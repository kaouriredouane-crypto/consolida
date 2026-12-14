//! Dashboards on a small group: a holding HO billing fees to a university
//! UA (programmes MED and PHA, tuition linked to the headcount STU), with a
//! budget B, actuals R up to November and the previous year's actuals P.

use std::collections::BTreeMap;

use super::super::tests::{account, bu, chart, entity, fact, version};
use super::super::*;
use super::*;
use crate::project::data::Fact;
use crate::project::settings::{DriverUnit, IcRule, ProjectSettings, Version};
use crate::security::permissions::Scope;

fn months(from: &str, n: i32) -> Vec<String> {
    let start = dataset_period(from);
    (0..n).map(|i| format_month(start + i)).collect()
}

fn dataset_period(p: &str) -> i32 {
    let (y, m) = p.split_once('-').unwrap();
    y.parse::<i32>().unwrap() * 12 + m.parse::<i32>().unwrap() - 1
}

fn format_month(n: i32) -> String {
    format!("{:04}-{:02}", n.div_euclid(12), n.rem_euclid(12) + 1)
}

pub(super) fn dataset() -> Dataset {
    let mut accounts = chart();
    accounts.push(account("617", None, "CHARGE", "PERSONNEL"));
    accounts.push(account("6171", Some("617"), "CHARGE", "PERSONNEL"));
    accounts.push(account("670", None, "CHARGE", "INCOME_TAX"));
    accounts.push(account("6701", Some("670"), "CHARGE", "INCOME_TAX"));
    for (i, a) in accounts.iter_mut().enumerate() {
        a.sort = i as i32;
        if a.code == "7111" {
            a.driver = Some("STU".into());
        }
    }
    let prior = Version {
        fiscal_year: 2026,
        ..version("P", "REALISE")
    };
    let mut amounts: Vec<Fact> = Vec::new();
    let mut drivers: Vec<Fact> = Vec::new();
    let mut id = 0;
    let mut push = |list: &mut Vec<Fact>,
                    v: &str,
                    e: &str,
                    b: &str,
                    a: &str,
                    p: &str,
                    cents: i64,
                    partner: Option<&str>| {
        id += 1;
        list.push(fact(id, v, e, b, Some(a), p, cents, partner));
    };
    for (m, p) in months("2026-09", 12).iter().enumerate() {
        push(&mut amounts, "B", "UA", "MED", "7111", p, 1_000_000, None);
        push(&mut amounts, "B", "UA", "PHA", "7111", p, 500_000, None);
        push(&mut amounts, "B", "UA", "MED", "6171", p, 400_000, None);
        push(&mut amounts, "B", "HO", "SIE", "6131", p, 100_000, None);
        push(&mut amounts, "B", "UA", "MED", "6701", p, 50_000, None);
        push(&mut drivers, "B", "UA", "MED", "STU", p, 1_000, None);
        push(&mut drivers, "B", "UA", "PHA", "STU", p, 500, None);
        if m < 3 {
            push(&mut amounts, "R", "UA", "MED", "7111", p, 900_000, None);
            push(&mut amounts, "R", "UA", "PHA", "7111", p, 700_000, None);
            push(&mut amounts, "R", "UA", "MED", "6171", p, 450_000, None);
            push(&mut amounts, "R", "HO", "SIE", "6131", p, 100_000, None);
            push(&mut amounts, "R", "HO", "SIE", "7127", p, 100_000, Some("UA"));
            push(&mut amounts, "R", "UA", "PHA", "6137", p, 80_000, None);
            push(&mut amounts, "R", "UA", "MED", "6701", p, 50_000, None);
            push(&mut drivers, "R", "UA", "MED", "STU", p, 900, None);
            push(&mut drivers, "R", "UA", "PHA", "STU", p, 700, None);
        }
    }
    for p in months("2025-09", 3) {
        push(&mut amounts, "P", "UA", "MED", "7111", &p, 800_000, None);
        push(&mut amounts, "P", "UA", "MED", "6171", &p, 380_000, None);
    }
    Dataset {
        currency: "MAD".into(),
        entities: vec![entity("HO", "MAD"), entity("UA", "MAD")],
        bus: vec![
            bu("SIE", "HO", "SUPPORT"),
            bu("MED", "UA", "PRODUCTIVE"),
            bu("PHA", "UA", "PRODUCTIVE"),
        ],
        settings: ProjectSettings {
            accounts,
            drivers: vec![DriverUnit {
                code: "STU".into(),
                label_fr: "Étudiants".into(),
                label_en: "Students".into(),
                unit: "ETUDIANT".into(),
                agg_mode: "AVG".into(),
                sector: None,
            }],
            ic_rules: vec![IcRule {
                entity: "UA".into(),
                account: "6137".into(),
                partner: Some("HO".into()),
            }],
            versions: vec![version("B", "BUDGET_INITIAL"), version("R", "REALISE"), prior],
            ..ProjectSettings::default()
        },
        amounts,
        drivers,
    }
}

