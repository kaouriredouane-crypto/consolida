//! Gateway of the teaching budget to the full budget (PRD EX-PE80, EX-PE81).
//!
//! The settings (calendar, mapping, fees) live in the pedagogical record;
//! a publication creates an import batch (`AMOUNTS`) in the target version
//! for one entity and BU. It replaces the previous publication of the same
//! method there (its facts are superseded, never deleted) and is cancelled
//! like any batch (EX-I12), which brings the previous one back.

use serde::{Deserialize, Serialize};

use super::pedagogy_ops::key;
use super::{err, forbidden, store, ProjectService, ServiceResult};
use crate::pedagogy::bridge::GatewayCategory;
use crate::pedagogy::bridge::{
    default_calendar, nom_plan, nominal_calendar, parse_month, stat_plan, GatewayMapping, GatewayPlan,
    GatewaySettings, PermanentsBasis, TuitionFee, CATEGORIES,
};
use crate::pedagogy::workbook::WorkbookKind;
use crate::pedagogy::{nominal, stat};
use crate::project::data::{BatchSummary, ImportBatch, NewFact};
use crate::project::time::iso8601;
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{allowed, Permission, Target};

const MAX_MONTHS: usize = 24;
const MAX_WEIGHT: i64 = 10_000;
/// 10 million MAD per student and year.
const MAX_FEE: i64 = 1_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayTarget {
    pub version: String,
    pub entity: String,
    pub bu: String,
    /// Nominative method only; ignored for the statistical one.
    pub basis: PermanentsBasis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayRequest {
    pub kind: WorkbookKind,
    /// `None`: the plan is shown without checking a target.
    pub target: Option<GatewayTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewayView {
    pub kind: WorkbookKind,
    pub can_edit: bool,
    /// Saved settings, or the proposal when none is saved yet.
    pub settings: GatewaySettings,
    pub saved: bool,
    /// Programs of a statistical workbook (tuition fees).
    pub programs: Vec<String>,
    pub plan: GatewayPlan,
    /// Months of the plan outside the fiscal year of the target version.
    pub outside: Vec<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub outside_cents: i64,
    /// First and last months of the target version (`AAAA-MM`).
    pub range: Option<(String, String)>,
    /// Blocking reasons (i18n keys under `pedagogy.bridge.blocking`).
    pub blocking: Vec<String>,
    /// Publications of this method, newest first.
    pub publications: Vec<ImportBatch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GatewaySaveRequest {
    pub kind: WorkbookKind,
    pub settings: GatewaySettings,
}

/// Marker of the batches published by the gateway (`ImportBatch.sheet`).
fn marker(kind: WorkbookKind) -> String {
    format!("PEDAGOGIE-{}", key(kind))
}

fn invalid(key: &str) -> crate::error::AppError {
    err("INVALID_INPUT", key)
}

impl ProjectService {
    fn bridge_record(&self, kind: WorkbookKind) -> ServiceResult<super::PedagogyRecord> {
        self.load_pedagogy(kind)?
            .ok_or_else(|| err("NOT_FOUND", "pedagogy.bridge.noWorkbook"))
    }

    /// Proposal before any setting: the calendar of the workbook (nominative)
    /// or twelve months from October of the latest budget year
    /// (statistical); the accounts of the plan that fit, when they exist.
    pub(crate) fn proposed_bridge(&self, record: &super::PedagogyRecord) -> ServiceResult<GatewaySettings> {
        let settings = self.load_settings()?;
        let has = |code: &str| settings.accounts.iter().any(|a| a.code == code);
        let suggest = |c: GatewayCategory| match c {
            GatewayCategory::Vacations | GatewayCategory::Internships | GatewayCategory::Surveillance => {
                has("6136").then(|| "6136".to_owned())
            }
            GatewayCategory::Permanents => has("6171").then(|| "6171".to_owned()),
            GatewayCategory::Revenue => has("7111").then(|| "7111".to_owned()),
            // The withholding tax has no default (owner's decision): the
            // user chooses its account.
            GatewayCategory::Withholding | GatewayCategory::OtherCharges => None,
        };
        let mapping = CATEGORIES
            .iter()
            .map(|c| GatewayMapping {
                category: *c,
                account: suggest(*c),
            })
            .collect();
        let calendar = match (&record.stat, &record.nominal) {
            (_, Some(model)) => nominal_calendar(model),
            _ => {
                let year = settings
                    .versions
                    .iter()
                    .map(|v| v.fiscal_year)
                    .max()
                    .unwrap_or(2027);
                default_calendar(&format!("{:04}-10", year - 1))
            }
        };
        let tuition = record
            .stat
            .as_ref()
            .map(|m| {
                m.programs
                    .iter()
                    .map(|p| TuitionFee {
                        program: p.code.clone(),
                        cents: 0,
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(GatewaySettings {
            calendar,
            mapping,
            tuition,
        })
    }

    fn bridge_plan(
        record: &super::PedagogyRecord,
        settings: &GatewaySettings,
        basis: PermanentsBasis,
    ) -> GatewayPlan {
        match (&record.stat, &record.nominal) {
            (Some(model), _) => stat_plan(&stat::run(model), settings),
            (_, Some(model)) => nom_plan(model, &nominal::run(model), settings, basis),
            _ => GatewayPlan::default(),
        }
    }

    fn publications(&self, kind: WorkbookKind) -> ServiceResult<Vec<ImportBatch>> {
        let tag = marker(kind);
        let mut out: Vec<ImportBatch> = self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .filter(|b| b.sheet == tag)
            .collect();
        out.reverse();
        Ok(out)
    }

    /// Fiscal range of a version for an entity.
    fn target_range(&self, target: &GatewayTarget) -> ServiceResult<(String, String)> {
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == target.version)
            .ok_or_else(|| invalid("pedagogy.bridge.errors.version"))?;
        let entity = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .find(|e| e.code == target.entity)
            .ok_or_else(|| invalid("pedagogy.bridge.errors.entity"))?;
        let bu_ok = self
            .repo
            .business_units()
            .map_err(store)?
            .iter()
            .any(|b| b.code == target.bu && b.entity == target.entity);
        if !bu_ok {
            return Err(invalid("pedagogy.bridge.errors.bu"));
        }
        Ok(fiscal_range(version.fiscal_year, entity.fy_start_month))
    }

    /// Settings, plan and publications of a method.
    pub fn pedagogy_bridge(&mut self, req: GatewayRequest, now_ms: i64) -> ServiceResult<GatewayView> {
        let user = self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let record = self.bridge_record(req.kind)?;
        let saved = record.bridge.is_some();
        let settings = match &record.bridge {
            Some(s) => s.clone(),
            None => self.proposed_bridge(&record)?,
        };
        let basis = req.target.as_ref().map_or(PermanentsBasis::Cash, |t| t.basis);
        let plan = Self::bridge_plan(&record, &settings, basis);
        let mut blocking = Vec::new();
        if !plan.unmapped().is_empty() {
            blocking.push("unmapped".to_owned());
        }
        if !plan.unspread().is_empty() {
            blocking.push("unspread".to_owned());
        }
        let (range, outside, outside_cents) = match &req.target {
            Some(t) => {
                let (from, to) = self.target_range(t)?;
                let out: Vec<_> = plan
                    .lines
                    .iter()
                    .filter(|l| l.period < from || l.period > to)
                    .collect();
                let mut months: Vec<String> = out.iter().map(|l| l.period.clone()).collect();
                months.sort();
                months.dedup();
                let cents = out.iter().map(|l| l.cents).sum();
                if out.len() == plan.lines.len() {
                    blocking.push("outsideYear".to_owned());
                }
                (Some((from, to)), months, cents)
            }
            None => (None, Vec::new(), 0),
        };
        if plan.lines.is_empty() {
            blocking.push("empty".to_owned());
        }
        Ok(GatewayView {
            kind: req.kind,
            can_edit: allowed(user.role, &user.scope, Permission::EditData, Target::Global),
            programs: record
                .stat
                .as_ref()
                .map(|m| m.programs.iter().map(|p| p.code.clone()).collect())
                .unwrap_or_default(),
            settings,
            saved,
            plan,
            outside,
            outside_cents,
            range,
            blocking,
            publications: self.publications(req.kind)?,
        })
    }

    /// Saves the calendar, the mapping and the fees of a method.
    pub fn pedagogy_bridge_save(&mut self, req: GatewaySaveRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Global)?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let mut record = self.bridge_record(req.kind)?;
        let s = &req.settings;
        let mut months: Vec<&str> = s.calendar.iter().map(|m| m.month.as_str()).collect();
        months.sort_unstable();
        months.dedup();
        let calendar_ok = !s.calendar.is_empty()
            && s.calendar.len() <= MAX_MONTHS
            && months.len() == s.calendar.len()
            && s.calendar.iter().all(|m| {
                parse_month(&m.month).is_some()
                    && [m.s1, m.s2, m.annual]
                        .iter()
                        .all(|w| (0..=MAX_WEIGHT).contains(w))
            });
        if !calendar_ok {
            return Err(invalid("pedagogy.bridge.errors.calendar"));
        }
        let settings = self.load_settings()?;
        let accounts_ok = s.mapping.len() <= CATEGORIES.len()
            && s.mapping.iter().all(|m| {
                m.account
                    .as_ref()
                    .is_none_or(|a| settings.accounts.iter().any(|x| &x.code == a))
            });
        if !accounts_ok {
            return Err(invalid("pedagogy.bridge.errors.account"));
        }
        let fees_ok = s.tuition.len() <= 50
            && s.tuition
                .iter()
                .all(|f| (0..=MAX_FEE).contains(&f.cents) && f.program.chars().count() <= 100);
        if !fees_ok {
            return Err(invalid("pedagogy.bridge.errors.fee"));
        }
        let before = record.bridge.clone();
        record.bridge = Some(req.settings.clone());
        self.store_pedagogy(&record)?;
        self.audit(
            now_ms,
            "PEDAGOGY_BRIDGE_SAVED",
            "pedagogy",
            key(req.kind),
            before.as_ref(),
            Some(&req.settings),
        )
    }

    /// Publishes the plan into the full budget (EX-PE81).
    pub fn pedagogy_publish(&mut self, req: GatewayRequest, now_ms: i64) -> ServiceResult<ImportBatch> {
        let target = req
            .target
            .clone()
            .ok_or_else(|| invalid("pedagogy.bridge.errors.version"))?;
        let user = self.require(now_ms, Permission::EditData, Target::Entity(&target.entity))?;
        self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
        let view = self.pedagogy_bridge(req.clone(), now_ms)?;
        if !view.saved {
            return Err(invalid("pedagogy.bridge.errors.notSaved"));
        }
        if !view.blocking.is_empty() {
            return Err(invalid("pedagogy.bridge.errors.blocking"));
        }
        let settings = self.load_settings()?;
        if settings
            .versions
            .iter()
            .any(|v| v.code == target.version && v.locked)
        {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &target.version,
                None::<&()>,
                None::<&()>,
            );
            return Err(invalid("import.errors.locked"));
        }
        if !allowed(
            user.role,
            &user.scope,
            Permission::EditData,
            Target::Bu {
                entity: &target.entity,
                bu: &target.bu,
            },
        ) {
            return Err(forbidden());
        }
        let record = self.bridge_record(req.kind)?;
        let (from, to) = view
            .range
            .clone()
            .ok_or_else(|| invalid("pedagogy.bridge.errors.version"))?;
        let facts: Vec<NewFact> = view
            .plan
            .lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.period >= from && l.period <= to)
            .map(|(i, l)| NewFact {
                version: target.version.clone(),
                entity: target.entity.clone(),
                bu: target.bu.clone(),
                account: l.account.clone(),
                period: l.period.clone(),
                cents: l.cents,
                partner: None,
                source_code: format!("PED-{:?}", l.category).to_uppercase(),
                source_label: record.file_name.clone(),
                row: u32::try_from(i + 1).unwrap_or(u32::MAX),
            })
            .collect();
        // The previous publication of this method for the same target is
        // replaced: its facts are superseded, and come back if this batch is
        // cancelled.
        let tag = marker(req.kind);
        let mut supersede = Vec::new();
        for b in self.repo.batches().map_err(store)? {
            let same = b.sheet == tag
                && b.status == "ACTIVE"
                && b.summary.versions == [target.version.clone()]
                && b.summary.entities == [target.entity.clone()]
                && b.summary.bus == [target.bu.clone()];
            if same {
                supersede.extend(
                    self.repo
                        .batch_facts(b.id, 0)
                        .map_err(store)?
                        .into_iter()
                        .filter(|f| f.superseded_by.is_none())
                        .map(|f| f.id),
                );
            }
        }
        let mut periods: Vec<String> = facts.iter().map(|f| f.period.clone()).collect();
        periods.sort();
        periods.dedup();
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let mut batch = ImportBatch {
            id: 0,
            kind: "AMOUNTS".into(),
            file_name: record.file_name.clone(),
            file_sha256: String::new(),
            sheet: tag,
            mode: "REPLACE".into(),
            rows_read: count(view.plan.lines.len()),
            facts: count(facts.len()),
            status: "ACTIVE".into(),
            created_at: iso8601(now_ms),
            created_by: user.login.clone(),
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: vec![target.version.clone()],
                entities: vec![target.entity.clone()],
                bus: vec![target.bu.clone()],
                periods,
                total_cents: facts.iter().map(|f| f.cents).sum(),
                replaced: count(supersede.len()),
                to_classify: 0,
            },
        };
        batch.id = self
            .repo
            .insert_import(&batch, &facts, &supersede)
            .map_err(store)?;
        self.audit(
            now_ms,
            "PEDAGOGY_PUBLISHED",
            "import_batch",
            &batch.id.to_string(),
            None::<&()>,
            Some(&(&batch, &target)),
        )?;
        Ok(batch)
    }
}
