//! Phase 4 dashboards on the demo project: the summary and the income
//! statement agree with the engine, and only the group roles edit the
//! message titles.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::ProjectService;
use crate::consolidation::dashboard::{DashboardRequest, IndicatorUnit};
use crate::consolidation::{ConsolidationMode, ConsolidationRequest, Perimeter};

const T: i64 = 1_798_761_600_000;

fn request(mode: ConsolidationMode) -> DashboardRequest {
    DashboardRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2027-03".into(),
        reference: "B2027".into(),
        compare: "R2027".into(),
        prior: Some("R2026".into()),
        fiscal_from: "2026-09".into(),
        fiscal_to: "2027-08".into(),
        mode,
        allocation: false,
        alignment: Default::default(),
    }
}

fn engine_total(s: &mut ProjectService, req: &DashboardRequest) -> Vec<i64> {
    s.consolidate(
        ConsolidationRequest {
            perimeter: req.perimeter.clone(),
            from: req.from.clone(),
            to: req.to.clone(),
            versions: vec![req.reference.clone(), req.compare.clone()],
            mode: req.mode,
            allocation: req.allocation,
            dims: Vec::new(),
            align_to: None,
        },
        T,
    )
    .unwrap()
    .totals
}

#[test]
fn the_dashboards_agree_with_the_engine_on_the_demo() {
    let mut s = open_demo(T).unwrap();
    for mode in [ConsolidationMode::Aggregated, ConsolidationMode::Consolidated] {
        let req = request(mode);
        let totals = engine_total(&mut s, &req);
        let pnl = s.pnl_statement(req.clone(), T).unwrap();
        let net = pnl.rows.iter().find(|r| r.id == "S:NET_RESULT").unwrap().figures;
        assert_eq!(vec![net.reference, net.compare], totals, "{mode:?}");
        assert_eq!(pnl.prior.as_deref(), Some("R2026"));
        assert!(pnl.has_landing);
        assert!(net.prior.is_some_and(|p| p != 0));
        assert!(pnl.sources.lines > 0 && pnl.sources.first_batch.is_some());

        let summary = s.summary_report(req, T).unwrap();
        let card = |code: &str| summary.kpis.iter().find(|k| k.code == code).unwrap().clone();
        assert_eq!(card("NET_RESULT").compare, Some(net.compare));
        assert_eq!(card("NET_RESULT").reference, Some(net.reference));
        // Tuition per student: 7111 is linked to the headcount.
        let unit = card("PER_UNIT");
        assert_eq!(unit.unit, IndicatorUnit::MoneyPerUnit);
        assert_eq!(unit.driver.as_deref(), Some("STUDENTS"));
        assert!(unit.compare.is_some_and(|v| v > 0));
        assert_eq!(summary.spark_periods.len(), 12);
        assert!(!summary.top_unfavorable.is_empty() && !summary.top_favorable.is_empty());
    }
}

#[test]
fn only_the_group_roles_edit_the_message_titles() {
    let mut s = open_demo(T).unwrap();
    let key = "D01|HOLDING|2026-09|2027-03|B2027|R2027".to_owned();
    let title = s
        .set_title(key.clone(), Some("  Le résultat  dépasse le budget ".into()), T)
        .unwrap()
        .unwrap();
    assert_eq!(title.text, "Le résultat dépasse le budget");
    assert_eq!(
        s.set_title(key.clone(), Some("x".repeat(91)), T)
            .unwrap_err()
            .message_key,
        "dashboard.errors.titleLength"
    );
    for login in ["direction", "auditeur", "ctrl.ua"] {
        s.lock(T);
        s.login(login, DEMO_PASSWORD, T).unwrap();
        // Everyone reads the edited title…
        assert_eq!(s.list_titles(T).unwrap().len(), 1, "{login}");
        // …but cannot change it.
        assert_eq!(
            s.set_title(key.clone(), None, T).unwrap_err().message_key,
            "errors.forbidden",
            "{login}"
        );
    }
    s.lock(T);
    s.login("cg.groupe", DEMO_PASSWORD, T).unwrap();
    assert_eq!(s.set_title(key, None, T).unwrap(), None);
    assert!(s.list_titles(T).unwrap().is_empty());
}

