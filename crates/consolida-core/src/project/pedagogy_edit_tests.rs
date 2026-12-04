//! Hypotheses changed in the application (EX-PE71) and switch of a program
//! to the nominative method (EX-PE02).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{PedagogySwitchRequest, PedagogyUpdateRequest, ProjectService};
use crate::pedagogy::nominal_report::NomFilter;
use crate::pedagogy::workbook::WorkbookKind;

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn full_cost(s: &mut ProjectService) -> i64 {
    let o = s
        .pedagogy_overview(
            NomFilter {
                year: None,
                semester: None,
            },
            T,
        )
        .unwrap();
    let rep = o.statistical.unwrap().report;
    rep.programs
        .iter()
        .find(|p| p.program.is_none())
        .unwrap()
        .indicators
        .full_cost
}

#[test]
fn a_changed_headcount_changes_the_budget_and_is_journaled_without_figures() {
    let mut s = demo_as("cg.groupe");
    let before = full_cost(&mut s);
    let view = s.pedagogy_model(WorkbookKind::Statistical, T).unwrap();
    assert!(view.can_edit);
    let mut model = view.stat.unwrap();
    model.cohorts[0].headcount += 40;
    s.pedagogy_update(
        PedagogyUpdateRequest {
            kind: WorkbookKind::Statistical,
            stat: Some(model),
            nominal: None,
        },
        T,
    )
    .unwrap();
    assert_ne!(full_cost(&mut s), before);
    let o = s
        .pedagogy_overview(
            NomFilter {
                year: None,
                semester: None,
            },
            T,
        )
        .unwrap();
    let source = o.statistical.unwrap().source;
    assert_eq!(source.edited_by.as_deref(), Some("cg.groupe"));
    assert!(source.concordance.is_none());
    let journal = s.audit_page(0, 10, T).unwrap();
    let entry = journal
        .entries
        .iter()
        .find(|e| e.action == "PEDAGOGY_EDITED")
        .unwrap();
    let after = entry.after.as_deref().unwrap_or_default();
    assert!(after.contains("headcounts"), "{after}");
    assert!(!after.contains("payroll"), "{after}");
}

#[test]
fn invalid_hypotheses_and_other_roles_are_refused() {
    let mut s = demo_as("cg.groupe");
    let mut model = s
        .pedagogy_model(WorkbookKind::Nominative, T)
        .unwrap()
        .nominal
        .unwrap();
    model.assignments[0].hours = -1;
    let e = s
        .pedagogy_update(
            PedagogyUpdateRequest {
                kind: WorkbookKind::Nominative,
                stat: None,
                nominal: Some(model),
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "pedagogy.edit.errors.negative");
    for login in ["direction", "auditeur", "ctrl.ua"] {
        let mut other = demo_as(login);
        assert_eq!(
            other
                .pedagogy_model(WorkbookKind::Statistical, T)
                .unwrap_err()
                .code,
            "FORBIDDEN",
            "{login}"
        );
    }
}

#[test]
fn a_program_switches_to_the_nominative_method() {
    let mut s = demo_as("cg.groupe");
    let program = s
        .pedagogy_model(WorkbookKind::Statistical, T)
        .unwrap()
        .stat
        .unwrap()
        .programs[0]
        .code
        .clone();
    let report = s
        .pedagogy_switch(
            PedagogySwitchRequest {
                program: program.clone(),
                start: "2026-10".into(),
            },
            T,
        )
        .unwrap();
    assert!(report.lines > 0);
    let nominal = s
        .pedagogy_model(WorkbookKind::Nominative, T)
        .unwrap()
        .nominal
        .unwrap();
    assert_eq!(i64::try_from(nominal.assignments.len()).unwrap(), report.lines);
    assert!(nominal.assignments.iter().all(|a| a.teacher.is_empty()));
    let o = s
        .pedagogy_overview(
            NomFilter {
                year: None,
                semester: None,
            },
            T,
        )
        .unwrap();
    assert!(o.nominal.unwrap().source.file_name.ends_with(&program));
    let e = s
        .pedagogy_switch(
            PedagogySwitchRequest {
                program: "XXX".into(),
                start: "2026-10".into(),
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "pedagogy.edit.errors.program");
}
