use std::collections::BTreeMap;

use proptest::prelude::*;

use super::*;
use crate::balance::BalanceRowKind as K;
use crate::statements::{self, Item, Row};

fn entry(entity: &str, code: &str, cents: i64) -> Entry {
    Entry {
        entity: entity.into(),
        code: code.into(),
        partner: None,
        cents,
    }
}

/// A balanced trial balance: capital, reserves, result, shares, cash.
fn books(entity: &str, capital: i64, reserves: i64, products: i64, charges: i64, shares: i64) -> Vec<Entry> {
    let cash = capital + reserves + products - charges - shares;
    let mut out = vec![
        entry(entity, "1111", -capital),
        entry(entity, "1140", -reserves),
        entry(entity, "7111", -products),
        entry(entity, "6111", charges),
        entry(entity, "5141", cash),
    ];
    if shares != 0 {
        out.push(entry(entity, "2511", shares));
    }
    out
}

fn link(holder: &str, subsidiary: &str, pct: u32, cost: i64, equity: i64) -> Link {
    Link {
        holder: holder.into(),
        subsidiary: subsidiary.into(),
        interest_bps: pct * 100,
        control_bps: pct * 100,
        joint: false,
        acquired: "2020-01-01".into(),
        cost_cents: cost,
        equity_cents: equity,
        goodwill_years: 0,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn run(entities: &[String], entries: &[Entry], links: &[Link]) -> Outcome {
    let none = BTreeMap::new();
    consolidate(&Input {
        entities,
        entries,
        translation: &none,
        pre_acquisition: &[],
        links,
        closing: "2026-12",
        fiscal_start: "2026-01",
    })
    .expect("valid register")
}

fn total(o: &Outcome, kind: K) -> i64 {
    o.journal.iter().filter(|l| l.kind == kind).map(|l| l.cents).sum()
}

fn items(o: &Outcome) -> Vec<Item> {
    o.balance
        .lines
        .iter()
        .map(|((kind, code), l)| Item {
            kind: *kind,
            code: code.clone(),
            cents: l.consolidated(),
        })
        .collect()
}

fn net(rows: &[Row], key: &str) -> i64 {
    rows.iter()
        .find(|r| r.key == key)
        .map(Row::net)
        .unwrap_or_else(|| panic!("no row {key}"))
}

fn row<'a>(o: &'a Outcome, e: &str) -> &'a PerimeterRow {
    o.perimeter.iter().find(|r| r.entity == e).expect("row")
}

#[test]
fn an_empty_register_integrates_every_entity_fully() {
    let ents = names(&["HO", "A"]);
    let mut entries = books("HO", 1000, 0, 100, 50, 0);
    entries.extend(books("A", 500, 0, 80, 60, 0));
    let o = run(&ents, &entries, &[]);
    assert!(o
        .perimeter
        .iter()
        .all(|r| r.method == Method::Parent && r.factor_bps == 10_000));
    assert!(o.journal.is_empty());
}

