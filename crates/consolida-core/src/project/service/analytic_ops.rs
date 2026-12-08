//! Analytical allocation (roadmap step 4): rules of an entity that move the
//! amounts of its « Non réparti » BU to its BUs, in every version.
//!
//! - The rules are kept per entity (catalog `ANALYTIC_RULES`) and apply to
//!   every version, budget and actuals alike.
//! - The view shows, account by account and sub-account by sub-account, the
//!   amount of the « Non réparti » BU, the rule applied, the share of each
//!   BU and the part that stays unallocated.
//! - Applying writes one batch (`RÉPARTITION`) per version and entity, which
//!   replaces the previous one: for each source fact, the parts on the
//!   target BUs and the opposite on the « Non réparti » BU. The source facts
//!   stay intact and traceable.
//! - `KEY` rules use the allocation keys of the settings: fixed shares,
//!   driver (over the months of the version) or revenue (products of the
//!   BU in the version, after the allocation of the products).

use std::collections::{BTreeMap, HashMap};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::analytic::{allocate, validate, AnalyticRule, RuleMethod, RuleScope, SourceAmount, Weights};
use crate::import::unallocated_bu;
use crate::project::data::{BatchSummary, Fact, ImportBatch, NewFact};
use crate::project::settings::{ProjectSettings as Settings, Version};
use crate::project::time::iso8601;
use crate::security::permissions::{allowed, Permission, Target};

const RULES_KIND: &str = "ANALYTIC_RULES";
const RUN_KIND: &str = "ANALYTIC_RUN";
/// Marker of the batches written by the allocation (`ImportBatch.sheet`).
pub const ANALYTIC_SHEET: &str = "REPARTITION";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticRequest {
    pub version: String,
    pub entity: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticRulesSaveRequest {
    /// Version shown after saving.
    pub version: String,
    pub entity: String,
    pub rules: Vec<AnalyticRule>,
}

/// A BU or an allocation key that a rule can name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticOption {
    pub code: String,
    pub name: String,
    /// Method of a key (`FIXED`, `DRIVER`, `REVENUE`); empty for a BU.
    pub method: String,
}