#[test]
fn the_analysis_pages_agree_with_the_engine_on_the_demo() {
    use crate::consolidation::dashboard::{
        AxisRequest, BridgeRequest, BridgeTarget, HeatmapRequest, HeatmapRows, TrendRequest,
    };
    let mut s = open_demo(T).unwrap();
    let req = request(ConsolidationMode::Consolidated);
    let totals = engine_total(&mut s, &req);
    let bridge = s
        .bridge_report(
            BridgeRequest {
                filters: req.clone(),
                target: BridgeTarget::Compare,
            },
            T,
        )
        .unwrap();
    assert_eq!(vec![bridge.start, bridge.end], totals);
    assert!(!bridge.vpm.is_empty(), "tuition is linked to the headcount");
    let heat = s
        .heatmap_report(
            HeatmapRequest {
                filters: req.clone(),
                rows: HeatmapRows::Entity,
            },
            T,
        )
        .unwrap();
    assert_eq!(vec![heat.total.reference, heat.total.compare], totals);
    let trends = s
        .trend_report(
            TrendRequest {
                filters: req.clone(),
                months: 24,
            },
            T,
        )
        .unwrap();
    assert_eq!(trends.periods.len(), 24);
    assert!(trends.last_actual.is_some());
    let axes = s
        .axis_report(
            AxisRequest {
                filters: req.clone(),
                axis: None,
            },
            T,
        )
        .unwrap();
    assert!(axes.axis.is_some() && !axes.rows.is_empty());
    assert_eq!(axes.rows.iter().map(|r| r.compare.result).sum::<i64>(), totals[1]);

    let controls = s.controls_report(req.clone(), T).unwrap();
    assert_eq!(controls.checks.len(), 7);
    assert!(controls.audit.as_ref().is_some_and(|a| a.intact));

    // An entity controller sees the controls of their scope, not the log.
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let mine = s.controls_report(req, T).unwrap();
    assert!(mine.audit.is_none());
    let audit = mine.checks.iter().find(|c| c.code == "AUDIT").unwrap();
    assert_eq!(
        audit.status,
        crate::consolidation::dashboard::ControlStatus::Unavailable
    );
}

