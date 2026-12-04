//! Pedagogical budget in the demo project: every reader of the dashboards
//! sees the aggregates, only the group roles see the detail by teacher and
//! import a workbook (law 09-08), and an import is journalled.

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{PedagogyImportRequest, ProjectService};
use crate::pedagogy::nominal_report::NomFilter;
use crate::pedagogy::workbook::{Sheets, WorkbookKind};

const T: i64 = 1_798_761_600_000;

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

#[test]
fn group_roles_see_the_detail_by_teacher() {
    let mut s = demo_as("cg.groupe");
    let o = s.pedagogy_overview(NomFilter::default(), T).unwrap();
    assert!(o.can_import && o.can_see_salaries);
    let stat = o.statistical.expect("statistical workbook");
    assert!(stat.report.programs.len() == 3);
    let nom = o.nominal.expect("nominative workbook");
    assert_eq!(nom.permanents.len(), 4);
    assert!(!nom.vacataires.is_empty());
    assert_eq!(nom.semesters, vec![1, 2, 3, 4]);
    // The filtered dashboard keeps the year-1 lines only.
    let y1 = s
        .pedagogy_overview(
            NomFilter {
                year: Some(1),
                semester: None,
            },
            T,
        )
        .unwrap()
        .nominal
        .unwrap();
    assert!(y1.dashboard.cash.hours < nom.dashboard.cash.hours);
    assert_eq!(y1.dashboard.cash.students, 48);
}

#[test]
fn other_readers_see_aggregates_only_and_cannot_import() {
    for login in ["direction", "auditeur", "ctrl.ua"] {
        let mut s = demo_as(login);
        let o = s.pedagogy_overview(NomFilter::default(), T).unwrap();
        assert!(!o.can_import && !o.can_see_salaries, "{login}");
        let nom = o.nominal.unwrap();
        assert!(nom.permanents.is_empty() && nom.vacataires.is_empty(), "{login}");
        assert!(nom.dashboard.cash.cost > 0);
        let req = PedagogyImportRequest {
            file_name: "x.xlsx".into(),
            sheets: Sheets::new(),
        };
        assert_eq!(
            s.pedagogy_import(req, T).unwrap_err().code,
            "FORBIDDEN",
            "{login}"
        );
        assert_eq!(
            s.pedagogy_remove(WorkbookKind::Nominative, T).unwrap_err().code,
            "FORBIDDEN"
        );
    }
}

#[test]
fn import_checks_the_layout_and_the_size_then_is_journalled() {
    let mut s = demo_as("admin");
    let mut sheets = Sheets::new();
    sheets.insert("Feuil1".into(), vec![vec!["a".into()]]);
    let bad = s.pedagogy_import(
        PedagogyImportRequest {
            file_name: "inconnu.xlsx".into(),
            sheets: sheets.clone(),
        },
        T,
    );
    assert_eq!(bad.unwrap_err().message_key, "pedagogy.errors.unknownLayout");
    sheets.insert("Énorme".into(), vec![vec![String::new(); 10]; 6_000]);
    let big = s.pedagogy_import(
        PedagogyImportRequest {
            file_name: "gros.xlsx".into(),
            sheets,
        },
        T,
    );
    assert_eq!(big.unwrap_err().message_key, "pedagogy.errors.tooLarge");

    s.pedagogy_remove(WorkbookKind::Statistical, T).unwrap();
    let o = s.pedagogy_overview(NomFilter::default(), T).unwrap();
    assert!(o.statistical.is_none() && o.nominal.is_some());
    let journal = s.audit_page(0, 20, T).unwrap();
    assert!(journal.entries.iter().any(|e| e.action == "PEDAGOGY_REMOVED"));
}
