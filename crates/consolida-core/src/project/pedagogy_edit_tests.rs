//! Hypotheses changed in the application (EX-PE71) and switch of a program
//! to the nominative method (EX-PE02).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{PedagogyCompareRequest, PedagogySwitchRequest, PedagogyUpdateRequest, ProjectService};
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

fn overview(s: &mut ProjectService) -> super::service::PedagogyOverview {
    s.pedagogy_overview(
        NomFilter {
            year: None,
            semester: None,
        },
        T,
    )
    .unwrap()
}

#[test]
fn curricula_are_compared_by_every_reader_and_unknown_names_are_refused() {
    // A reader without salary rights sees the aggregates of the comparator.
    let mut s = demo_as("direction");
    let stat = overview(&mut s).statistical.unwrap();
    let (program, list) = stat.curricula.iter().find(|(_, l)| l.len() > 2).unwrap();
    assert!(list.contains(&"Nouveau 2027".to_owned()));
    let c = s
        .pedagogy_compare(
            PedagogyCompareRequest {
                program: program.clone(),
                a: "Nouveau".into(),
                b: "Nouveau 2027".into(),
            },
            T,
        )
        .unwrap();
    assert!(!c.common_levels.is_empty());
    assert_ne!(c.common_a.variable_cost, c.common_b.variable_cost);
    let refused = s.pedagogy_compare(
        PedagogyCompareRequest {
            program: program.clone(),
            a: "Nouveau".into(),
            b: "Inconnu".into(),
        },
        T,
    );
    assert!(refused.is_err());
}

#[test]
fn a_new_variant_appears_side_by_side_with_the_active_scenario() {
    let mut s = demo_as("cg.groupe");
    assert_eq!(overview(&mut s).statistical.unwrap().scenarios.len(), 2);
    let mut model = s
        .pedagogy_model(WorkbookKind::Statistical, T)
        .unwrap()
        .stat
        .unwrap();
    let mut low = model.scenario.clone();
    low.code = "Bas".into();
    low.headcount_var_ppm = -100_000;
    model.variants.push(low);
    s.pedagogy_update(
        PedagogyUpdateRequest {
            kind: WorkbookKind::Statistical,
            stat: Some(model.clone()),
            nominal: None,
        },
        T,
    )
    .unwrap();
    let scenarios = overview(&mut s).statistical.unwrap().scenarios;
    assert_eq!(scenarios.len(), 3);
    assert!(scenarios[0].active);
    assert!(scenarios[2].pole.headcount < scenarios[0].pole.headcount);
    // Two scenarios with the same name are refused.
    let mut dup = model;
    let again = dup.variants[0].clone();
    dup.variants.push(again);
    let refused = s.pedagogy_update(
        PedagogyUpdateRequest {
            kind: WorkbookKind::Statistical,
            stat: Some(dup),
            nominal: None,
        },
        T,
    );
    assert!(refused.is_err());
}
