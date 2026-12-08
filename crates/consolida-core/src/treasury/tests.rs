use proptest::prelude::*;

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

#[test]
fn days_count_the_actual_calendar_days() {
    // September 2026 to March 2027: 30 + 31 + 30 + 31 + 31 + 28 + 31.
    assert_eq!(days_between("2026-09", "2027-03"), 212);
    assert_eq!(days_between("2028-01", "2028-02"), 60);
    assert_eq!(days_between("2027-01", "2027-12"), 365);
    assert_eq!(days_between("2027-05", "2027-04"), 0);
    assert_eq!(days_between("bad", "2027-04"), 0);
}

#[test]
fn vat_and_delays_are_rounded() {
    assert_eq!(with_vat(1_000, 2_000), 1_200);
    assert_eq!(with_vat(1_001, 2_000), 1_201);
    assert_eq!(with_vat(1_000, 0), 1_000);
    // 300 / 1 200 × 212 days = 53.0 days.
    assert_eq!(delay(300, 1_200, 212), Some(530));
    assert_eq!(delay(1, 3, 1), Some(3));
    assert_eq!(delay(5, 0, 30), None);
    assert_eq!(delay(5, -10, 30), None);
}

#[test]
fn indicators_follow_the_balance_with_vat() {
    let items = vec![
        item("3421", 2_400),
        item("3424", 600),
        item("3411", 999),
        item("3111", 500),
        item("5141", 1_000),
        item("5541", -200),
        item("4411", -1_200),
        item("4421", -777),
        item("7121", -10_000),
        item("6121", 1_000),
        item("6131", 2_000),
        item("1111", -6_322),
    ];
    let s = build(&items);
    let x = inputs(&s, &items, &s);
    assert_eq!(x.receivables, 3_000);
    assert_eq!(x.payables, 1_200);
    assert_eq!(x.stocks, 500);
    assert_eq!(x.net_cash, 800);
    assert_eq!(x.revenue, 10_000);
    assert_eq!(x.purchases, 3_000);
    assert_eq!(x.consumed, 1_000);
    let k = kpis(&x, with_vat(x.revenue, 2_000), with_vat(x.purchases, 2_000), 360);
    // 3 000 / 12 000 × 360 = 90 days; 1 200 / 3 600 × 360 = 120 days.
    assert_eq!(k.dso, Some(900));
    assert_eq!(k.dpo, Some(1_200));
    // 500 / 1 000 × 360 = 180 days.
    assert_eq!(k.dio, Some(1_800));
    assert_eq!(k.cycle, Some(900 + 1_800 - 1_200));
    assert_eq!(k.wcr_days, delay(x.working_capital_requirement, 10_000, 360));
}

#[test]
fn without_stocks_the_cycle_ignores_the_inventory() {
    let x = Inputs {
        receivables: 100,
        payables: 50,
        revenue: 1_000,
        purchases: 500,
        ..Inputs::default()
    };
    let k = kpis(&x, 1_000, 500, 100);
    assert_eq!(k.dio, None);
    assert_eq!(k.cycle, Some(100 - 100));
    let k = kpis(&Inputs::default(), 0, 0, 100);
    assert_eq!(k, Kpis::default());
}

proptest! {
    // VAT never lowers a flow and a delay scales with the days.
    #[test]
    fn vat_and_days_are_monotonic(cents in 0i64..10_000_000, bps in 0i64..3_000, days in 1i64..400) {
        prop_assert!(with_vat(cents, bps) >= cents);
        let flow = cents + 1;
        let one = delay(flow, flow, days);
        prop_assert_eq!(one, Some(days * 10));
    }
}
