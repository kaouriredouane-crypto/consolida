//! Statement of cash flows and statement of changes in equity (v1.9.3).

use std::collections::BTreeMap;

use proptest::prelude::*;

use super::*;

fn entry(entity: &str, code: &str, cents: i64) -> Entry {
    Entry {
        entity: entity.into(),
        code: code.into(),
        partner: None,
        cents,
    }
}

/// Books of an entity, the cash (5141) balancing them.
fn books(entity: &str, items: &[(&str, i64)]) -> Vec<Entry> {
    let mut out: Vec<Entry> = items.iter().map(|(c, v)| entry(entity, c, *v)).collect();
    let cash: i64 = items.iter().map(|(_, v)| v).sum();
    out.push(entry(entity, "5141", -cash));
    out
}

fn links() -> Vec<Link> {
    vec![Link {
        holder: "HO".into(),
        subsidiary: "UB".into(),
        interest_bps: 8_500,
        control_bps: 8_500,
        joint: false,
        acquired: "2020-01-01".into(),
        cost_cents: 85_000,
        equity_cents: 100_000,
        goodwill_years: 0,
    }]
}

fn run(entries: &[Entry], restatements: &[Restatement], closing: &str) -> Report {
    let none = BTreeMap::new();
    let entities = vec!["HO".to_owned(), "UB".to_owned()];
    report(&Input {
        entities: &entities,
        entries,
        translation: &none,
        pre_acquisition: &[],
        links: &links(),
        closing,
        fiscal_start: &format!("{}-01", &closing[..4]),
        restatements,
        prior_amortization: 0,
    })
    .expect("valid register")
}

/// Closing of the comparative year.
fn opening() -> Vec<Entry> {
    let mut e = books(
        "HO",
        &[
            ("1111", -200_000),
            ("2511", 85_000),
            ("2332", 60_000),
            ("2833", -6_000),
            ("7121", -50_000),
            ("6171", 30_000),
            ("6193", 6_000),
        ],
    );
    e.extend(books(
        "UB",
        &[
            ("1111", -100_000),
            ("3421", 20_000),
            ("4411", -15_000),
            ("7121", -80_000),
            ("6171", 60_000),
        ],
    ));
    e
}

/// Closing of the period: capex 20 000, depreciation 8 000, a loan of
/// 30 000 with 1 000 of interest; the results of the comparative year are
/// in the reserves.
fn closing(extra: &[(&str, i64)]) -> Vec<Entry> {
    let mut ho = vec![
        ("1111", -200_000),
        ("1161", -14_000),
        ("2511", 85_000),
        ("2332", 80_000),
        ("2833", -14_000),
        ("7121", -60_000),
        ("6171", 35_000),
        ("6193", 8_000),
        ("6311", 1_000),
        ("1481", -30_000),
    ];
    ho.extend_from_slice(extra);
    let mut e = books("HO", &ho);
    e.extend(books(
        "UB",
        &[
            ("1111", -100_000),
            ("1161", -20_000),
            ("3421", 26_000),
            ("4411", -18_000),
            ("7121", -90_000),
            ("6171", 70_000),
        ],
    ));
    e
}

fn flows_of(open: &Report, close: &Report, dividends: Option<i64>) -> Vec<Row> {
    cash_flows(
        &open.lines,
        &close.lines,
        (open.statements.oci, close.statements.oci),
        dividends,
    )
}

fn cash_of(r: &Report) -> i64 {
    value(&r.statements.assets, "cash") - value(&r.statements.equity_liabilities, "bankOverdrafts")
}

