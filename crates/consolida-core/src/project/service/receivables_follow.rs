//! Doubtful receivables and collection follow-up (v1.8.1): the provision
//! grid (`receivable_grid`), the exceptions by customer
//! (`receivable_rule`, key `entity|customer`) and the last reminder sent
//! to a customer (`receivable_dunning`, same key), with the part of the
//! customer-account page built from them.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::receivables_view::ReceivableCustomer;
use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::assets;
use crate::receivables::follow::{self, DunningLevel, ProvisionRule, DEFAULT_GRID};
use crate::receivables::BUCKETS;
use crate::security::permissions::{Permission, Target};

const GRID: &str = "receivable_grid";
const RULES: &str = "receivable_rule";
const DUNNING: &str = "receivable_dunning";
/// Customers listed in the provision table and in the follow-up.
pub const MAX_ROWS: usize = 300;
const MAX_TEXT: usize = 500;

fn key(entity: &str, customer: &str) -> String {
    format!("{entity}|{customer}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProvisionGridRequest {
    /// One rate per aging bucket, basis points.
    pub grid: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProvisionRuleRequest {
    pub entity: String,
    pub customer: String,
    /// `None` removes the exception.
    pub rule: Option<ProvisionRule>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DunningAction {
    pub level: DunningLevel,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DunningSaveRequest {
    pub entity: String,
    pub customer: String,
    /// `None` clears the follow-up of the customer.
    pub action: Option<DunningAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StoredRule {
    entity: String,
    customer: String,
    rule: ProvisionRule,
    reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct StoredDunning {
    entity: String,
    customer: String,
    action: DunningAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProvisionEntity {
    pub entity: String,
    pub name: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub vat_bps: i64,
    /// Open debits excluding VAT.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub base: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub proposed: i64,
    /// Provisions of the balance (3942), positive.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub booked: i64,
    /// Proposed − booked: an allowance (6196) when positive, a reversal
    /// (7196) when negative.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub adjustment: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProvisionCustomer {
    pub entity: String,
    pub customer: String,
    pub name: Option<String>,
    /// Open debits including VAT, and those past 90 days.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub debit: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub over90: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub base: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub proposed: i64,
    pub rule: Option<ProvisionRule>,
    pub reason: Option<String>,
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProvisionView {
    pub grid: Vec<u32>,
    pub default_grid: bool,
    pub can_edit_grid: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub base: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub proposed: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub booked: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub adjustment: i64,
    pub entities: Vec<ProvisionEntity>,
    /// Customers with a proposal or an exception, the largest first.
    pub customers: Vec<ProvisionCustomer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DunningRow {
    pub entity: String,
    pub customer: String,
    pub name: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub overdue: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub over90: i64,
    /// Level proposed from the oldest overdue debit.
    pub proposed: Option<DunningLevel>,
    pub last: Option<DunningAction>,
    /// The last reminder sent is milder than the level proposed.
    pub behind: bool,
    pub can_edit: bool,
}

/// What the follow-up needs of an entity of the scope.
pub(super) struct FollowEntity<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub has_data: bool,
    pub booked: i64,
    pub can_edit: bool,
}

impl ProjectService {
    fn grid(&self) -> ServiceResult<Option<[u32; BUCKETS]>> {
        Ok(self
            .repo
            .catalog(GRID)
            .map_err(store)?
            .first()
            .and_then(|j| serde_json::from_str::<[u32; BUCKETS]>(j).ok()))
    }

    fn rules(&self) -> ServiceResult<HashMap<String, StoredRule>> {
        Ok(self
            .repo
            .catalog(RULES)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<StoredRule>(j).ok())
            .map(|r| (key(&r.entity, &r.customer), r))
            .collect())
    }

    fn dunning(&self) -> ServiceResult<HashMap<String, DunningAction>> {
        Ok(self
            .repo
            .catalog(DUNNING)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<StoredDunning>(j).ok())
            .map(|d| (key(&d.entity, &d.customer), d.action))
            .collect())
    }

    /// Writes an exception and a reminder without journal (demonstration).
    pub(crate) fn seed_follow(
        &mut self,
        entity: &str,
        customer: &str,
        rule: Option<(ProvisionRule, &str)>,
        action: Option<DunningAction>,
    ) -> ServiceResult<()> {
        let k = key(entity, customer);
        if let Some((rule, reason)) = rule {
            let stored = StoredRule {
                entity: entity.to_owned(),
                customer: customer.to_owned(),
                rule,
                reason: reason.to_owned(),
            };
            let json = serde_json::to_string(&stored).map_err(|e| err_internal(&e))?;
            self.repo.put_catalog(RULES, &k, 0, &json).map_err(store)?;
        }
        if let Some(action) = action {
            let stored = StoredDunning {
                entity: entity.to_owned(),
                customer: customer.to_owned(),
                action,
            };
            let json = serde_json::to_string(&stored).map_err(|e| err_internal(&e))?;
            self.repo.put_catalog(DUNNING, &k, 0, &json).map_err(store)?;
        }
        Ok(())
    }

    /// Changes the provision grid (group administrator or controller).
    pub fn provision_grid_save(&mut self, req: ProvisionGridRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let grid: [u32; BUCKETS] = req
            .grid
            .as_slice()
            .try_into()
            .map_err(|_| err("INVALID_INPUT", "receivables.errors.grid"))?;
        if !follow::valid_grid(&grid) {
            return Err(err("INVALID_INPUT", "receivables.errors.grid"));
        }
        let before = self.grid()?.unwrap_or(DEFAULT_GRID);
        let json = serde_json::to_string(&grid).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(GRID, "grid", 0, &json).map_err(store)?;
        self.audit(
            now_ms,
            "RECEIVABLE_GRID",
            GRID,
            "grid",
            Some(&before),
            Some(&grid),
        )
    }

    /// Sets or removes the exception of a customer (journaled).
    pub fn provision_rule_save(&mut self, req: ProvisionRuleRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let reason = req.reason.trim().to_owned();
        if req.customer.trim().is_empty() || req.customer.len() > 40 {
            return Err(err("INVALID_INPUT", "receivables.errors.customer"));
        }
        if let Some(ProvisionRule::Rate(r)) = req.rule {
            if r > follow::FULL {
                return Err(err("INVALID_INPUT", "receivables.errors.rate"));
            }
        }
        if req.rule.is_some() && (reason.is_empty() || reason.chars().count() > MAX_TEXT) {
            return Err(err("INVALID_INPUT", "receivables.errors.reason"));
        }
        let k = key(&req.entity, &req.customer);
        let before = self.rules()?.remove(&k);
        match req.rule {
            Some(rule) => {
                let stored = StoredRule {
                    entity: req.entity.clone(),
                    customer: req.customer.clone(),
                    rule,
                    reason,
                };
                let json = serde_json::to_string(&stored).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(RULES, &k, 0, &json).map_err(store)?;
                self.audit(
                    now_ms,
                    "RECEIVABLE_RULE",
                    RULES,
                    &k,
                    before.as_ref(),
                    Some(&stored),
                )
            }
            None => {
                if before.is_none() {
                    return Err(err("NOT_FOUND", "errors.notFound"));
                }
                self.repo.delete_catalog(RULES, &k).map_err(store)?;
                self.audit(now_ms, "RECEIVABLE_RULE", RULES, &k, before.as_ref(), None::<&()>)
            }
        }
    }

    /// Records the last reminder sent to a customer, or clears it.
    pub fn dunning_save(&mut self, req: DunningSaveRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        if req.customer.trim().is_empty() || req.customer.len() > 40 {
            return Err(err("INVALID_INPUT", "receivables.errors.customer"));
        }
        let k = key(&req.entity, &req.customer);
        let before = self.dunning()?.remove(&k);
        match req.action {
            Some(mut action) => {
                if assets::day(&action.date).is_none() {
                    return Err(err("INVALID_INPUT", "receivables.errors.dunningDate"));
                }
                action.comment = action.comment.trim().to_owned();
                if action.comment.chars().count() > MAX_TEXT {
                    return Err(err("INVALID_INPUT", "receivables.errors.comment"));
                }
                let stored = StoredDunning {
                    entity: req.entity.clone(),
                    customer: req.customer.clone(),
                    action,
                };
                let json = serde_json::to_string(&stored).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(DUNNING, &k, 0, &json).map_err(store)?;
                self.audit(
                    now_ms,
                    "RECEIVABLE_DUNNING",
                    DUNNING,
                    &k,
                    before.as_ref(),
                    Some(&stored),
                )
            }
            None => {
                if before.is_none() {
                    return Err(err("NOT_FOUND", "errors.notFound"));
                }
                self.repo.delete_catalog(DUNNING, &k).map_err(store)?;
                self.audit(
                    now_ms,
                    "RECEIVABLE_DUNNING",
                    DUNNING,
                    &k,
                    before.as_ref(),
                    None::<&()>,
                )
            }
        }
    }

    /// Provisions and follow-up of the customers of the scope.
    pub(super) fn follow_up(
        &self,
        entities: &[FollowEntity<'_>],
        customers: &[ReceivableCustomer],
        can_edit_grid: bool,
    ) -> ServiceResult<(ProvisionView, Vec<DunningRow>)> {
        let stored = self.grid()?;
        let grid = stored.unwrap_or(DEFAULT_GRID);
        let rules = self.rules()?;
        let actions = self.dunning()?;
        let mut vat = HashMap::new();
        for e in entities {
            vat.insert(e.code, self.entity_vat(e.code)?);
        }
        let edit: HashMap<&str, bool> = entities.iter().map(|e| (e.code, e.can_edit)).collect();
        let mut per_entity: HashMap<&str, (i64, i64)> = HashMap::new();
        let mut rows = Vec::new();
        let mut dunning = Vec::new();
        for c in customers {
            let debits = c.amounts.buckets;
            let rule = rules.get(&key(&c.entity, &c.customer));
            let rate = vat.get(c.entity.as_str()).copied().unwrap_or(0);
            let (base, proposed) = follow::provision(&debits, &grid, rule.map(|r| r.rule), rate);
            let sums = per_entity.entry(c.entity.as_str()).or_default();
            sums.0 += base;
            sums.1 += proposed;
            let can_edit = edit.get(c.entity.as_str()).copied().unwrap_or(false);
            if proposed > 0 || rule.is_some() {
                rows.push(ProvisionCustomer {
                    entity: c.entity.clone(),
                    customer: c.customer.clone(),
                    name: c.name.clone(),
                    debit: c.amounts.debit,
                    over90: c.amounts.over90,
                    base,
                    proposed,
                    rule: rule.map(|r| r.rule),
                    reason: rule.map(|r| r.reason.clone()),
                    can_edit,
                });
            }
            let level = follow::dunning_level(&debits);
            let last = actions.get(&key(&c.entity, &c.customer)).cloned();
            if level.is_some() || last.is_some() {
                dunning.push(DunningRow {
                    entity: c.entity.clone(),
                    customer: c.customer.clone(),
                    name: c.name.clone(),
                    total: c.amounts.total,
                    overdue: c.amounts.overdue,
                    over90: c.amounts.over90,
                    behind: level.is_some_and(|l| last.as_ref().is_none_or(|a| a.level < l)),
                    proposed: level,
                    last,
                    can_edit,
                });
            }
        }
        rows.sort_by(|a, b| {
            b.proposed
                .cmp(&a.proposed)
                .then_with(|| (&a.entity, &a.customer).cmp(&(&b.entity, &b.customer)))
        });
        rows.truncate(MAX_ROWS);
        dunning.sort_by(|a, b| {
            b.proposed
                .cmp(&a.proposed)
                .then_with(|| b.overdue.cmp(&a.overdue))
                .then_with(|| (&a.entity, &a.customer).cmp(&(&b.entity, &b.customer)))
        });
        dunning.truncate(MAX_ROWS);

        let lines: Vec<ProvisionEntity> = entities
            .iter()
            .filter(|e| e.has_data || e.booked != 0)
            .map(|e| {
                let (base, proposed) = per_entity.get(e.code).copied().unwrap_or((0, 0));
                ProvisionEntity {
                    entity: e.code.to_owned(),
                    name: e.name.to_owned(),
                    vat_bps: vat.get(e.code).copied().unwrap_or(0),
                    base,
                    proposed,
                    booked: e.booked,
                    adjustment: proposed - e.booked,
                }
            })
            .collect();
        let view = ProvisionView {
            grid: grid.to_vec(),
            default_grid: stored.is_none(),
            can_edit_grid,
            base: lines.iter().map(|e| e.base).sum(),
            proposed: lines.iter().map(|e| e.proposed).sum(),
            booked: lines.iter().map(|e| e.booked).sum(),
            adjustment: lines.iter().map(|e| e.adjustment).sum(),
            entities: lines,
            customers: rows,
        };
        Ok((view, dunning))
    }
}
