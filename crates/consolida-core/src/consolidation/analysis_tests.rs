//! Worked examples of the variance analysis and the landing, on a
//! university UA with two programmes (MED, PHA) whose tuition fees follow
//! their headcount (driver STU, last value of the period).

use super::tests::{bu, chart, entity, fact, version};
use super::*;
use crate::project::data::Fact;
use crate::project::settings::{DriverUnit, ProjectSettings, Threshold};

const MONTHS: [&str; 4] = ["2026-09", "2026-10", "2026-11", "2026-12"];

fn dataset() -> Dataset {
    let mut accounts = chart();
    for a in &mut accounts {
        if a.code == "7111" {
            a.driver = Some("STU".into());
        }
    }
    let mut amounts: Vec<Fact> = Vec::new();
    let mut drivers: Vec<Fact> = Vec::new();
    let mut id = 0;
    let mut push = |list: &mut Vec<Fact>, v: &str, b: &str, a: &str, p: &str, cents: i64| {
        id += 1;
        list.push(fact(id, v, "UA", b, Some(a), p, cents, None));
    };
    for (m, p) in MONTHS.iter().enumerate() {
        // Budget: MED 1 000 000 and PHA 500 000 per month, 10 students each.
        push(&mut amounts, "B", "MED", "7111", p, 1_000_000);
        push(&mut amounts, "B", "PHA", "7111", p, 500_000);
        push(&mut amounts, "B", "MED", "6131", p, 200_000);
        push(&mut drivers, "B", "MED", "STU", p, 1_000);
        push(&mut drivers, "B", "PHA", "STU", p, 1_000);
        // Actual (Sept. to Nov.): students moved from MED to PHA.
        if m < 3 {
            push(&mut amounts, "R", "MED", "7111", p, 600_000);
            push(&mut amounts, "R", "PHA", "7111", p, 750_000);
            push(&mut amounts, "R", "MED", "6131", p, 260_000);
            push(&mut drivers, "R", "MED", "STU", p, 500);
            push(&mut drivers, "R", "PHA", "STU", p, 1_500);
        }
    }
    // Manual landing: tuition of December re-estimated.
    push(&mut amounts, "L", "MED", "7111", "2026-12", 1_750_000);
    Dataset {
        currency: "MAD".into(),
        entities: vec![entity("UA", "MAD")],
        bus: vec![bu("MED", "UA", "PRODUCTIVE"), bu("PHA", "UA", "PRODUCTIVE")],
        settings: ProjectSettings {
            accounts,
            drivers: vec![DriverUnit {
                code: "STU".into(),
                label_fr: "Étudiants".into(),
                label_en: "Students".into(),
                unit: "ETUDIANT".into(),
                agg_mode: "LAST".into(),
                sector: None,
            }],
            thresholds: vec![Threshold {
                scope: "DEFAULT".into(),
                target: String::new(),
                pct_bps: 500,
                abs_cents: 100_000,
                logic: "AND".into(),
            }],
            versions: vec![
                version("B", "BUDGET_INITIAL"),
                version("R", "REALISE"),
                version("L", "ATTERRISSAGE"),
            ],
            ..ProjectSettings::default()
        },
        amounts,
        drivers,
    }
}

fn variance(data: &Prepared) -> VarianceReport {
    variance_report(
        data,
        &VarianceRequest {
            perimeter: Perimeter::Holding,
            from: "2026-09".into(),
            to: "2026-11".into(),
            reference: "B".into(),
            compare: "R".into(),
            mode: ConsolidationMode::Consolidated,
            allocation: false,
            alignment: Default::default(),
        },
        &Scope::all(),
    )
    .unwrap()
}

fn line<'a>(r: &'a VarianceReport, account: &str) -> &'a VarianceRow {
    r.rows
        .iter()
        .find(|x| x.account.as_deref() == Some(account))
        .unwrap()
}

#[test]
fn a_cost_overrun_is_unfavourable_and_over_the_threshold() {
    let data = Prepared::new(dataset());
    let r = variance(&data);
    let rent = line(&r, "6131");
    assert_eq!((rent.reference, rent.compare), (-600_000, -780_000));
    assert_eq!(rent.variance, -180_000);
    assert_eq!(rent.variance_bps, Some(-3_000));
    assert!(!rent.favorable);
    assert!(rent.over_threshold);
    assert_eq!(rent.vpm, None);
    // Subtotal and result.
    let external = r
        .rows
        .iter()
        .find(|x| x.account.is_none() && x.family == "EXTERNAL")
        .unwrap();
    assert_eq!(external.variance, -180_000);
    assert_eq!(r.total.variance, -450_000 - 180_000);
}

