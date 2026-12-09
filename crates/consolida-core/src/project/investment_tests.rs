//! Investment budget through the service (v1.7.1).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    GlobalBudgetRequest, InvestmentKey, InvestmentSaveRequest, InvestmentsRequest, InvestmentsView,
    PlanHorizon, ProjectService, StageRequest, TreasuryPlanRequest, INVESTMENT_SHEET,
};
use crate::assets::investment::{Investment, Payment};
use crate::assets::Method;
use crate::import::table::TableKind;

const T: i64 = 1_798_761_600_000;

fn req(entity: &str) -> InvestmentsRequest {
    InvestmentsRequest {
        version: "B2027".into(),
        entity: entity.into(),
    }
}

fn demo_as(login: &str) -> ProjectService {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login(login, DEMO_PASSWORD, T).unwrap();
    s
}

fn project(code: &str) -> Investment {
    Investment {
        version: "B2027".into(),
        entity: "UA".into(),
        code: code.into(),
        label: "Véhicule de service".into(),
        account: "2340".into(),
        in_service: "2027-07-01".into(),
        cost: 24_000_000,
        life_months: 60,
        method: Method::Linear,
        vat_bps: Some(1_000),
        schedule: vec![
            Payment {
                period: "2027-06".into(),
                bps: 5_000,
            },
            Payment {
                period: "2027-07".into(),
                bps: 5_000,
            },
        ],
    }
}

fn computed(v: &InvestmentsView, account: &str) -> Vec<i64> {
    let d = v.dotations.iter().find(|d| d.account == account).unwrap();
    d.register.iter().zip(&d.projects).map(|(r, p)| r + p).collect()
}

#[test]
fn projects_are_paid_and_depreciated_over_the_fiscal_year() {
    let mut s = open_demo(T).unwrap();
    let v = s.investments(req("UA"), T).unwrap();
    assert_eq!(v.months.first().map(String::as_str), Some("2026-09"));
    assert_eq!(v.months.len(), 12);
    assert_eq!(v.projects.len(), 2);
    for p in &v.projects {
        assert_eq!(p.payments.iter().map(|c| c.net).sum::<i64>(), p.investment.cost);
        assert_eq!(p.vat_bps, v.entity_vat_bps);
        let vat: i64 = p.payments.iter().map(|c| c.vat).sum();
        assert_eq!(
            vat,
            crate::assets::investment::share(p.investment.cost, p.vat_bps)
        );
        assert!(p.dotation > 0);
        assert_eq!(p.dotation_account.as_deref(), Some("6193"));
    }
    // The extension is paid over three months, the equipment in May.
    let ext = v
        .projects
        .iter()
        .find(|p| p.investment.code == "UA-INV-01")
        .unwrap();
    assert_eq!(ext.payments.len(), 3);
    let it = v
        .projects
        .iter()
        .find(|p| p.investment.code == "UA-INV-02")
        .unwrap();
    assert_eq!(it.payments[0].period, "2027-05");
    // Register + projects; the demo budget already holds a 6193.
    let d = v.dotations.iter().find(|d| d.account == "6193").unwrap();
    assert!(d.register.iter().sum::<i64>() > 0);
    assert_eq!(
        d.projects.iter().sum::<i64>(),
        v.projects.iter().map(|p| p.dotation).sum::<i64>()
    );
    assert!(d.other.iter().sum::<i64>() > 0);
    assert!(d.published.iter().all(|x| *x == 0));
    assert!(v.stale && v.published_at.is_none());
    // No depreciation before the projects are put in service.
    assert_eq!(d.projects[..8].iter().sum::<i64>(), 0);
}

