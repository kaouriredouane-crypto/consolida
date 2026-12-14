//! Worked examples of the consolidation engine on a small group:
//! a holding HO (MAD) billing management fees, a university UA (MAD) and a
//! European school EU (EUR).

use super::*;
use crate::project::data::{Fact, NewFact};
use crate::project::model::{BusinessUnit, Entity};
use crate::project::settings::{
    Account, AllocationKey, AllocationTarget, CurrencyRate, IcRule, ProjectSettings, Threshold, Version,
};

pub(super) fn entity(code: &str, currency: &str) -> Entity {
    Entity {
        code: code.into(),
        name: code.into(),
        sector: "OTHER".into(),
        currency: currency.into(),
        fy_start_month: 9,
        ownership_bps: 10_000,
        in_scope_from: None,
        in_scope_to: None,
        active: true,
    }
}

pub(super) fn bu(code: &str, entity: &str, role: &str) -> BusinessUnit {
    BusinessUnit {
        code: code.into(),
        name: code.into(),
        entity: entity.into(),
        budget_type: "MIXTE".into(),
        role: role.into(),
        owner: String::new(),
        active: true,
    }
}

pub(super) fn account(code: &str, parent: Option<&str>, nature: &str, family: &str) -> Account {
    Account {
        code: code.into(),
        parent: parent.map(Into::into),
        level: if parent.is_some() { 2 } else { 1 },
        label_fr: code.into(),
        label_en: code.into(),
        nature: nature.into(),
        family: family.into(),
        cgnc_ref: None,
        driver: None,
        sort: 0,
    }
}

pub(super) fn chart() -> Vec<Account> {
    vec![
        account("70", None, "PRODUIT", "REVENUE"),
        account("7111", Some("70"), "PRODUIT", "REVENUE"),
        account("7127", Some("70"), "PRODUIT", "REVENUE"),
        account("61", None, "CHARGE", "EXTERNAL"),
        account("6131", Some("61"), "CHARGE", "EXTERNAL"),
        account("6137", Some("61"), "CHARGE", "EXTERNAL"),
    ]
}

