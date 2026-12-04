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