#[test]
fn the_flows_explain_the_change_in_cash() {
    let (o, c) = (
        run(&opening(), &[], "2025-12"),
        run(&closing(&[]), &[], "2026-12"),
    );
    let f = flows_of(&o, &c, None);
    assert_eq!(value_of(&f, "cfOpeningCash"), cash_of(&o));
    assert_eq!(value_of(&f, "cfClosingCash"), cash_of(&c));
    assert_eq!(value_of(&f, "cfNetChange"), cash_of(&c) - cash_of(&o));
    assert_eq!(value_of(&f, "cfUnexplained"), 0);
    assert_eq!(
        value_of(&f, defs::NET_RESULT),
        value(&c.statements.income, defs::NET_RESULT)
    );
    assert_eq!(value_of(&f, "cfDepreciation"), 8_000);
    assert_eq!(value_of(&f, "cfCapex"), -20_000);
    assert_eq!(value_of(&f, "cfFinanceCosts"), 1_000);
    assert_eq!(value_of(&f, "cfInterestPaid"), -1_000);
    assert_eq!(value_of(&f, "cfBorrowings"), 30_000);
    assert_eq!(value_of(&f, "cfReceivables"), -6_000);
    assert_eq!(value_of(&f, "cfPayables"), 3_000);
    // No dividend: the equity moves only by the result.
    assert_eq!(value_of(&f, "cfDividendsAndOther"), 0);
}

#[test]
fn a_new_lease_is_not_a_cash_flow() {
    // Right of use 5 000, depreciation 1 000, interest 300, rents 1 200
    // reversed: the principal repaid is 900.
    let lease = Restatement {
        entity: "HO".into(),
        standard: Standard::Ifrs16,
        lines: [
            ("2380", 5_000),
            ("2838", -1_000),
            ("6193", 1_000),
            ("1488", -4_100),
            ("6311", 300),
            ("6131", -1_200),
        ]
        .iter()
        .map(|(c, v)| RLine {
            code: (*c).into(),
            cents: *v,
        })
        .collect(),
    };
    let o = run(&opening(), &[], "2025-12");
    let plain = flows_of(&o, &run(&closing(&[]), &[], "2026-12"), None);
    let f = flows_of(&o, &run(&closing(&[]), &[lease], "2026-12"), None);
    assert_eq!(value_of(&f, "cfLeases"), -900);
    assert_eq!(value_of(&f, "cfCapex"), value_of(&plain, "cfCapex"));
    assert_eq!(value_of(&f, "cfInterestPaid"), -1_300);
    assert_eq!(value_of(&f, "cfDepreciation"), 9_000);
    assert_eq!(value_of(&f, "cfNetChange"), value_of(&plain, "cfNetChange"));
    assert_eq!(value_of(&f, "cfUnexplained"), 0);
}

#[test]
fn dividends_entered_take_their_line() {
    let (o, c) = (
        run(&opening(), &[], "2025-12"),
        run(&closing(&[]), &[], "2026-12"),
    );
    let f = flows_of(&o, &c, Some(5_000));
    assert_eq!(value_of(&f, "cfDividends"), -5_000);
    assert_eq!(value_of(&f, "cfOtherEquity"), 5_000);
    let e = changes_in_equity(&o.statements, &c.statements, Some((5_000, 0)));
    let row = |k: &str| e.iter().find(|r| r.key == k).expect("row").values;
    assert_eq!(row("dividends")[1], -5_000);
    assert_eq!(row("otherMovements")[1], 5_000);
}

fn columns_add_up(open: &Statements, close: &Statements, rows: &[EquityRow]) {
    let row = |k: &str| rows.iter().find(|r| r.key == k).expect("row").values;
    let (first, last) = (row("opening"), row("closing"));
    for col in 0..6 {
        let moves: i64 = rows
            .iter()
            .filter(|r| r.level == StatementLevel::Line)
            .map(|r| r.values[col])
            .sum();
        assert_eq!(first[col] + moves, last[col], "column {col}");
    }
    let e = &close.equity_liabilities;
    assert_eq!(last[3], value(e, defs::EQUITY_GROUP));
    assert_eq!(last[4], value(e, defs::MINORITY));
    assert_eq!(last[5], value(e, defs::TOTAL_EQUITY));
    assert_eq!(first[5], value(&open.equity_liabilities, defs::TOTAL_EQUITY));
}

