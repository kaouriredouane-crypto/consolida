//! Consolidated IFRS statements through the service (v1.9.2).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    IfrsAction, IfrsDecideRequest, IfrsLine, IfrsStatementsRequest, IfrsStatementsView, IfrsView,
    ProjectService, StatementsRequest,
};
use crate::ifrs::Standard;
use crate::ifrs_statements::BridgeStep;

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn view(s: &mut ProjectService, simulate: bool) -> IfrsStatementsView {
    s.ifrs_statements(
        IfrsStatementsRequest {
            version: "R2027".into(),
            period: None,
            compare: None,
            simulate,
        },
        T,
    )
    .unwrap()
}

fn proposals(s: &mut ProjectService) -> IfrsView {
    s.ifrs(
        StatementsRequest {
            version: "R2027".into(),
            period: None,
            compare: None,
        },
        T,
    )
    .unwrap()
}

fn validate(s: &mut ProjectService, entity: &str, standard: Standard) {
    let v = proposals(s);
    let p = v
        .items
        .iter()
        .find(|i| i.proposal.entity == entity && i.proposal.standard == standard)
        .unwrap_or_else(|| panic!("{entity} {standard:?}"));
    s.ifrs_decide(
        IfrsDecideRequest {
            version: "R2027".into(),
            period: None,
            entity: entity.into(),
            standard,
            fingerprint: p.proposal.fingerprint.clone(),
            action: IfrsAction::Validate,
            reason: String::new(),
        },
        T,
    )
    .unwrap();
}

fn get(rows: &[IfrsLine], key: &str) -> i64 {
    rows.iter()
        .find(|r| r.key == key)
        .map(|r| r.cents)
        .unwrap_or_else(|| panic!("no row {key}"))
}

fn warned(v: &IfrsStatementsView, key: &str) -> bool {
    v.warnings.iter().any(|w| w.key == key)
}

fn reconciles(v: &IfrsStatementsView) {
    assert_eq!(
        get(&v.assets, "totalAssets"),
        get(&v.equity_liabilities, "totalEquityLiabilities")
    );
    let b = &v.bridge;
    let closing: i64 = b.rows.iter().map(|r| r.closing).sum();
    let result: i64 = b.rows.iter().map(|r| r.result).sum();
    assert_eq!(b.cgnc_equity + closing, b.ifrs_equity);
    assert_eq!(b.cgnc_result + result, b.ifrs_result);
    assert_eq!(get(&v.equity_liabilities, "equityGroup"), b.ifrs_equity);
    assert_eq!(get(&v.income, "groupResult"), b.ifrs_result);
}

#[test]
fn without_validation_only_the_goodwill_is_restated() {
    let mut s = demo_as("cg.groupe");
    let v = view(&mut s, false);
    reconciles(&v);
    assert_eq!(v.counts.included, 0);
    assert_eq!(v.counts.pending, 14);
    assert!(warned(&v, "pendingLeftOut"));
    assert!(warned(&v, "noRestatement"));
    assert!(v.compare.is_some(), "{:?}", v.warnings);
    assert!(v.assets.iter().all(|r| r.previous.is_some()));
    // UB and CC were bought with a goodwill amortized in CGNC.
    let steps: Vec<BridgeStep> = v.bridge.rows.iter().map(|r| r.step).collect();
    assert_eq!(steps, vec![BridgeStep::Goodwill]);
    assert!(v.bridge.rows[0].result > 0);
    assert_eq!(get(&v.income, "goodwillAmortization"), 0);
    assert!(v.unmapped.is_empty(), "{:?}", v.unmapped);
}

#[test]
fn the_simulation_includes_every_pending_proposal() {
    let mut s = demo_as("cg.groupe");
    let v = view(&mut s, true);
    reconciles(&v);
    assert_eq!(v.counts.included, 14);
    assert!(warned(&v, "simulation"));
    let steps: Vec<BridgeStep> = v.bridge.rows.iter().map(|r| r.step).collect();
    for step in [
        BridgeStep::Ifrs16,
        BridgeStep::Ias19,
        BridgeStep::Ias38,
        BridgeStep::Ias12,
        BridgeStep::Ias36,
    ] {
        assert!(steps.contains(&step), "{steps:?}");
    }
    assert!(get(&v.income, "goodwillAmortization") > 0);
    assert!(get(&v.assets, "rightOfUse") > 0);
    assert!(get(&v.equity_liabilities, "leaseLiabilities") > 0);
    assert!(get(&v.equity_liabilities, "employeeBenefits") > 0);
    assert_eq!(
        get(&v.comprehensive, "totalComprehensive"),
        get(&v.comprehensive, "comprehensiveGroup") + get(&v.comprehensive, "comprehensiveMinority")
    );
}

#[test]
fn a_validated_restatement_enters_the_statements() {
    let mut s = demo_as("cg.groupe");
    let ua = proposals(&mut s)
        .items
        .iter()
        .find(|i| i.proposal.entity == "UA" && i.proposal.standard == Standard::Ifrs16)
        .map(|i| i.proposal.clone())
        .unwrap();
    validate(&mut s, "UA", Standard::Ifrs16);
    let v = view(&mut s, false);
    reconciles(&v);
    assert_eq!(v.counts.included, 1);
    let row = v
        .bridge
        .rows
        .iter()
        .find(|r| r.step == BridgeStep::Ifrs16)
        .unwrap();
    // UA is held at 100 %: the whole effect goes to the group.
    assert_eq!(row.result, ua.result);
    assert_eq!(row.closing, ua.result + ua.equity_opening + ua.oci);
    assert_eq!(row.minority, 0);
}

#[test]
fn minorities_bear_their_share_of_a_restatement_of_ub() {
    let mut s = demo_as("cg.groupe");
    let ub = proposals(&mut s)
        .items
        .iter()
        .find(|i| i.proposal.entity == "UB" && i.proposal.standard == Standard::Ias38)
        .map(|i| i.proposal.clone())
        .unwrap();
    validate(&mut s, "UB", Standard::Ias38);
    let v = view(&mut s, false);
    reconciles(&v);
    let row = v
        .bridge
        .rows
        .iter()
        .find(|r| r.step == BridgeStep::Ias38)
        .unwrap();
    let whole = ub.result + ub.equity_opening + ub.oci;
    assert_eq!(row.closing + row.minority, whole);
    assert!((row.minority * 100 - whole * 15).abs() <= 100, "{row:?} {whole}");
}

#[test]
fn a_validated_tax_on_pending_restatements_is_flagged() {
    let mut s = demo_as("cg.groupe");
    validate(&mut s, "UA", Standard::Ias12);
    let v = view(&mut s, false);
    assert!(v
        .warnings
        .iter()
        .any(|w| w.key == "taxOnPending" && w.value == "UA"));
}

#[test]
fn entity_controllers_cannot_see_the_ifrs_statements() {
    let mut s = demo_as("ctrl.ua");
    let e = s
        .ifrs_statements(
            IfrsStatementsRequest {
                version: "R2027".into(),
                period: None,
                compare: None,
                simulate: false,
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "ifrsStatements.errors.groupOnly");
}
