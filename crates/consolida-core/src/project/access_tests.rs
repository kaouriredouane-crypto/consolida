//! Audit v2.0: every finance view added in v1.5 to v1.9 refuses a locked
//! project, whether locked by hand or after the idle delay.

use super::demo_project::open_demo;
use super::service::{
    AssetsRequest, BalanceRequest, IfrsStatementsRequest, PlanHorizon, ProjectService, ReceivablesRequest,
    StatementsRequest, TreasuryPlanRequest, TreasuryRequest,
};
use crate::project::service::ServiceResult;

const T: i64 = 1_798_761_600_000;

fn st() -> StatementsRequest {
    StatementsRequest {
        version: "R2027".into(),
        period: None,
        compare: None,
    }
}

/// Code of the error of each view, or `OK`.
fn codes(s: &mut ProjectService, now: i64) -> Vec<(&'static str, String)> {
    fn code<V>(r: ServiceResult<V>) -> String {
        r.map_or_else(|e| e.code, |_| "OK".to_string())
    }
    vec![
        (
            "balance",
            code(s.balance(
                BalanceRequest {
                    version: "R2027".into(),
                    period: None,
                    depth: 4,
                },
                now,
            )),
        ),
        ("statements", code(s.statements(st(), now))),
        ("dashboardCgnc", code(s.dashboard_cgnc(st(), now))),
        (
            "treasury",
            code(s.treasury(
                TreasuryRequest {
                    version: "R2027".into(),
                    period: None,
                },
                now,
            )),
        ),
        (
            "treasuryPlan",
            code(s.treasury_plan(
                TreasuryPlanRequest {
                    version: "R2027".into(),
                    period: None,
                    source: None,
                    horizon: PlanHorizon::FiscalYear,
                    entity: None,
                },
                now,
            )),
        ),
        (
            "assets",
            code(s.assets(
                AssetsRequest {
                    version: "R2027".into(),
                    period: None,
                    entity: None,
                },
                now,
            )),
        ),
        (
            "receivables",
            code(s.receivables(
                ReceivablesRequest {
                    version: "R2027".into(),
                    period: None,
                    entity: None,
                },
                now,
            )),
        ),
        ("statutory", code(s.statutory(st(), now))),
        ("ifrs", code(s.ifrs(st(), now))),
        (
            "ifrsStatements",
            code(s.ifrs_statements(
                IfrsStatementsRequest {
                    version: "R2027".into(),
                    period: None,
                    compare: None,
                    simulate: false,
                },
                now,
            )),
        ),
    ]
}

#[test]
fn every_finance_view_answers_an_open_session() {
    let mut s = open_demo(T).unwrap();
    for (view, code) in codes(&mut s, T) {
        assert_eq!(code, "OK", "{view}");
    }
}

#[test]
fn every_finance_view_refuses_a_locked_project() {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    for (view, code) in codes(&mut s, T) {
        assert_eq!(code, "LOCKED", "{view}");
    }
}

#[test]
fn every_finance_view_refuses_after_the_idle_delay() {
    let mut s = open_demo(T).unwrap();
    let later = T + 11 * 60_000;
    let all = codes(&mut s, later);
    // The first call locks the project; every later one finds it locked.
    for (view, code) in all {
        assert_eq!(code, "LOCKED", "{view}");
    }
}
