//! Treasury indicators (v1.6.0), from the balances already imported.
//!
//! Owner's decisions (08/12/2026):
//! - receivables and payables are compared with the revenue and the
//!   purchases **including VAT**, at a rate set by entity (20 % by default);
//! - the days are the **actual days** elapsed since the start of the fiscal
//!   year, up to the end of the closing month;
//! - receivables: 3421, 3423, 3424, 3425; payables: 4411, 4413, 4415, 4417
//!   (advances received 4421 and paid 3411 excluded).
//!
//! Delays are in tenths of a day; a delay over a nil or negative flow is
//! `None`. Amounts are in cents.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::statements::{Item, Row, Statements};

pub const RECEIVABLES: [&str; 4] = ["3421", "3423", "3424", "3425"];
pub const PAYABLES: [&str; 4] = ["4411", "4413", "4415", "4417"];
/// Default VAT rate, in basis points.
pub const DEFAULT_VAT_BPS: i64 = 2_000;

/// What the indicators are computed from (cents, HT for the flows).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Inputs {
    pub receivables: i64,
    pub payables: i64,
    pub stocks: i64,
    pub net_cash: i64,
    pub working_capital_requirement: i64,
    /// Revenue HT (711 + 712).
    pub revenue: i64,
    /// Purchases HT: goods, materials and external charges (611 to 614).
    pub purchases: i64,
    /// Cost of goods and materials consumed (611 + 612).
    pub consumed: i64,
}

fn net(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, Row::net)
}

fn sum_codes(items: &[Item], codes: &[&str]) -> i64 {
    items
        .iter()
        .filter(|i| codes.iter().any(|c| i.code.starts_with(c)))
        .map(|i| i.cents)
        .sum()
}

/// Inputs from the statements of the balance-sheet date (`sheet`, built
/// from `sheet_items`) and of the income period.
pub fn inputs(sheet: &Statements, sheet_items: &[Item], income: &Statements) -> Inputs {
    let a = |k: &str| net(&sheet.assets, k);
    let l = |k: &str| net(&sheet.liabilities, k);
    let i = |k: &str| net(&income.income, k);
    Inputs {
        receivables: sum_codes(sheet_items, &RECEIVABLES),
        payables: -sum_codes(sheet_items, &PAYABLES),
        stocks: a("stocks"),
        net_cash: a("totalCashAssets") - l("totalCashLiabilities"),
        working_capital_requirement: a("totalCurrentAssets") - l("totalCurrentLiabilities"),
        revenue: i("salesGoods") + i("salesServices"),
        purchases: i("purchasesGoods") + i("purchasesMaterials") + i("externalCharges"),
        consumed: i("purchasesGoods") + i("purchasesMaterials"),
    }
}

/// `cents` with VAT at `vat_bps`, rounded to the cent.
pub fn with_vat(cents: i64, vat_bps: i64) -> i64 {
    (Decimal::from(cents) * Decimal::from(10_000 + vat_bps) / Decimal::from(10_000))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
        .unwrap_or(0)
}

/// `stock / flow × days`, in tenths of a day.
pub fn delay(stock: i64, flow: i64, days: i64) -> Option<i64> {
    if flow <= 0 || days <= 0 {
        return None;
    }
    (Decimal::from(stock) * Decimal::from(days) * Decimal::from(10) / Decimal::from(flow))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
}

/// The indicators of one scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Kpis {
    /// Days of sales outstanding (tenths of a day).
    pub dso: Option<i64>,
    /// Days of payables outstanding.
    pub dpo: Option<i64>,
    /// Days of inventory (`None` without consumption).
    pub dio: Option<i64>,
    /// Cash conversion cycle: DSO + DIO − DPO (DIO 0 without stocks).
    pub cycle: Option<i64>,
    /// Working capital requirement in days of revenue HT.
    pub wcr_days: Option<i64>,
}

/// Indicators from the inputs, the flows with VAT and the days elapsed.
pub fn kpis(x: &Inputs, revenue_ttc: i64, purchases_ttc: i64, days: i64) -> Kpis {
    let dso = delay(x.receivables, revenue_ttc, days);
    let dpo = delay(x.payables, purchases_ttc, days);
    let dio = if x.stocks == 0 {
        None
    } else {
        delay(x.stocks, x.consumed, days)
    };
    let cycle = match (dso, dpo) {
        (Some(s), Some(p)) => Some(s + dio.unwrap_or(0) - p),
        _ => None,
    };
    Kpis {
        dso,
        dpo,
        dio,
        cycle,
        wcr_days: delay(x.working_capital_requirement, x.revenue, days),
    }
}

/// Days in month `m` (1–12) of year `y`.
pub(crate) fn month_days(y: i32, m: u32) -> i64 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

pub(crate) fn parse(period: &str) -> Option<(i32, u32)> {
    let (y, m) = period.split_once('-')?;
    let (y, m) = (y.parse().ok()?, m.parse().ok()?);
    (1..=12).contains(&m).then_some((y, m))
}

/// Calendar days from the first day of `start` to the last day of `end`
/// (`AAAA-MM`, inclusive); 0 when `end` is before `start`.
pub fn days_between(start: &str, end: &str) -> i64 {
    let (Some((mut y, mut m)), Some(last)) = (parse(start), parse(end)) else {
        return 0;
    };
    let mut days = 0;
    while (y, m) <= last {
        days += month_days(y, m);
        if m == 12 {
            y += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
    days
}

pub mod plan;
#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod tests;
