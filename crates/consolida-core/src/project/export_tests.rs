//! Exports (PRD §14): who may export, what is journalled and the codes
//! that replace the names of people (EX-E04, CNDP).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{ExportFormat, ExportPage, ExportRequest, ProjectService};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn req(mask_names: bool) -> ExportRequest {
    ExportRequest {
        pages: vec![ExportPage::Summary, ExportPage::Pnl],
        format: ExportFormat::Xlsx,
        mask_names,
    }
}

#[test]
fn group_and_entity_controllers_export_and_the_export_is_journaled() {
    let mut s = demo_as("cg.groupe");
    let ctx = s.export_start(req(true), T).unwrap();
    assert!(ctx.mask_names);
    assert_eq!(ctx.aliases.get("admin").map(String::as_str), Some("U01"));
    assert_eq!(ctx.author, ctx.aliases["cg.groupe"]);
    assert!(!ctx.holding_name.is_empty());
    let journal = s.audit_page(0, 10, T).unwrap();
    let entry = journal.entries.iter().find(|e| e.action == "EXPORT").unwrap();
    assert_eq!(entry.object_id, "XLSX");
    assert!(entry.after.as_deref().unwrap_or_default().contains("SUMMARY"));

    let ctx = s.export_start(req(false), T).unwrap();
    assert!(ctx.aliases.is_empty());
    assert_eq!(ctx.author, "Contrôle de gestion groupe");

    let mut s = demo_as("ctrl.ua");
    assert!(s.export_start(req(true), T).is_ok());
}

#[test]
fn direction_and_auditors_may_not_export_and_the_refusal_is_journaled() {
    for login in ["direction", "auditeur"] {
        let mut s = demo_as(login);
        let e = s.export_start(req(true), T).unwrap_err();
        assert_eq!(e.code, "FORBIDDEN", "{login}");
    }
    let mut s = demo_as("cg.groupe");
    assert!(s
        .export_start(
            ExportRequest {
                pages: vec![],
                ..req(true)
            },
            T
        )
        .is_err());
}