pub(super) fn request(mode: ConsolidationMode) -> DashboardRequest {
    DashboardRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2026-11".into(),
        reference: "B".into(),
        compare: "R".into(),
        prior: Some("P".into()),
        fiscal_from: "2026-09".into(),
        fiscal_to: "2027-08".into(),
        mode,
        allocation: false,
        alignment: Default::default(),
    }
}

fn row<'a>(s: &'a PnlStatement, id: &str) -> &'a StatementRow {
    s.rows
        .iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("row {id}"))
}

#[test]
fn the_net_result_is_the_engine_total_in_both_modes() {
    let data = Prepared::new(dataset());
    for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
        let req = request(mode);
        let s = pnl_statement(&data, &req, &Scope::all()).unwrap();
        let cube = consolidate(
            &data,
            &req.query(vec!["B".into(), "R".into()], vec![]),
            &Scope::all(),
        )
        .unwrap();
        let net = row(&s, "S:NET_RESULT").figures;
        assert_eq!(
            [net.reference, net.compare],
            [cube.totals[0], cube.totals[1]],
            "{mode:?}"
        );
        // The families and system lines add up to the net result.
        let top: i64 = s
            .rows
            .iter()
            .filter(|r| matches!(r.kind, StatementKind::Family | StatementKind::System))
            .map(|r| r.figures.compare)
            .sum();
        assert_eq!(top, net.compare);
        assert_eq!(
            row(&s, "S:NET_RESULT").members.len(),
            s.rows
                .iter()
                .filter(|r| matches!(r.kind, StatementKind::Family | StatementKind::System))
                .count()
        );
    }
}

#[test]
fn children_add_up_to_their_parent_cent_for_cent() {
    // CLAUDE.md §6.1: Σ BU = entity, Σ entities = account, Σ accounts = family.
    let data = Prepared::new(dataset());
    let s = pnl_statement(&data, &request(ConsolidationMode::Consolidated), &Scope::all()).unwrap();
    let mut sums: BTreeMap<&str, (i64, i64, i64)> = BTreeMap::new();
    for r in &s.rows {
        if let Some(p) = &r.parent_id {
            let e = sums.entry(p.as_str()).or_default();
            e.0 += r.figures.reference;
            e.1 += r.figures.compare;
            e.2 += r.figures.prior.unwrap_or(0);
        }
    }
    assert!(!sums.is_empty());
    for (parent, (reference, compare, prior)) in sums {
        let f = row(&s, parent).figures;
        assert_eq!(
            (f.reference, f.compare, f.prior.unwrap_or(0)),
            (reference, compare, prior),
            "{parent}"
        );
    }
    // The reciprocity gap is on its own line, never absorbed.
    assert_eq!(row(&s, "SYS:IC_DIFF").figures.compare, 300_000 - 240_000);
}

