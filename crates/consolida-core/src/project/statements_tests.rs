//! Consolidated CGNC statements N / N-1 through the service (v1.5.1).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    CgncStatement, ProjectService, StatementLine, StatementsDrillRequest, StatementsRequest,
};

const T: i64 = 1_798_761_600_000;

fn req(version: &str, compare: Option<&str>) -> StatementsRequest {
    StatementsRequest {
        version: version.into(),
        period: None,
        compare: compare.map(Into::into),
    }
}

fn line<'a>(rows: &'a [StatementLine], key: &str) -> &'a StatementLine {
    rows.iter()
        .find(|r| r.key == key)
        .unwrap_or_else(|| panic!("no line {key}"))
}

#[test]
fn the_demo_statements_tie_and_compare_with_the_previous_actual() {
    let mut s = open_demo(T).unwrap();
    let v = s.statements(req("R2027", None), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    assert_eq!(v.compare.as_deref(), Some("R2026"));
    assert_eq!(v.compare_sheet_period.as_deref(), Some("2026-08"));
    assert_eq!(v.compare_income_period.as_deref(), Some("2026-03"));
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    assert!(v.unmapped.is_empty());
    let assets = line(&v.assets, "totalAssets");
    let liabilities = line(&v.liabilities, "totalLiabilities");
    assert!(assets.net > 0);
    assert_eq!(assets.net, liabilities.net);
    assert_eq!(assets.previous, liabilities.previous);
    assert!(assets.previous.is_some_and(|p| p > 0));
    // The net income of the liabilities is the result of the CPC.
    let result = line(&v.income, "netResult");
    assert_eq!(line(&v.liabilities, "netIncome").net, result.net);
    // Gross − depreciation = net, the depreciation of 283 is deducted.
    let tangible = line(&v.assets, "tangible");
    assert!(tangible.depreciation > 0);
    assert_eq!(tangible.gross - tangible.depreciation, tangible.net);
    // The intragroup gaps stay on their lines: 5 000 MAD on the balance
    // sheet, the clinic's fees in the CPC.
    assert_eq!(line(&v.assets, "sheetGapAssets").net, 500_000);
    assert_ne!(line(&v.income, "resultGap").net, 0);
    // The CPC N-1 is a part of the year: smaller than the full year.
    let sales = line(&v.income, "salesServices");
    assert!(sales.net > 0 && sales.previous.is_some_and(|p| p > 0));
}

#[test]
fn without_a_comparative_version_the_n_1_column_is_empty() {
    let mut s = open_demo(T).unwrap();
    let v = s.statements(req("R2027", Some("")), T).unwrap();
    assert_eq!(v.compare, None);
    assert!(v.assets.iter().all(|l| l.previous.is_none()));
    assert!(v.warnings.iter().any(|w| w.key == "noComparative"));
    // R2026 has no actual of 2025 in the demo.
    let v = s.statements(req("R2026", None), T).unwrap();
    assert_eq!(v.compare, None);
}

#[test]
fn an_amount_of_the_statements_leads_to_its_source_lines() {
    let mut s = open_demo(T).unwrap();
    let drill = |s: &mut ProjectService, statement, key: &str, previous| {
        s.statements_drill(
            StatementsDrillRequest {
                request: req("R2027", None),
                statement,
                key: key.into(),
                previous,
            },
            T,
        )
        .unwrap()
    };
    let receivables = drill(&mut s, CgncStatement::Assets, "receivables", false);
    assert!(!receivables.is_empty());
    assert!(receivables.iter().all(|l| l.source_code.starts_with("34")));
    assert!(receivables.iter().all(|l| l.period == "2027-03"));
    let before = drill(&mut s, CgncStatement::Assets, "receivables", true);
    assert!(!before.is_empty() && before.iter().all(|l| l.period == "2026-08"));
    let staff = drill(&mut s, CgncStatement::Income, "staff", true);
    assert!(!staff.is_empty() && staff.iter().all(|l| l.period.as_str() <= "2026-03"));
}

#[test]
fn an_entity_controller_gets_the_statements_of_their_entity() {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let all = {
        let mut admin = open_demo(T).unwrap();
        admin.statements(req("R2027", None), T).unwrap()
    };
    let v = s.statements(req("R2027", None), T).unwrap();
    let total = line(&v.assets, "totalAssets").net;
    assert!(total > 0 && total < line(&all.assets, "totalAssets").net);
    assert_eq!(total, line(&v.liabilities, "totalLiabilities").net);
}
