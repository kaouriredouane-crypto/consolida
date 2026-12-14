//! Phase 3 acceptance on the demo project: the engine reproduces the demo
//! cube, isolates the deliberate reciprocity gap and flags the BUs with
//! charges only.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use crate::consolidation::{
    ConsolidationMode, ConsolidationRequest, Dim, DrillRequest, Origin, Perimeter, ReciprocityStatus,
    LINE_IC_DIFF,
};
use crate::demo::facts::{Cube, Mode, Version, CURRENT_FY, LAST_ACTUAL_MONTH};

const T: i64 = 1_798_761_600_000;

fn request(mode: ConsolidationMode, dims: Vec<Dim>) -> ConsolidationRequest {
    ConsolidationRequest {
        perimeter: Perimeter::Holding,
        from: "2026-09".into(),
        to: "2027-03".into(),
        versions: vec!["R2027".into(), "B2027".into()],
        mode,
        allocation: false,
        dims,
        align_to: None,
    }
}

#[test]
fn the_engine_reproduces_the_demo_cube() {
    let mut s = open_demo(T).unwrap();
    let cube = Cube::generate();
    for (mode, demo_mode) in [
        (ConsolidationMode::Aggregated, Mode::Aggregated),
        (ConsolidationMode::Consolidated, Mode::Consolidated),
    ] {
        let r = s.consolidate(request(mode, vec![Dim::Account]), T).unwrap();
        let actual = cube.sum(
            demo_mode,
            Version::Actual,
            CURRENT_FY,
            0..=LAST_ACTUAL_MONTH,
            |_| true,
        );
        let budget = cube.sum(
            demo_mode,
            Version::Budget,
            CURRENT_FY,
            0..=LAST_ACTUAL_MONTH,
            |_| true,
        );
        assert_eq!(r.totals, vec![actual, budget]);
    }
}

#[test]
fn the_deliberate_reciprocity_gap_is_on_its_own_line() {
    let mut s = open_demo(T).unwrap();
    let r = s
        .consolidate(request(ConsolidationMode::Consolidated, vec![Dim::Account]), T)
        .unwrap();
    let gap = r
        .cells
        .iter()
        .find(|c| c.key[0] == LINE_IC_DIFF)
        .map(|c| c.values[0])
        .unwrap_or(0);
    assert_ne!(gap, 0);
    let row = r
        .reciprocity
        .iter()
        .find(|x| x.version == "R2027" && x.status == ReciprocityStatus::OverThreshold)
        .expect("the clinic's forgotten fees appear in the reciprocity table");
    assert_eq!((row.seller.as_str(), row.buyer.as_str()), ("HO", "CC"));
    assert_eq!(row.gap, gap);
    // The line traces back to the holding's invoice.
    let d = s
        .drill(
            DrillRequest {
                query: request(ConsolidationMode::Consolidated, vec![Dim::Account]),
                version: "R2027".into(),
                key: vec![LINE_IC_DIFF.into()],
            },
            T,
        )
        .unwrap();
    assert_eq!(d.total, gap);
    assert!(d
        .lines
        .iter()
        .all(|l| l.origin == Origin::IcReclass && l.row.is_some()));
}

#[test]
fn bus_with_charges_only_are_left_out_of_the_margin_and_flagged() {
    let mut s = open_demo(T).unwrap();
    let r = s
        .consolidate(request(ConsolidationMode::Aggregated, vec![]), T)
        .unwrap();
    let c = &r.coverage[0];
    assert!(c.charges_only.contains(&"SC".to_owned()), "{c:?}");
    assert!(!c.complete.contains(&"SC".to_owned()));
    assert!(c.unallocated_costs < 0);
    assert_eq!(
        c.margin_complete_scope + c.unallocated_costs + c.unmatched_revenue,
        r.totals[0]
    );
    // With the allocation of support costs, the margin after allocation
    // bears them.
    let mut req = request(ConsolidationMode::Consolidated, vec![]);
    req.allocation = true;
    let a = s.consolidate(req, T).unwrap();
    let cov = &a.coverage[0];
    assert!(cov.margin_after_allocation.unwrap() < cov.margin_complete_scope);
    assert!(a
        .allocations
        .iter()
        .any(|x| x.key == "SC-UA" && x.warning.is_none()));
}

#[test]
fn a_scoped_controller_sees_its_entity_only() {
    let mut s = open_demo(T).unwrap();
    let all = s
        .consolidate(request(ConsolidationMode::Aggregated, vec![Dim::Entity]), T)
        .unwrap();
    assert!(all.cells.len() > 1);
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let own = s
        .consolidate(request(ConsolidationMode::Aggregated, vec![Dim::Entity]), T)
        .unwrap();
    assert_eq!(
        own.cells.iter().map(|c| c.key[0].as_str()).collect::<Vec<_>>(),
        ["UA"]
    );
    s.lock(T);
    s.login("auditeur", DEMO_PASSWORD, T).unwrap();
    // The auditor sees the dashboards (PRD §13.1).
    assert!(s
        .consolidate(request(ConsolidationMode::Aggregated, vec![]), T)
        .is_ok());
}

#[test]
fn the_cache_is_dropped_by_a_write() {
    let mut s = open_demo(T).unwrap();
    let before = s
        .consolidate(request(ConsolidationMode::Aggregated, vec![]), T)
        .unwrap();
    // UB leaves the perimeter before the fiscal year (EX-P03).
    let mut ub = s
        .structure(T)
        .unwrap()
        .entities
        .into_iter()
        .find(|e| e.entity.code == "UB")
        .unwrap()
        .entity;
    ub.in_scope_to = Some("2026-08".into());
    s.save_entity(ub, T).unwrap();
    let after = s
        .consolidate(request(ConsolidationMode::Aggregated, vec![]), T)
        .unwrap();
    assert_ne!(before.totals, after.totals);
    assert!(after.coverage[0].empty.iter().any(|b| b == "ARC"));
}
