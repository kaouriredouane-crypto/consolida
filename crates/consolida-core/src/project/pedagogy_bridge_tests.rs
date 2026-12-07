//! Gateway of the teaching budget to the full budget (EX-PE80, EX-PE81):
//! settings saved and journalled, publication as a batch that replaces the
//! previous one of the same target, cancellation that brings it back.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{GatewayRequest, GatewaySaveRequest, GatewayTarget, ProjectService};
use crate::pedagogy::bridge::{GatewayCategory, PermanentsBasis};
use crate::pedagogy::workbook::WorkbookKind;

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn target(basis: PermanentsBasis) -> Option<GatewayTarget> {
    Some(GatewayTarget {
        version: "B2027".into(),
        entity: "UA".into(),
        bu: "MED".into(),
        basis,
    })
}

fn req(kind: WorkbookKind) -> GatewayRequest {
    GatewayRequest {
        kind,
        target: target(PermanentsBasis::Cash),
    }
}

#[test]
fn a_publication_replaces_the_previous_one_and_is_reversible() {
    let mut s = demo_as("cg.groupe");
    // The demo comes with tuition fees (saved settings): start from a
    // workbook whose gateway was never set.
    let mut record = s.load_pedagogy(WorkbookKind::Statistical).unwrap().unwrap();
    record.bridge = None;
    s.store_pedagogy(&record).unwrap();
    let view = s.pedagogy_bridge(req(WorkbookKind::Statistical), T).unwrap();
    assert!(!view.saved && view.can_edit);
    // The withholding tax has no default account: the user chooses it.
    assert!(view.blocking.contains(&"unmapped".to_owned()));
    assert_eq!(
        s.pedagogy_publish(req(WorkbookKind::Statistical), T)
            .unwrap_err()
            .message_key,
        "pedagogy.bridge.errors.notSaved"
    );

    let mut settings = view.settings.clone();
    for m in &mut settings.mapping {
        if m.category == GatewayCategory::Withholding {
            m.account = Some("6161".into());
        }
    }
    s.pedagogy_bridge_save(
        GatewaySaveRequest {
            kind: WorkbookKind::Statistical,
            settings: settings.clone(),
        },
        T,
    )
    .unwrap();
    let view = s.pedagogy_bridge(req(WorkbookKind::Statistical), T).unwrap();
    assert!(view.saved && view.blocking.is_empty(), "{:?}", view.blocking);
    assert_eq!(view.range, Some(("2026-09".into(), "2027-08".into())));
    let planned: i64 = view.plan.lines.iter().map(|l| l.cents).sum();

    let first = s.pedagogy_publish(req(WorkbookKind::Statistical), T).unwrap();
    assert_eq!(first.summary.total_cents, planned, "Σ lot = Σ plan");
    assert_eq!(first.summary.replaced, 0);
    let second = s.pedagogy_publish(req(WorkbookKind::Statistical), T).unwrap();
    assert_eq!(
        second.summary.replaced, first.facts,
        "la publication précédente est remplacée"
    );
    let detail = s.import_detail(second.id, T).unwrap();
    assert!(detail
        .facts
        .iter()
        .all(|f| f.data.source_code.starts_with("PED-") && f.data.entity == "UA"));

    s.cancel_import(second.id, T).unwrap();
    let batches = s.list_imports(T).unwrap();
    let status = |id: i64| batches.iter().find(|b| b.id == id).map(|b| b.status.clone());
    assert_eq!(status(second.id).as_deref(), Some("CANCELLED"));
    assert_eq!(status(first.id).as_deref(), Some("ACTIVE"));
    let view = s.pedagogy_bridge(req(WorkbookKind::Statistical), T).unwrap();
    assert_eq!(view.publications.len(), 2);

    let journal = s.audit_page(0, 20, T).unwrap();
    let actions: Vec<&str> = journal.entries.iter().map(|e| e.action.as_str()).collect();
    for a in ["PEDAGOGY_BRIDGE_SAVED", "PEDAGOGY_PUBLISHED", "IMPORT_CANCEL"] {
        assert!(actions.contains(&a), "{a} absent du journal");
    }
}

