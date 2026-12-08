//! Indicators of the consolidated dashboard (v1.5.2): headline amounts and
//! balance-sheet structure, from the statements of a balance-sheet date and
//! of an income period (the same balance for N; two for N-1).
//!
//! Ratios are computed in decimal and rounded to basis points (1 % = 100;
//! a multiple of 1.25 = 12 500); a ratio over a nil amount is `None`.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use super::esg::{caf, revenue, tfr};
use super::{Item, Row, Statements};

/// How an indicator is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum IndicatorKind {
    /// Cents.
    Amount,
    /// Basis points of a percentage.
    Percent,
    /// Basis points of a multiple (12 500 = 1.25).
    Times,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indicator {
    /// i18n key under `dashboard.indicators`.
    pub key: &'static str,
    pub kind: IndicatorKind,
    pub value: Option<i64>,
}

fn net(rows: &[Row], key: &str) -> i64 {
    rows.iter().find(|r| r.key == key).map_or(0, Row::net)
}

/// `num / den` in basis points, rounded half away from zero.
pub fn ratio(num: i64, den: i64) -> Option<i64> {
    if den == 0 {
        return None;
    }
    (Decimal::from(num) * Decimal::from(10_000) / Decimal::from(den))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_i64()
}

fn figure(f: &[super::esg::Figure], key: &str) -> i64 {
    f.iter().find(|x| x.key == key).map_or(0, |x| x.value)
}

/// Headline amounts of an income period: revenue, value added, EBITDA,
/// net result, CAF.
pub fn headline(income: &Statements, items: &[Item]) -> [(&'static str, i64); 5] {
    let t = tfr(income);
    let c = caf(income, items);
    [
        ("revenue", revenue(income)),
        ("valueAdded", figure(&t, "valueAdded")),
        ("ebitda", figure(&t, "ebitda")),
        ("netResult", figure(&t, "netResult")),
        ("caf", figure(&c, "caf")),
    ]
}

/// Every indicator: the headline of `income` (with its lines `items`),
/// the structure of `sheet`, the profitability of both.
pub fn indicators(sheet: &Statements, income: &Statements, items: &[Item]) -> Vec<Indicator> {
    let amount = |key, value| Indicator {
        key,
        kind: IndicatorKind::Amount,
        value: Some(value),
    };
    let a = |k: &str| net(&sheet.assets, k);
    let l = |k: &str| net(&sheet.liabilities, k);
    let head = headline(income, items);
    let get = |k: &str| head.iter().find(|(x, _)| *x == k).map_or(0, |(_, v)| *v);
    let working_capital = l("totalPermanent") - a("totalFixedAssets");
    let wcr = a("totalCurrentAssets") - l("totalCurrentLiabilities");
    let net_cash = a("totalCashAssets") - l("totalCashLiabilities");
    let equity = l("totalEquity");
    let mut out: Vec<Indicator> = head.iter().map(|(k, v)| amount(*k, *v)).collect();
    out.extend([
        amount("workingCapital", working_capital),
        amount("workingCapitalRequirement", wcr),
        amount("netCash", net_cash),
        Indicator {
            key: "autonomy",
            kind: IndicatorKind::Percent,
            value: ratio(equity, l("totalLiabilities")),
        },
        Indicator {
            key: "gearing",
            kind: IndicatorKind::Percent,
            value: ratio(l("financingDebts"), equity),
        },
        Indicator {
            key: "liquidity",
            kind: IndicatorKind::Times,
            value: ratio(
                a("totalCurrentAssets") + a("totalCashAssets"),
                l("totalCurrentLiabilities") + l("totalCashLiabilities"),
            ),
        },
        Indicator {
            key: "roe",
            kind: IndicatorKind::Percent,
            value: ratio(get("netResult"), equity),
        },
        Indicator {
            key: "ebitdaMargin",
            kind: IndicatorKind::Percent,
            value: ratio(get("ebitda"), get("revenue")),
        },
        Indicator {
            key: "netMargin",
            kind: IndicatorKind::Percent,
            value: ratio(get("netResult"), get("revenue")),
        },
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance::BalanceRowKind;
    use crate::statements::build;

    fn item(code: &str, cents: i64) -> Item {
        Item {
            kind: BalanceRowKind::Account,
            code: code.into(),
            cents,
        }
    }

    fn value(v: &[Indicator], key: &str) -> Option<i64> {
        v.iter().find(|i| i.key == key).and_then(|i| i.value)
    }

    #[test]
    fn a_ratio_is_rounded_to_basis_points_and_none_over_zero() {
        assert_eq!(ratio(1, 3), Some(3_333));
        assert_eq!(ratio(2, 3), Some(6_667));
        assert_eq!(ratio(-1, 8), Some(-1_250));
        assert_eq!(ratio(5, 0), None);
    }

    #[test]
    fn structure_indicators_follow_the_balance_sheet() {
        let items = vec![
            item("2332", 10_000),
            item("2832", -2_000),
            item("3421", 3_000),
            item("5141", 1_000),
            item("1111", -6_000),
            item("1481", -2_000),
            item("4411", -2_500),
            item("5541", -500),
            item("7121", -4_000),
            item("6171", 2_000),
            item("6193", 1_000),
        ];
        let s = build(&items);
        let v = indicators(&s, &s, &items);
        // Equity 6 000 + result 1 000; permanent 9 000; fixed 8 000.
        assert_eq!(value(&v, "workingCapital"), Some(1_000));
        assert_eq!(value(&v, "workingCapitalRequirement"), Some(500));
        assert_eq!(value(&v, "netCash"), Some(500));
        assert_eq!(value(&v, "autonomy"), ratio(7_000, 12_000));
        assert_eq!(value(&v, "gearing"), ratio(2_000, 7_000));
        assert_eq!(value(&v, "liquidity"), Some(13_333));
        assert_eq!(value(&v, "roe"), ratio(1_000, 7_000));
        assert_eq!(value(&v, "revenue"), Some(4_000));
        assert_eq!(value(&v, "ebitda"), Some(2_000));
        assert_eq!(value(&v, "caf"), Some(2_000));
        assert_eq!(value(&v, "ebitdaMargin"), Some(5_000));
        assert_eq!(value(&v, "netMargin"), Some(2_500));
    }
}
