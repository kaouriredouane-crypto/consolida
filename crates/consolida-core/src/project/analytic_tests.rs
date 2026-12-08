//! Analytical allocation (roadmap step 4): rules of an entity, most precise
//! rule first, keys of the settings, batch that replaces the previous one,
//! unallocated part kept on the « Non réparti » BU, locked versions and
//! rights.

use std::collections::HashMap;

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    AnalyticRequest, AnalyticRulesSaveRequest, AnalyticView, GlobalBudgetRequest, GlobalBudgetSaveRequest,
    ProjectService, ANALYTIC_SHEET,
};
use crate::analytic::{AnalyticRule, RuleMethod, RuleScope, RuleShare};
use crate::budget::{BudgetLine, Phasing};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn req(version: &str, entity: &str) -> AnalyticRequest {
    AnalyticRequest {
        version: version.into(),
        entity: entity.into(),
    }
}

fn shares(code: &str, scope: RuleScope, pattern: &str, targets: &[(&str, i32)]) -> AnalyticRule {
    AnalyticRule {
        code: code.into(),
        label: format!("Règle {code}"),
        scope,
        pattern: pattern.into(),
        method: RuleMethod::Shares,
        shares: targets
            .iter()
            .map(|(bu, bps)| RuleShare {
                bu: (*bu).into(),
                bps: *bps,
            })
            .collect(),
        key: None,
        active: true,
    }
}

fn keyed(code: &str, scope: RuleScope, pattern: &str, key: &str) -> AnalyticRule {
    AnalyticRule {
        method: RuleMethod::Key,
        shares: vec![],
        key: Some(key.into()),
        ..shares(code, scope, pattern, &[])
    }
}

fn save_rules(
    s: &mut ProjectService,
    entity: &str,
    rules: Vec<AnalyticRule>,
) -> Result<AnalyticView, String> {
    s.analytic_save_rules(
        AnalyticRulesSaveRequest {
            version: "B2027".into(),
            entity: entity.into(),
            rules,
        },
        T,
    )
    .map_err(|e| e.message_key)
}

/// Enters a global budget on UA: one product and three charges.
fn enter_budget(s: &mut ProjectService, amounts: [i64; 4]) -> [String; 4] {
    let view = s
        .global_budget(
            GlobalBudgetRequest {
                version: "B2027".into(),
                entity: "UA".into(),
                reference: Some(String::new()),
            },
            T,
        )
        .unwrap();
    let product = view
        .rows
        .iter()
        .find(|r| r.nature == "PRODUIT")
        .unwrap()
        .account
        .clone();
    let charges: Vec<String> = view
        .rows
        .iter()
        .filter(|r| r.nature == "CHARGE")
        .take(3)
        .map(|r| r.account.clone())
        .collect();
    let accounts = [
        product,
        charges[0].clone(),
        charges[1].clone(),
        charges[2].clone(),
    ];
    let lines = accounts
        .iter()
        .zip(amounts)
        .map(|(a, annual)| BudgetLine {
            account: a.clone(),
            phasing: Phasing::Even,
            annual,
            months: vec![],
        })
        .collect();
    s.global_budget_save(
        GlobalBudgetSaveRequest {
            version: "B2027".into(),
            entity: "UA".into(),
            reference: String::new(),
            lines,
        },
        T,
    )
    .unwrap();
    accounts
}

/// Net amount of each BU of UA in the allocation batches of B2027.
fn moved(s: &mut ProjectService) -> HashMap<String, i64> {
    let batches: Vec<i64> = s
        .list_imports(T)
        .unwrap()
        .into_iter()
        .filter(|b| b.sheet == ANALYTIC_SHEET)
        .map(|b| b.id)
        .collect();
    let mut out = HashMap::new();
    for f in s.repository_mut().active_facts("AMOUNTS", "B2027").unwrap() {
        if batches.contains(&f.batch) {
            *out.entry(f.data.bu.clone()).or_default() += f.data.cents;
        }
    }
    out
}