pub(super) fn version(code: &str, kind: &str) -> Version {
    Version {
        code: code.into(),
        kind: kind.into(),
        label: code.into(),
        fiscal_year: 2027,
        locked: false,
        fx_rate_type: None,
        reference: None,
        statuses: Default::default(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn fact(
    id: i64,
    version: &str,
    entity: &str,
    bu: &str,
    account: Option<&str>,
    period: &str,
    cents: i64,
    partner: Option<&str>,
) -> Fact {
    Fact {
        id,
        batch: 1,
        data: NewFact {
            version: version.into(),
            entity: entity.into(),
            bu: bu.into(),
            account: account.map(Into::into),
            period: period.into(),
            cents,
            partner: partner.map(Into::into),
            source_code: account.unwrap_or("999").into(),
            source_label: "ligne".into(),
            row: id as u32 + 1,
        },
        superseded_by: None,
    }
}

fn rate(period: &str, kind: &str, rate: &str) -> CurrencyRate {
    CurrencyRate {
        from: "EUR".into(),
        to: "MAD".into(),
        period: period.into(),
        rate_type: kind.into(),
        rate: rate.into(),
    }
}

fn dataset() -> Dataset {
    let settings = ProjectSettings {
        accounts: chart(),
        rates: vec![rate("2026-09", "AVG", "10.8"), rate("2026-09", "BUDGET", "11")],
        thresholds: vec![Threshold {
            scope: "DEFAULT".into(),
            target: String::new(),
            pct_bps: 500,
            abs_cents: 10_000,
            logic: "AND".into(),
        }],
        ic_rules: vec![IcRule {
            entity: "UA".into(),
            account: "6137".into(),
            partner: Some("HO".into()),
        }],
        allocation_keys: vec![
            AllocationKey {
                code: "SIEGE".into(),
                name: "Siège".into(),
                method: "REVENUE".into(),
                driver: None,
                source_bu: "SIE".into(),
                targets: ["SC", "MED", "PHA"]
                    .iter()
                    .map(|b| AllocationTarget {
                        bu: (*b).into(),
                        share_bps: None,
                    })
                    .collect(),
                cascade_order: 1,
                active: true,
            },
            AllocationKey {
                code: "SC".into(),
                name: "Services centraux".into(),
                method: "FIXED".into(),
                driver: None,
                source_bu: "SC".into(),
                targets: vec![
                    AllocationTarget {
                        bu: "MED".into(),
                        share_bps: Some(7_500),
                    },
                    AllocationTarget {
                        bu: "PHA".into(),
                        share_bps: Some(2_500),
                    },
                ],
                cascade_order: 2,
                active: true,
            },
        ],
        versions: vec![version("B", "BUDGET_INITIAL"), version("R", "REALISE")],
        ..ProjectSettings::default()
    };
    let p = "2026-09";
    Dataset {
        currency: "MAD".into(),
        entities: vec![entity("HO", "MAD"), entity("UA", "MAD"), entity("EU", "EUR")],
        bus: vec![
            bu("SIE", "HO", "SUPPORT"),
            bu("MED", "UA", "PRODUCTIVE"),
            bu("PHA", "UA", "PRODUCTIVE"),
            bu("SC", "UA", "SUPPORT"),
            bu("EUB", "EU", "PRODUCTIVE"),
        ],
        settings,
        amounts: vec![
            // Holding: fees billed to UA (partner column), rent.
            fact(1, "R", "HO", "SIE", Some("7127"), p, 100_000, Some("UA")),
            fact(2, "R", "HO", "SIE", Some("6131"), p, 300_000, None),
            // UA: tuition, rent, fees booked for 800 only (rule → HO).
            fact(3, "R", "UA", "MED", Some("7111"), p, 3_000_000, None),
            fact(4, "R", "UA", "MED", Some("6131"), p, 1_000_000, None),
            fact(5, "R", "UA", "PHA", Some("7111"), p, 1_000_000, None),
            fact(6, "R", "UA", "PHA", Some("6137"), p, 80_000, None),
            fact(7, "R", "UA", "SC", Some("6131"), p, 200_000, None),
            // EU in euros: 1 000,00 EUR of revenue in Sept. and Oct.
            fact(8, "R", "EU", "EUB", Some("7111"), p, 100_000, None),
            fact(9, "R", "EU", "EUB", Some("7111"), "2026-10", 100_000, None),
            fact(10, "B", "EU", "EUB", Some("7111"), p, 100_000, None),
            // A line « à classer ».
            fact(11, "R", "UA", "MED", None, p, 5_000, None),
        ],
        drivers: Vec::new(),
    }
}

fn request(versions: &[&str], mode: ConsolidationMode, dims: Vec<Dim>) -> ConsolidationRequest {
    ConsolidationRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2026-10".into(),
        versions: versions.iter().map(|v| (*v).to_owned()).collect(),
        mode,
        allocation: false,
        dims,
        align_to: None,
    }
}

fn value(cube: &ResultCube, key: &[&str], version: usize) -> i64 {
    cube.cells
        .iter()
        .filter(|c| c.key.iter().zip(key).all(|(a, b)| a == b))
        .map(|c| c.values[version])
        .sum()
}

#[test]
fn aggregates_signed_by_impact_and_converts_with_the_version_rate_type() {
    let data = Prepared::new(dataset());
    let req = request(
        &["R", "B"],
        ConsolidationMode::Aggregated,
        vec![Dim::Entity, Dim::Account],
    );
    let cube = consolidate(&data, &req, &Scope::all()).unwrap();
    // HO: +1 000 − 3 000 ; UA: 30 000 − 10 000 + 10 000 − 800 − 2 000.
    assert_eq!(value(&cube, &["HO"], 0), -200_000);
    assert_eq!(value(&cube, &["UA"], 0), 2_720_000);
    // EU, actual at the average rate (10,8), October falls back on September.
    assert_eq!(value(&cube, &["EU"], 0), 2_160_000);
    // Budget at the budget rate (11).
    assert_eq!(value(&cube, &["EU"], 1), 1_100_000);
    assert_eq!(cube.totals[0], -200_000 + 2_720_000 + 2_160_000);
    assert!(cube.warnings.contains(&EngineWarning::RateFallback {
        from: "EUR".into(),
        to: "MAD".into(),
        rate_type: "AVG".into(),
        period: "2026-10".into(),
        used_period: "2026-09".into(),
    }));
    assert_eq!(
        cube.to_classify,
        ToClassify {
            lines: 1,
            cents: 5_000
        }
    );
    assert!(cube.reciprocity.is_empty());
}

#[test]
fn eliminates_the_reconciled_amount_and_isolates_the_reciprocity_gap() {
    let data = Prepared::new(dataset());
    let dims = vec![Dim::Account];
    let agg = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Aggregated, dims.clone()),
        &Scope::all(),
    )
    .unwrap();
    let cons = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Consolidated, dims),
        &Scope::all(),
    )
    .unwrap();
    // The result is unchanged; 800 eliminated on both sides, gap 200.
    assert_eq!(agg.totals, cons.totals);
    assert_eq!(value(&cons, &["7127"], 0), 0);
    assert_eq!(value(&cons, &["6137"], 0), 0);
    assert_eq!(value(&cons, &[LINE_IC_DIFF], 0), 20_000);
    let r = &cons.reciprocity[0];
    assert_eq!(
        (
            r.seller.as_str(),
            r.buyer.as_str(),
            r.revenue,
            r.charge,
            r.gap,
            r.eliminated
        ),
        ("HO", "UA", 100_000, 80_000, 20_000, 80_000)
    );
    // 200,00 > threshold 100,00.
    assert_eq!(r.status, ReciprocityStatus::OverThreshold);
    assert_eq!(r.gap_periods, ["2026-09"]);
}

