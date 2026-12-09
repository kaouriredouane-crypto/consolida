//! Treasury indicators (v1.6.0): DSO, DPO, days of inventory, cash
//! conversion cycle, working capital requirement in days, net cash; for
//! the group (consolidated balance) and each entity (its own balance), with
//! the monthly trend of the version. VAT rates by entity are kept in the
//! catalog (`treasury_vat`), changed by whoever manages the structure.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceSource, BalanceWarning, Gathered, MAX_SOURCES};
use super::settings_ops::err_internal;
use super::statements_ops::{balance_req, consolidated, items_of};
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::balance::{side_of, BalanceRowKind, BalanceSide};
use crate::project::workflow::fiscal_range;
use crate::security::permissions::{allowed, Permission};
use crate::statements::contribution::entity_items;
use crate::statements::{self, Item};
use crate::treasury::{self, days_between, kpis, with_vat, Inputs, Kpis, DEFAULT_VAT_BPS};

const KIND: &str = "treasury_vat";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryRequest {
    pub version: String,
    /// Closing month `AAAA-MM`; `None`: the last month with data.
    pub period: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TreasuryUnit {
    /// Tenths of a day.
    Days,
    /// Cents.
    Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryIndicator {
    /// i18n key under `treasury.indicators`.
    pub key: String,
    pub unit: TreasuryUnit,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub value: Option<i64>,
    /// Value at the end of the previous month of the version, if any.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub previous: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub delta: Option<i64>,
    /// Whether the change is good news; `None`: no change.
    pub favorable: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryAmount {
    /// i18n key under `treasury.amounts`.
    pub key: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub value: i64,
    /// Source lines reachable by `treasuryDrill` with this key.
    pub drill: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryPoint {
    pub period: String,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dso: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dpo: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dio: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net_cash: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryEntity {
    pub entity: String,
    pub name: String,
    pub vat_bps: i32,
    /// Days elapsed since the start of the entity's fiscal year.
    pub days: i32,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dso: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dpo: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub dio: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub cycle: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub wcr_days: Option<i64>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub receivables: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub payables: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub net_cash: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    /// First month of the group's fiscal year and days elapsed.
    pub start_period: Option<String>,
    pub days: i32,
    pub indicators: Vec<TreasuryIndicator>,
    pub amounts: Vec<TreasuryAmount>,
    pub series: Vec<TreasuryPoint>,
    pub entities: Vec<TreasuryEntity>,
    /// The user may change the VAT rates.
    pub can_edit: bool,
    pub warnings: Vec<BalanceWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryVatRequest {
    pub entity: String,
    /// VAT rate in basis points (0 to 10 000).
    pub vat_bps: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TreasuryDrillRequest {
    pub request: TreasuryRequest,
    /// `receivables`, `payables`, `stocks`, `cash`, `revenue` or `purchases`.
    pub key: String,
    /// One entity, or the whole scope.
    pub entity: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct VatSetting {
    vat_bps: i32,
}

/// The group (or one entity) at one closing month.
pub(super) struct Snapshot {
    pub(super) inputs: Inputs,
    pub(super) kpis: Kpis,
    revenue_ttc: i64,
    purchases_ttc: i64,
}

pub(super) fn entity_lines(b: &crate::balance::Balance, col: usize) -> Vec<Item> {
    b.lines
        .iter()
        .map(|((kind, code), l)| Item {
            kind: *kind,
            code: code.clone(),
            cents: l.entities.get(col).copied().unwrap_or(0),
        })
        .collect()
}

fn snapshot(items: &[Item], revenue_ttc: i64, purchases_ttc: i64, days: i64) -> Snapshot {
    let s = statements::build(items);
    let inputs = treasury::inputs(&s, items, &s);
    Snapshot {
        kpis: kpis(&inputs, revenue_ttc, purchases_ttc, days),
        inputs,
        revenue_ttc,
        purchases_ttc,
    }
}

/// Key of a balance line for the drill, `None` when it feeds no amount.
fn drill_key(code: &str, cents: i64) -> Option<&'static str> {
    if treasury::RECEIVABLES.iter().any(|p| code.starts_with(p)) {
        return Some("receivables");
    }
    if treasury::PAYABLES.iter().any(|p| code.starts_with(p)) {
        return Some("payables");
    }
    match statements::row_of(BalanceRowKind::Account, code, cents) {
        "stocks" => Some("stocks"),
        "cashAssets" | "cashLiabilities" => Some("cash"),
        "salesGoods" | "salesServices" => Some("revenue"),
        "purchasesGoods" | "purchasesMaterials" | "externalCharges" => Some("purchases"),
        _ => None,
    }
}

fn favorable(key: &str, delta: i64) -> Option<bool> {
    match key {
        _ if delta == 0 => None,
        "netCash" | "dpo" => Some(delta > 0),
        _ => Some(delta < 0),
    }
}

impl ProjectService {
    pub(super) fn vat_rates(&self) -> ServiceResult<HashMap<String, i32>> {
        let mut out = HashMap::new();
        for json in self.repo.catalog(KIND).map_err(store)? {
            if let Ok((entity, s)) = serde_json::from_str::<(String, VatSetting)>(&json) {
                out.insert(entity, s.vat_bps);
            }
        }
        Ok(out)
    }

    /// Group snapshot and entity snapshots of a gathered balance.
    pub(super) fn treasury_at(
        &self,
        g: &Gathered,
        rates: &HashMap<String, i32>,
        starts: &HashMap<String, String>,
        group_start: Option<&str>,
    ) -> (Snapshot, Vec<(Snapshot, i64)>) {
        let period = g.period.clone().unwrap_or_default();
        let balance = consolidated(g);
        let (mut revenue_ttc, mut purchases_ttc) = (0, 0);
        let mut per_entity = Vec::new();
        for (c, e) in g.entities.iter().enumerate() {
            let vat = i64::from(rates.get(&e.code).copied().unwrap_or(DEFAULT_VAT_BPS as i32));
            // The group's flows: each entity after its eliminations.
            let after = statements::build(&entity_items(&balance, c));
            let x = treasury::inputs(&after, &[], &after);
            revenue_ttc += with_vat(x.revenue, vat);
            purchases_ttc += with_vat(x.purchases, vat);
            // The entity's own indicators: its balance before eliminations.
            let own = entity_lines(&balance, c);
            let s = statements::build(&own);
            let y = treasury::inputs(&s, &own, &s);
            let days = starts.get(&e.code).map_or(0, |st| days_between(st, &period));
            per_entity.push((
                snapshot(&own, with_vat(y.revenue, vat), with_vat(y.purchases, vat), days),
                days,
            ));
        }
        let days = group_start.map_or(0, |st| days_between(st, &period));
        let group = snapshot(&items_of(&balance), revenue_ttc, purchases_ttc, days);
        (group, per_entity)
    }

    /// The treasury indicators of a version at a closing month.
    pub fn treasury(&mut self, req: TreasuryRequest, now_ms: i64) -> ServiceResult<TreasuryView> {
        let user = self.guard(now_ms, false)?;
        let can_edit = allowed(
            user.role,
            &user.scope,
            Permission::ManageStructure,
            Target::Global,
        );
        let version = self
            .load_settings()?
            .versions
            .into_iter()
            .find(|v| v.code == req.version)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let g = self.gather(&balance_req(&req.version, req.period.clone()), now_ms)?;
        let rates = self.vat_rates()?;
        let all = self.repo.entities().map_err(store)?;
        let starts: HashMap<String, String> = all
            .iter()
            .map(|e| {
                (
                    e.code.clone(),
                    fiscal_range(version.fiscal_year, e.fy_start_month).0,
                )
            })
            .collect();
        let group_start = g.entities.first().and_then(|e| starts.get(&e.code)).cloned();
        let (now, entities) = self.treasury_at(&g, &rates, &starts, group_start.as_deref());
        // Monthly trend of the group, up to the closing month: only the
        // months with a balance sheet imported (stale positions against
        // fresh flows would make up delays).
        let mut series = Vec::new();
        let current = g.period.clone();
        for p in g
            .periods
            .iter()
            .filter(|p| current.as_ref().is_some_and(|c| *p <= c))
        {
            let snap = if Some(p) == current.as_ref() {
                None
            } else {
                let gp = self.gather(&balance_req(&req.version, Some(p.clone())), now_ms)?;
                if !gp.entities.iter().any(|e| e.positions_period.as_ref() == Some(p)) {
                    continue;
                }
                Some(self.treasury_at(&gp, &rates, &starts, group_start.as_deref()).0)
            };
            let s = snap.as_ref().unwrap_or(&now);
            series.push(TreasuryPoint {
                period: p.clone(),
                dso: s.kpis.dso,
                dpo: s.kpis.dpo,
                dio: s.kpis.dio,
                net_cash: s.inputs.net_cash,
            });
        }
        let before = series.len().checked_sub(2).and_then(|i| series.get(i)).cloned();
        let indicator = |key: &str, unit, value: Option<i64>, previous: Option<i64>| {
            let delta = value.zip(previous).map(|(a, b)| a - b);
            TreasuryIndicator {
                key: key.to_owned(),
                unit,
                value,
                previous,
                delta,
                favorable: delta.and_then(|d| favorable(key, d)),
            }
        };
        let k = now.kpis;
        let p = before.as_ref();
        let indicators = vec![
            indicator("dso", TreasuryUnit::Days, k.dso, p.and_then(|x| x.dso)),
            indicator("dpo", TreasuryUnit::Days, k.dpo, p.and_then(|x| x.dpo)),
            indicator("dio", TreasuryUnit::Days, k.dio, p.and_then(|x| x.dio)),
            indicator("cycle", TreasuryUnit::Days, k.cycle, None),
            indicator("wcrDays", TreasuryUnit::Days, k.wcr_days, None),
            indicator(
                "netCash",
                TreasuryUnit::Amount,
                Some(now.inputs.net_cash),
                p.map(|x| x.net_cash),
            ),
        ];
        let x = now.inputs;
        let amount = |key: &str, value, drill| TreasuryAmount {
            key: key.to_owned(),
            value,
            drill,
        };
        let amounts = vec![
            amount("receivables", x.receivables, true),
            amount("revenue", x.revenue, true),
            amount("revenueTtc", now.revenue_ttc, false),
            amount("payables", x.payables, true),
            amount("purchases", x.purchases, true),
            amount("purchasesTtc", now.purchases_ttc, false),
            amount("stocks", x.stocks, true),
            amount("consumed", x.consumed, false),
            amount("workingCapitalRequirement", x.working_capital_requirement, false),
            amount("netCash", x.net_cash, true),
        ];
        let entities = g
            .entities
            .iter()
            .zip(entities)
            .map(|(e, (s, days))| TreasuryEntity {
                entity: e.code.clone(),
                name: e.name.clone(),
                vat_bps: rates.get(&e.code).copied().unwrap_or(DEFAULT_VAT_BPS as i32),
                days: i32::try_from(days).unwrap_or(0),
                dso: s.kpis.dso,
                dpo: s.kpis.dpo,
                dio: s.kpis.dio,
                cycle: s.kpis.cycle,
                wcr_days: s.kpis.wcr_days,
                receivables: s.inputs.receivables,
                payables: s.inputs.payables,
                net_cash: s.inputs.net_cash,
            })
            .collect();
        let mut warnings = g.warnings.clone();
        if !g.periods.is_empty() && g.entries.iter().all(|e| side_of(&e.code) != BalanceSide::Sheet) {
            warnings.push(BalanceWarning {
                key: "noTreasurySheet".into(),
                value: req.version.clone(),
            });
        }
        let days = group_start
            .as_deref()
            .zip(g.period.as_deref())
            .map_or(0, |(s, p)| days_between(s, p));
        Ok(TreasuryView {
            version: req.version,
            period: g.period.clone(),
            periods: g.periods.clone(),
            currency: g.currency.clone(),
            start_period: group_start,
            days: i32::try_from(days).unwrap_or(0),
            indicators,
            amounts,
            series,
            entities,
            can_edit,
            warnings,
        })
    }

    /// Changes the VAT rate of an entity (journaled).
    pub fn treasury_set_vat(&mut self, req: TreasuryVatRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        if !(0..=10_000).contains(&req.vat_bps) {
            return Err(err("INVALID_INPUT", "treasury.errors.vat"));
        }
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == req.entity)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let before = self.vat_rates()?.get(&req.entity).copied();
        let after = VatSetting { vat_bps: req.vat_bps };
        let json = serde_json::to_string(&(&req.entity, &after)).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(KIND, &req.entity, 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "TREASURY_VAT",
            "entity",
            &req.entity,
            before.as_ref(),
            Some(&req.vat_bps),
        )
    }

    /// Source lines of an amount of the treasury page (CLAUDE.md §6.8).
    pub fn treasury_drill(
        &mut self,
        req: TreasuryDrillRequest,
        now_ms: i64,
    ) -> ServiceResult<Vec<BalanceSource>> {
        let g = self.gather(
            &balance_req(&req.request.version, req.request.period.clone()),
            now_ms,
        )?;
        Ok(g.entries
            .iter()
            .zip(g.sources)
            .filter(|(e, _)| req.entity.as_ref().is_none_or(|x| *x == e.entity))
            .filter(|(e, _)| drill_key(&e.code, e.cents) == Some(req.key.as_str()))
            .map(|(_, s)| s)
            .take(MAX_SOURCES)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{drill_key, favorable};

    #[test]
    fn a_line_feeds_one_amount_and_a_rise_reads_by_indicator() {
        assert_eq!(drill_key("34211", 10), Some("receivables"));
        assert_eq!(drill_key("4417", -10), Some("payables"));
        assert_eq!(drill_key("4421", -10), None);
        assert_eq!(drill_key("5141", 10), Some("cash"));
        assert_eq!(drill_key("7121", -10), Some("revenue"));
        assert_eq!(drill_key("6131", 10), Some("purchases"));
        assert_eq!(favorable("dso", 10), Some(false));
        assert_eq!(favorable("dpo", 10), Some(true));
        assert_eq!(favorable("netCash", -1), Some(false));
        assert_eq!(favorable("dso", 0), None);
    }
}
