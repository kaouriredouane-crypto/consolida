//! IFRS restatements through the service (v1.9.1).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    EmployeeSaveRequest, IfrsAction, IfrsDecideRequest, IfrsStatus, IfrsView, LeaseSaveRequest,
    ProjectService, RegisterKey, StageRequest, StatementsRequest,
};
use crate::ifrs::{Basis, Employee, Frequency, Lease, Standard};
use crate::import::table::TableKind;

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

fn item<'v>(v: &'v IfrsView, entity: &str, standard: Standard) -> &'v super::service::IfrsItem {
    v.items
        .iter()
        .find(|i| i.proposal.entity == entity && i.proposal.standard == standard)
        .unwrap_or_else(|| panic!("{entity} {standard:?}"))
}

fn decide(
    s: &mut ProjectService,
    v: &IfrsView,
    entity: &str,
    standard: Standard,
    action: IfrsAction,
    reason: &str,
) -> Result<(), String> {
    let fingerprint = item(v, entity, standard).proposal.fingerprint.clone();
    s.ifrs_decide(
        IfrsDecideRequest {
            version: "R2027".into(),
            period: None,
            entity: entity.into(),
            standard,
            fingerprint,
            action,
            reason: reason.into(),
        },
        T,
    )
    .map_err(|e| e.message_key)
}