#[test]
fn the_changes_in_equity_add_up_to_the_closing() {
    let (o, c) = (
        run(&opening(), &[], "2025-12"),
        run(&closing(&[]), &[], "2026-12"),
    );
    let e = changes_in_equity(&o.statements, &c.statements, None);
    columns_add_up(&o.statements, &c.statements, &e);
    let row = |k: &str| e.iter().find(|r| r.key == k).expect("row").values;
    // UB's result of 20 000: 15 % to the minorities.
    assert_eq!(row("netResult")[4], 3_000);
    assert_eq!(row("dividendsAndOther"), [0; 6]);
}

proptest! {
    #[test]
    fn the_cash_flows_always_reconcile(
        moves in proptest::collection::vec((0usize..12, -9_000i64..9_000), 0..10),
        oci in -3_000i64..3_000,
        dividends in proptest::option::of(0i64..10_000),
    ) {
        let accounts = [
            "2380", "2838", "1488", "6193", "6311", "7511", "6513", "3421", "4411", "1481",
            "1161", "2332",
        ];
        let extra: Vec<(&str, i64)> = moves.iter().map(|(a, x)| (accounts[*a], *x)).collect();
        let remeasurement = Restatement {
            entity: "UB".into(),
            standard: Standard::Ias19,
            lines: vec![
                RLine { code: "1555".into(), cents: oci },
                RLine { code: crate::ifrs::OCI.into(), cents: -oci },
            ],
        };
        let o = run(&opening(), &[], "2025-12");
        let c = run(&closing(&extra), &[remeasurement], "2026-12");
        let f = flows_of(&o, &c, dividends);
        prop_assert_eq!(value_of(&f, "cfUnexplained"), 0);
        prop_assert_eq!(value_of(&f, "cfNetChange"), cash_of(&c) - cash_of(&o));
        let e = changes_in_equity(&o.statements, &c.statements, dividends.map(|d| (d, 0)));
        columns_add_up(&o.statements, &c.statements, &e);
    }
}

fn translated(entries: &[Entry], cents: i64, closing: &str) -> Report {
    let mut entries = entries.to_vec();
    entries.push(entry("UB", "5141", -cents));
    let translation = BTreeMap::from([("UB".to_owned(), cents)]);
    let entities = vec!["HO".to_owned(), "UB".to_owned()];
    report(&Input {
        entities: &entities,
        entries: &entries,
        translation: &translation,
        pre_acquisition: &[],
        links: &links(),
        closing,
        fiscal_start: &format!("{}-01", &closing[..4]),
        restatements: &[],
        prior_amortization: 0,
    })
    .expect("valid register")
}

#[test]
fn translation_differences_are_other_comprehensive_income() {
    let o = translated(&opening(), 600, "2025-12");
    let c = translated(&closing(&[]), 2_000, "2026-12");
    let ci = &c.statements.comprehensive;
    // A loss of 2 000 on the translation of UB, 15 % for the minorities.
    assert_eq!(value(ci, "translationDifferences"), -2_000);
    assert_eq!(value(ci, "totalOci"), -2_000);
    assert_eq!(c.statements.oci.translation, (-2_000, -300));
    assert_eq!(
        value(ci, "comprehensiveMinority"),
        value(&c.statements.income, defs::MINORITY_RESULT) - 300
    );
    let e = changes_in_equity(&o.statements, &c.statements, None);
    columns_add_up(&o.statements, &c.statements, &e);
    let row = |k: &str| e.iter().find(|r| r.key == k).expect("row").values;
    assert_eq!(row("oci")[2], -1_700);
    assert_eq!(row("oci")[4], -300);
    assert_eq!(row("dividendsAndOther")[4], 0);
    let f = flows_of(&o, &c, None);
    assert_eq!(value_of(&f, "cfUnexplained"), 0);
    assert_eq!(value_of(&f, "cfDividendsAndOther"), 0);
}
