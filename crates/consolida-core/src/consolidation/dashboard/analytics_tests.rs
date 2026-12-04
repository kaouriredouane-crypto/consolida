//! Dashboards of v0.5.1 (EX-D03 to EX-D06, EX-D09) on the small group of
//! `tests.rs`: every figure must add up to the engine, cent for cent.

use std::collections::BTreeMap;

use super::super::*;
use super::tests::{dataset, request};
use super::*;
use crate::project::settings::{Axis, AxisValue, Threshold};
use crate::security::permissions::Scope;

fn data() -> Prepared {
    Prepared::new(dataset())
}

fn deltas(steps: &[BridgeStep]) -> i64 {
    steps
        .iter()
        .filter(|s| s.kind == BridgeStepKind::Delta)
        .map(|s| s.amount)
        .sum()
}

fn engine_totals(data: &Prepared, req: &DashboardRequest) -> (i64, i64) {
    let cube = consolidate(
        data,
        &req.query(vec![req.reference.clone(), req.compare.clone()], vec![]),
        &Scope::all(),
    )
    .unwrap();
    (cube.totals[0], cube.totals[1])
}

#[test]
fn the_cascade_goes_from_the_reference_to_the_compared_result() {
    let data = data();
    for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
        let req = request(mode);
        let r = bridge_report(
            &data,
            &BridgeRequest {
                filters: req.clone(),
                target: BridgeTarget::Compare,
            },
            &Scope::all(),
        )
        .unwrap();
        assert_eq!((r.start, r.end), engine_totals(&data, &req), "{mode:?}");
        for steps in [&r.by_line, &r.by_entity, &r.by_effect] {
            assert_eq!(steps.first().map(|s| s.amount), Some(r.start));
            assert_eq!(steps.last().map(|s| s.amount), Some(r.end));
            assert_eq!(r.start + deltas(steps), r.end);
        }
        // Tuition is linked to the headcount: its three effects add up.
        let v = r.vpm.iter().find(|v| v.account == "7111").unwrap();
        assert_eq!(v.volume + v.mix + v.price, v.compare - v.reference);
        assert_eq!((v.reference, v.compare), (4_500_000, 4_800_000));
        assert_eq!(
            (r.compare_from.as_str(), r.compare_to.as_str()),
            ("2026-09", "2026-11")
        );
    }
}

#[test]
fn the_landing_cascade_matches_the_landing_column_of_the_statement() {
    let data = data();
    let req = request(ConsolidationMode::Aggregated);
    let r = bridge_report(
        &data,
        &BridgeRequest {
            filters: req.clone(),
            target: BridgeTarget::Landing,
        },
        &Scope::all(),
    )
    .unwrap();
    let s = pnl_statement(&data, &req, &Scope::all()).unwrap();
    let net = s.rows.iter().find(|r| r.id == "S:NET_RESULT").unwrap().figures;
    assert_eq!(Some(r.end), net.landing);
    assert_eq!(r.last_actual.as_deref(), Some("2026-11"));
    assert_eq!(r.reference_to, "2027-08");
    assert_eq!(r.compare_to, "2026-11");
    // Full-year budget: 12 × (1 500 000 − 400 000 − 100 000 − 50 000).
    assert_eq!(r.start, 12 * 950_000);
    assert_eq!(r.start + deltas(&r.by_line), r.end);
    assert_eq!(r.start + deltas(&r.by_entity), r.end);
    assert!(r.by_effect.is_empty());
    assert!(r.headline.key.starts_with("dashboard.bridge.headline.landing"));
}

fn heatmap(data: &Prepared, rows: HeatmapRows, mode: ConsolidationMode) -> HeatmapReport {
    heatmap_report(
        data,
        &HeatmapRequest {
            filters: request(mode),
            rows,
        },
        &Scope::all(),
    )
    .unwrap()
}