#[test]
fn publishing_writes_the_depreciation_to_the_version_once() {
    let mut s = open_demo(T).unwrap();
    let v = s.investment_publish(req("UA"), T).unwrap();
    assert!(!v.stale && v.published_at.is_some());
    let d = v.dotations.iter().find(|d| d.account == "6193").unwrap();
    assert_eq!(d.published, computed(&v, "6193"));
    // Published again: replaced, not added.
    let again = s.investment_publish(req("UA"), T + 1).unwrap();
    assert_eq!(
        again
            .dotations
            .iter()
            .find(|d| d.account == "6193")
            .unwrap()
            .published,
        d.published
    );
    // Each fact is traceable to its asset or project.
    let facts = s.repository_mut().active_facts("AMOUNTS", "B2027").unwrap();
    let batches = s.repository_mut().batches().unwrap();
    let ours: Vec<i64> = batches
        .iter()
        .filter(|b| b.sheet == INVESTMENT_SHEET && b.status == "ACTIVE")
        .map(|b| b.id)
        .collect();
    let mine: Vec<_> = facts.iter().filter(|f| ours.contains(&f.batch)).collect();
    assert!(mine.iter().any(|f| f.data.source_code == "UA-INV-01"));
    assert!(mine.iter().any(|f| f.data.source_code == "UA-BAT-01"));
    assert!(mine
        .iter()
        .all(|f| f.data.bu == crate::import::unallocated_bu("UA")));
    // The global budget shows it locked, among the imports.
    let g = s
        .global_budget(
            GlobalBudgetRequest {
                version: "B2027".into(),
                entity: "UA".into(),
                reference: Some(String::new()),
            },
            T,
        )
        .unwrap();
    let row = g.rows.iter().find(|r| r.account == "6193").unwrap();
    let expected: Vec<i64> = d.published.iter().zip(&d.other).map(|(p, o)| p + o).collect();
    assert_eq!(row.imported, expected);
    // A new project makes the publication stale.
    s.investment_save(
        InvestmentSaveRequest {
            investment: project("UA-VEH-01"),
            previous_code: None,
        },
        T,
    )
    .unwrap();
    assert!(s.investments(req("UA"), T).unwrap().stale);
    let actions: Vec<String> = s
        .audit_page(0, 20, T)
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert!(actions.contains(&"INVESTMENT_PUBLISH".to_owned()));
    assert!(actions.contains(&"INVESTMENT".to_owned()));
}

#[test]
fn a_project_is_entered_renamed_checked_and_removed() {
    let mut s = open_demo(T).unwrap();
    let save = |s: &mut ProjectService, i: Investment, previous: Option<&str>| {
        s.investment_save(
            InvestmentSaveRequest {
                investment: i,
                previous_code: previous.map(Into::into),
            },
            T,
        )
    };
    save(&mut s, project("UA-VEH-01"), None).unwrap();
    assert!(save(&mut s, project("UA-VEH-01"), None).is_err());
    let mut bad = project("UA-VEH-09");
    bad.schedule[0].bps = 4_000;
    let e = save(&mut s, bad, None).unwrap_err();
    assert_eq!(e.message_key, "investments.errors.scheduleTotal");
    let mut actual = project("UA-VEH-09");
    actual.version = "R2027".into();
    assert!(save(&mut s, actual, None).is_err());
    save(&mut s, project("UA-VEH-02"), Some("UA-VEH-01")).unwrap();
    let v = s.investments(req("UA"), T).unwrap();
    let row = v
        .projects
        .iter()
        .find(|p| p.investment.code == "UA-VEH-02")
        .unwrap();
    assert_eq!(row.vat_bps, 1_000);
    assert_eq!(row.payments[0].net, 12_000_000);
    assert_eq!(row.payments[0].vat, 1_200_000);
    assert!(!v.projects.iter().any(|p| p.investment.code == "UA-VEH-01"));
    s.investment_delete(
        InvestmentKey {
            version: "B2027".into(),
            entity: "UA".into(),
            code: "UA-VEH-02".into(),
        },
        T,
    )
    .unwrap();
    assert_eq!(s.investments(req("UA"), T).unwrap().projects.len(), 2);
    // A locked version takes no change.
    s.lock_for_tests("B2027");
    assert!(save(&mut s, project("UA-VEH-03"), None).is_err());
    assert!(s.investment_publish(req("UA"), T).is_err());
    assert!(!s.investments(req("UA"), T).unwrap().can_edit);
}

