//! Variance analysis (PRD §7, EX-A01 to EX-A03) and landing (EX-V04), on
//! top of the consolidation engine. Amounts keep the engine sign (income
//! +, charges −): a positive variance is always favourable.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::allocate::driver_weight;
use super::dataset::{format_period, parse_period, Prepared};
use super::rows::Query;
use super::types::{Alignment, ConsolidationMode, ConsolidationRequest, Dim, EngineWarning, Perimeter};
use super::vpm::{split, BuFigures};
use super::{consolidate, invalid};
use crate::error::AppError;
use crate::project::settings::{is_significant, threshold_for};
use crate::security::permissions::Scope;

/// Compare two versions over a range of months (EX-A01).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VarianceRequest {
    pub perimeter: Perimeter,
    pub from: String,
    pub to: String,
    /// The basis (budget, N-1, initial…).
    pub reference: String,
    /// What is compared with it (actual, landing, revised…).
    pub compare: String,
    pub mode: ConsolidationMode,
    pub allocation: bool,
    /// Months of `from..=to` belong to `compare`; by default the reference
    /// is read on the same months of its own fiscal year.
    #[serde(default)]
    pub alignment: Alignment,
}

/// Volume, mix and price effects of an account linked to a driver.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VpmSplit {
    pub driver: String,
    /// Quantities in hundredths of the driver unit.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub qty_reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub qty_compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub volume: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub mix: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub price: i64,
}

/// One line of the variance table: a family (subtotal) or an account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VarianceRow {
    pub family: String,
    /// `None` for the family subtotal.
    pub account: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reference: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub compare: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    /// Variance / |reference|, in basis points; `None` when the reference is 0.
    pub variance_bps: Option<i32>,
    /// Positive impact on the result (EX-A02).
    pub favorable: bool,
    /// Above the materiality threshold (account, else entity, else default).
    pub over_threshold: bool,
    pub vpm: Option<VpmSplit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct VarianceReport {
    pub currency: String,
    pub reference: String,
    pub compare: String,
    pub rows: Vec<VarianceRow>,
    /// Result of the perimeter (one line, no family).
    pub total: VarianceRow,
    pub warnings: Vec<EngineWarning>,
}

/// Variance in basis points of |reference|, rounded half away from zero.
pub(crate) fn variance_bps(reference: i64, variance: i64) -> Option<i32> {
    if reference == 0 {
        return None;
    }
    let bps = Decimal::from(variance)
        .checked_mul(Decimal::from(10_000))?
        .checked_div(Decimal::from(reference.unsigned_abs()))?
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    i32::try_from(bps).ok()
}

/// The single entity of the perimeter, for its threshold.
fn single_entity(p: &Perimeter) -> &str {
    match p {
        Perimeter::Entities { codes } if codes.len() == 1 => codes[0].as_str(),
        _ => "",
    }
}

fn row(
    data: &Prepared,
    entity: &str,
    family: &str,
    account: Option<&str>,
    values: (i64, i64),
) -> VarianceRow {
    let (reference, compare) = values;
    let variance = compare.saturating_sub(reference);
    let over_threshold = account
        .and_then(|a| threshold_for(&data.settings.thresholds, entity, a))
        .or_else(|| threshold_for(&data.settings.thresholds, entity, ""))
        .is_some_and(|t| is_significant(t, compare, reference));
    VarianceRow {
        family: family.to_owned(),
        account: account.map(str::to_owned),
        reference,
        compare,
        variance,
        variance_bps: variance_bps(reference, variance),
        favorable: variance >= 0,
        over_threshold,
        vpm: None,
    }
}

fn base(req: &VarianceRequest, versions: Vec<String>, dims: Vec<Dim>) -> ConsolidationRequest {
    ConsolidationRequest {
        perimeter: req.perimeter.clone(),
        from: req.from.clone(),
        to: req.to.clone(),
        versions,
        mode: req.mode,
        allocation: req.allocation,
        dims,
        align_to: req.alignment.anchor(&req.compare),
    }
}

/// Variance table by family and account, with the volume / mix / price
/// split of the accounts linked to a driver.
pub fn variance_report(
    data: &Prepared,
    req: &VarianceRequest,
    scope: &Scope,
) -> Result<VarianceReport, AppError> {
    if req.reference == req.compare {
        return Err(invalid("consolidation.errors.versions", req.compare.clone()));
    }
    let versions = vec![req.reference.clone(), req.compare.clone()];
    let entity = single_entity(&req.perimeter);
    let pair = |v: &[i64]| (v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(0));
    let families = consolidate(data, &base(req, versions.clone(), vec![Dim::Family]), scope)?;
    let accounts = consolidate(
        data,
        &base(req, versions.clone(), vec![Dim::Family, Dim::Account]),
        scope,
    )?;
    let mut rows: Vec<VarianceRow> = families
        .cells
        .iter()
        .map(|c| row(data, entity, &c.key[0], None, pair(&c.values)))
        .collect();
    let mut account_rows: Vec<VarianceRow> = accounts
        .cells
        .iter()
        .map(|c| row(data, entity, &c.key[0], Some(&c.key[1]), pair(&c.values)))
        .collect();
    add_vpm(data, req, scope, &versions, &mut account_rows)?;
    rows.extend(account_rows);
    let total = row(data, entity, "", None, pair(&families.totals));
    Ok(VarianceReport {
        currency: families.currency,
        reference: req.reference.clone(),
        compare: req.compare.clone(),
        rows,
        total: VarianceRow {
            over_threshold: false,
            ..total
        },
        warnings: families.warnings,
    })
}