#[test]
fn nominative_publication_follows_the_chosen_basis() {
    let mut s = demo_as("cg.groupe");
    let view = s.pedagogy_bridge(req(WorkbookKind::Nominative), T).unwrap();
    let mut settings = view.settings;
    for m in &mut settings.mapping {
        m.account.get_or_insert_with(|| "6161".into());
    }
    s.pedagogy_bridge_save(
        GatewaySaveRequest {
            kind: WorkbookKind::Nominative,
            settings,
        },
        T,
    )
    .unwrap();
    let perm = |s: &mut ProjectService, basis| -> i64 {
        let r = GatewayRequest {
            kind: WorkbookKind::Nominative,
            target: Some(GatewayTarget {
                bu: "ARC".into(),
                entity: "UB".into(),
                ..target(basis).unwrap()
            }),
        };
        let v = s.pedagogy_bridge(r, T).unwrap();
        v.plan
            .totals
            .iter()
            .find(|t| t.category == GatewayCategory::Permanents)
            .map_or(0, |t| t.cents)
    };
    let cash = perm(&mut s, PermanentsBasis::Cash);
    let valued = perm(&mut s, PermanentsBasis::Valued);
    assert!(cash > valued && valued > 0, "décaissé {cash} > valorisé {valued}");
}

#[test]
fn settings_are_checked_and_reserved_to_the_group_roles() {
    let mut s = demo_as("cg.groupe");
    let mut settings = s
        .pedagogy_bridge(req(WorkbookKind::Statistical), T)
        .unwrap()
        .settings;
    settings.calendar[1].month = settings.calendar[0].month.clone();
    let save = |s: &mut ProjectService, settings| {
        s.pedagogy_bridge_save(
            GatewaySaveRequest {
                kind: WorkbookKind::Statistical,
                settings,
            },
            T,
        )
    };
    assert_eq!(
        save(&mut s, settings.clone()).unwrap_err().message_key,
        "pedagogy.bridge.errors.calendar"
    );
    let mut bad = s
        .pedagogy_bridge(req(WorkbookKind::Statistical), T)
        .unwrap()
        .settings;
    bad.mapping[0].account = Some("9999".into());
    assert_eq!(
        save(&mut s, bad).unwrap_err().message_key,
        "pedagogy.bridge.errors.account"
    );
    // A wrong BU for the entity is refused.
    let wrong = GatewayRequest {
        kind: WorkbookKind::Statistical,
        target: Some(GatewayTarget {
            bu: "ARC".into(),
            ..target(PermanentsBasis::Cash).unwrap()
        }),
    };
    assert_eq!(
        s.pedagogy_bridge(wrong, T).unwrap_err().message_key,
        "pedagogy.bridge.errors.bu"
    );

    for login in ["direction", "auditeur", "ctrl.ua"] {
        let mut s = demo_as(login);
        assert_eq!(
            s.pedagogy_bridge(req(WorkbookKind::Statistical), T)
                .unwrap_err()
                .code,
            "FORBIDDEN",
            "{login}"
        );
    }
}

#[test]
fn the_excel_export_is_reserved_to_the_salary_roles_and_journaled() {
    let mut s = demo_as("cg.groupe");
    for kind in [WorkbookKind::Statistical, WorkbookKind::Nominative] {
        let book = s.pedagogy_export(kind, T).unwrap();
        assert!(book.sheets.len() >= 8);
        assert!(book.sheets.iter().all(|sh| !sh.rows.is_empty()), "{kind:?}");
    }
    let journal = s.audit_page(0, 20, T).unwrap();
    assert!(journal.entries.iter().any(|e| e.action == "PEDAGOGY_EXPORTED"));
    for login in ["direction", "auditeur", "ctrl.ua"] {
        let mut other = demo_as(login);
        let e = other.pedagogy_export(WorkbookKind::Nominative, T).unwrap_err();
        assert_eq!(e.code, "FORBIDDEN", "{login}");
    }
}