#[test]
fn the_sector_indicators_are_computed_on_their_sector() {
    use crate::consolidation::dashboard::{KpiDirection, SectorKpiUnit, ALL_SECTORS};
    let mut s = open_demo(T).unwrap();
    let req = request(ConsolidationMode::Consolidated);
    let report = s.kpi_report(req.clone(), T).unwrap();
    let sectors: Vec<&str> = report.sections.iter().map(|x| x.sector.as_str()).collect();
    assert_eq!(sectors, [ALL_SECTORS, "HIGHER_EDUCATION", "HEALTH"]);
    let kpi = |sector: &str, code: &str| {
        report
            .sections
            .iter()
            .find(|x| x.sector == sector)
            .and_then(|x| x.kpis.iter().find(|k| k.code == code))
            .cloned()
            .unwrap_or_else(|| panic!("{sector} {code}"))
    };
    // EBITDA margin of the whole perimeter = EBITDA ÷ revenue of the statement.
    let pnl = s.pnl_statement(req.clone(), T).unwrap();
    let row = |id: &str| pnl.rows.iter().find(|r| r.id == id).unwrap().figures;
    let margin = kpi(ALL_SECTORS, "EBITDA_MARGIN");
    assert_eq!(margin.unit, SectorKpiUnit::Percent);
    let expected = (rust_decimal::Decimal::from(row("S:EBITDA").compare)
        * rust_decimal::Decimal::from(10_000)
        / rust_decimal::Decimal::from(row("F:REVENUE").compare))
    .round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointAwayFromZero);
    assert_eq!(margin.compare, i64::try_from(expected).ok());
    // Gross margin = (revenue − purchases consumed) ÷ revenue: the other
    // operating income (grants, write-backs) is not in it, so it stays
    // below 100 %.
    let gross = kpi(ALL_SECTORS, "GROSS_MARGIN_RATE");
    let purchases = row("F:PURCHASES").compare;
    let revenue = row("F:REVENUE").compare;
    assert!(row("F:OTHER_INCOME").compare != 0);
    let expected = (rust_decimal::Decimal::from(revenue - purchases.abs())
        * rust_decimal::Decimal::from(10_000)
        / rust_decimal::Decimal::from(revenue))
    .round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointAwayFromZero);
    assert_eq!(gross.compare, i64::try_from(expected).ok());
    assert!(gross.compare.is_some_and(|v| v <= 10_000));
    // Occupancy of the clinic: 7 months × 2 958 actual patient days over
    // 120 beds × 212 calendar days (September → March).
    let occupancy = kpi("HEALTH", "BED_OCCUPANCY");
    assert_eq!(
        occupancy.compare,
        Some((7 * 2_958 * 10_000 + 120 * 212 / 2) / (120 * 212))
    );
    assert!(occupancy.favorable);
    // Average stay: 20 706 days ÷ (7 × 640) admissions = 4,62 days.
    assert_eq!(kpi("HEALTH", "AVERAGE_LENGTH_OF_STAY").compare, Some(462));
    let per_student = kpi("HIGHER_EDUCATION", "REVENUE_PER_STUDENT");
    assert_eq!(per_student.unit, SectorKpiUnit::MoneyPerUnit);
    assert_eq!(per_student.per.as_deref(), Some("STUDENT"));
    assert!(per_student.compare.is_some_and(|v| v > 0));
    assert_eq!(per_student.spark_compare.len(), 12);
    assert!(per_student.inputs.contains(&"D:STUDENTS".to_owned()));
    // Account groups of the demo chart: the teaching cost (teachers' pay and
    // visiting lecturers) per student is part of the cost per student.
    let teaching = kpi("HIGHER_EDUCATION", "PEDAGOGICAL_COST_PER_STUDENT");
    let cost = kpi("HIGHER_EDUCATION", "COST_PER_STUDENT");
    assert!(teaching.compare.is_some_and(|v| v > 0 && Some(v) < cost.compare));
    let vacations = kpi("HIGHER_EDUCATION", "VACATION_COST_SHARE");
    assert!(vacations.compare.is_some_and(|v| v > 0 && v < 10_000));
    assert_eq!(vacations.direction, KpiDirection::Target);
    assert!(vacations.favorable);
    // Money indicators and comparisons with the reference.
    let ebitda = kpi(ALL_SECTORS, "EBITDA");
    assert_eq!(ebitda.unit, SectorKpiUnit::Money);
    assert_eq!(ebitda.compare, Some(row("S:EBITDA").compare));
    // Growth against the previous year's actual (N-1 requested).
    assert!(kpi(ALL_SECTORS, "REVENUE_GROWTH").compare.is_some_and(|v| v > 0));
    let variance = kpi(ALL_SECTORS, "BUDGET_VARIANCE");
    assert_eq!(variance.reference, Some(0));
    assert_eq!(
        variance.compare,
        Some(row("S:NET_RESULT").compare - row("S:NET_RESULT").reference)
    );
    // The headcount drivers of a sector that is not in the demo are missing.
    let all = report.sections.iter().find(|x| x.sector == ALL_SECTORS).unwrap();
    assert!(all
        .unavailable
        .iter()
        .any(|(code, d)| code == "DSO" && d == &["RECEIVABLES"]));
    // An entity controller sees the university sector only.
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let own = s.kpi_report(req, T).unwrap();
    let sectors: Vec<&str> = own.sections.iter().map(|x| x.sector.as_str()).collect();
    assert_eq!(sectors, [ALL_SECTORS, "HIGHER_EDUCATION"]);
}

#[test]
fn the_reporting_by_line_adds_up_to_the_statement() {
    use crate::consolidation::dashboard::LineReportRequest;
    let mut s = open_demo(T).unwrap();
    let req = request(ConsolidationMode::Consolidated);
    let pnl = s.pnl_statement(req.clone(), T).unwrap();
    let personnel = pnl.rows.iter().find(|r| r.id == "F:PERSONNEL").unwrap().figures;
    let report = s
        .line_report(
            LineReportRequest {
                filters: req.clone(),
                line: "F:PERSONNEL".into(),
            },
            T,
        )
        .unwrap();
    assert!(report.charge);
    // Charges read as magnitudes.
    assert_eq!(report.total.compare, -personnel.compare);
    assert_eq!(report.total.reference, -personnel.reference);
    for rows in [&report.by_account, &report.by_entity, &report.by_bu] {
        let sum: i64 = rows.iter().map(|r| r.figures.compare).sum();
        assert_eq!(sum, report.total.compare);
    }
    for axis in &report.by_axis {
        let sum: i64 = axis.rows.iter().map(|r| r.figures.compare).sum();
        assert_eq!(sum, report.total.compare, "{}", axis.axis);
    }
    let months: i64 = report.months.iter().filter_map(|m| m.compare).sum();
    assert_eq!(
        months, report.total.compare,
        "actual months are the analysed ones"
    );
    assert!(report.months.iter().skip(7).all(|m| m.compare.is_none()));
    // An account: no breakdown by account; an unknown line is refused.
    let account = s
        .line_report(
            LineReportRequest {
                filters: req.clone(),
                line: "A:6136".into(),
            },
            T,
        )
        .unwrap();
    assert!(account.by_account.is_empty() && account.charge);
    assert!(s
        .line_report(
            LineReportRequest {
                filters: req,
                line: "A:9999".into(),
            },
            T,
        )
        .is_err());
}

