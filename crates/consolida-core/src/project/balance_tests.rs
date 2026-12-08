//! Consolidated trial balance through the service (v1.5.0), on the demo.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{BalanceDrillRequest, BalanceRequest, BalanceView, ProjectService};
use crate::balance::{BalanceRowKind, BalanceSide};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn req(version: &str, depth: u8) -> BalanceRequest {
    BalanceRequest {
        version: version.into(),
        period: None,
        depth,
    }
}

fn row<'a>(v: &'a BalanceView, kind: BalanceRowKind, code: &str) -> Option<&'a super::service::BalanceRow> {
    v.rows.iter().find(|r| r.kind == kind && r.code == code)
}

#[test]
fn the_demo_balance_is_balanced_with_its_eliminations() {
    let mut s = open_demo(T).unwrap();
    let v = s.balance(req("R2027", 4), T).unwrap();
    assert_eq!(v.period.as_deref(), Some("2027-03"));
    let codes: Vec<_> = v.entities.iter().map(|e| e.code.as_str()).collect();
    assert_eq!(codes, ["UA", "UB", "CC", "HO"]);
    assert!(v
        .entities
        .iter()
        .all(|e| e.positions_period.as_deref() == Some("2027-03")));
    // Each entity's trial balance sums to zero, so does the group.
    assert!(v.total.entities.iter().all(|c| *c == 0), "{:?}", v.total);
    assert_eq!(
        (v.total.aggregate, v.total.eliminations, v.total.consolidated),
        (0, 0, 0)
    );
    assert!(v.warnings.is_empty(), "{:?}", v.warnings);
    // Σ entities = aggregate; aggregate + eliminations = consolidated.
    for r in &v.rows {
        assert_eq!(r.entities.iter().sum::<i64>(), r.aggregate);
        assert_eq!(r.aggregate + r.eliminations, r.consolidated);
    }
    // Intragroup accounts are cleared; the clinic's 5 000 MAD stays apart.
    assert_eq!(row(&v, BalanceRowKind::Account, "3481").unwrap().consolidated, 0);
    assert_eq!(row(&v, BalanceRowKind::Account, "4481").unwrap().consolidated, 0);
    assert_eq!(
        row(&v, BalanceRowKind::SheetGap, "").unwrap().consolidated,
        500_000
    );
    let sheet: Vec<_> = v
        .pairs
        .iter()
        .filter(|p| p.side == BalanceSide::Sheet)
        .map(|p| (p.first.as_str(), p.second.as_str(), p.gap))
        .collect();
    assert_eq!(sheet, [("UA", "HO", 0), ("UB", "HO", 0), ("CC", "HO", 500_000)]);
    // The management fees of the result are eliminated too.
    assert!(v
        .pairs
        .iter()
        .any(|p| p.side == BalanceSide::Result && p.eliminated > 0));
    // A 4-digit account takes the imported label.
    assert_eq!(
        row(&v, BalanceRowKind::Account, "1111").unwrap().label_fr,
        "Capital social"
    );
    // Class subtotals add up to the total.
    let sum: i64 = v.classes.iter().map(|c| c.consolidated).sum();
    assert_eq!(sum, v.total.consolidated);
}

#[test]
fn depth_and_closing_month_change_the_view() {
    let mut s = open_demo(T).unwrap();
    let v = s.balance(req("R2027", 2), T).unwrap();
    assert!(v
        .rows
        .iter()
        .filter(|r| r.kind == BalanceRowKind::Account)
        .all(|r| r.code.len() <= 2));
    assert_eq!(
        row(&v, BalanceRowKind::Account, "34").unwrap().label_fr,
        "Créances de l'actif circulant"
    );
    let prior = s.balance(req("R2026", 1), T).unwrap();
    assert_eq!(prior.period.as_deref(), Some("2026-08"));
    assert_eq!(prior.total.consolidated, 0);
    // A budget has no balance sheet: the result alone, reported.
    let budget = s.balance(req("B2027", 3), T).unwrap();
    assert!(budget.warnings.iter().any(|w| w.key == "noPositions"));
    assert!(budget
        .rows
        .iter()
        .all(|r| r.code.is_empty() || r.code.as_str() >= "6"));
}

#[test]
fn a_cell_traces_back_to_its_source_lines() {
    let mut s = open_demo(T).unwrap();
    let request = req("R2027", 3);
    let v = s.balance(request.clone(), T).unwrap();
    let cell = row(&v, BalanceRowKind::Account, "348").unwrap();
    let ho = v.entities.iter().position(|e| e.code == "HO").unwrap();
    let lines = s
        .balance_drill(
            BalanceDrillRequest {
                request,
                kind: BalanceRowKind::Account,
                code: "348".into(),
                entity: Some("HO".into()),
            },
            T,
        )
        .unwrap();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines.iter().map(|l| l.cents).sum::<i64>(), cell.entities[ho]);
    assert!(lines
        .iter()
        .all(|l| l.batch > 0 && l.row >= 2 && l.partner.is_some()));
}

#[test]
fn an_entity_controller_sees_their_entity_only() {
    let mut s = demo_as("ctrl.ua");
    let v = s.balance(req("R2027", 4), T).unwrap();
    let codes: Vec<_> = v.entities.iter().map(|e| e.code.as_str()).collect();
    assert_eq!(codes, ["UA"]);
    // No partner in the perimeter: nothing is eliminated.
    assert!(v.pairs.is_empty());
    assert_eq!(v.total.eliminations, 0);
}