#[test]
fn a_flow_with_an_entity_outside_the_perimeter_is_not_eliminated() {
    let data = Prepared::new(dataset());
    let mut req = request(&["R"], ConsolidationMode::Consolidated, vec![Dim::Account]);
    req.perimeter = Perimeter::Entities {
        codes: vec!["UA".into()],
    };
    let cube = consolidate(&data, &req, &Scope::all()).unwrap();
    assert_eq!(value(&cube, &["6137"], 0), -80_000);
    assert!(cube.reciprocity.is_empty());
    assert_eq!(cube.totals[0], 2_720_000);
}

#[test]
fn allocates_support_costs_in_cascade_without_creating_a_cent() {
    let data = Prepared::new(dataset());
    let mut req = request(&["R"], ConsolidationMode::Aggregated, vec![Dim::Bu, Dim::Account]);
    req.allocation = true;
    let cube = consolidate(&data, &req, &Scope::all()).unwrap();
    // SIE net = 1 000 − 3 000 = −2 000, by revenue: SC 0, MED 30 000, PHA 10 000.
    let siege = &cube.allocations[0];
    assert_eq!((siege.key.as_str(), siege.amount), ("SIEGE", -200_000));
    assert_eq!(
        siege.shares.iter().map(|s| s.cents).collect::<Vec<_>>(),
        vec![0, -150_000, -50_000]
    );
    // SC net = −2 000 (no share of SIE), 75 % / 25 %.
    let sc = &cube.allocations[1];
    assert_eq!(sc.amount, -200_000);
    assert_eq!(value(&cube, &["MED", LINE_ALLOCATED], 0), -150_000 - 150_000);
    assert_eq!(value(&cube, &["SIE"], 0), 0);
    assert_eq!(value(&cube, &["SC"], 0), 0);
    // Total unchanged.
    let plain = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Aggregated, vec![]),
        &Scope::all(),
    )
    .unwrap();
    assert_eq!(cube.totals, plain.totals);
    // Coverage: margin before and after allocation.
    let c = &cube.coverage[0];
    // SIE has income and charges; SC has charges only.
    assert_eq!(c.charges_only, ["SC"]);
    assert_eq!(c.margin_complete_scope, -200_000 + 2_000_000 + 920_000);
    // After allocation, the complete BUs bear the cost of SC as well.
    assert_eq!(c.margin_after_allocation, Some(2_000_000 + 920_000 - 400_000));
}

#[test]
fn coverage_reports_bus_with_charges_or_income_only() {
    let data = Prepared::new(dataset());
    let cube = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Aggregated, vec![]),
        &Scope::all(),
    )
    .unwrap();
    let c = &cube.coverage[0];
    assert_eq!(c.complete, ["SIE", "MED", "PHA"]);
    assert_eq!(c.revenue_only, ["EUB"]);
    assert_eq!(c.charges_only, ["SC"]);
    assert_eq!(
        c.margin_complete_scope + c.unallocated_costs + c.unmatched_revenue,
        cube.totals[0]
    );
}

#[test]
fn drill_returns_the_source_lines_of_a_cell() {
    let data = Prepared::new(dataset());
    let query = request(
        &["R"],
        ConsolidationMode::Consolidated,
        vec![Dim::Entity, Dim::Account],
    );
    let d = drill(
        &data,
        &DrillRequest {
            query,
            version: "R".into(),
            key: vec!["UA".into(), "6137".into()],
        },
        &Scope::all(),
    )
    .unwrap();
    assert_eq!(d.total, 0);
    let origins: Vec<Origin> = d.lines.iter().map(|l| l.origin).collect();
    assert!(origins.contains(&Origin::Fact) && origins.contains(&Origin::Elimination));
    let fact = d.lines.iter().find(|l| l.origin == Origin::Fact).unwrap();
    assert_eq!(
        (fact.fact, fact.row, fact.partner.as_deref()),
        (Some(6), Some(7), Some("HO"))
    );
    // Converted line: the rate is traced.
    let eu = drill(
        &data,
        &DrillRequest {
            query: request(&["R"], ConsolidationMode::Aggregated, vec![Dim::Entity]),
            version: "R".into(),
            key: vec!["EU".into()],
        },
        &Scope::all(),
    )
    .unwrap();
    let fx = eu.lines[0].fx.as_ref().unwrap();
    assert_eq!((fx.rate.as_str(), fx.rate_type.as_str()), ("10.8", "AVG"));
}