#[test]
fn balances_follow_the_french_presentation() {
    let data = Prepared::new(dataset());
    let s = pnl_statement(&data, &request(ConsolidationMode::Aggregated), &Scope::all()).unwrap();
    let order: Vec<&str> = s
        .rows
        .iter()
        .filter(|r| r.parent_id.is_none())
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(
        order,
        [
            "F:REVENUE",
            "F:EXTERNAL",
            "S:VALUE_ADDED",
            "F:PERSONNEL",
            "S:EBITDA",
            "S:OPERATING_RESULT",
            "S:CURRENT_RESULT",
            "F:INCOME_TAX",
            "S:NET_RESULT",
        ]
    );
    let f = |id: &str| row(&s, id).figures;
    // Revenue: actual 3 × 1 600 000 + fees 300 000; budget 3 × 1 500 000.
    assert_eq!(
        (f("F:REVENUE").reference, f("F:REVENUE").compare),
        (4_500_000, 5_100_000)
    );
    assert_eq!(f("F:REVENUE").variance_bps, Some(1_333));
    assert!(f("F:REVENUE").favorable);
    assert_eq!(f("S:EBITDA").compare, 5_100_000 - 540_000 - 1_350_000);
    assert!(!f("F:PERSONNEL").favorable);
    // N-1: the same months of the previous year.
    assert_eq!(f("F:REVENUE").prior, Some(2_400_000));
    assert_eq!(s.prior_from.as_deref(), Some("2025-09"));
    assert_eq!(f("F:PERSONNEL").prior, Some(-1_140_000));
    // Landing: actual to date + the 9 remaining budget months.
    assert!(s.has_landing);
    assert_eq!(row(&s, "A:7111").figures.landing, Some(4_800_000 + 9 * 1_500_000));
    assert_eq!(row(&s, "A:7111:E:UA").figures.landing, None);
    assert!(f("S:NET_RESULT").landing.is_some());
    assert_eq!(s.headline.key, "dashboard.pnl.headline.aboveDriver");
}

#[test]
fn no_landing_or_prior_when_they_do_not_apply() {
    let data = Prepared::new(dataset());
    let req = DashboardRequest {
        reference: "R".into(),
        compare: "B".into(),
        prior: Some("UNKNOWN".into()),
        ..request(ConsolidationMode::Aggregated)
    };
    let s = pnl_statement(&data, &req, &Scope::all()).unwrap();
    assert!(!s.has_landing);
    assert_eq!(s.prior, None);
    assert!(s
        .rows
        .iter()
        .all(|r| r.figures.landing.is_none() && r.figures.prior.is_none()));
    let same = DashboardRequest {
        compare: "R".into(),
        ..req
    };
    assert_eq!(
        pnl_statement(&data, &same, &Scope::all())
            .unwrap_err()
            .message_key,
        "consolidation.errors.versions"
    );
}

#[test]
fn sources_name_the_batches_and_lines_read() {
    let data = Prepared::new(dataset());
    let s = pnl_statement(&data, &request(ConsolidationMode::Aggregated), &Scope::all()).unwrap();
    assert_eq!(s.sources.versions, ["B", "R"]);
    // 3 months × (5 budget lines + 7 actual lines).
    assert_eq!(s.sources.lines, 36);
    assert_eq!((s.sources.first_batch, s.sources.last_batch), (Some(1), Some(1)));
}