fn stage(s: &mut ProjectService, rows: &[Vec<&str>]) {
    s.stage_import(
        StageRequest {
            file_name: "registre.xlsx".into(),
            file_sha256: "cd".repeat(32),
            sheet: "Registre".into(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
                .collect(),
        },
        T,
    )
    .unwrap();
}

#[test]
fn the_demo_proposes_every_standard_balanced_and_cited() {
    let mut s = demo_as("cg.groupe");
    let v = s.ifrs(req(), T).unwrap();
    assert!(v.opening_period.is_some(), "{:?}", v.warnings);
    assert_eq!(item(&v, "UA", Standard::Ifrs16).proposal.basis, Basis::Register);
    assert_eq!(item(&v, "CC", Standard::Ifrs16).proposal.basis, Basis::Register);
    // The school and the holding have rents but no contract.
    assert_eq!(item(&v, "UB", Standard::Ifrs16).proposal.basis, Basis::Estimate);
    assert!(v
        .warnings
        .iter()
        .any(|w| w.key == "leaseEstimate" && w.value == "UB"));
    assert_eq!(item(&v, "UB", Standard::Ias38).proposal.basis, Basis::Balances);
    for e in ["HO", "UA", "UB", "CC"] {
        assert_eq!(item(&v, e, Standard::Ias19).proposal.basis, Basis::Census);
        assert_eq!(item(&v, e, Standard::Ias12).proposal.basis, Basis::Restatements);
    }
    for i in &v.items {
        let p = &i.proposal;
        assert_eq!(p.lines.iter().map(|l| l.cents).sum::<i64>(), 0, "{p:?}");
        assert!(!p.paragraphs.is_empty());
        assert_eq!(i.status, IfrsStatus::Proposed);
    }
    assert_eq!(v.totals.proposed as usize, v.items.len());
    assert!(v.can_decide && v.can_edit_staff && v.can_edit_settings);
    assert_eq!(v.employees.len(), 12);
    assert_eq!(v.leases.len(), 3);
    assert!(v.leases.iter().all(|l| l.figures.is_some()));
}

#[test]
fn group_roles_validate_and_reject_with_a_reason_and_a_journal() {
    let mut s = demo_as("cg.groupe");
    let v = s.ifrs(req(), T).unwrap();
    let tax_before = item(&v, "UB", Standard::Ias12).proposal.clone();
    decide(&mut s, &v, "UA", Standard::Ifrs16, IfrsAction::Validate, "").unwrap();
    assert_eq!(
        decide(&mut s, &v, "UB", Standard::Ias38, IfrsAction::Reject, "  ").unwrap_err(),
        "ifrs.errors.reason"
    );
    decide(
        &mut s,
        &v,
        "UB",
        Standard::Ias38,
        IfrsAction::Reject,
        "Non significatif",
    )
    .unwrap();
    let v = s.ifrs(req(), T).unwrap();
    let ua = item(&v, "UA", Standard::Ifrs16);
    assert_eq!(ua.status, IfrsStatus::Validated);
    assert_eq!(ua.decided_by.as_deref(), Some("cg.groupe"));
    let ub = item(&v, "UB", Standard::Ias38);
    assert_eq!(ub.status, IfrsStatus::Rejected);
    assert_eq!(ub.reason.as_deref(), Some("Non significatif"));
    // A rejected restatement bears no deferred tax.
    assert_ne!(
        item(&v, "UB", Standard::Ias12).proposal.fingerprint,
        tax_before.fingerprint
    );
    assert_eq!((v.totals.validated, v.totals.rejected), (1, 1));
    assert_eq!(v.totals.validated_result, ua.proposal.result);
    // A stale fingerprint is refused.
    let e = s
        .ifrs_decide(
            IfrsDecideRequest {
                version: "R2027".into(),
                period: None,
                entity: "CC".into(),
                standard: Standard::Ifrs16,
                fingerprint: "old".into(),
                action: IfrsAction::Validate,
                reason: String::new(),
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "ifrs.errors.stale");
    decide(&mut s, &v, "UA", Standard::Ifrs16, IfrsAction::Reset, "").unwrap();
    let v = s.ifrs(req(), T).unwrap();
    assert_eq!(item(&v, "UA", Standard::Ifrs16).status, IfrsStatus::Proposed);
    let actions: Vec<String> = s
        .audit_page(0, 10, T)
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert_eq!(actions.iter().filter(|a| *a == "IFRS_DECISION").count(), 3);
}

#[test]
fn a_changed_register_brings_a_validated_proposal_back() {
    let mut s = demo_as("admin");
    let v = s.ifrs(req(), T).unwrap();
    decide(&mut s, &v, "CC", Standard::Ifrs16, IfrsAction::Validate, "").unwrap();
    let mut lease = v
        .leases
        .iter()
        .find(|l| l.lease.entity == "CC")
        .unwrap()
        .lease
        .clone();
    lease.payment_cents += 1_000_000;
    s.lease_save(
        LeaseSaveRequest {
            previous: Some(RegisterKey {
                entity: "CC".into(),
                code: lease.code.clone(),
            }),
            lease,
        },
        T,
    )
    .unwrap();
    let v = s.ifrs(req(), T).unwrap();
    let cc = item(&v, "CC", Standard::Ifrs16);
    assert_eq!(cc.status, IfrsStatus::Proposed);
    assert!(cc.changed);
}

#[test]
fn entity_controllers_see_their_entity_without_the_salaries() {
    let mut s = demo_as("ctrl.ua");
    let v = s.ifrs(req(), T).unwrap();
    assert!(
        v.items.iter().all(|i| i.proposal.entity == "UA"),
        "{:?}",
        v.entities
    );
    assert!(!v.can_decide && !v.can_edit_staff && !v.can_edit_settings);
    assert!(v.employees.is_empty());
    assert_eq!(v.staff.iter().map(|c| c.count).sum::<u32>(), 4);
    assert_eq!(v.lease_entities, vec!["UA".to_owned()]);
    assert!(decide(&mut s, &v, "UA", Standard::Ias19, IfrsAction::Validate, "").is_err());
    // It may keep the contracts of its entity, not the census.
    let lease = Lease {
        entity: "UA".into(),
        code: "BAIL-ANNEXE".into(),
        label: "Annexe".into(),
        start: "2026-09-01".into(),
        months: 36,
        payment_cents: 5_000_000,
        frequency: Frequency::Monthly,
        advance: true,
        rate_bps: 600,
    };
    s.lease_save(
        LeaseSaveRequest {
            previous: None,
            lease: lease.clone(),
        },
        T,
    )
    .unwrap();
    let other = Lease {
        entity: "CC".into(),
        ..lease
    };
    assert!(s
        .lease_save(
            LeaseSaveRequest {
                previous: None,
                lease: other
            },
            T
        )
        .is_err());
    let employee = Employee {
        entity: "UA".into(),
        code: "S-U09".into(),
        birth: "1990-01-01".into(),
        hire: "2020-01-01".into(),
        salary_cents: 1_000_000,
    };
    assert!(s
        .employee_save(
            EmployeeSaveRequest {
                previous: None,
                employee
            },
            T
        )
        .is_err());
}

#[test]
fn the_census_is_journaled_without_dates_or_salaries() {
    let mut s = demo_as("admin");
    let employee = Employee {
        entity: "HO".into(),
        code: "S-H09".into(),
        birth: "1985-02-03".into(),
        hire: "2015-04-05".into(),
        salary_cents: 3_456_700,
    };
    s.employee_save(
        EmployeeSaveRequest {
            previous: None,
            employee,
        },
        T,
    )
    .unwrap();
    let page = s.audit_page(0, 5, T).unwrap();
    let entry = page
        .entries
        .iter()
        .find(|e| e.action == "IFRS_EMPLOYEE_SAVE")
        .unwrap();
    let text = format!("{entry:?}");
    assert!(
        !text.contains("3456700") && !text.contains("1985-02-03"),
        "{text}"
    );
    s.employee_delete(
        RegisterKey {
            entity: "HO".into(),
            code: "S-H09".into(),
        },
        T,
    )
    .unwrap();
}

#[test]
fn leases_and_the_census_are_imported_from_sheets() {
    let mut s = demo_as("admin");
    stage(
        &mut s,
        &[
            vec![
                "Entité",
                "Contrat",
                "Libellé",
                "Date de début",
                "Durée (mois)",
                "Loyer",
                "Périodicité",
                "Terme à échoir",
                "Taux",
            ],
            vec![
                "ub",
                "BAIL-RABAT",
                "Locaux de Rabat",
                "01/09/2024",
                "72",
                "120 000",
                "mensuel",
                "oui",
                "6,5 %",
            ],
            vec![
                "HO",
                "BAIL-SIEGE",
                "",
                "2025-01-01",
                "5 ans",
                "90 000",
                "trimestriel",
                "échu",
                "6",
            ],
            vec!["ZZ", "X", "", "2025-01-01", "12", "1", "", "", "6"],
        ],
    );
    let cfg = s.analyze_table(TableKind::Leases, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!((check.created, check.errors), (2, 1), "{:?}", check.rows);
    assert_eq!(
        check.rows[0].error.as_deref(),
        Some("import.issues.unknownEntity")
    );
    stage(
        &mut s,
        &[
            vec![
                "Entité",
                "Contrat",
                "Date de début",
                "Durée",
                "Loyer",
                "Périodicité",
                "Taux",
            ],
            vec!["UB", "BAIL-RABAT", "01/09/2024", "72", "120 000", "M", "6,5"],
            vec!["UA", "BAIL-CAMPUS", "2022-09-01", "144", "950 000", "", "6"],
        ],
    );
    let cfg = s.analyze_table(TableKind::Leases, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!(
        (check.created, check.updated, check.errors),
        (1, 1, 0),
        "{:?}",
        check.rows
    );
    assert_eq!(s.commit_table(&cfg, T).unwrap().batch.kind, "LEASES");
    let v = s.ifrs(req(), T).unwrap();
    assert_eq!(item(&v, "UB", Standard::Ifrs16).proposal.basis, Basis::Register);
    let ub = v.leases.iter().find(|l| l.lease.code == "BAIL-RABAT").unwrap();
    assert_eq!(
        (ub.lease.months, ub.lease.rate_bps, ub.lease.advance),
        (72, 650, true)
    );

    stage(
        &mut s,
        &[
            vec![
                "Matricule",
                "Entité",
                "Date de naissance",
                "Date d'embauche",
                "Salaire brut mensuel",
            ],
            vec!["S-B03", "UB", "12/05/1980", "01/10/2015", "21 500"],
            vec!["S-B04", "UB", "1992-13-01", "2019-01-01", "9 000"],
        ],
    );
    let cfg = s.analyze_table(TableKind::Employees, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!((check.created, check.errors), (1, 1), "{:?}", check.rows);
    assert_eq!(check.rows[0].error.as_deref(), Some("ifrs.errors.date"));
}

#[test]
fn only_salary_roles_import_the_census() {
    let mut s = demo_as("ctrl.ua");
    stage(&mut s, &[vec!["Matricule", "Entité"], vec!["S-U09", "UA"]]);
    assert_eq!(
        s.analyze_table(TableKind::Employees, T).unwrap_err().code,
        "FORBIDDEN"
    );
    assert!(s.analyze_table(TableKind::Leases, T).is_ok());
}