#[test]
fn heat_map_rows_and_columns_add_up_to_the_engine_total() {
    let data = data();
    for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
        let (reference, compare) = engine_totals(&data, &request(mode));
        for by in [HeatmapRows::Entity, HeatmapRows::Bu] {
            let h = heatmap(&data, by, mode);
            assert_eq!(
                (h.total.reference, h.total.compare),
                (reference, compare),
                "{mode:?} {by:?}"
            );
            let rows: i64 = h.rows.iter().map(|r| r.total.compare).sum();
            let columns: i64 = h.totals.iter().map(|c| c.compare).sum();
            assert_eq!((rows, columns), (compare, compare));
            for r in &h.rows {
                assert_eq!(r.cells.len(), h.columns.len());
                assert_eq!(r.cells.iter().map(|c| c.compare).sum::<i64>(), r.total.compare);
            }
        }
        // CLAUDE.md §6.1: the BUs of an entity add up to the entity.
        let entities = heatmap(&data, HeatmapRows::Entity, mode);
        let bus = heatmap(&data, HeatmapRows::Bu, mode);
        for e in &entities.rows {
            for (i, c) in e.cells.iter().enumerate() {
                let sum: i64 = bus
                    .rows
                    .iter()
                    .filter(|b| b.entity == e.code)
                    .map(|b| b.cells[i].compare)
                    .sum();
                assert_eq!(sum, c.compare, "{} {}", e.code, entities.columns[i]);
            }
        }
    }
}

#[test]
fn heat_map_cells_are_read_against_the_thresholds() {
    let data = data();
    let h = heatmap(&data, HeatmapRows::Entity, ConsolidationMode::Aggregated);
    // No threshold in the settings: nothing is flagged.
    assert_eq!(h.alerts, 0);
    assert_eq!(h.headline.key, "dashboard.heatmap.headline.none");

    let mut d = dataset();
    d.settings.thresholds.push(Threshold {
        scope: "DEFAULT".into(),
        target: String::new(),
        pct_bps: 500,
        abs_cents: 10_000,
        logic: "AND".into(),
    });
    let h = heatmap(
        &Prepared::new(d),
        HeatmapRows::Entity,
        ConsolidationMode::Aggregated,
    );
    let col = h.columns.iter().position(|c| c == "PERSONNEL").unwrap();
    let ua = h.rows.iter().find(|r| r.code == "UA").unwrap();
    // Payroll: budget 1 200 000, actual 1 350 000 (−12,5 %, beyond 2 × 5 %).
    let c = &ua.cells[col];
    assert_eq!((c.reference, c.compare), (-1_200_000, -1_350_000));
    assert_eq!((c.status, c.severity), (HeatStatus::Unfavorable, 2));
    assert!(h.alerts >= 2);
    assert_eq!(h.headline.key, "dashboard.heatmap.headline.worstEntity");
}

fn trends(data: &Prepared, months: u8) -> TrendReport {
    trend_report(
        data,
        &TrendRequest {
            filters: request(ConsolidationMode::Aggregated),
            months,
        },
        &Scope::all(),
    )
    .unwrap()
}

#[test]
fn trends_project_the_landing_of_the_statement() {
    let data = data();
    let t = trends(&data, 12);
    assert_eq!(t.periods.first().map(String::as_str), Some("2026-09"));
    assert_eq!(t.periods.len(), 12);
    assert_eq!(t.last_actual.as_deref(), Some("2026-11"));
    let s = pnl_statement(&data, &request(ConsolidationMode::Aggregated), &Scope::all()).unwrap();
    let landing = |id: &str| s.rows.iter().find(|r| r.id == id).unwrap().figures.landing;
    let by_code: BTreeMap<&str, &TrendSeries> = t.series.iter().map(|s| (s.code.as_str(), s)).collect();
    assert_eq!(
        Some(by_code["NET_RESULT"].landing.central),
        landing("S:NET_RESULT")
    );
    assert_eq!(Some(by_code["REVENUE"].landing.central), landing("F:REVENUE"));
    // A charge reads as a magnitude.
    assert_eq!(
        Some(-by_code["PERSONNEL"].landing.central),
        landing("F:PERSONNEL")
    );

    let revenue = by_code["REVENUE"];
    // Actual months: tuition 1 600 000 + fees 100 000.
    assert_eq!(revenue.points[0].compare, Some(1_700_000));
    assert_eq!(revenue.points[3].compare, None);
    assert_eq!(revenue.points[3].projection, Some(1_500_000));
    // Band: budget 1 500 000, trend 1 700 000 (N-1 has no December).
    assert_eq!(
        (revenue.points[3].low, revenue.points[3].high),
        (Some(1_500_000), Some(1_700_000))
    );
    assert_eq!(revenue.landing.prior_method, None);
    assert_eq!(revenue.landing.high, 3 * 1_700_000 + 9 * 1_700_000);
    assert_eq!(revenue.landing.low, revenue.landing.central);
    // The previous year shows on the same months.
    assert_eq!(revenue.points[0].prior, Some(800_000));
    for s in &t.series {
        assert!(s.landing.low <= s.landing.central && s.landing.central <= s.landing.high);
        for p in &s.points {
            if let (Some(l), Some(c), Some(h)) = (p.low, p.projection, p.high) {
                assert!(l <= c && c <= h, "{} {}", s.code, p.period);
            }
        }
    }
    assert!(t.headline.key.starts_with("dashboard.trends.headline."));
}