#[test]
fn summary_cards_read_charges_as_magnitudes() {
    let data = Prepared::new(dataset());
    let r = summary_report(&data, &request(ConsolidationMode::Aggregated), &Scope::all()).unwrap();
    let card = |code: &str| r.kpis.iter().find(|k| k.code == code).unwrap();
    assert_eq!(r.kpis.len(), 6);
    assert_eq!(
        (card("REVENUE").reference, card("REVENUE").compare),
        (Some(4_500_000), Some(5_100_000))
    );
    let personnel = card("PERSONNEL");
    assert_eq!(
        (personnel.reference, personnel.compare),
        (Some(1_200_000), Some(1_350_000))
    );
    assert_eq!(personnel.variance, Some(150_000));
    assert!(!personnel.favorable);
    assert_eq!(personnel.line, "F:PERSONNEL");
    // EBITDA margin in basis points, variance in points.
    let margin = card("EBITDA_MARGIN");
    assert_eq!(margin.compare, Some(6_294)); // 3 210 000 / 5 100 000
    assert_eq!(margin.variance_bps, None);
    // Tuition per student: 4 800 000 / 16 students.
    let unit = card("PER_UNIT");
    assert_eq!(unit.unit, IndicatorUnit::MoneyPerUnit);
    assert_eq!((unit.reference, unit.compare), (Some(300_000), Some(300_000)));
    assert_eq!(unit.driver.as_deref(), Some("STU"));
    // Sparklines over the fiscal year; actuals stop at the last month.
    assert_eq!(r.spark_periods.len(), 12);
    let revenue = card("REVENUE");
    assert_eq!(revenue.spark_compare[0], Some(1_700_000));
    assert_eq!(revenue.spark_compare[3], None);
    assert_eq!(revenue.spark_reference[11], Some(1_500_000));
}

#[test]
fn summary_waterfalls_and_top_variances_add_up() {
    let data = Prepared::new(dataset());
    let r = summary_report(&data, &request(ConsolidationMode::Consolidated), &Scope::all()).unwrap();
    for steps in [&r.waterfall_by_line, &r.waterfall_by_entity] {
        let start = steps.first().unwrap();
        let end = steps.last().unwrap();
        assert_eq!(
            (start.kind, end.kind),
            (BridgeStepKind::Start, BridgeStepKind::End)
        );
        let deltas: i64 = steps
            .iter()
            .filter(|s| s.kind == BridgeStepKind::Delta)
            .map(|s| s.amount)
            .sum();
        assert_eq!(start.amount + deltas, end.amount);
        assert!(steps.len() <= 2 + summary::WATERFALL_STEPS + 1);
    }
    assert!(r.top_unfavorable.len() <= 5 && r.top_favorable.len() <= 5);
    assert!(r.top_unfavorable.iter().all(|t| !t.favorable && t.variance < 0));
    assert!(r
        .top_favorable
        .windows(2)
        .all(|w| w[0].variance.unsigned_abs() >= w[1].variance.unsigned_abs()));
    assert_eq!(r.top_favorable[0].account, "7111");
    assert!(r.headline.key.starts_with("dashboard.summary.headline.above"));
}

#[test]
fn the_user_scope_restricts_the_dashboards() {
    let data = Prepared::new(dataset());
    let scope = Scope {
        all: false,
        entities: vec!["UA".into()],
        bus: Vec::new(),
    };
    let s = pnl_statement(&data, &request(ConsolidationMode::Aggregated), &scope).unwrap();
    assert!(s
        .rows
        .iter()
        .all(|r| r.entity.as_deref().is_none_or(|e| e == "UA")));
    let r = summary_report(&data, &request(ConsolidationMode::Aggregated), &scope).unwrap();
    assert!(r
        .top_favorable
        .iter()
        .chain(&r.top_unfavorable)
        .all(|t| t.entity == "UA"));
}

#[test]
fn a_version_of_another_fiscal_year_is_compared_on_its_own_months_by_default() {
    let data = Prepared::new(dataset());
    let mut req = request(ConsolidationMode::Aggregated);
    // The actual of 2026 (September–November 2025) as the reference.
    req.reference = "P".into();
    req.prior = None;
    let revenue = |r: &SummaryReport| {
        let c = r.kpis.iter().find(|k| k.code == "REVENUE").unwrap();
        (c.reference, c.compare)
    };
    let aligned = summary_report(&data, &req, &Scope::all()).unwrap();
    assert_eq!(revenue(&aligned), (Some(2_400_000), Some(5_100_000)));
    assert!(aligned.sources.lines > 0);
    // Same calendar months: nothing in 2026-09..11 for the 2026 actual.
    req.alignment = Alignment::Calendar;
    let calendar = summary_report(&data, &req, &Scope::all()).unwrap();
    assert_eq!(revenue(&calendar).0.unwrap_or(0), 0);
}
