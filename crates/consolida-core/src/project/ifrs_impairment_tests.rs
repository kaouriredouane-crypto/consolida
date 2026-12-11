//! IAS 36 impairment tests of the goodwill through the service (v1.9.4).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    IfrsAction, IfrsDecideRequest, IfrsStatementsRequest, ProjectService, StatementsRequest,
};
use crate::ifrs::impairment::Dcf;
use crate::ifrs::{Basis, Standard};

const T: i64 = 1_798_761_600_000;

fn req() -> StatementsRequest {
    StatementsRequest {
        version: "R2027".into(),
        period: None,
        compare: None,
    }
}

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn enter(s: &mut ProjectService, entity: &str, flow: i64) -> Result<(), String> {
    let mut settings = s.ifrs(req(), T).unwrap().settings;
    settings.impairment.insert(
        entity.into(),
        Dcf {
            flows: vec![flow; 5],
            discount_bps: 1_000,
            growth_bps: 200,
        },
    );
    s.ifrs_settings_save(settings, T).map_err(|e| e.message_key)
}

fn statements(s: &mut ProjectService) -> super::service::IfrsStatementsView {
    s.ifrs_statements(
        IfrsStatementsRequest {
            version: "R2027".into(),
            period: None,
            compare: None,
            simulate: false,
        },
        T,
    )
    .unwrap()
}

fn goodwill(v: &super::service::IfrsStatementsView) -> i64 {
    v.assets
        .iter()
        .find(|r| r.key == "goodwill")
        .map(|r| r.cents)
        .unwrap_or(0)
}

fn decide(s: &mut ProjectService, entity: &str) {
    let v = s.ifrs(req(), T).unwrap();
    let item = v
        .items
        .iter()
        .find(|i| i.proposal.entity == entity && i.proposal.standard == Standard::Ias36)
        .unwrap();
    s.ifrs_decide(
        IfrsDecideRequest {
            version: "R2027".into(),
            period: None,
            entity: entity.into(),
            standard: Standard::Ias36,
            fingerprint: item.proposal.fingerprint.clone(),
            action: IfrsAction::Validate,
            reason: String::new(),
        },
        T,
    )
    .unwrap();
}

#[test]
fn the_demo_tests_each_subsidiary_with_a_goodwill() {
    let mut s = demo_as("admin");
    let v = s.ifrs(req(), T).unwrap();
    let entities: Vec<&str> = v.impairments.iter().map(|t| t.entity.as_str()).collect();
    assert_eq!(entities, ["CC", "UB"]);
    for t in &v.impairments {
        assert_eq!(t.carrying, t.net_assets + t.goodwill_gross);
        assert_eq!(t.value_in_use, t.discounted_flows + t.terminal_value);
        assert_eq!(t.loss, (t.carrying - t.value_in_use).max(0));
    }
    // The clinic's business plan is entered and falls short: a partial
    // impairment, proposed as a forecast.
    let cc = v.impairments.iter().find(|t| t.entity == "CC").unwrap();
    assert!(cc.entered);
    assert!(cc.impairment > 0 && cc.impairment < cc.goodwill);
    let item = v
        .items
        .iter()
        .find(|i| i.proposal.standard == Standard::Ias36)
        .unwrap();
    assert_eq!(item.proposal.entity, "CC");
    assert_eq!(item.proposal.basis, Basis::Forecast);
    assert_eq!(item.proposal.lines.iter().map(|l| l.cents).sum::<i64>(), 0);
    // The university is prefilled from its result and passes.
    let ub = v.impairments.iter().find(|t| t.entity == "UB").unwrap();
    assert!(!ub.entered);
    assert_eq!(ub.interest_bps, 8_500);
    assert_eq!(ub.impairment, 0);
    assert_eq!(
        v.items
            .iter()
            .filter(|i| i.proposal.standard == Standard::Ias36)
            .count(),
        1
    );
}