#[test]
fn tuition_variance_splits_into_volume_mix_and_price() {
    let data = Prepared::new(dataset());
    let r = variance(&data);
    let fees = line(&r, "7111");
    assert_eq!((fees.reference, fees.compare), (4_500_000, 4_050_000));
    let vpm = fees.vpm.clone().unwrap();
    assert_eq!((vpm.qty_reference, vpm.qty_compare), (2_000, 2_000));
    assert_eq!(vpm.volume, 0);
    assert_eq!(vpm.mix, -750_000);
    assert_eq!(vpm.price, 300_000);
    assert_eq!(vpm.volume + vpm.mix + vpm.price, fees.variance);
}

#[test]
fn the_same_version_cannot_be_compared_with_itself() {
    let data = Prepared::new(dataset());
    let err = variance_report(
        &data,
        &VarianceRequest {
            perimeter: Perimeter::Holding,
            from: "2026-09".into(),
            to: "2026-11".into(),
            reference: "R".into(),
            compare: "R".into(),
            mode: ConsolidationMode::Consolidated,
            allocation: false,
            alignment: Default::default(),
        },
        &Scope::all(),
    );
    assert!(err.is_err());
}

fn landing(data: &Prepared, method: LandingMethod, trend_months: u8) -> LandingReport {
    landing_report(
        data,
        &LandingRequest {
            perimeter: Perimeter::Holding,
            from: MONTHS[0].into(),
            to: MONTHS[3].into(),
            actual: "R".into(),
            budget: "B".into(),
            manual: Some("L".into()),
            last_actual: None,
            trend_months,
            method,
            overrides: [("6131".to_owned(), LandingMethod::BudgetRemaining)].into(),
            mode: ConsolidationMode::Consolidated,
            allocation: false,
        },
        &Scope::all(),
    )
    .unwrap()
}

#[test]
fn landing_by_the_three_methods() {
    let data = Prepared::new(dataset());
    let r = landing(&data, LandingMethod::Trend, 3);
    assert_eq!(r.last_actual.as_deref(), Some("2026-11"));
    assert_eq!(r.remaining_months, 1);
    let fees = r
        .rows
        .iter()
        .find(|x| x.account.as_deref() == Some("7111"))
        .unwrap();
    assert_eq!(fees.actual_to_date, 4_050_000);
    assert_eq!(fees.budget, 6_000_000);
    // (a) actual + remaining budget; (b) actual + average of 3 months.
    assert_eq!(fees.budget_remaining, 5_550_000);
    assert_eq!(fees.trend, 5_400_000);
    assert_eq!(fees.manual, Some(1_750_000));
    assert_eq!((fees.method, fees.landing), (LandingMethod::Trend, 5_400_000));
    assert_eq!(fees.variance, -600_000);
    assert!(!fees.favorable);
    // The override keeps the remaining budget for rent.
    let rent = r
        .rows
        .iter()
        .find(|x| x.account.as_deref() == Some("6131"))
        .unwrap();
    assert_eq!(
        (rent.method, rent.landing),
        (LandingMethod::BudgetRemaining, -980_000)
    );
    // The result is the sum of the chosen landings.
    assert_eq!(r.total.landing, 5_400_000 - 980_000);
}

#[test]
fn the_trend_averages_the_last_months_only() {
    let data = Prepared::new(dataset());
    let r = landing(&data, LandingMethod::Trend, 1);
    let rent = r
        .rows
        .iter()
        .find(|x| x.account.as_deref() == Some("6131"))
        .unwrap();
    assert_eq!(rent.trend, -780_000 - 260_000);
    assert!(landing_report(
        &data,
        &LandingRequest {
            trend_months: 0,
            ..LandingRequest {
                perimeter: Perimeter::Holding,
                from: MONTHS[0].into(),
                to: MONTHS[3].into(),
                actual: "R".into(),
                budget: "B".into(),
                manual: None,
                last_actual: None,
                trend_months: 3,
                method: LandingMethod::Trend,
                overrides: Default::default(),
                mode: ConsolidationMode::Aggregated,
                allocation: false,
            }
        },
        &Scope::all()
    )
    .is_err());
}