#[test]
fn trends_cover_24_months_and_refuse_other_lengths() {
    let data = data();
    let t = trends(&data, 24);
    assert_eq!(t.periods.len(), 24);
    assert_eq!(t.periods.first().map(String::as_str), Some("2025-09"));
    let err = trend_report(
        &data,
        &TrendRequest {
            filters: request(ConsolidationMode::Aggregated),
            months: 6,
        },
        &Scope::all(),
    );
    assert!(err.is_err());
}

#[test]
fn axis_values_add_up_and_margins_keep_to_complete_bus() {
    let data = data();
    let none = axis_report(
        &data,
        &AxisRequest {
            filters: request(ConsolidationMode::Aggregated),
            axis: None,
        },
        &Scope::all(),
    )
    .unwrap();
    assert_eq!(none.axis, None);
    assert_eq!(none.headline.key, "dashboard.axes.headline.noAxis");

    let mut d = dataset();
    d.settings.axes.push(Axis {
        code: "PROG".into(),
        name: "Programmes".into(),
        values: vec![
            AxisValue {
                code: "SANTE".into(),
                label: "Santé".into(),
            },
            AxisValue {
                code: "PHARMA".into(),
                label: "Pharmacie".into(),
            },
        ],
        assignments: [("MED", "SANTE"), ("PHA", "PHARMA")]
            .into_iter()
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
            .collect(),
    });
    let data = Prepared::new(d);
    let req = request(ConsolidationMode::Aggregated);
    let a = axis_report(
        &data,
        &AxisRequest {
            filters: req.clone(),
            axis: None,
        },
        &Scope::all(),
    )
    .unwrap();
    assert_eq!(a.axis.as_deref(), Some("PROG"));
    let (reference, compare) = engine_totals(&data, &req);
    // CLAUDE.md §6.2: the values (and the BUs without one) add up.
    assert_eq!(a.rows.iter().map(|r| r.compare.result).sum::<i64>(), compare);
    assert_eq!(a.rows.iter().map(|r| r.reference.result).sum::<i64>(), reference);
    let row = |v: &str| a.rows.iter().find(|r| r.value == v).unwrap();
    // Santé: tuition 2 700 000 − payroll 1 350 000 − tax 150 000.
    let sante = row("SANTE");
    assert_eq!(sante.compare.revenue, 2_700_000);
    assert_eq!(sante.compare.margin, Some(1_200_000));
    assert_eq!(sante.compare.margin_bps, Some(4_444));
    // Pharmacie in the budget has income only: no margin, partial coverage.
    let pharma = row("PHARMA");
    assert_eq!(pharma.reference.margin, None);
    assert_eq!(pharma.compare.margin, Some(2_100_000 - 240_000));
    // Per student: 2 700 000 / 900 students (hundredths of a unit).
    assert_eq!(sante.compare.per_unit, Some(300_000));
    assert_eq!(a.rows[0].value, "SANTE");
    assert_eq!(a.headline.key, "dashboard.axes.headline.spread");
    assert!(row("").bus.contains(&"SIE".to_owned()));
}

#[test]
fn data_controls_report_the_reciprocity_gap() {
    let data = data();
    let c = data_controls(&data, &request(ConsolidationMode::Aggregated), &Scope::all()).unwrap();
    let gap = c
        .reciprocity
        .iter()
        .find(|r| r.seller == "HO" && r.buyer == "UA")
        .unwrap();
    assert_eq!(gap.gap, 300_000 - 240_000);
    assert_eq!(c.reciprocity_status, ControlStatus::Alert);
    assert_eq!(c.to_classify.lines, 0);
    assert_eq!(c.to_classify_status, ControlStatus::Ok);
    assert!(c.coverage.is_some());
}