fn add_vpm(
    data: &Prepared,
    req: &VarianceRequest,
    scope: &Scope,
    versions: &[String],
    rows: &mut [VarianceRow],
) -> Result<(), AppError> {
    let linked: BTreeMap<&str, &str> = data
        .settings
        .accounts
        .iter()
        .filter_map(|a| Some((a.code.as_str(), a.driver.as_deref()?)))
        .collect();
    if !rows
        .iter()
        .any(|r| r.account.as_deref().is_some_and(|a| linked.contains_key(a)))
    {
        return Ok(());
    }
    let by_bu = consolidate(
        data,
        &base(req, versions.to_vec(), vec![Dim::Account, Dim::Bu]),
        scope,
    )?;
    let q = Query::new(data, &base(req, versions.to_vec(), vec![]), scope)?;
    let (Some(&vr), Some(&vc)) = (q.versions.first(), q.versions.get(1)) else {
        return Ok(());
    };
    for r in rows.iter_mut() {
        let Some(account) = r.account.as_deref() else {
            continue;
        };
        let Some(driver) = linked.get(account) else {
            continue;
        };
        let Some(&d) = data.driver_ix.get(*driver) else {
            continue;
        };
        let mut figures: Vec<BuFigures> = Vec::new();
        for (bu, inside) in q.bu_in.iter().enumerate() {
            if !inside {
                continue;
            }
            let code = data.bus.get(bu).map_or("", |b| b.code.as_str());
            let cell = by_bu
                .cells
                .iter()
                .find(|c| c.key[0] == account && c.key[1] == code);
            let (reference, compare) = cell.map_or((0, 0), |c| (c.values[0], c.values[1]));
            let bu = u32::try_from(bu).unwrap_or(u32::MAX);
            let f = BuFigures {
                reference,
                compare,
                qty_reference: driver_weight(data, vr, bu, d, q.window(vr, (q.from, q.to))),
                qty_compare: driver_weight(data, vc, bu, d, q.window(vc, (q.from, q.to))),
            };
            if f != BuFigures::default() {
                figures.push(f);
            }
        }
        if let Some(e) = split(&figures) {
            let whole = |x: Decimal| {
                i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero))
                    .unwrap_or(0)
            };
            r.vpm = Some(VpmSplit {
                driver: (*driver).to_owned(),
                qty_reference: whole(figures.iter().map(|f| f.qty_reference).sum()),
                qty_compare: whole(figures.iter().map(|f| f.qty_compare).sum()),
                volume: e.volume,
                mix: e.mix,
                price: e.price,
            });
        }
    }
    Ok(())
}