#[test]
fn the_most_precise_rule_allocates_and_the_rest_stays_unallocated() {
    let mut s = demo_as("cg.groupe");
    let [product, c1, c2, c3] = enter_budget(&mut s, [100_000_001, 50_000_000, 30_000_000, 20_000_003]);
    let view = save_rules(
        &mut s,
        "UA",
        vec![
            shares("C1", RuleScope::Account, &c1, &[("MED", 6_000), ("PHA", 2_500)]),
            keyed("C2", RuleScope::SubAccount, &c2, "SC-UA"),
            keyed("PROD", RuleScope::Nature, "PRODUIT", "SIEGE"),
            shares("CH", RuleScope::Nature, "CHARGE", &[("SC", 10_000)]),
        ],
    )
    .unwrap();
    assert_eq!(view.bu, "UA-NR");
    assert!(view.bus.iter().all(|b| b.code != "UA-NR"));
    assert!(view.applied_at.is_none() && !view.stale);
    let row = |a: &str| view.rows.iter().find(|r| r.account == a).unwrap();
    let ix = |bu: &str| view.bus.iter().position(|b| b.code == bu).unwrap();
    for r in &view.rows {
        assert_eq!(
            r.amounts.parts.iter().sum::<i64>() + r.amounts.kept,
            r.amounts.cents,
            "aucun centime créé ni perdu"
        );
    }
    // A rule on the account beats the rule on the nature; 15 % stay.
    let r1 = row(&c1);
    assert_eq!(r1.rule.as_deref(), Some("C1"));
    assert_eq!(r1.amounts.parts[ix("MED")], 30_000_000);
    assert_eq!(r1.amounts.parts[ix("PHA")], 12_500_000);
    assert_eq!(r1.amounts.kept, 7_500_000);
    // A driver key (students): the three faculties, nothing kept.
    let r2 = row(&c2);
    assert_eq!(r2.rule.as_deref(), Some("C2"));
    assert_eq!(r2.amounts.kept, 0);
    assert!(r2.amounts.parts[ix("MED")] > r2.amounts.parts[ix("PHA")]);
    assert_eq!(r2.amounts.parts[ix("SC")], 0, "hors de la clé");
    // The nature rule takes the rest of the charges.
    let r3 = row(&c3);
    assert_eq!(
        (r3.rule.as_deref(), r3.amounts.parts[ix("SC")]),
        (Some("CH"), 20_000_003)
    );
    // Revenue key on the products of the BUs.
    let p = row(&product);
    assert_eq!((p.rule.as_deref(), p.amounts.kept), (Some("PROD"), 0));
    assert_eq!(view.charges.kept, 7_500_000);
    assert_eq!(view.products.cents, 100_000_001);

    // Applying writes one batch; its total is zero, the « Non réparti »
    // BU keeps the unallocated part.
    let applied = s.analytic_apply(req("B2027", "UA"), T).unwrap();
    assert_eq!(applied.applied_by.as_deref(), Some("cg.groupe"));
    assert!(!applied.stale);
    let batch = s
        .list_imports(T)
        .unwrap()
        .into_iter()
        .find(|b| b.sheet == ANALYTIC_SHEET)
        .unwrap();
    assert_eq!(batch.summary.total_cents, 0);
    let net = moved(&mut s);
    let allocated = 100_000_001 + 50_000_000 + 30_000_000 + 20_000_003 - 7_500_000;
    assert_eq!(net.get("UA-NR").copied(), Some(-allocated));
    assert!(net.get("SC").copied().unwrap_or(0) >= 20_000_003);

    // The budget changes: the batch is stale until applied again, and the
    // new batch replaces the old one.
    enter_budget(&mut s, [100_000_001, 60_000_000, 30_000_000, 20_000_003]);
    assert!(s.analytic(req("B2027", "UA"), T).unwrap().stale);
    s.analytic_apply(req("B2027", "UA"), T).unwrap();
    let net = moved(&mut s);
    assert_eq!(net.get("UA-NR").copied(), Some(-(allocated + 8_500_000)));
    assert!(!s.analytic(req("B2027", "UA"), T).unwrap().stale);

    // Actuals: no amount on the « Non réparti » BU, nothing to allocate.
    let actuals = s.analytic(req("R2027", "UA"), T).unwrap();
    assert!(actuals.rows.is_empty() && actuals.rules.len() == 4);
}

#[test]
fn rules_are_checked_against_the_entity() {
    let mut s = demo_as("cg.groupe");
    let account = enter_budget(&mut s, [100, 100, 100, 100])[1].clone();
    let cases = [
        (
            shares("A", RuleScope::Account, &account, &[("HOS", 5_000)]),
            "analytic.errors.bu",
        ),
        (
            shares("A", RuleScope::Account, &account, &[("UA-NR", 5_000)]),
            "analytic.errors.bu",
        ),
        (
            shares("A", RuleScope::Account, "999999", &[("MED", 5_000)]),
            "analytic.errors.account",
        ),
        (
            keyed("A", RuleScope::Account, &account, "NOPE"),
            "analytic.errors.key",
        ),
        (
            shares("A", RuleScope::Nature, "AUTRE", &[("MED", 5_000)]),
            "analytic.errors.nature",
        ),
        (
            shares(
                "A",
                RuleScope::Account,
                &account,
                &[("MED", 6_000), ("PHA", 5_000)],
            ),
            "analytic.errors.total",
        ),
    ];
    for (rule, key) in cases {
        assert_eq!(save_rules(&mut s, "UA", vec![rule]).unwrap_err(), key);
    }
    let twice = vec![
        shares("A", RuleScope::Account, &account, &[("MED", 5_000)]),
        shares("B", RuleScope::Account, &account, &[("PHA", 5_000)]),
    ];
    assert_eq!(
        save_rules(&mut s, "UA", twice).unwrap_err(),
        "analytic.errors.duplicatePattern"
    );
    // A key of the settings is filtered to the BUs of the entity.
    let view = save_rules(
        &mut s,
        "UA",
        vec![keyed("A", RuleScope::Account, &account, "SIEGE"), {
            let mut k = keyed("B", RuleScope::Nature, "", "SC-UA");
            k.active = false;
            k
        }],
    )
    .unwrap();
    let row = view.rows.iter().find(|r| r.account == account).unwrap();
    assert_eq!(row.rule.as_deref(), Some("A"));
}

#[test]
fn locked_versions_and_rights_are_respected() {
    let mut s = demo_as("ctrl.ua");
    let view = s.analytic(req("B2027", "UA"), T).unwrap();
    assert!(view.can_edit);
    assert!(save_rules(&mut s, "UA", vec![]).is_ok());
    assert!(s.analytic(req("B2027", "CC"), T).is_err(), "périmètre");
    assert!(save_rules(&mut s, "CC", vec![]).is_err());

    let mut reader = demo_as("direction");
    assert!(!reader.analytic(req("B2027", "UA"), T).unwrap().can_edit);
    assert!(save_rules(&mut reader, "UA", vec![]).is_err());
    assert!(reader.analytic_apply(req("B2027", "UA"), T).is_err());

    let mut admin = demo_as("admin");
    admin.lock_for_tests("B2027");
    let view = admin.analytic(req("B2027", "UA"), T).unwrap();
    assert!(view.locked && !view.can_edit);
    assert_eq!(
        admin
            .analytic_apply(req("B2027", "UA"), T)
            .unwrap_err()
            .message_key,
        "import.errors.locked"
    );
}
