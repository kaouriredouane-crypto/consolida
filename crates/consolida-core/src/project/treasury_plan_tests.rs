//! Cash plan through the service (v1.6.1).

use super::demo_project::open_demo;
use super::service::{
    DelayMode, DelaySetting, PlanFlow, PlanHorizon, TreasuryDelayRequest, TreasuryFlowsRequest,
    TreasuryPlanRequest, TreasuryPlanView, TreasuryRequest,
};

const T: i64 = 1_798_761_600_000;

fn req(horizon: PlanHorizon, entity: Option<&str>) -> TreasuryPlanRequest {
    TreasuryPlanRequest {
        version: "R2027".into(),
        period: None,
        source: None,
        horizon,
        entity: entity.map(Into::into),
    }
}

fn line(v: &TreasuryPlanView, key: &str) -> Vec<i64> {
    v.lines
        .iter()
        .find(|l| l.key == key)
        .map(|l| l.values.clone())
        .unwrap_or_else(|| panic!("no line {key}"))
}

#[test]
fn the_plan_starts_from_the_net_cash_and_reads_the_landing() {
    let mut s = open_demo(T).unwrap();
    let v = s.treasury_plan(req(PlanHorizon::FiscalYear, None), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    assert_eq!(
        v.months,
        vec!["2027-04", "2027-05", "2027-06", "2027-07", "2027-08"]
    );
    // The demo landing is empty: the initial budget is read.
    assert_eq!(v.sources_used, vec!["B2027"]);
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    // The opening cash is the net cash of the treasury page.
    let t = s
        .treasury(
            TreasuryRequest {
                version: "R2027".into(),
                period: None,
            },
            T,
        )
        .unwrap();
    let net_cash = t.amounts.iter().find(|a| a.key == "netCash").map(|a| a.value);
    assert_eq!(Some(v.opening_cash), net_cash);
    // Receipts and payments come from the landing.
    assert!(
        line(&v, "customers").iter().all(|c| *c > 0),
        "{:?}",
        line(&v, "customers")
    );
    assert!(line(&v, "staff").iter().all(|c| *c < 0));
    // Closing cash = opening + cumulated net flows.
    let mut cash = v.opening_cash;
    for (n, c) in line(&v, "netFlow").iter().zip(line(&v, "closingCash")) {
        cash += n;
        assert_eq!(cash, c);
    }
    assert_eq!(v.entities.len(), 4);
    assert!(v.lowest_cash.is_some());
}

#[test]
fn horizons_give_twelve_months_or_thirteen_weeks() {
    let mut s = open_demo(T).unwrap();
    let m = s.treasury_plan(req(PlanHorizon::Months12, None), T).unwrap();
    assert_eq!(m.columns.len(), 12);
    // No forecast for the next fiscal year in the demo.
    assert!(m
        .warnings
        .iter()
        .any(|w| w.key == "noForecast" && w.value == "2028"));
    let w = s.treasury_plan(req(PlanHorizon::Weeks13, None), T).unwrap();
    assert_eq!(w.columns.len(), 13);
    assert_eq!(w.columns[0].start.as_deref(), Some("2027-04-01"));
    assert_eq!(w.columns[12].end.as_deref(), Some("2027-06-30"));
    // 13 weeks = April to June: the same cash at the end of June.
    let f = s.treasury_plan(req(PlanHorizon::FiscalYear, None), T).unwrap();
    assert_eq!(line(&w, "closingCash").last(), line(&f, "closingCash").get(2));
}

#[test]
fn an_entity_plan_and_its_settings() {
    let mut s = open_demo(T).unwrap();
    let before = s
        .treasury_plan(req(PlanHorizon::FiscalYear, Some("UA")), T)
        .unwrap();
    assert_eq!(before.entity.as_deref(), Some("UA"));
    s.treasury_plan_set_delays(
        TreasuryDelayRequest {
            entity: "UA".into(),
            setting: DelaySetting {
                mode: DelayMode::Manual,
                dso: 0,
                dpo: 0,
            },
        },
        T,
    )
    .unwrap();
    s.treasury_plan_save_flows(
        TreasuryFlowsRequest {
            entity: "UA".into(),
            flows: vec![PlanFlow {
                category: "investments".into(),
                period: "2027-05".into(),
                cents: 1_000_000,
            }],
        },
        T,
    )
    .unwrap();
    let after = s
        .treasury_plan(req(PlanHorizon::FiscalYear, Some("UA")), T)
        .unwrap();
    let ua = after.entities.iter().find(|e| e.entity == "UA").unwrap();
    assert_eq!((ua.dso, ua.dpo), (0, 0));
    assert_ne!(line(&after, "customers"), line(&before, "customers"));
    assert_eq!(line(&after, "investments"), vec![0, -1_000_000, 0, 0, 0]);
    assert_eq!(after.flows.len(), 1);
    // A negative investment is refused; zero removes the flow.
    let bad = s.treasury_plan_save_flows(
        TreasuryFlowsRequest {
            entity: "UA".into(),
            flows: vec![PlanFlow {
                category: "investments".into(),
                period: "2027-05".into(),
                cents: -1,
            }],
        },
        T,
    );
    assert!(bad.is_err());
    s.treasury_plan_save_flows(
        TreasuryFlowsRequest {
            entity: "UA".into(),
            flows: vec![PlanFlow {
                category: "investments".into(),
                period: "2027-05".into(),
                cents: 0,
            }],
        },
        T,
    )
    .unwrap();
    let cleared = s
        .treasury_plan(req(PlanHorizon::FiscalYear, Some("UA")), T)
        .unwrap();
    assert!(cleared.flows.is_empty());
    let page = s.audit_page(0, 10, T).unwrap();
    assert!(page.entries.iter().any(|e| e.action == "TREASURY_FLOWS"));
    assert!(page.entries.iter().any(|e| e.action == "TREASURY_DELAYS"));
}

#[test]
fn the_group_opening_is_the_sum_of_its_entities() {
    let mut s = open_demo(T).unwrap();
    let g = s.treasury_plan(req(PlanHorizon::FiscalYear, None), T).unwrap();
    let mut total = 0;
    for e in ["UA", "UB", "CC", "HO"] {
        total += s
            .treasury_plan(req(PlanHorizon::FiscalYear, Some(e)), T)
            .unwrap()
            .opening_cash;
    }
    assert_eq!(g.opening_cash, total);
}