#[test]
fn small_flows_impair_the_whole_goodwill_and_feed_the_statements() {
    let mut s = demo_as("admin");
    enter(&mut s, "UB", 100_000).unwrap();
    let v = s.ifrs(req(), T).unwrap();
    let ub = v.impairments.iter().find(|t| t.entity == "UB").unwrap();
    assert!(ub.entered);
    assert_eq!(ub.impairment, ub.goodwill);
    assert!(ub.excess > 0);
    assert!(v
        .warnings
        .iter()
        .any(|w| w.key == "impairmentExcess" && w.value == "UB"));

    let before = statements(&mut s);
    decide(&mut s, "UB");
    let after = statements(&mut s);
    assert_eq!(goodwill(&before) - goodwill(&after), ub.goodwill);
    let row = after
        .bridge
        .rows
        .iter()
        .find(|r| r.step == crate::ifrs_statements::BridgeStep::Ias36)
        .unwrap();
    assert_eq!(row.result, -ub.goodwill);
    assert_eq!(row.minority, 0);
    assert_eq!(after.bridge.ifrs_result, before.bridge.ifrs_result - ub.goodwill);
}

#[test]
fn large_flows_propose_nothing() {
    let mut s = demo_as("admin");
    enter(&mut s, "CC", 100_000_000_000).unwrap();
    let v = s.ifrs(req(), T).unwrap();
    assert!(v.impairments.iter().all(|t| t.impairment == 0));
    assert!(!v.items.iter().any(|i| i.proposal.standard == Standard::Ias36));
}

#[test]
fn invalid_hypotheses_are_refused() {
    let mut s = demo_as("admin");
    let mut settings = s.ifrs(req(), T).unwrap().settings;
    settings.impairment.insert(
        "UB".into(),
        Dcf {
            flows: vec![1; 5],
            discount_bps: 500,
            growth_bps: 500,
        },
    );
    let e = s.ifrs_settings_save(settings.clone(), T).unwrap_err();
    assert_eq!(e.message_key, "ifrs.errors.impairment");
    settings.impairment.insert(
        "UB".into(),
        Dcf {
            flows: vec![1; 4],
            discount_bps: 1_000,
            growth_bps: 200,
        },
    );
    let e = s.ifrs_settings_save(settings, T).unwrap_err();
    assert_eq!(e.message_key, "ifrs.errors.impairment");
}

#[test]
fn only_the_structure_managers_enter_the_hypotheses() {
    let mut s = demo_as("auditeur");
    let v = s.ifrs(req(), T).unwrap();
    assert!(!v.can_edit_settings);
    assert_eq!(v.impairments.len(), 2);
    assert!(enter(&mut s, "UB", 100_000).is_err());
}

fn at(period: &str) -> StatementsRequest {
    StatementsRequest {
        version: "R2027".into(),
        period: Some(period.into()),
        compare: None,
    }
}

#[test]
fn an_impairment_validated_earlier_is_carried_forward() {
    let mut s = demo_as("admin");
    // February: small flows, the whole goodwill of UB is impaired and validated.
    enter(&mut s, "UB", 100_000).unwrap();
    let feb = s.ifrs(at("2027-02"), T).unwrap();
    let item = feb
        .items
        .iter()
        .find(|i| i.proposal.entity == "UB" && i.proposal.standard == Standard::Ias36)
        .unwrap();
    let validated = crate::ifrs::impairment::amount(&item.proposal.lines);
    assert!(validated > 0);
    s.ifrs_decide(
        IfrsDecideRequest {
            version: "R2027".into(),
            period: Some("2027-02".into()),
            entity: "UB".into(),
            standard: Standard::Ias36,
            fingerprint: item.proposal.fingerprint.clone(),
            action: IfrsAction::Validate,
            reason: String::new(),
        },
        T,
    )
    .unwrap();
    // March: the plan is now generous, yet the impairment stays (§124),
    // applied without a new decision.
    enter(&mut s, "UB", 100_000_000_000).unwrap();
    let mar = s.ifrs(at("2027-03"), T).unwrap();
    let ub = mar.impairments.iter().find(|t| t.entity == "UB").unwrap();
    assert_eq!(ub.loss, 0);
    assert_eq!(
        (ub.carried, ub.impairment, ub.carried_before),
        (validated, validated, 0)
    );
    let item = mar
        .items
        .iter()
        .find(|i| i.proposal.entity == "UB" && i.proposal.standard == Standard::Ias36)
        .unwrap();
    assert_eq!(item.status, super::service::IfrsStatus::Validated);
    let v = statements(&mut s);
    let row = v
        .bridge
        .rows
        .iter()
        .find(|r| r.step == crate::ifrs_statements::BridgeStep::Ias36)
        .unwrap();
    assert_eq!(row.result, -validated);
}
