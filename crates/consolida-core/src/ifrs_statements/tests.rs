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

fn books(entity: &str, capital: i64, products: i64, charges: i64, shares: i64) -> Vec<Entry> {
    let cash = capital + products - charges - shares;
    let mut out = vec![
        entry(entity, "1111", -capital),
        entry(entity, "7121", -products),
        entry(entity, "6171", charges),
        entry(entity, "5141", cash),
    ];
    if shares != 0 {
        out.push(entry(entity, "2511", shares));
    }
    out
}

fn link(subsidiary: &str, pct: u32, cost: i64, equity: i64, years: u32) -> Link {
    Link {
        holder: "HO".into(),
        subsidiary: subsidiary.into(),
        interest_bps: pct * 100,
        control_bps: pct * 100,
        joint: false,
        acquired: "2020-01-01".into(),
        cost_cents: cost,
        equity_cents: equity,
        goodwill_years: years,
    }
}

fn line(code: &str, cents: i64) -> RLine {
    RLine {
        code: code.into(),
        cents,
    }
}

fn restatement(entity: &str, standard: Standard, lines: &[(&str, i64)]) -> Restatement {
    Restatement {
        entity: entity.into(),
        standard,
        lines: lines.iter().map(|(c, v)| line(c, *v)).collect(),
    }
}

struct Case {
    entities: Vec<String>,
    entries: Vec<Entry>,
    links: Vec<Link>,
}

/// HO holds UB at 85 % (no goodwill unless `cost` exceeds 85 000).
fn case(cost: i64, years: u32) -> Case {
    let mut entries = books("HO", 200_000, 50_000, 30_000, cost);
    entries.extend(books("UB", 100_000, 80_000, 60_000, 0));
    Case {
        entities: vec!["HO".into(), "UB".into()],
        entries,
        links: vec![link("UB", 85, cost, 100_000, years)],
    }
}

fn run(c: &Case, restatements: &[Restatement], prior: i64) -> Report {
    let none = BTreeMap::new();
    report(&Input {
        entities: &c.entities,
        entries: &c.entries,
        translation: &none,
        pre_acquisition: &[],
        links: &c.links,
        closing: "2026-12",
        fiscal_start: "2026-01",
        restatements,
        prior_amortization: prior,
    })
    .expect("valid register")
}

fn get(rows: &[Row], key: &str) -> i64 {
    rows.iter()
        .find(|r| r.key == key)
        .map(|r| r.cents)
        .unwrap_or_else(|| panic!("no row {key}"))
}

fn balanced(s: &Statements) {
    assert_eq!(
        get(&s.assets, defs::TOTAL_ASSETS),
        get(&s.equity_liabilities, defs::TOTAL_EQUITY_LIABILITIES)
    );
}

fn lease() -> Restatement {
    // Right of use 1 000, liability 900, rents −200, depreciation 80,
    // interest 20: the result of UB increases by 100.
    restatement(
        "UB",
        Standard::Ifrs16,
        &[
            ("2380", 1_000),
            ("1488", -900),
            ("6131", -200),
            ("6193", 80),
            ("6311", 20),
        ],
    )
}

#[test]
fn without_restatement_ifrs_equals_cgnc() {
    let r = run(&case(85_000, 0), &[], 0);
    balanced(&r.statements);
    assert!(r.bridge.rows.is_empty());
    assert_eq!(r.bridge.ifrs_equity, r.bridge.cgnc_equity);
    assert_eq!(r.bridge.ifrs_result, r.bridge.cgnc_result);
    assert_eq!(r.bridge.ifrs_minority, r.bridge.cgnc_minority);
    // Revenue of both entities, staff costs.
    assert_eq!(get(&r.statements.income, "revenue"), 130_000);
    assert_eq!(get(&r.statements.income, "staffCosts"), 90_000);
    // Minority share: 15 % of the result of UB (20 000).
    assert_eq!(get(&r.statements.income, defs::MINORITY_RESULT), 3_000);
    assert_eq!(get(&r.statements.income, defs::GROUP_RESULT), 37_000);
}

#[test]
fn restatement_lines_take_their_ifrs_line() {
    let tax = restatement(
        "UB",
        Standard::Ias12,
        &[("3458", 30), ("4458", -10), ("6701", -20)],
    );
    let r = run(&case(85_000, 0), &[lease(), tax], 0);
    balanced(&r.statements);
    let s = &r.statements;
    assert_eq!(get(&s.assets, "rightOfUse"), 1_000);
    assert_eq!(get(&s.assets, "deferredTaxAssets"), 30);
    assert_eq!(get(&s.equity_liabilities, "leaseLiabilities"), 900);
    assert_eq!(get(&s.equity_liabilities, "deferredTaxLiabilities"), 10);
    assert_eq!(get(&s.income, "depreciationProvisions"), 80);
    assert_eq!(get(&s.income, "financeCosts"), 20);
    assert!(s.unmapped.is_empty());
}

#[test]
fn minorities_bear_their_share_of_a_restatement() {
    let r = run(&case(85_000, 0), &[lease()], 0);
    let row = &r.bridge.rows[0];
    assert_eq!(row.step, BridgeStep::Ifrs16);
    assert_eq!(row.result, 85);
    assert_eq!(row.closing, 85);
    assert_eq!(row.opening, 0);
    assert_eq!(row.minority, 15);
    assert_eq!(r.bridge.ifrs_result - r.bridge.cgnc_result, 85);
    assert!(row.paragraphs.contains(&"IFRS 16 §22".to_owned()));
}

