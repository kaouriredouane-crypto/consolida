//! Statement of changes in equity, statement of cash flows and dividends
//! entered, through the service (v1.9.3).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    IfrsDividendRequest, IfrsEquityRow, IfrsLine, IfrsStatementsRequest, IfrsStatementsView, ProjectService,
};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn view(s: &mut ProjectService, simulate: bool) -> IfrsStatementsView {
    s.ifrs_statements(
        IfrsStatementsRequest {
            version: "R2027".into(),
            period: None,
            compare: None,
            simulate,
        },
        T,
    )
    .unwrap()
}

fn get(rows: &[IfrsLine], key: &str) -> i64 {
    rows.iter()
        .find(|r| r.key == key)
        .map(|r| r.cents)
        .unwrap_or_else(|| panic!("no row {key}"))
}

fn eq_row<'a>(rows: &'a [IfrsEquityRow], key: &str) -> &'a [i64] {
    &rows
        .iter()
        .find(|r| r.key == key)
        .unwrap_or_else(|| panic!("no row {key}"))
        .values
}

fn dividend(s: &mut ProjectService, entity: &str, cents: Option<i64>) {
    s.ifrs_dividend_save(
        IfrsDividendRequest {
            version: "R2027".into(),
            entity: entity.into(),
            cents,
        },
        T,
    )
    .unwrap();
}

fn consistent(v: &IfrsStatementsView) {
    let f = &v.cash_flows;
    assert!(!f.is_empty(), "cash flows");
    assert_eq!(get(f, "cfUnexplained"), 0);
    assert_eq!(
        get(f, "cfClosingCash"),
        get(&v.assets, "cash") - get(&v.equity_liabilities, "bankOverdrafts")
    );
    assert_eq!(
        get(f, "cfOpeningCash") + get(f, "cfNetChange"),
        get(f, "cfClosingCash")
    );
    let e = &v.equity;
    let closing = eq_row(e, "closing");
    assert_eq!(closing[5], get(&v.equity_liabilities, "totalEquity"));
    assert_eq!(closing[3], get(&v.equity_liabilities, "equityGroup"));
    let opening = eq_row(e, "opening");
    for col in 0..6 {
        let moves: i64 = e
            .iter()
            .filter(|r| r.level == crate::statements::StatementLevel::Line)
            .map(|r| r.values[col])
            .sum();
        assert_eq!(opening[col] + moves, closing[col], "column {col}");
    }
}

#[test]
fn the_new_statements_reconcile_in_both_modes() {
    let mut s = demo_as("admin");
    consistent(&view(&mut s, false));
    consistent(&view(&mut s, true));
}

#[test]
fn dividends_entered_take_their_line() {
    let mut s = demo_as("admin");
    let before = view(&mut s, false);
    assert!(before.can_edit);
    assert!(before.equity.iter().any(|r| r.key == "dividendsAndOther"));
    let ho = before
        .dividend_entities
        .iter()
        .find(|e| e.entity == "HO")
        .unwrap();
    assert!(ho.parent && ho.minority_bps == 0);
    let ub = before
        .dividend_entities
        .iter()
        .find(|e| e.entity == "UB")
        .unwrap();
    assert_eq!((ub.parent, ub.minority_bps), (false, 1_500));
    dividend(&mut s, "HO", Some(1_000_000));
    // 15 % of UB is held outside the group.
    dividend(&mut s, "UB", Some(200_000));
    let v = view(&mut s, false);
    consistent(&v);
    assert_eq!(v.dividends.len(), 2);
    let d = eq_row(&v.equity, "dividends");
    assert_eq!(d[1], -1_000_000);
    assert_eq!(d[4], -30_000);
    assert_eq!(get(&v.cash_flows, "cfDividends"), -1_030_000);
    let total = |v: &IfrsStatementsView| get(&v.cash_flows, "cfNetChange");
    assert_eq!(total(&v), total(&before));
    dividend(&mut s, "HO", None);
    dividend(&mut s, "UB", None);
    let after = view(&mut s, false);
    assert!(after.dividends.is_empty());
    assert!(after.equity.iter().any(|r| r.key == "dividendsAndOther"));
    let actions: Vec<String> = s
        .audit_page(0, 20, T)
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert_eq!(actions.iter().filter(|a| *a == "IFRS_DIVIDEND").count(), 4);
}

#[test]
fn dividends_are_entered_by_the_group_only() {
    let mut s = demo_as("ctrl.ua");
    let r = s.ifrs_dividend_save(
        IfrsDividendRequest {
            version: "R2027".into(),
            entity: "UA".into(),
            cents: Some(100),
        },
        T,
    );
    assert!(r.is_err());
    let mut s = demo_as("admin");
    let r = s.ifrs_dividend_save(
        IfrsDividendRequest {
            version: "R2027".into(),
            entity: "HO".into(),
            cents: Some(-1),
        },
        T,
    );
    assert!(r.is_err());
}
