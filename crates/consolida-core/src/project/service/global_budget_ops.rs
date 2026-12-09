//! Global budget of an entity (roadmap step 3): a balance of classes 6 and
//! 7 entered in the application, account by account.
//!
//! - The accounts shown are those the entity uses: present in its imported
//!   balances (any version), fed by the teaching budget, or added by hand.
//! - The amounts published by the teaching budget gateway are shown and
//!   locked (changed in the teaching budget only); a complement can be
//!   entered on the same account. Other imports of the version are shown
//!   too, so that nothing is counted twice.
//! - A reference version (actuals or budget of the previous year, or none)
//!   gives a starting point and a monthly profile.
//! - Saving keeps the entry (catalog `GLOBAL_BUDGET`) and writes it to the
//!   version as one batch on the « Non réparti » BU of the entity, which
//!   replaces the previous entry of the same version and entity.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::budget::{normalize, BudgetLine};
use crate::import::unallocated_bu;
use crate::project::data::{BatchSummary, ImportBatch, NewFact};
use crate::project::settings::Version;
use crate::project::time::iso8601;
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{allowed, Permission, Target};

const KIND: &str = "GLOBAL_BUDGET";
/// Marker of the batches written by the global budget (`ImportBatch.sheet`).
pub const GLOBAL_BUDGET_SHEET: &str = "BUDGET-GLOBAL";
const PEDAGOGY_PREFIX: &str = "PEDAGOGIE-";
/// Version kinds that take a global budget.
pub const BUDGET_KINDS: [&str; 3] = ["BUDGET_INITIAL", "BUDGET_REVISE", "SCENARIO"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GlobalBudgetRequest {
    pub version: String,
    pub entity: String,
    /// Reference version: `None` keeps the saved one (or the default:
    /// actuals, then budget, of the previous year); `Some("")` means none.
    pub reference: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GlobalBudgetSaveRequest {
    pub version: String,
    pub entity: String,
    /// `""`: no reference.
    pub reference: String,
    pub lines: Vec<BudgetLine>,
}

/// One account of the global budget; every vector has one amount per month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GlobalBudgetRow {
    pub account: String,
    pub label_fr: String,
    pub label_en: String,
    /// `PRODUIT` or `CHARGE`.
    pub nature: String,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub reference: Vec<i64>,
    /// Published by the teaching budget gateway (locked).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub pedagogy: Vec<i64>,
    /// Other imports of the version (locked).
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub imported: Vec<i64>,
    /// Amount entered in the global budget, if any.
    pub line: Option<BudgetLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct GlobalBudgetView {
    pub version: String,
    pub entity: String,
    pub can_edit: bool,
    pub locked: bool,
    /// BU that receives the entry.
    pub bu: String,
    /// Months of the fiscal year of the version for this entity (`AAAA-MM`).
    pub months: Vec<String>,
    /// Chosen reference version (`None`: no reference).
    pub reference: Option<String>,
    /// Versions that can serve as reference.
    pub references: Vec<String>,
    pub rows: Vec<GlobalBudgetRow>,
    pub saved_at: Option<String>,
    pub saved_by: Option<String>,
}

/// Entry kept in the catalog, one per version and entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlobalBudgetRecord {
    version: String,
    entity: String,
    reference: String,
    lines: Vec<BudgetLine>,
    saved_at: String,
    saved_by: String,
}

fn invalid(key: &str) -> crate::error::AppError {
    err("INVALID_INPUT", key)
}

fn record_key(version: &str, entity: &str) -> String {
    format!("{version}|{entity}")
}

/// The twelve months of a fiscal year (`AAAA-MM`).
pub(super) fn fiscal_months(fiscal_year: i32, start_month: u32) -> Vec<String> {
    let (from, _) = fiscal_range(fiscal_year, start_month);
    let year: i32 = from.get(..4).and_then(|y| y.parse().ok()).unwrap_or(fiscal_year);
    let month: i32 = from.get(5..).and_then(|m| m.parse().ok()).unwrap_or(1);
    (0..12)
        .map(|i| {
            let n = month - 1 + i;
            format!("{:04}-{:02}", year + n / 12, n % 12 + 1)
        })
        .collect()
}

/// Amounts by account and month index.
type Grid = BTreeMap<String, Vec<i64>>;

fn add(grid: &mut Grid, account: &str, index: usize, cents: i64) {
    let row = grid.entry(account.to_owned()).or_insert_with(|| vec![0; 12]);
    if let Some(m) = row.get_mut(index) {
        *m = m.saturating_add(cents);
    }
}

impl ProjectService {
    fn load_global_budget(&self, version: &str, entity: &str) -> ServiceResult<Option<GlobalBudgetRecord>> {
        Ok(self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<GlobalBudgetRecord>(j).ok())
            .find(|r| r.version == version && r.entity == entity))
    }

    /// Creates the « Non réparti » BU of an entity when it does not exist.
    pub(super) fn ensure_unallocated_bu(&mut self, entity: &str, now_ms: i64) -> ServiceResult<String> {
        let code = unallocated_bu(entity);
        let exists = self
            .repo
            .business_units()
            .map_err(store)?
            .iter()
            .any(|b| b.code == code);
        if !exists {
            let bu = crate::project::model::BusinessUnit {
                code: code.clone(),
                name: super::import_ops::UNALLOCATED_NAME.to_owned(),
                entity: entity.to_owned(),
                budget_type: "MIXTE".into(),
                role: "SUPPORT".into(),
                owner: String::new(),
                active: true,
            };
            bu.validate().map_err(invalid)?;
            self.repo.upsert_business_unit(&bu).map_err(store)?;
            self.audit(now_ms, "BU_CREATE", "bu", &bu.code, None::<&()>, Some(&bu))?;
        }
        Ok(code)
    }

    pub(super) fn budget_version(&self, code: &str) -> ServiceResult<(Version, Vec<Version>)> {
        let versions = self.load_settings()?.versions;
        let version = versions
            .iter()
            .find(|v| v.code == code)
            .cloned()
            .ok_or_else(|| invalid("globalBudget.errors.version"))?;
        if !BUDGET_KINDS.contains(&version.kind.as_str()) {
            return Err(invalid("globalBudget.errors.kind"));
        }
        Ok((version, versions))
    }

    pub(super) fn entity_start(&self, entity: &str) -> ServiceResult<u32> {
        self.repo
            .entities()
            .map_err(store)?
            .into_iter()
            .find(|e| e.code == entity)
            .map(|e| e.fy_start_month)
            .ok_or_else(|| invalid("globalBudget.errors.entity"))
    }

    /// Facts of the entity in a version, by account and month of `months`.
    /// With `split`, the facts are sorted into (teaching budget, other
    /// imports); the global budget's own batches are left out.
    fn entity_grids(&self, version: &str, entity: &str, months: &[String]) -> ServiceResult<(Grid, Grid)> {
        let sheets: HashMap<i64, String> = self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .map(|b| (b.id, b.sheet))
            .collect();
        let index: HashMap<&str, usize> = months.iter().enumerate().map(|(i, m)| (m.as_str(), i)).collect();
        let (mut pedagogy, mut other) = (Grid::new(), Grid::new());
        for f in self.repo.active_facts("AMOUNTS", version).map_err(store)? {
            if f.data.entity != entity {
                continue;
            }
            let (Some(account), Some(&i)) = (f.data.account.as_deref(), index.get(f.data.period.as_str()))
            else {
                continue;
            };
            let sheet = sheets.get(&f.batch).map(String::as_str).unwrap_or_default();
            if sheet == GLOBAL_BUDGET_SHEET || sheet == super::analytic_ops::ANALYTIC_SHEET {
                continue;
            }
            if sheet.starts_with(PEDAGOGY_PREFIX) {
                add(&mut pedagogy, account, i, f.data.cents);
            } else {
                add(&mut other, account, i, f.data.cents);
            }
        }
        Ok((pedagogy, other))
    }

    /// The reference grid: all the facts of the entity in the reference
    /// version, month by month of its own fiscal year.
    fn reference_grid(&self, reference: &Version, entity: &str, start: u32) -> ServiceResult<Grid> {
        let months = fiscal_months(reference.fiscal_year, start);
        let (pedagogy, other) = self.entity_grids(&reference.code, entity, &months)?;
        let mut grid = other;
        for (account, values) in pedagogy {
            for (i, v) in values.into_iter().enumerate() {
                add(&mut grid, &account, i, v);
            }
        }
        // The global budget of the reference counts too.
        if let Some(r) = self.load_global_budget(&reference.code, entity)? {
            for l in &r.lines {
                for (i, v) in l.months.iter().enumerate() {
                    add(&mut grid, &l.account, i, *v);
                }
            }
        }
        Ok(grid)
    }

    /// Accounts the entity has used in any version.
    fn accounts_used(&self, entity: &str, versions: &[Version]) -> ServiceResult<BTreeSet<String>> {
        let mut used = BTreeSet::new();
        for v in versions {
            for f in self.repo.active_facts("AMOUNTS", &v.code).map_err(store)? {
                if f.data.entity == entity {
                    used.extend(f.data.account);
                }
            }
        }
        Ok(used)
    }

    pub fn global_budget(
        &mut self,
        req: GlobalBudgetRequest,
        now_ms: i64,
    ) -> ServiceResult<GlobalBudgetView> {
        let user = self.require(now_ms, Permission::ViewDashboards, Target::Entity(&req.entity))?;
        let (version, versions) = self.budget_version(&req.version)?;
        let start = self.entity_start(&req.entity)?;
        let saved = self.load_global_budget(&req.version, &req.entity)?;
        let references: Vec<String> = versions
            .iter()
            .filter(|v| v.code != version.code)
            .map(|v| v.code.clone())
            .collect();
        let default_reference = || {
            ["REALISE", "BUDGET_INITIAL", "BUDGET_REVISE"]
                .iter()
                .find_map(|kind| {
                    versions
                        .iter()
                        .find(|v| v.fiscal_year == version.fiscal_year - 1 && v.kind == *kind)
                        .map(|v| v.code.clone())
                })
        };
        let chosen = match (&req.reference, &saved) {
            (Some(r), _) => Some(r.clone()).filter(|r| !r.is_empty()),
            (None, Some(s)) => Some(s.reference.clone()).filter(|r| !r.is_empty()),
            (None, None) => default_reference(),
        };
        let reference = match &chosen {
            Some(code) => Some(
                versions
                    .iter()
                    .find(|v| v.code == *code && v.code != version.code)
                    .cloned()
                    .ok_or_else(|| invalid("globalBudget.errors.reference"))?,
            ),
            None => None,
        };
        let months = fiscal_months(version.fiscal_year, start);
        let (pedagogy, imported) = self.entity_grids(&version.code, &req.entity, &months)?;
        let reference_grid = match &reference {
            Some(r) => self.reference_grid(r, &req.entity, start)?,
            None => Grid::new(),
        };
        let lines: BTreeMap<String, BudgetLine> = saved
            .as_ref()
            .map(|s| s.lines.iter().map(|l| (l.account.clone(), l.clone())).collect())
            .unwrap_or_default();

        let mut used = self.accounts_used(&req.entity, &versions)?;
        used.extend(pedagogy.keys().cloned());
        used.extend(lines.keys().cloned());
        let accounts = self.load_settings()?.accounts;
        let mut chart: Vec<_> = accounts.iter().filter(|a| used.contains(&a.code)).collect();
        chart.sort_by(|a, b| {
            (a.nature != "PRODUIT", a.sort, &a.code).cmp(&(b.nature != "PRODUIT", b.sort, &b.code))
        });
        let zeros = || vec![0; 12];
        let rows = chart
            .into_iter()
            .map(|a| GlobalBudgetRow {
                account: a.code.clone(),
                label_fr: a.label_fr.clone(),
                label_en: a.label_en.clone(),
                nature: a.nature.clone(),
                reference: reference_grid.get(&a.code).cloned().unwrap_or_else(zeros),
                pedagogy: pedagogy.get(&a.code).cloned().unwrap_or_else(zeros),
                imported: imported.get(&a.code).cloned().unwrap_or_else(zeros),
                line: lines.get(&a.code).cloned(),
            })
            .collect();
        let can_edit = !version.locked
            && allowed(
                user.role,
                &user.scope,
                Permission::EditData,
                Target::Entity(&req.entity),
            );
        Ok(GlobalBudgetView {
            version: version.code.clone(),
            entity: req.entity.clone(),
            can_edit,
            locked: version.locked,
            bu: unallocated_bu(&req.entity),
            months,
            reference: reference.map(|r| r.code),
            references,
            rows,
            saved_at: saved.as_ref().map(|s| s.saved_at.clone()),
            saved_by: saved.map(|s| s.saved_by),
        })
    }

    /// Saves the entry and writes it to the version (one batch that
    /// replaces the previous entry of the same version and entity).
    pub fn global_budget_save(
        &mut self,
        req: GlobalBudgetSaveRequest,
        now_ms: i64,
    ) -> ServiceResult<GlobalBudgetView> {
        let user = self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let (version, versions) = self.budget_version(&req.version)?;
        if version.locked {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &version.code,
                None::<&()>,
                None::<&()>,
            );
            return Err(invalid("import.errors.locked"));
        }
        let start = self.entity_start(&req.entity)?;
        let reference = if req.reference.is_empty() {
            None
        } else {
            Some(
                versions
                    .iter()
                    .find(|v| v.code == req.reference && v.code != version.code)
                    .cloned()
                    .ok_or_else(|| invalid("globalBudget.errors.reference"))?,
            )
        };
        let reference_grid = match &reference {
            Some(r) => self.reference_grid(r, &req.entity, start)?,
            None => Grid::new(),
        };
        let accounts = self.load_settings()?.accounts;
        let mut seen = BTreeSet::new();
        let mut lines = Vec::with_capacity(req.lines.len());
        for l in &req.lines {
            if !accounts.iter().any(|a| a.code == l.account) {
                return Err(invalid("globalBudget.errors.account"));
            }
            if !seen.insert(l.account.clone()) {
                return Err(invalid("globalBudget.errors.duplicate"));
            }
            let profile = reference_grid.get(&l.account).map(Vec::as_slice);
            lines.push(normalize(l, 12, profile).map_err(|e| invalid(e.key()))?);
        }
        let months = fiscal_months(version.fiscal_year, start);
        let bu = self.ensure_unallocated_bu(&req.entity, now_ms)?;
        let facts: Vec<NewFact> = lines
            .iter()
            .enumerate()
            .flat_map(|(row, l)| {
                let (version, entity, bu) = (&req.version, &req.entity, &bu);
                l.months
                    .iter()
                    .zip(&months)
                    .filter(|(cents, _)| **cents != 0)
                    .map(move |(cents, period)| NewFact {
                        version: version.clone(),
                        entity: entity.clone(),
                        bu: bu.clone(),
                        account: Some(l.account.clone()),
                        period: period.clone(),
                        cents: *cents,
                        partner: None,
                        // The account itself is the sub-account (analytical
                        // allocation rules match it); the label keeps the phasing.
                        source_code: l.account.clone(),
                        source_label: format!("BG-{:?}", l.phasing).to_uppercase(),
                        row: u32::try_from(row + 1).unwrap_or(u32::MAX),
                    })
            })
            .collect();
        let mut supersede = Vec::new();
        for b in self.repo.batches().map_err(store)? {
            let same = b.sheet == GLOBAL_BUDGET_SHEET
                && b.status == "ACTIVE"
                && b.summary.versions == [req.version.clone()]
                && b.summary.entities == [req.entity.clone()];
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
        let at = iso8601(now_ms);
        if !facts.is_empty() || !supersede.is_empty() {
            let mut periods: Vec<String> = facts.iter().map(|f| f.period.clone()).collect();
            periods.sort();
            periods.dedup();
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            let batch = ImportBatch {
                id: 0,
                kind: "AMOUNTS".into(),
                file_name: "Budget global".into(),
                file_sha256: String::new(),
                sheet: GLOBAL_BUDGET_SHEET.into(),
                mode: "REPLACE".into(),
                rows_read: count(lines.len()),
                facts: count(facts.len()),
                status: "ACTIVE".into(),
                created_at: at.clone(),
                created_by: user.login.clone(),
                cancelled_at: None,
                cancelled_by: None,
                summary: BatchSummary {
                    versions: vec![req.version.clone()],
                    entities: vec![req.entity.clone()],
                    bus: vec![bu.clone()],
                    periods,
                    total_cents: facts.iter().map(|f| f.cents).sum(),
                    replaced: count(supersede.len()),
                    to_classify: 0,
                },
            };
            self.repo
                .insert_import(&batch, &facts, &supersede)
                .map_err(store)?;
        }
        let record = GlobalBudgetRecord {
            version: req.version.clone(),
            entity: req.entity.clone(),
            reference: req.reference.clone(),
            lines,
            saved_at: at,
            saved_by: user.login.clone(),
        };
        let json = serde_json::to_string(&record).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(KIND, &record_key(&req.version, &req.entity), 0, &json)
            .map_err(store)?;
        let summary = (
            record.lines.len(),
            facts.len(),
            facts.iter().map(|f| f.cents).sum::<i64>(),
        );
        self.audit(
            now_ms,
            "GLOBAL_BUDGET_SAVED",
            "global_budget",
            &record_key(&req.version, &req.entity),
            None::<&()>,
            Some(&summary),
        )?;
        self.global_budget(
            GlobalBudgetRequest {
                version: req.version,
                entity: req.entity,
                reference: Some(req.reference),
            },
            now_ms,
        )
    }
}

#[cfg(test)]
impl ProjectService {
    /// Locks a version without the validation circuit (tests only).
    pub(crate) fn lock_for_tests(&mut self, code: &str) {
        use crate::project::settings::SettingRecord;
        let mut v = self
            .load_settings()
            .ok()
            .and_then(|s| s.versions.into_iter().find(|v| v.code == code))
            .unwrap_or_else(|| panic!("version {code}"));
        v.locked = true;
        let json = serde_json::to_string(&v).unwrap();
        let record = SettingRecord::Version(v);
        self.repo
            .put_catalog(record.kind().name(), &record.key(), record.sort(), &json)
            .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::fiscal_months;

    #[test]
    fn fiscal_months_follow_the_entity_start() {
        let m = fiscal_months(2027, 9);
        assert_eq!(
            (m[0].as_str(), m[11].as_str(), m.len()),
            ("2026-09", "2027-08", 12)
        );
        let m = fiscal_months(2027, 1);
        assert_eq!((m[0].as_str(), m[11].as_str()), ("2027-01", "2027-12"));
    }
}