#[test]
fn opening_effect_and_oci_are_split() {
    let benefits = restatement(
        "UB",
        Standard::Ias19,
        &[("1161", 400), ("1158", -100), ("6176", 50), ("1555", -350)],
    );
    let r = run(&case(85_000, 0), &[benefits], 0);
    balanced(&r.statements);
    let row = &r.bridge.rows[0];
    assert_eq!(row.oci, 85);
    assert_eq!(row.result, -43);
    assert_eq!(row.closing, -298);
    assert_eq!(row.opening, row.closing - row.result - row.oci);
    let c = &r.statements.comprehensive;
    assert_eq!(get(c, "remeasurements"), 100);
    assert_eq!(get(c, "comprehensiveMinority") - 3_000, 15 - 7);
    assert_eq!(
        get(c, "totalComprehensive"),
        get(c, "comprehensiveGroup") + get(c, "comprehensiveMinority")
    );
}

#[test]
fn goodwill_is_no_longer_amortized() {
    // Cost 95 000 for 85 % of 100 000: goodwill 10 000 over 10 years.
    // Seven years amortized in CGNC (2020-2026): net 3 000.
    let r = run(&case(95_000, 10), &[], 1_000);
    balanced(&r.statements);
    assert_eq!(get(&r.statements.income, defs::GOODWILL_AMORTIZATION), 0);
    let row = r
        .bridge
        .rows
        .iter()
        .find(|x| x.step == BridgeStep::Goodwill)
        .expect("row");
    assert_eq!(row.result, 1_000);
    assert_eq!(row.opening, 1_000);
    assert_eq!(row.minority, 0);
    assert_eq!(get(&r.statements.assets, defs::GOODWILL), 5_000);
}

#[test]
fn an_impairment_reduces_the_goodwill_and_the_group_result() {
    let impairment = restatement("UB", Standard::Ias36, &[("6194", 2_000), ("2900", -2_000)]);
    let before = run(&case(95_000, 10), &[], 1_000);
    let r = run(&case(95_000, 10), &[impairment], 1_000);
    balanced(&r.statements);
    assert_eq!(get(&r.statements.assets, defs::GOODWILL), 3_000);
    assert_eq!(get(&r.statements.income, defs::GOODWILL_AMORTIZATION), 2_000);
    let row = r
        .bridge
        .rows
        .iter()
        .find(|x| x.step == BridgeStep::Ias36)
        .expect("row");
    assert_eq!((row.result, row.opening, row.minority), (-2_000, 0, 0));
    assert_eq!(r.bridge.ifrs_result, before.bridge.ifrs_result - 2_000);
    assert_eq!(r.bridge.ifrs_minority, before.bridge.ifrs_minority);
    assert_eq!(
        r.bridge.cgnc_equity + r.bridge.rows.iter().map(|x| x.closing).sum::<i64>(),
        r.bridge.ifrs_equity
    );
}

#[test]
fn prior_amortization_is_capped() {
    let r = run(&case(95_000, 10), &[], 1_000_000);
    let row = r
        .bridge
        .rows
        .iter()
        .find(|x| x.step == BridgeStep::Goodwill)
        .expect("row");
    // Seven years amortized (2020-2026): six before the period.
    assert_eq!(row.opening, 6_000);
    assert_eq!(get(&r.statements.assets, defs::GOODWILL), 10_000);
}

proptest! {
    #[test]
    fn the_bridge_reconciles_and_the_sheet_balances(
        amounts in proptest::collection::vec((0usize..4, 0usize..2, -5_000i64..5_000, -5_000i64..5_000), 0..6),
        pct in 51u32..100,
    ) {
        let mut c = case(85_000, 0);
        c.links[0].interest_bps = pct * 100;
        c.links[0].control_bps = pct * 100;
        let accounts = ["1488", "1161", "1158", "6131"];
        let restatements: Vec<Restatement> = amounts
            .iter()
            .enumerate()
            .map(|(i, (a, e, x, y))| {
                let entity = if *e == 0 { "HO" } else { "UB" };
                let standard = Standard::ALL[i % 4];
                restatement(entity, standard, &[(accounts[*a], *x), ("2380", *y), ("6193", -x - y)])
            })
            .collect();
        let r = run(&c, &restatements, 0);
        balanced(&r.statements);
        let b = &r.bridge;
        let sum = |f: fn(&BridgeRow) -> i64| b.rows.iter().map(f).sum::<i64>();
        prop_assert_eq!(b.cgnc_equity + sum(|x| x.closing), b.ifrs_equity);
        prop_assert_eq!(b.cgnc_result + sum(|x| x.result), b.ifrs_result);
        prop_assert_eq!(b.cgnc_minority + sum(|x| x.minority), b.ifrs_minority);
        prop_assert_eq!(sum(|x| x.oci), b.ifrs_oci);
    }
}

#[test]
fn negative_goodwill_goes_to_the_reserves() {
    // Cost 80 000 for 85 % of 100 000: negative goodwill 5 000.
    let r = run(&case(80_000, 0), &[], 0);
    balanced(&r.statements);
    assert_eq!(get(&r.statements.equity_liabilities, defs::NEGATIVE_GOODWILL), 0);
    let row = r
        .bridge
        .rows
        .iter()
        .find(|x| x.step == BridgeStep::NegativeGoodwill)
        .expect("row");
    assert_eq!(row.opening, 5_000);
    assert_eq!(row.result, 0);
}