#[test]
fn full_integration_eliminates_shares_and_isolates_minorities() {
    let ents = names(&["HO", "B"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 1200);
    entries.extend(books("B", 1000, 500, 800, 500, 0));
    let o = run(&ents, &entries, &[link("HO", "B", 60, 1200, 1200)]);
    let b = row(&o, "B");
    assert_eq!(
        (b.method, b.interest_bps, b.factor_bps),
        (Method::Full, 6000, 10_000)
    );
    assert_eq!(total(&o, K::Goodwill), 480);
    // Minorities: 40 % of the equity (1 500) and of the result (300).
    assert_eq!(total(&o, K::Minority), -600 - 120);
    assert_eq!(total(&o, K::MinorityResult), 120);
    // Group share of the reserves since the acquisition: 60 % × 300.
    assert_eq!(total(&o, K::ConsolidatedReserves), -180);
    assert_eq!(o.journal.iter().map(|l| l.cents).sum::<i64>(), 0);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
    assert_eq!(net(&st.income, "consolidatedResult"), 300);
    assert_eq!(net(&st.income, "groupResult"), 180);
    assert_eq!(net(&st.liabilities, "minorityInterests"), 720);
    assert_eq!(o.shares[0].gap_cents, 0);
}

#[test]
fn indirect_holdings_multiply_the_percentages() {
    let ents = names(&["HO", "H", "S"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 900);
    entries.extend(books("H", 1000, 0, 0, 0, 800));
    entries.extend(books("S", 1000, 0, 0, 0, 0));
    let links = [link("HO", "H", 60, 900, 1000), link("H", "S", 80, 800, 1000)];
    let o = run(&ents, &entries, &links);
    assert_eq!(row(&o, "S").interest_bps, 4800);
    assert_eq!(row(&o, "S").method, Method::Full);
    // At acquisition values, the group reserves stay at zero.
    assert_eq!(total(&o, K::ConsolidatedReserves), 0);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
}

#[test]
fn joint_control_is_integrated_proportionally() {
    let ents = names(&["HO", "C"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 500);
    entries.extend(books("C", 1000, 200, 400, 300, 0));
    let mut l = link("HO", "C", 50, 500, 1000);
    l.joint = true;
    let o = run(&ents, &entries, &[l]);
    let c = row(&o, "C");
    assert_eq!((c.method, c.factor_bps), (Method::Proportional, 5000));
    assert_eq!(total(&o, K::Minority), 0);
    assert_eq!(total(&o, K::ConsolidatedReserves), -100);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(net(&st.income, "groupResult"), 50);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
}

#[test]
fn significant_influence_uses_the_equity_method() {
    let ents = names(&["HO", "D", "E"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 400);
    entries.extend(books("D", 1000, 0, 500, 300, 0));
    entries.extend(books("E", 1000, 0, 0, 0, 0));
    entries.push(entry("HO", "2511", 50));
    entries.push(entry("HO", "5141", -50));
    let o = run(
        &ents,
        &entries,
        &[link("HO", "D", 30, 400, 1000), link("HO", "E", 10, 50, 1000)],
    );
    assert_eq!(row(&o, "D").method, Method::Equity);
    assert_eq!(row(&o, "E").method, Method::Excluded);
    assert_eq!(o.columns, names(&["HO"]));
    // 30 % × (1 000 + 200).
    assert_eq!(total(&o, K::EquityMethod), 360);
    assert_eq!(total(&o, K::EquityMethodResult), -60);
    assert_eq!(total(&o, K::Goodwill), 100);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(net(&st.income, "groupResult"), 60);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
}

#[test]
fn goodwill_is_amortized_over_its_period() {
    let ents = names(&["HO", "B"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 1200);
    entries.extend(books("B", 1000, 0, 0, 0, 0));
    let mut l = link("HO", "B", 100, 2200, 1000);
    l.goodwill_years = 10;
    l.acquired = "2024-07-01".into();
    let o = run(&ents, &entries, &[l]);
    assert_eq!(total(&o, K::Goodwill), 1200);
    // 30 months of 120 at the closing, 12 of them this year.
    assert_eq!(total(&o, K::GoodwillDepreciation), -300);
    assert_eq!(total(&o, K::GoodwillAmortization), 120);
}

#[test]
fn intragroup_dividends_go_back_to_the_reserves() {
    let ents = names(&["HO", "A"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 1000);
    entries.push(Entry {
        partner: Some("A".into()),
        ..entry("HO", "7321", -100)
    });
    entries.push(entry("HO", "5141", 100));
    entries.extend(books("A", 1000, 0, 0, 0, 0));
    let o = run(&ents, &entries, &[link("HO", "A", 100, 1000, 1000)]);
    let d: Vec<_> = o
        .journal
        .iter()
        .filter(|l| l.step == JournalStep::Dividends)
        .collect();
    assert_eq!(d.len(), 2);
    assert_eq!(d.iter().map(|l| l.cents).sum::<i64>(), 0);
    assert!(o.balance.pairs.is_empty());
}

#[test]
fn later_acquisitions_and_invalid_registers() {
    let ents = names(&["HO", "B"]);
    let mut l = link("HO", "B", 60, 0, 0);
    l.acquired = "2027-03-01".into();
    let o = run(&ents, &books("B", 10, 0, 0, 0, 0), &[l.clone()]);
    assert_eq!(row(&o, "B").note, Some(PerimeterNote::AcquiredLater));
    let back = link("B", "HO", 10, 0, 0);
    assert!(matches!(
        validate(&ents, &[l.clone(), back]),
        Err(StatutoryError::Cycle(_))
    ));
    assert!(matches!(
        validate(&ents, &[l.clone(), l.clone()]),
        Err(StatutoryError::Duplicate(..))
    ));
    let mut bad = l.clone();
    bad.acquired = "2026-02-30".into();
    assert!(matches!(validate(&ents, &[bad]), Err(StatutoryError::Date(_))));
    assert!(matches!(
        validate(&ents, &[link("HO", "X", 10, 0, 0)]),
        Err(StatutoryError::UnknownEntity(_))
    ));
    assert_eq!(validate(&ents, &[l]), Ok(()));
}

#[test]
fn stand_alone_entities_of_a_register_are_outside_the_group() {
    let ents = names(&["HO", "B", "C"]);
    let o = run(&ents, &books("C", 10, 0, 5, 2, 0), &[link("HO", "B", 100, 0, 0)]);
    assert_eq!(row(&o, "HO").method, Method::Parent);
    assert_eq!(row(&o, "B").method, Method::Full);
    assert_eq!(row(&o, "C").method, Method::Excluded);
    assert_eq!(row(&o, "C").note, Some(PerimeterNote::NotHeld));
    assert_eq!(row(&o, "C").factor_bps, 0);
}

proptest! {
    #[test]
    fn statutory_statements_always_balance(
        pct_b in 1u32..=100, pct_c in 1u32..=100, joint in any::<bool>(),
        cap in 1i64..1_000_000, res in -500_000i64..500_000, prod in 0i64..900_000, chg in 0i64..900_000,
        cost in 0i64..2_000_000, eq in -100_000i64..1_000_000, years in 0u32..20,
    ) {
        let ents = names(&["HO", "B", "C"]);
        let mut entries = books("HO", 9_000_000, 0, 0, 0, cost * 2);
        entries.extend(books("B", cap, res, prod, chg, cost));
        entries.extend(books("C", cap, -res / 2, chg, prod, 0));
        let mut l1 = link("HO", "B", pct_b, cost, eq);
        l1.goodwill_years = years;
        let mut l2 = link("B", "C", pct_c, cost, eq);
        l2.joint = joint;
        let mut l3 = link("HO", "C", (100 - pct_c).min(30), cost, eq);
        l3.acquired = "2026-04-15".into();
        let links = if pct_c == 100 { vec![l1, l2] } else { vec![l1, l2, l3] };
        let o = run(&ents, &entries, &links);
        prop_assert_eq!(o.journal.iter().map(|l| l.cents).sum::<i64>(), 0);
        let st = statements::build_with(&items(&o), true);
        prop_assert_eq!(net(&st.assets, "totalAssets"), net(&st.liabilities, "totalLiabilities"));
    }
}

fn run_with(entries: &[Entry], links: &[Link], before: &[Entry]) -> Outcome {
    let ents: Vec<String> = links
        .iter()
        .flat_map(|l| [l.holder.clone(), l.subsidiary.clone()])
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let none = BTreeMap::new();
    consolidate(&Input {
        entities: &ents,
        entries,
        translation: &none,
        pre_acquisition: before,
        links,
        closing: "2026-12",
        fiscal_start: "2026-01",
    })
    .expect("valid register")
}

#[test]
fn only_the_result_earned_since_an_acquisition_of_the_year_is_consolidated() {
    let mut entries = books("HO", 5000, 0, 0, 0, 1200);
    entries.extend(books("B", 1000, 500, 800, 500, 0));
    // January to March, before the acquisition of April: a result of 60.
    let before = vec![entry("B", "7111", -200), entry("B", "6111", 140)];
    let mut l = link("HO", "B", 60, 1200, 1560);
    l.acquired = "2026-04-01".into();
    let o = run_with(&entries, &[l], &before);
    assert_eq!(row(&o, "B").note, Some(PerimeterNote::AcquiredInYear));
    assert_eq!(o.journal.iter().map(|l| l.cents).sum::<i64>(), 0);
    // The minorities keep 40 % of the whole net assets (1 800).
    assert_eq!(total(&o, K::Minority), -720);
    assert_eq!(total(&o, K::MinorityResult), 96);
    // No reserves were earned by the group since the acquisition.
    assert_eq!(total(&o, K::ConsolidatedReserves), 0);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
    assert_eq!(net(&st.income, "consolidatedResult"), 240);
    assert_eq!(net(&st.income, "groupResult"), 144);
    let pre: Vec<_> = o
        .journal
        .iter()
        .filter(|l| l.step == JournalStep::PreAcquisition)
        .collect();
    assert!(pre.iter().any(|l| l.code == "7111" && l.cents == 200));
    assert!(pre.iter().any(|l| l.code == "6111" && l.cents == -140));
}

#[test]
fn an_equity_method_share_counts_from_the_acquisition() {
    let mut entries = books("HO", 5000, 0, 0, 0, 300);
    entries.extend(books("C", 1000, 0, 400, 300, 0));
    let before = vec![entry("C", "7111", -150), entry("C", "6111", 110)];
    let mut l = link("HO", "C", 30, 300, 1040);
    l.acquired = "2026-07-01".into();
    let o = run_with(&entries, &[l], &before);
    assert_eq!(row(&o, "C").method, Method::Equity);
    // 30 % of the 60 earned from July.
    assert_eq!(total(&o, K::EquityMethodResult), -18);
    assert_eq!(o.journal.iter().map(|l| l.cents).sum::<i64>(), 0);
}

#[test]
fn the_minorities_bear_their_share_of_the_translation_difference() {
    let ents = names(&["HO", "B"]);
    let mut entries = books("HO", 5000, 0, 0, 0, 1200);
    entries.extend(books("B", 1000, 500, 800, 500, 0));
    entries.push(entry("B", "5141", -100));
    let translation = BTreeMap::from([("B".to_owned(), 100)]);
    let o = consolidate(&Input {
        entities: &ents,
        entries: &entries,
        translation: &translation,
        pre_acquisition: &[],
        links: &[link("HO", "B", 60, 1200, 1200)],
        closing: "2026-12",
        fiscal_start: "2026-01",
    })
    .expect("valid register");
    let step: Vec<_> = o
        .journal
        .iter()
        .filter(|l| l.step == JournalStep::Translation)
        .map(|l| (l.kind, l.cents))
        .collect();
    assert_eq!(step, vec![(K::Translation, -40), (K::Minority, 40)]);
    let line = &o.balance.lines[&(K::Translation, String::new())];
    assert_eq!(line.consolidated(), 60);
    let st = statements::build_with(&items(&o), true);
    assert_eq!(
        net(&st.assets, "totalAssets"),
        net(&st.liabilities, "totalLiabilities")
    );
}