/// Amounts of a line or a total: source, share of each BU (in the order
/// of `AnalyticView.bus`) and unallocated part, over the whole version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticAmounts {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub cents: i64,
    #[cfg_attr(feature = "ts", ts(type = "Array<number>"))]
    pub parts: Vec<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub kept: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticRow {
    pub account: String,
    /// Own account code of the entity.
    pub source_code: String,
    pub label_fr: String,
    pub label_en: String,
    /// `PRODUIT` or `CHARGE`.
    pub nature: String,
    /// Code of the rule applied, if any.
    pub rule: Option<String>,
    /// The rule's key has no usable weight in this version.
    pub empty_key: bool,
    pub amounts: AnalyticAmounts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AnalyticView {
    pub version: String,
    pub entity: String,
    /// Every version (allocation applies to budget and actuals alike).
    pub versions: Vec<String>,
    pub can_edit: bool,
    pub locked: bool,
    /// The « Non réparti » BU of the entity.
    pub bu: String,
    /// BUs that can receive an allocation.
    pub bus: Vec<AnalyticOption>,
    pub keys: Vec<AnalyticOption>,
    pub rules: Vec<AnalyticRule>,
    pub rows: Vec<AnalyticRow>,
    pub products: AnalyticAmounts,
    pub charges: AnalyticAmounts,
    pub rules_saved_at: Option<String>,
    pub rules_saved_by: Option<String>,
    pub applied_at: Option<String>,
    pub applied_by: Option<String>,
    /// The batch written differs from what the rules give now (amounts of
    /// the « Non réparti » BU or rules changed since).
    pub stale: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RulesRecord {
    entity: String,
    rules: Vec<AnalyticRule>,
    saved_at: String,
    saved_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RunRecord {
    version: String,
    entity: String,
    applied_at: String,
    applied_by: String,
}

fn invalid(key: &str) -> crate::error::AppError {
    err("INVALID_INPUT", key)
}

fn run_key(version: &str, entity: &str) -> String {
    format!("{version}|{entity}")
}

/// Movement key: (BU, account, period, own account code).
type MoveKey = (String, String, String, String);

/// What the rules give for a version and an entity.
struct Computed {
    rows: Vec<AnalyticRow>,
    facts: Vec<NewFact>,
}

impl ProjectService {
    fn load_rules(&self, entity: &str) -> ServiceResult<Option<RulesRecord>> {
        Ok(self
            .repo
            .catalog(RULES_KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<RulesRecord>(j).ok())
            .find(|r| r.entity == entity))
    }

    fn load_run(&self, version: &str, entity: &str) -> ServiceResult<Option<RunRecord>> {
        Ok(self
            .repo
            .catalog(RUN_KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<RunRecord>(j).ok())
            .find(|r| r.version == version && r.entity == entity))
    }

    fn analytic_version(&self, settings: &Settings, code: &str) -> ServiceResult<Version> {
        settings
            .versions
            .iter()
            .find(|v| v.code == code)
            .cloned()
            .ok_or_else(|| invalid("analytic.errors.version"))
    }

    /// BUs of the entity that can receive an allocation.
    fn analytic_targets(&self, entity: &str) -> ServiceResult<Vec<AnalyticOption>> {
        let nr = unallocated_bu(entity);
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == entity)
        {
            return Err(invalid("analytic.errors.entity"));
        }
        let mut bus: Vec<AnalyticOption> = self
            .repo
            .business_units()
            .map_err(store)?
            .into_iter()
            .filter(|b| b.entity == entity && b.active && b.code != nr)
            .map(|b| AnalyticOption {
                code: b.code,
                name: b.name,
                method: String::new(),
            })
            .collect();
        bus.sort_by(|a, b| a.code.cmp(&b.code));
        Ok(bus)
    }

    /// Batches of the allocation (by id) and the sheets of all batches.
    fn batch_sheets(&self) -> ServiceResult<HashMap<i64, String>> {
        Ok(self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .map(|b| (b.id, b.sheet))
            .collect())
    }

    /// Weights of a `KEY` rule for the entity in a version.
    fn key_weights(
        settings: &Settings,
        key: &str,
        targets: &[AnalyticOption],
        drivers: &[Fact],
        revenue: &HashMap<String, i64>,
    ) -> Option<Weights> {
        let key = settings.allocation_keys.iter().find(|k| k.code == key)?;
        let agg = key
            .driver
            .as_ref()
            .and_then(|d| settings.drivers.iter().find(|u| u.code == *d))
            .map_or("SUM", |u| u.agg_mode.as_str());
        let weights: Vec<(String, Decimal)> = key
            .targets
            .iter()
            .filter(|t| targets.iter().any(|o| o.code == t.bu))
            .map(|t| {
                let w = match key.method.as_str() {
                    "FIXED" => Decimal::from(t.share_bps.unwrap_or(0).max(0)),
                    "DRIVER" => {
                        let mut by_month: BTreeMap<&str, i64> = BTreeMap::new();
                        for d in drivers.iter().filter(|d| {
                            d.data.bu == t.bu && d.data.account.as_deref() == key.driver.as_deref()
                        }) {
                            *by_month.entry(d.data.period.as_str()).or_default() += d.data.cents;
                        }
                        let sum: i64 = by_month.values().sum();
                        let w = match agg {
                            "AVG" if !by_month.is_empty() => Decimal::from(sum)
                                .checked_div(Decimal::from(by_month.len() as i64))
                                .unwrap_or(Decimal::ZERO),
                            "LAST" => Decimal::from(by_month.values().next_back().copied().unwrap_or(0)),
                            _ => Decimal::from(sum),
                        };
                        w.max(Decimal::ZERO)
                    }
                    _ => Decimal::from(revenue.get(&t.bu).copied().unwrap_or(0).max(0)),
                };
                (t.bu.clone(), w)
            })
            .collect();
        let w = Weights {
            targets: weights,
            kept: Decimal::ZERO,
        };
        w.targets.iter().any(|(_, x)| *x > Decimal::ZERO).then_some(w)
    }

    /// Applies the rules to the facts of the « Non réparti » BU.
    fn analytic_compute(
        &self,
        settings: &Settings,
        version: &str,
        entity: &str,
        rules: &[AnalyticRule],
        targets: &[AnalyticOption],
    ) -> ServiceResult<Computed> {
        let nr = unallocated_bu(entity);
        let sheets = self.batch_sheets()?;
        let sheet = |f: &Fact| sheets.get(&f.batch).map(String::as_str).unwrap_or_default();
        let parents: HashMap<&str, Option<&str>> = settings
            .accounts
            .iter()
            .map(|a| (a.code.as_str(), a.parent.as_deref()))
            .collect();
        let chart: HashMap<&str, &crate::project::settings::Account> =
            settings.accounts.iter().map(|a| (a.code.as_str(), a)).collect();
        let lineage = |code: &str| {
            let mut out = vec![code.to_owned()];
            let mut cur = parents.get(code).copied().flatten();
            while let Some(p) = cur {
                if out.iter().any(|o| o == p) || out.len() > 8 {
                    break;
                }
                out.push(p.to_owned());
                cur = parents.get(p).copied().flatten();
            }
            out
        };
        let facts = self.repo.active_facts("AMOUNTS", version).map_err(store)?;
        let mut sources: Vec<(&Fact, SourceAmount)> = Vec::new();
        let mut revenue: HashMap<String, i64> = HashMap::new();
        for f in facts
            .iter()
            .filter(|f| f.data.entity == entity && sheet(f) != ANALYTIC_SHEET)
        {
            let Some(account) = f.data.account.as_deref() else {
                continue;
            };
            let nature = chart.get(account).map_or("CHARGE", |a| a.nature.as_str());
            if f.data.bu == nr {
                sources.push((
                    f,
                    SourceAmount {
                        source_code: f.data.source_code.clone(),
                        accounts: lineage(account),
                        nature: nature.to_owned(),
                        cents: f.data.cents,
                    },
                ));
            } else if nature == "PRODUIT" {
                *revenue.entry(f.data.bu.clone()).or_default() += f.data.cents;
            }
        }
        let drivers: Vec<Fact> = self
            .repo
            .active_facts("DRIVERS", version)
            .map_err(store)?
            .into_iter()
            .filter(|d| d.data.entity == entity)
            .collect();
        let weights_for = |revenue: &HashMap<String, i64>| -> Vec<Option<Weights>> {
            rules
                .iter()
                .map(|r| match r.method {
                    RuleMethod::Shares => Some(Weights::of_shares(&r.shares)),
                    RuleMethod::Key => r
                        .key
                        .as_deref()
                        .and_then(|k| Self::key_weights(settings, k, targets, &drivers, revenue)),
                })
                .collect()
        };
        // Products first: the revenue keys of the charges then see the
        // products allocated to the BUs.
        let (products, charges): (Vec<_>, Vec<_>) =
            sources.into_iter().partition(|(_, s)| s.nature == "PRODUIT");
        let amounts: Vec<SourceAmount> = products.iter().map(|(_, s)| s.clone()).collect();
        let first = allocate(&amounts, rules, &weights_for(&revenue));
        for a in &first {
            for p in &a.parts {
                *revenue.entry(p.bu.clone()).or_default() += p.cents;
            }
        }
        let amounts: Vec<SourceAmount> = charges.iter().map(|(_, s)| s.clone()).collect();
        let second = allocate(&amounts, rules, &weights_for(&revenue));

        let index: HashMap<&str, usize> = targets
            .iter()
            .enumerate()
            .map(|(i, t)| (t.code.as_str(), i))
            .collect();
        let mut rows: BTreeMap<(bool, i32, String, String), AnalyticRow> = BTreeMap::new();
        let mut out = Vec::new();
        for ((fact, source), alloc) in products.iter().zip(&first).chain(charges.iter().zip(&second)) {
            let account = fact.data.account.clone().unwrap_or_default();
            let a = chart.get(account.as_str());
            let key = (
                source.nature != "PRODUIT",
                a.map_or(0, |a| a.sort),
                account.clone(),
                source.source_code.clone(),
            );
            let row = rows.entry(key).or_insert_with(|| AnalyticRow {
                account: account.clone(),
                source_code: source.source_code.clone(),
                label_fr: a.map(|a| a.label_fr.clone()).unwrap_or_default(),
                label_en: a.map(|a| a.label_en.clone()).unwrap_or_default(),
                nature: source.nature.clone(),
                rule: None,
                empty_key: false,
                amounts: AnalyticAmounts {
                    cents: 0,
                    parts: vec![0; targets.len()],
                    kept: 0,
                },
            });
            let rule = alloc.rule.and_then(|i| rules.get(i)).map(|r| r.code.clone());
            if row.rule.is_none() {
                row.rule = rule.clone();
            }
            row.empty_key |= alloc.empty_key;
            row.amounts.cents += source.cents;
            row.amounts.kept += alloc.kept;
            let label = format!(
                "{} ← #{}/{}",
                rule.as_deref().unwrap_or_default(),
                fact.batch,
                fact.data.row
            );
            let mut given = 0i64;
            for p in &alloc.parts {
                if let Some(slot) = index
                    .get(p.bu.as_str())
                    .and_then(|&i| row.amounts.parts.get_mut(i))
                {
                    *slot += p.cents;
                }
                given += p.cents;
                out.push(NewFact {
                    bu: p.bu.clone(),
                    cents: p.cents,
                    source_label: label.clone(),
                    row: 0,
                    ..fact.data.clone()
                });
            }
            if given != 0 {
                out.push(NewFact {
                    bu: nr.clone(),
                    cents: -given,
                    source_label: label,
                    row: 0,
                    ..fact.data.clone()
                });
            }
        }
        for (i, f) in out.iter_mut().enumerate() {
            f.row = u32::try_from(i + 1).unwrap_or(u32::MAX);
            f.partner = None;
        }
        Ok(Computed {
            rows: rows.into_values().collect(),
            facts: out,
        })
    }

    fn totals(rows: &[AnalyticRow], nature: &str, width: usize) -> AnalyticAmounts {
        let mut t = AnalyticAmounts {
            cents: 0,
            parts: vec![0; width],
            kept: 0,
        };
        for r in rows.iter().filter(|r| r.nature == nature) {
            t.cents += r.amounts.cents;
            t.kept += r.amounts.kept;
            for (s, p) in t.parts.iter_mut().zip(&r.amounts.parts) {
                *s += p;
            }
        }
        t
    }

    /// Active allocation batches of a version and an entity.
    fn analytic_batches(&self, version: &str, entity: &str) -> ServiceResult<Vec<ImportBatch>> {
        Ok(self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .filter(|b| {
                b.sheet == ANALYTIC_SHEET
                    && b.status == "ACTIVE"
                    && b.summary.versions == [version.to_owned()]
                    && b.summary.entities == [entity.to_owned()]
            })
            .collect())
    }

    fn move_map<'a>(facts: impl Iterator<Item = &'a NewFact>) -> BTreeMap<MoveKey, i64> {
        let mut map = BTreeMap::new();
        for f in facts {
            let key = (
                f.bu.clone(),
                f.account.clone().unwrap_or_default(),
                f.period.clone(),
                f.source_code.clone(),
            );
            *map.entry(key).or_default() += f.cents;
        }
        map.retain(|_, v| *v != 0);
        map
    }

    pub fn analytic(&mut self, req: AnalyticRequest, now_ms: i64) -> ServiceResult<AnalyticView> {
        let user = self.require(now_ms, Permission::ViewDashboards, Target::Entity(&req.entity))?;
        let settings = self.load_settings()?;
        let version = self.analytic_version(&settings, &req.version)?;
        let bus = self.analytic_targets(&req.entity)?;
        let saved = self.load_rules(&req.entity)?;
        let rules = saved.as_ref().map(|s| s.rules.clone()).unwrap_or_default();
        let computed = self.analytic_compute(&settings, &version.code, &req.entity, &rules, &bus)?;
        let mut written = Vec::new();
        for b in self.analytic_batches(&version.code, &req.entity)? {
            written.extend(
                self.repo
                    .batch_facts(b.id, 0)
                    .map_err(store)?
                    .into_iter()
                    .filter(|f| f.superseded_by.is_none())
                    .map(|f| f.data),
            );
        }
        let run = self.load_run(&version.code, &req.entity)?;
        let stale = Self::move_map(written.iter()) != Self::move_map(computed.facts.iter())
            && (run.is_some() || !written.is_empty());
        let keys = settings
            .allocation_keys
            .iter()
            .map(|k| AnalyticOption {
                code: k.code.clone(),
                name: k.name.clone(),
                method: k.method.clone(),
            })
            .collect();
        let can_edit = !version.locked
            && allowed(
                user.role,
                &user.scope,
                Permission::EditData,
                Target::Entity(&req.entity),
            );
        let width = bus.len();
        Ok(AnalyticView {
            version: version.code.clone(),
            entity: req.entity.clone(),
            versions: settings.versions.iter().map(|v| v.code.clone()).collect(),
            can_edit,
            locked: version.locked,
            bu: unallocated_bu(&req.entity),
            products: Self::totals(&computed.rows, "PRODUIT", width),
            charges: Self::totals(&computed.rows, "CHARGE", width),
            bus,
            keys,
            rules,
            rows: computed.rows,
            rules_saved_at: saved.as_ref().map(|s| s.saved_at.clone()),
            rules_saved_by: saved.map(|s| s.saved_by),
            applied_at: run.as_ref().map(|r| r.applied_at.clone()),
            applied_by: run.map(|r| r.applied_by),
            stale,
        })
    }

    /// Saves the rules of an entity (for every version).
    pub fn analytic_save_rules(
        &mut self,
        req: AnalyticRulesSaveRequest,
        now_ms: i64,
    ) -> ServiceResult<AnalyticView> {
        let user = self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let settings = self.load_settings()?;
        let bus = self.analytic_targets(&req.entity)?;
        let mut rules = req.rules.clone();
        for r in &mut rules {
            r.code = r.code.trim().to_owned();
            r.pattern = r.pattern.trim().to_owned();
            r.label = r.label.trim().to_owned();
            match r.method {
                RuleMethod::Shares => r.key = None,
                RuleMethod::Key => r.shares.clear(),
            }
        }
        validate(&rules).map_err(|(_, e)| invalid(e.key()))?;
        for r in &rules {
            if r.scope == RuleScope::Account && !settings.accounts.iter().any(|a| a.code == r.pattern) {
                return Err(invalid("analytic.errors.account"));
            }
            if r.shares.iter().any(|s| !bus.iter().any(|b| b.code == s.bu)) {
                return Err(invalid("analytic.errors.bu"));
            }
            if let Some(k) = &r.key {
                if !settings.allocation_keys.iter().any(|x| x.code == *k) {
                    return Err(invalid("analytic.errors.key"));
                }
            }
        }
        let before = self.load_rules(&req.entity)?.map(|r| r.rules);
        let record = RulesRecord {
            entity: req.entity.clone(),
            rules,
            saved_at: iso8601(now_ms),
            saved_by: user.login.clone(),
        };
        let json = serde_json::to_string(&record).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(RULES_KIND, &req.entity, 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "ANALYTIC_RULES_SAVED",
            "analytic_rules",
            &req.entity,
            before.as_ref(),
            Some(&record.rules),
        )?;
        self.analytic(
            AnalyticRequest {
                version: req.version,
                entity: req.entity,
            },
            now_ms,
        )
    }

    /// Writes the allocation of a version and an entity (one batch that
    /// replaces the previous one).
    pub fn analytic_apply(&mut self, req: AnalyticRequest, now_ms: i64) -> ServiceResult<AnalyticView> {
        let user = self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let settings = self.load_settings()?;
        let version = self.analytic_version(&settings, &req.version)?;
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
        let bus = self.analytic_targets(&req.entity)?;
        let rules = self.load_rules(&req.entity)?.map(|r| r.rules).unwrap_or_default();
        let computed = self.analytic_compute(&settings, &version.code, &req.entity, &rules, &bus)?;
        let facts = computed.facts;
        let mut supersede = Vec::new();
        for b in self.analytic_batches(&version.code, &req.entity)? {
            supersede.extend(
                self.repo
                    .batch_facts(b.id, 0)
                    .map_err(store)?
                    .into_iter()
                    .filter(|f| f.superseded_by.is_none())
                    .map(|f| f.id),
            );
        }
        let at = iso8601(now_ms);
        let moved: i64 = facts.iter().filter(|f| f.cents > 0).map(|f| f.cents).sum();
        if !facts.is_empty() || !supersede.is_empty() {
            let mut periods: Vec<String> = facts.iter().map(|f| f.period.clone()).collect();
            periods.sort();
            periods.dedup();
            let mut targets: Vec<String> = facts.iter().map(|f| f.bu.clone()).collect();
            targets.sort();
            targets.dedup();
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            let batch = ImportBatch {
                id: 0,
                kind: "AMOUNTS".into(),
                file_name: "Répartition analytique".into(),
                file_sha256: String::new(),
                sheet: ANALYTIC_SHEET.into(),
                mode: "REPLACE".into(),
                rows_read: count(facts.len()),
                facts: count(facts.len()),
                status: "ACTIVE".into(),
                created_at: at.clone(),
                created_by: user.login.clone(),
                cancelled_at: None,
                cancelled_by: None,
                summary: BatchSummary {
                    versions: vec![version.code.clone()],
                    entities: vec![req.entity.clone()],
                    bus: targets,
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
        let run = RunRecord {
            version: version.code.clone(),
            entity: req.entity.clone(),
            applied_at: at,
            applied_by: user.login.clone(),
        };
        let json = serde_json::to_string(&run).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(RUN_KIND, &run_key(&version.code, &req.entity), 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "ANALYTIC_APPLIED",
            "analytic",
            &run_key(&version.code, &req.entity),
            None::<&()>,
            Some(&(facts.len(), moved)),
        )?;
        self.analytic(req, now_ms)
    }
}