#[test]
fn the_cash_plan_pays_the_projects_with_their_vat() {
    let mut s = open_demo(T).unwrap();
    let v = s.investments(req("UA"), T).unwrap();
    let plan = s
        .treasury_plan(
            TreasuryPlanRequest {
                version: "R2027".into(),
                period: None,
                source: None,
                horizon: PlanHorizon::Months12,
                entity: Some("UA".into()),
            },
            T,
        )
        .unwrap();
    let line = |key: &str| {
        plan.lines
            .iter()
            .find(|l| l.key == key)
            .map(|l| l.values.clone())
            .unwrap()
    };
    let paid = line("budgetedInvestments");
    // Months after the 2027-03 closing: April is the first.
    let april: i64 = v
        .projects
        .iter()
        .flat_map(|p| &p.payments)
        .filter(|c| c.period == "2027-04")
        .map(|c| c.net + c.vat)
        .sum();
    assert!(april > 0);
    assert_eq!(paid[0], -april);
    let total: i64 = v
        .projects
        .iter()
        .flat_map(|p| &p.payments)
        .map(|c| c.net + c.vat)
        .sum();
    assert_eq!(paid.iter().sum::<i64>(), -total);
}

#[test]
fn roles_and_the_excel_import() {
    let mut d = demo_as("direction");
    let v = d.investments(req("UA"), T).unwrap();
    assert!(!v.can_edit && !v.projects.is_empty());
    assert!(d.investment_publish(req("UA"), T).is_err());

    let mut s = demo_as("ctrl.ua");
    assert!(s.investments(req("CC"), T).is_err());
    let mut foreign = project("CC-VEH-01");
    foreign.entity = "CC".into();
    assert!(s
        .investment_save(
            InvestmentSaveRequest {
                investment: foreign,
                previous_code: None
            },
            T
        )
        .is_err());

    let rows = [
        vec![
            "Version",
            "Entité",
            "Code",
            "Libellé",
            "Compte",
            "Mise en service",
            "Montant HT",
            "Durée",
            "TVA",
            "Échéancier",
        ],
        vec![
            "B2027",
            "UA",
            "UA-LAB-01",
            "Laboratoire",
            "2332",
            "01/07/2027",
            "500000",
            "10",
            "20 %",
            "06/2027 : 50 ; 07/2027 : 50",
        ],
        vec![
            "B2027",
            "UA",
            "UA-INV-01",
            "Extension (révisée)",
            "2321",
            "01/06/2027",
            "1200000",
            "25",
            "",
            "",
        ],
    ];
    s.stage_import(
        StageRequest {
            file_name: "investissements.xlsx".into(),
            file_sha256: "ab".repeat(32),
            sheet: "Projets".into(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
                .collect(),
        },
        T,
    )
    .unwrap();
    let cfg = s.analyze_table(TableKind::Investments, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!(
        (check.created, check.updated, check.errors),
        (1, 1, 0),
        "{:?}",
        check.rows
    );
    let done = s.commit_table(&cfg, T).unwrap();
    assert_eq!(done.batch.kind, "INVESTMENTS");
    let v = s.investments(req("UA"), T).unwrap();
    let lab = v
        .projects
        .iter()
        .find(|p| p.investment.code == "UA-LAB-01")
        .unwrap();
    assert_eq!(lab.investment.cost, 50_000_000);
    assert_eq!(lab.investment.schedule.len(), 2);
    assert_eq!(lab.vat_bps, 2_000);
    let ext = v
        .projects
        .iter()
        .find(|p| p.investment.code == "UA-INV-01")
        .unwrap();
    assert!(ext.investment.schedule.is_empty());

    // A row on another entity, or a wrong schedule, blocks the sheet.
    let bad = [
        vec![
            "Version",
            "Entité",
            "Code",
            "Libellé",
            "Compte",
            "Mise en service",
            "Montant HT",
            "Durée",
            "Échéancier",
        ],
        vec![
            "B2027",
            "UA",
            "UA-LAB-02",
            "Labo",
            "2332",
            "01/07/2027",
            "1000",
            "10",
            "06/2027 : 60",
        ],
        vec![
            "B2027",
            "CC",
            "CC-LAB-01",
            "Labo",
            "2332",
            "01/07/2027",
            "1000",
            "10",
            "",
        ],
    ];
    s.stage_import(
        StageRequest {
            file_name: "investissements.xlsx".into(),
            file_sha256: "cd".repeat(32),
            sheet: "Projets".into(),
            rows: bad
                .iter()
                .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
                .collect(),
        },
        T,
    )
    .unwrap();
    let cfg = s.analyze_table(TableKind::Investments, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!(check.errors, 2);
    let keys: Vec<String> = check.rows.iter().filter_map(|r| r.error.clone()).collect();
    assert!(keys.contains(&"investments.errors.scheduleTotal".to_owned()));
    assert!(keys.contains(&"import.issues.outOfScope".to_owned()));
}