/// Landing method (EX-V04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum LandingMethod {
    /// Actual to date + remaining budget.
    BudgetRemaining,
    /// Actual to date + average of the last n actual months × remaining months.
    Trend,
    /// The landing version, entered or imported.
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LandingRequest {
    pub perimeter: Perimeter,
    /// The months of the fiscal year, `AAAA-MM`.
    pub from: String,
    pub to: String,
    pub actual: String,
    pub budget: String,
    /// Landing version for the manual method.
    pub manual: Option<String>,
    /// Last closed month; `None`: the last month with actuals.
    pub last_actual: Option<String>,
    /// Months averaged by the trend method (1 to 12; 3 by default).
    pub trend_months: u8,
    /// Method of every account, unless overridden.
    pub method: LandingMethod,
    pub overrides: BTreeMap<String, LandingMethod>,
    pub mode: ConsolidationMode,
    pub allocation: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LandingRow {
    pub family: String,
    pub account: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub actual_to_date: i64,
    /// Full-year budget.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub budget: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub budget_remaining: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub trend: i64,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub manual: Option<i64>,
    pub method: LandingMethod,
    /// Landing of the chosen method.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub landing: i64,
    /// Landing − budget.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub variance: i64,
    pub variance_bps: Option<i32>,
    pub favorable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LandingReport {
    pub currency: String,
    /// Last closed month used (`None`: no actual yet).
    pub last_actual: Option<String>,
    pub remaining_months: u32,
    pub trend_months: u8,
    pub rows: Vec<LandingRow>,
    pub total: LandingRow,
    pub warnings: Vec<EngineWarning>,
}

/// Actual to date, remaining budget, full-year budget, actual of the trend
/// window, manual landing.
type MonthSums = (i64, i64, i64, i64, i64);

#[derive(Default, Clone, Copy)]
struct Sums {
    actual: i64,
    budget: i64,
    remaining: i64,
    trend: i64,
    manual: Option<i64>,
    landing: i64,
}

impl Sums {
    fn add(&mut self, o: &Sums) {
        self.actual += o.actual;
        self.budget += o.budget;
        self.remaining += o.remaining;
        self.trend += o.trend;
        self.manual = match (self.manual, o.manual) {
            (Some(a), Some(b)) => Some(a + b),
            (a, b) => a.or(b),
        };
        self.landing += o.landing;
    }

    fn to_row(self, family: &str, account: Option<&str>, method: LandingMethod) -> LandingRow {
        let variance = self.landing - self.budget;
        LandingRow {
            family: family.to_owned(),
            account: account.map(str::to_owned),
            actual_to_date: self.actual,
            budget: self.budget,
            budget_remaining: self.remaining,
            trend: self.trend,
            manual: self.manual,
            method,
            landing: self.landing,
            variance,
            variance_bps: variance_bps(self.budget, variance),
            favorable: variance >= 0,
        }
    }
}

/// Year-end landing of each account by the three methods (EX-V04).
pub fn landing_report(
    data: &Prepared,
    req: &LandingRequest,
    scope: &Scope,
) -> Result<LandingReport, AppError> {
    if !(1..=12).contains(&req.trend_months) {
        return Err(invalid(
            "analysis.errors.trendMonths",
            req.trend_months.to_string(),
        ));
    }
    let from =
        parse_period(&req.from).ok_or_else(|| invalid("consolidation.errors.period", req.from.clone()))?;
    let to = parse_period(&req.to).ok_or_else(|| invalid("consolidation.errors.period", req.to.clone()))?;
    let mut versions = vec![req.actual.clone(), req.budget.clone()];
    versions.extend(req.manual.clone());
    let cube = consolidate(
        data,
        &ConsolidationRequest {
            perimeter: req.perimeter.clone(),
            from: req.from.clone(),
            to: req.to.clone(),
            versions,
            mode: req.mode,
            allocation: req.allocation,
            dims: vec![Dim::Family, Dim::Account, Dim::Period],
            align_to: None,
        },
        scope,
    )?;
    let last = match &req.last_actual {
        Some(p) => Some(parse_period(p).ok_or_else(|| invalid("consolidation.errors.period", p.clone()))?),
        None => cube
            .cells
            .iter()
            .filter(|c| c.values[0] != 0)
            .filter_map(|c| parse_period(&c.key[2]))
            .max(),
    }
    .map(|l| l.clamp(from - 1, to))
    .filter(|l| *l >= from);
    let closed = last.unwrap_or(from - 1);
    let remaining = u32::try_from(to - closed).unwrap_or(0);
    let window_start = (closed - i32::from(req.trend_months) + 1).max(from);
    let window = u32::try_from(closed - window_start + 1).unwrap_or(0);

    // (family, account) → (actual to date, budget by month > closed, budget,
    // actual in the trend window, manual).
    let mut acc: BTreeMap<(String, String), MonthSums> = BTreeMap::new();
    for c in &cube.cells {
        let Some(p) = parse_period(&c.key[2]) else {
            continue;
        };
        let e = acc.entry((c.key[0].clone(), c.key[1].clone())).or_default();
        let (actual, budget) = (c.values[0], c.values[1]);
        e.2 += budget;
        if p <= closed {
            e.0 += actual;
            if p >= window_start {
                e.3 += actual;
            }
        } else {
            e.1 += budget;
        }
        e.4 += c.values.get(2).copied().unwrap_or(0);
    }
    let mut families: BTreeMap<String, Sums> = BTreeMap::new();
    let mut total = Sums {
        manual: req.manual.as_ref().map(|_| 0),
        ..Sums::default()
    };
    let mut rows = Vec::new();
    for ((family, account), (actual, rest, budget, recent, manual)) in acc {
        let projected = if window == 0 {
            0
        } else {
            let x = Decimal::from(recent) * Decimal::from(remaining) / Decimal::from(window);
            i64::try_from(x.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)).unwrap_or(0)
        };
        let method = req.overrides.get(&account).copied().unwrap_or(req.method);
        let manual = req.manual.as_ref().map(|_| manual);
        let s = Sums {
            actual,
            budget,
            remaining: actual + rest,
            trend: actual + projected,
            manual,
            landing: match method {
                LandingMethod::BudgetRemaining => actual + rest,
                LandingMethod::Trend => actual + projected,
                LandingMethod::Manual => manual.unwrap_or(actual + rest),
            },
        };
        families.entry(family.clone()).or_default().add(&s);
        total.add(&s);
        rows.push(s.to_row(&family, Some(&account), method));
    }
    for (family, s) in &families {
        rows.push(s.to_row(family, None, req.method));
    }
    Ok(LandingReport {
        currency: cube.currency,
        last_actual: last.map(format_period),
        remaining_months: remaining,
        trend_months: req.trend_months,
        rows,
        total: total.to_row("", None, req.method),
        warnings: cube.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_points_round_half_away_from_zero() {
        assert_eq!(variance_bps(1_000, 55), Some(550));
        assert_eq!(variance_bps(-3_000, -1), Some(-3));
        assert_eq!(variance_bps(0, 10), None);
        assert_eq!(variance_bps(-200, 50), Some(2_500));
    }
}