#[test]
fn views_agree_with_the_engine_and_are_saved_by_their_author() {
    use std::collections::BTreeMap;

    use crate::consolidation::dashboard::{ViewColumns, ViewMeasure, ViewRequest, ViewSpec, ViewVisual};
    use crate::consolidation::Dim;
    use crate::project::service::SaveViewRequest;
    let mut s = open_demo(T).unwrap();
    let req = request(ConsolidationMode::Consolidated);
    let totals = engine_total(&mut s, &req);
    let spec = ViewSpec {
        rows: vec![Dim::Entity, Dim::Family],
        columns: ViewColumns::Measures,
        measures: vec![
            ViewMeasure::Reference,
            ViewMeasure::Compare,
            ViewMeasure::Variance,
        ],
        families: vec![],
        visual: ViewVisual::Table,
    };
    let view = s
        .view_report(
            ViewRequest {
                filters: req.clone(),
                spec: spec.clone(),
            },
            T,
        )
        .unwrap();
    assert_eq!(
        view.total,
        vec![Some(totals[0]), Some(totals[1]), Some(totals[1] - totals[0])]
    );
    let sum: i64 = view.rows.iter().filter_map(|r| r.values[1]).sum();
    assert_eq!(sum, totals[1]);
    // By month: one column per month of the range, adding up to the total.
    let monthly = s
        .view_report(
            ViewRequest {
                filters: req,
                spec: ViewSpec {
                    rows: vec![Dim::Family],
                    columns: ViewColumns::Periods,
                    measures: vec![ViewMeasure::Compare],
                    families: vec!["PERSONNEL".into()],
                    visual: ViewVisual::Lines,
                },
            },
            T,
        )
        .unwrap();
    assert_eq!(monthly.columns.len(), 7);
    assert_eq!(monthly.rows.len(), 1);

    let filters: BTreeMap<String, String> = [("p".to_owned(), "E:UA".to_owned())].into();
    let saved = s
        .save_view(
            SaveViewRequest {
                id: None,
                name: " Charges  par entité ".into(),
                spec: spec.clone(),
                filters: filters.clone(),
            },
            T,
        )
        .unwrap();
    assert_eq!(
        (saved.id.as_str(), saved.name.as_str()),
        ("V0001", "Charges par entité")
    );
    assert_eq!(s.list_views(T).unwrap().len(), 1);
    // Another user sees it but may neither change nor remove it.
    s.lock(T);
    s.login("direction", DEMO_PASSWORD, T).unwrap();
    assert_eq!(s.list_views(T).unwrap().len(), 1);
    assert!(s.delete_view("V0001".into(), T).is_err());
    let own = s
        .save_view(
            SaveViewRequest {
                id: None,
                name: "Ma vue".into(),
                spec,
                filters,
            },
            T,
        )
        .unwrap();
    assert_eq!(own.id, "V0002");
    s.delete_view("V0002".into(), T).unwrap();
    s.lock(T);
    s.login("auditeur", DEMO_PASSWORD, T).unwrap();
    let listed = s.list_views(T).unwrap();
    assert_eq!(listed.len(), 1);
    assert!(s
        .save_view(
            SaveViewRequest {
                id: Some("V0001".into()),
                name: "x".into(),
                spec: listed[0].spec.clone(),
                filters: BTreeMap::new(),
            },
            T,
        )
        .is_err());
}
