//! Global budget of an entity (roadmap step 3): accounts used, reference of
//! the previous year, phasing, batch that replaces the previous entry on the
//! « Non réparti » BU, locked versions and rights.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{GlobalBudgetRequest, GlobalBudgetSaveRequest, ProjectService, GLOBAL_BUDGET_SHEET};
use crate::budget::{uplift, BudgetLine, Phasing};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn req(entity: &str) -> GlobalBudgetRequest {
    GlobalBudgetRequest {
        version: "B2027".into(),
        entity: entity.into(),
        reference: None,
    }
}

fn line(account: &str, phasing: Phasing, annual: i64) -> BudgetLine {
    BudgetLine {
        account: account.into(),
        phasing,
        annual,
        months: vec![],
    }
}

#[test]
fn a_global_budget_is_entered_then_replaced_on_the_unallocated_bu() {
    let mut s = demo_as("cg.groupe");
    let view = s.global_budget(req("UA"), T).unwrap();
    assert!(view.can_edit && !view.locked);
    assert_eq!(view.reference.as_deref(), Some("R2026"), "réalisé N-1 par défaut");
    assert_eq!(view.months.first().map(String::as_str), Some("2026-09"));
    assert_eq!(view.bu, "UA-NR");
    assert!(view.rows.iter().all(|r| r.reference.len() == 12));
    // Products come first.
    let first_charge = view.rows.iter().position(|r| r.nature == "CHARGE").unwrap();
    assert!(view.rows[first_charge..].iter().all(|r| r.nature == "CHARGE"));

    let with_ref: Vec<_> = view
        .rows
        .iter()
        .filter(|r| r.reference.iter().all(|m| *m >= 0) && r.reference.iter().sum::<i64>() > 0)
        .take(2)
        .collect();
    assert_eq!(
        with_ref.len(),
        2,
        "le réalisé 2026 de démonstration sert de référence"
    );
    let (a, b) = (with_ref[0].clone(), with_ref[1].clone());
    let target = uplift(a.reference.iter().sum(), 500).unwrap();
    let mut monthly = line(&b.account, Phasing::Monthly, 0);
    monthly.months = (1..=12).map(|m| m * 10_000).collect();
    let saved = s
        .global_budget_save(
            GlobalBudgetSaveRequest {
                version: "B2027".into(),
                entity: "UA".into(),
                reference: "R2026".into(),
                lines: vec![line(&a.account, Phasing::Profile, target), monthly],
            },
            T,
        )
        .unwrap();
    let row = saved.rows.iter().find(|r| r.account == a.account).unwrap();
    let entered = row.line.as_ref().unwrap();
    assert_eq!(entered.annual, target);
    assert_eq!(entered.months.iter().sum::<i64>(), target, "Σ mois = annuel");
    assert_eq!(saved.saved_by.as_deref(), Some("cg.groupe"));

    let batches = s.list_imports(T).unwrap();
    let first = batches
        .iter()
        .find(|b| b.sheet == GLOBAL_BUDGET_SHEET)
        .unwrap()
        .clone();
    assert_eq!(first.summary.bus, vec!["UA-NR".to_owned()]);
    assert_eq!(first.summary.total_cents, target + 78 * 10_000);
    assert_eq!(first.summary.replaced, 0);

    // A second save replaces the first entry, it does not add to it.
    s.global_budget_save(
        GlobalBudgetSaveRequest {
            version: "B2027".into(),
            entity: "UA".into(),
            reference: String::new(),
            lines: vec![line(&a.account, Phasing::Even, 120_000)],
        },
        T,
    )
    .unwrap();
    let batches = s.list_imports(T).unwrap();
    let second = batches
        .iter()
        .filter(|b| b.sheet == GLOBAL_BUDGET_SHEET)
        .max_by_key(|b| b.id)
        .unwrap();
    assert_eq!(second.summary.replaced, first.facts);
    assert_eq!(second.summary.total_cents, 120_000);
    let view = s
        .global_budget(
            GlobalBudgetRequest {
                reference: Some(String::new()),
                ..req("UA")
            },
            T,
        )
        .unwrap();
    assert_eq!(view.reference, None);
    assert!(view.rows.iter().all(|r| r.reference.iter().all(|m| *m == 0)));
    // The entry does not count as an import of the version.
    let row = view.rows.iter().find(|r| r.account == a.account).unwrap();
    assert_eq!(row.line.as_ref().unwrap().months, vec![10_000; 12]);
}

#[test]
fn a_profile_needs_a_reference_and_accounts_must_exist() {
    let mut s = demo_as("cg.groupe");
    let save = |s: &mut ProjectService, reference: &str, lines: Vec<BudgetLine>| {
        s.global_budget_save(
            GlobalBudgetSaveRequest {
                version: "B2027".into(),
                entity: "UA".into(),
                reference: reference.into(),
                lines,
            },
            T,
        )
        .unwrap_err()
        .message_key
    };
    let account = s.global_budget(req("UA"), T).unwrap().rows[0].account.clone();
    assert_eq!(
        save(&mut s, "", vec![line(&account, Phasing::Profile, 100)]),
        "globalBudget.errors.profile"
    );
    assert_eq!(
        save(&mut s, "", vec![line("999999", Phasing::Even, 100)]),
        "globalBudget.errors.account"
    );
    assert_eq!(
        save(
            &mut s,
            "",
            vec![line(&account, Phasing::Even, 1), line(&account, Phasing::Even, 2)]
        ),
        "globalBudget.errors.duplicate"
    );
    assert_eq!(
        s.global_budget(
            GlobalBudgetRequest {
                version: "R2026".into(),
                ..req("UA")
            },
            T
        )
        .unwrap_err()
        .message_key,
        "globalBudget.errors.kind"
    );
}

#[test]
fn a_locked_version_and_a_foreign_entity_are_refused() {
    let mut s = demo_as("ctrl.ua");
    assert!(s.global_budget(req("UA"), T).unwrap().can_edit);
    assert!(
        s.global_budget(req("CC"), T).is_err(),
        "périmètre de l'utilisateur"
    );

    let mut admin = demo_as("admin");
    admin.lock_for_tests("B2027");
    let view = admin.global_budget(req("UA"), T).unwrap();
    assert!(view.locked && !view.can_edit);
    let account = view.rows[0].account.clone();
    let e = admin
        .global_budget_save(
            GlobalBudgetSaveRequest {
                version: "B2027".into(),
                entity: "UA".into(),
                reference: String::new(),
                lines: vec![line(&account, Phasing::Even, 100)],
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "import.errors.locked");

    let mut reader = demo_as("direction");
    assert!(!reader.global_budget(req("UA"), T).unwrap().can_edit);
}