#[test]
fn the_user_scope_restricts_the_perimeter() {
    let data = Prepared::new(dataset());
    let scope = Scope {
        all: false,
        entities: vec!["UA".into()],
        bus: vec![],
    };
    let cube = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Aggregated, vec![Dim::Entity]),
        &scope,
    )
    .unwrap();
    assert_eq!(cube.cells.len(), 1);
    assert_eq!(cube.totals[0], 2_720_000);
}

#[test]
fn invalid_requests_are_refused() {
    let data = Prepared::new(dataset());
    let mut req = request(&["R"], ConsolidationMode::Aggregated, vec![]);
    req.from = "2026-13".into();
    assert_eq!(
        consolidate(&data, &req, &Scope::all()).unwrap_err().message_key,
        "consolidation.errors.period"
    );
    let req = request(&["X"], ConsolidationMode::Aggregated, vec![]);
    assert_eq!(
        consolidate(&data, &req, &Scope::all()).unwrap_err().message_key,
        "consolidation.errors.version"
    );
    let mut req = request(&["R"], ConsolidationMode::Aggregated, vec![]);
    req.to = "2026-08".into();
    assert_eq!(
        consolidate(&data, &req, &Scope::all()).unwrap_err().message_key,
        "consolidation.errors.range"
    );
    let req = request(&["R"], ConsolidationMode::Aggregated, vec![Dim::Bu, Dim::Bu]);
    assert_eq!(
        consolidate(&data, &req, &Scope::all()).unwrap_err().message_key,
        "consolidation.errors.dims"
    );
}

/// A budget of the next fiscal year (2028) next to the actual of 2027.
fn next_year_budget() -> Dataset {
    let mut d = dataset();
    let mut b = version("B28", "BUDGET_INITIAL");
    b.fiscal_year = 2028;
    d.settings.versions.push(b);
    d.amounts.push(fact(
        90,
        "B28",
        "UA",
        "MED",
        Some("7111"),
        "2027-09",
        4_000_000,
        None,
    ));
    d.amounts.push(fact(
        91,
        "B28",
        "UA",
        "MED",
        Some("7111"),
        "2027-10",
        1_000_000,
        None,
    ));
    d
}

#[test]
fn each_version_is_read_on_its_own_fiscal_year_when_aligned() {
    let data = Prepared::new(next_year_budget());
    let mut req = request(
        &["B28", "R"],
        ConsolidationMode::Aggregated,
        vec![Dim::Account, Dim::Period],
    );
    // Same calendar months: the 2028 budget has nothing on 2026-09..10.
    assert_eq!(
        value(&consolidate(&data, &req, &Scope::all()).unwrap(), &["7111"], 0),
        0
    );
    // Aligned on the actual: September 2027 sits next to September 2026.
    req.align_to = Some("R".into());
    let cube = consolidate(&data, &req, &Scope::all()).unwrap();
    assert_eq!(value(&cube, &["7111", "2026-09"], 0), 4_000_000);
    assert_eq!(value(&cube, &["7111", "2026-10"], 0), 1_000_000);
    // The actual is read as before.
    let plain = consolidate(
        &data,
        &request(&["R"], ConsolidationMode::Aggregated, vec![Dim::Account]),
        &Scope::all(),
    )
    .unwrap();
    assert_eq!(value(&cube, &["7111"], 1), value(&plain, &["7111"], 0));
}

#[test]
fn alignment_applies_to_a_version_read_alone_and_not_without_anchor() {
    let data = Prepared::new(next_year_budget());
    let mut req = request(&["B28"], ConsolidationMode::Aggregated, vec![Dim::Account]);
    assert_eq!(
        value(&consolidate(&data, &req, &Scope::all()).unwrap(), &["7111"], 0),
        0
    );
    // A drill on the budget alone, aligned on the actual's months.
    req.align_to = Some("R".into());
    assert_eq!(
        value(&consolidate(&data, &req, &Scope::all()).unwrap(), &["7111"], 0),
        5_000_000
    );
}
