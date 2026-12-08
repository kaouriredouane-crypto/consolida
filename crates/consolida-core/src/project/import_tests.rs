//! Imports through the project service: staging, checks, batches,
//! replacement, cancellation, locked versions and scopes (phase 2).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{CommitRequest, ProjectService, StageRequest};
use super::settings::Version;
use crate::audit;
use crate::import::ImportConfig;

const T: i64 = 1_798_761_600_000;
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn sheet(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
        .collect()
}

fn budget_ua() -> Vec<Vec<String>> {
    sheet(&[
        &["Budget 2027 — Université Atlas"],
        &["Compte", "Libellé", "Janv", "Févr", "Mars"],
        &[
            "711100",
            "Frais de scolarité",
            "1 000 000",
            "1 000 000",
            "1 000 000",
        ],
        &["613100", "Loyer du campus", "(50 000)", "50 000,00", "50 000 DH"],
        &["617150", "Salaires enseignants", "300 000", "300 000", "300 000"],
    ])
}

/// Stages a sheet and returns the detected configuration for UA / MED.
fn stage(s: &mut ProjectService, rows: Vec<Vec<String>>, sha: &str) -> ImportConfig {
    let staged = s
        .stage_import(
            StageRequest {
                file_name: "budget-ua.xlsx".into(),
                file_sha256: sha.into(),
                sheet: "Budget".into(),
                rows,
            },
            T,
        )
        .unwrap();
    let a = staged.analysis;
    ImportConfig {
        target: Default::default(),
        header_row: a.header_row,
        first_row: a.first_row,
        last_row: a.last_row,
        columns: a.columns,
        start_period: "2027-01".into(),
        entity: Some("UA".into()),
        bu: Some("MED".into()),
        version: Some("B2027".into()),
    }
}

/// Active facts of the batches imported by the test (the demo project
/// also holds its own demo batches).
fn own(s: &mut ProjectService, kind: &str, version: &str) -> Vec<crate::project::data::Fact> {
    let demo: Vec<i64> = s
        .repository_mut()
        .batches()
        .unwrap()
        .iter()
        .filter(|b| b.file_name.contains("démonstration"))
        .map(|b| b.id)
        .collect();
    s.repository_mut()
        .active_facts(kind, version)
        .unwrap()
        .into_iter()
        .filter(|f| !demo.contains(&f.batch))
        .collect()
}

/// Demo facts that a REPLACE of UA / MED in `period` also replaces.
fn demo_facts_of(s: &mut ProjectService, kind: &str, period: &str) -> u32 {
    let own: Vec<i64> = own(s, kind, "B2027").iter().map(|f| f.id).collect();
    s.repository_mut()
        .active_facts(kind, "B2027")
        .unwrap()
        .iter()
        .filter(|f| !own.contains(&f.id))
        .filter(|f| f.data.entity == "UA" && f.data.bu == "MED" && f.data.period == period)
        .count() as u32
}

fn commit(s: &mut ProjectService, config: ImportConfig, mode: &str) -> crate::project::data::ImportBatch {
    s.commit_import(
        CommitRequest {
            config,
            mode: mode.into(),
        },
        T,
    )
    .unwrap()
}

#[test]
fn a_batch_is_written_traced_and_journaled() {
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, budget_ua(), SHA);
    let check = s.check_import(&cfg, T).unwrap();
    assert!(!check.blocking, "{:?}", check.issues);
    assert_eq!(check.records, 9);
    // 3 000 000 + 50 000 + 900 000 MAD.
    assert_eq!(check.imported_total, 395_000_000);
    let batch = commit(&mut s, cfg, "ADD");
    assert_eq!(
        (batch.facts, batch.rows_read, batch.status.as_str()),
        (9, 3, "ACTIVE")
    );
    assert_eq!(batch.summary.periods, ["2027-01", "2027-02", "2027-03"]);
    let detail = s.import_detail(batch.id, T).unwrap();
    let rent = detail
        .facts
        .iter()
        .find(|f| f.data.source_code == "613100")
        .unwrap();
    assert_eq!(
        (rent.data.account.as_deref(), rent.data.row, rent.data.cents),
        (Some("6131"), 4, -5_000_000)
    );
    assert_eq!(s.list_imports(T).unwrap()[0].id, batch.id);
    let entries = s.repository_mut().audit_all().unwrap();
    assert!(entries.iter().any(|e| e.action == "IMPORT"));
    assert!(audit::verify(&entries).intact);
}

#[test]
fn the_same_file_is_reported_and_replace_supersedes_then_cancel_restores() {
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, budget_ua(), SHA);
    let first = commit(&mut s, cfg, "ADD");
    // Same file again: reported at staging.
    let staged = s
        .stage_import(
            StageRequest {
                file_name: "copie.xlsx".into(),
                file_sha256: SHA.to_uppercase(),
                sheet: "Budget".into(),
                rows: budget_ua(),
            },
            T,
        )
        .unwrap();
    assert_eq!(staged.duplicates.len(), 1);
    // A corrected file replaces January only.
    let corrected = sheet(&[&["Compte", "Janv"], &["711100", "900 000"]]);
    let cfg = stage(&mut s, corrected, &SHA.replace('0', "f"));
    let demo_january = demo_facts_of(&mut s, "AMOUNTS", "2027-01");
    let second = commit(&mut s, cfg, "REPLACE");
    assert_eq!(second.summary.replaced, 3 + demo_january);
    let active = own(&mut s, "AMOUNTS", "B2027");
    assert_eq!(active.len(), 9 - 3 + 1);
    // The first batch cannot be cancelled while the second replaces it.
    let e = s.cancel_import(first.id, T).unwrap_err();
    assert_eq!(e.message_key, "import.errors.replacedLater");
    s.cancel_import(second.id, T).unwrap();
    assert_eq!(own(&mut s, "AMOUNTS", "B2027").len(), 9);
    s.cancel_import(first.id, T).unwrap();
    assert!(own(&mut s, "AMOUNTS", "B2027").is_empty());
    assert_eq!(
        s.cancel_import(first.id, T).unwrap_err().message_key,
        "import.errors.alreadyCancelled"
    );
}

#[test]
fn unmapped_lines_block_the_commit() {
    let mut s = open_demo(T).unwrap();
    let rows = sheet(&[&["Compte", "Libellé", "Janv"], &["999999", "Inconnu", "10"]]);
    let cfg = stage(&mut s, rows, SHA);
    let check = s.check_import(&cfg, T).unwrap();
    assert!(check.blocking);
    assert_eq!(check.unmapped.len(), 1);
    let e = s
        .commit_import(
            CommitRequest {
                config: cfg,
                mode: "ADD".into(),
            },
            T,
        )
        .unwrap_err();
    assert_eq!(e.message_key, "import.errors.blocking");
}

#[test]
fn locked_versions_refuse_import_and_cancellation() {
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, budget_ua(), SHA);
    let batch = commit(&mut s, cfg.clone(), "ADD");
    let locked = Version {
        code: "B2027".into(),
        kind: "BUDGET_INITIAL".into(),
        label: "Budget initial 2027".into(),
        fiscal_year: 2027,
        locked: true,
        fx_rate_type: None,
        reference: None,
        statuses: Default::default(),
    };
    let json = serde_json::to_string(&locked).unwrap();
    s.repository_mut()
        .put_catalog("version", "B2027", 0, &json)
        .unwrap();
    let e = s.cancel_import(batch.id, T).unwrap_err();
    assert_eq!(e.message_key, "import.errors.locked");
    let cfg = stage(&mut s, budget_ua(), SHA);
    assert!(s.check_import(&cfg, T).unwrap().blocking);
    let entries = s.repository_mut().audit_all().unwrap();
    assert!(entries.iter().any(|e| e.action == "DENIED_LOCKED"));
    // A version holding data cannot be deleted either.
    let e = s
        .delete_setting(super::settings::SettingKind::Version, "B2027", T)
        .unwrap_err();
    assert_eq!(e.message_key, "errors.inUse");
}

#[test]
fn entity_controllers_import_within_their_scope_only() {
    let mut s = open_demo(T).unwrap();
    s.lock(T);
    s.login("ctrl.ua", DEMO_PASSWORD, T).unwrap();
    let cfg = stage(&mut s, budget_ua(), SHA);
    assert!(!s.check_import(&cfg, T).unwrap().blocking);
    let mut other = cfg.clone();
    other.entity = Some("CC".into());
    other.bu = Some("HOS".into());
    let check = s.check_import(&other, T).unwrap();
    assert!(check.counts.iter().any(|c| c.key == "import.issues.outOfScope"));
    commit(&mut s, cfg, "ADD");
    for login in ["direction", "auditeur"] {
        s.lock(T);
        s.login(login, DEMO_PASSWORD, T).unwrap();
        let e = s
            .stage_import(
                StageRequest {
                    file_name: "x.csv".into(),
                    file_sha256: SHA.into(),
                    sheet: "x".into(),
                    rows: budget_ua(),
                },
                T,
            )
            .unwrap_err();
        assert_eq!(e.code, "FORBIDDEN", "{login}");
    }
}

#[test]
fn oversized_or_malformed_sheets_are_refused() {
    let mut s = open_demo(T).unwrap();
    let mut req = StageRequest {
        file_name: "x.csv".into(),
        file_sha256: "pas-un-hash".into(),
        sheet: "x".into(),
        rows: budget_ua(),
    };
    assert_eq!(
        s.stage_import(req.clone(), T).unwrap_err().message_key,
        "import.errors.file"
    );
    req.file_sha256 = SHA.into();
    req.rows = vec![vec!["x".repeat(40_000)]];
    assert_eq!(
        s.stage_import(req.clone(), T).unwrap_err().message_key,
        "import.errors.cellTooLarge"
    );
    req.rows = vec![vec![String::new()]];
    assert_eq!(
        s.stage_import(req, T).unwrap_err().message_key,
        "import.errors.emptySheet"
    );
    // Nothing staged: checking is refused.
    s.discard_import(T).unwrap();
    let cfg = ImportConfig {
        target: Default::default(),
        header_row: 1,
        first_row: 2,
        last_row: 2,
        columns: vec![],
        start_period: "2027-01".into(),
        entity: None,
        bu: None,
        version: None,
    };
    assert_eq!(
        s.check_import(&cfg, T).unwrap_err().message_key,
        "import.errors.noFile"
    );
}

#[test]
fn driver_quantities_are_a_batch_of_their_own_kind() {
    use crate::import::ImportTarget;
    let mut s = open_demo(T).unwrap();
    let rows = sheet(&[
        &["Inducteurs 2027"],
        &["Code", "Inducteur", "T1"],
        &["STUDENTS", "Effectif étudiants", "1 250"],
        &["", "Heures d'enseignement", "900"],
    ]);
    let mut cfg = stage(&mut s, rows, SHA);
    cfg.target = ImportTarget::Drivers;
    let check = s.check_import(&cfg, T).unwrap();
    assert!(!check.blocking, "{:?}", check.issues);
    let batch = commit(&mut s, cfg.clone(), "REPLACE");
    assert_eq!(batch.kind, "DRIVERS");
    // Headcount: 1 250 each month of the quarter; hours: 300 a month.
    let drivers = own(&mut s, "DRIVERS", "B2027");
    assert_eq!(drivers.len(), 6);
    assert!(drivers
        .iter()
        .filter(|f| f.data.account.as_deref() == Some("STUDENTS"))
        .all(|f| f.data.cents == 125_000));
    // Amounts are not touched, and a REPLACE of drivers replaces drivers.
    assert!(own(&mut s, "AMOUNTS", "B2027").is_empty());
    let mut cfg2 = stage(
        &mut s,
        sheet(&[
            &["Inducteurs"],
            &["Code", "Inducteur", "Janv"],
            &["STUDENTS", "", "1 300"],
        ]),
        SHA,
    );
    cfg2.target = ImportTarget::Drivers;
    commit(&mut s, cfg2, "REPLACE");
    let after = own(&mut s, "DRIVERS", "B2027");
    assert_eq!(after.iter().filter(|f| f.data.period == "2027-01").count(), 1);
    assert_eq!(after.len(), 5);
}

#[test]
fn a_saved_profile_is_proposed_for_a_file_with_the_same_header() {
    use super::service::SaveProfileRequest;
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, budget_ua(), SHA);
    s.save_import_profile(
        SaveProfileRequest {
            name: "Budget UA mensuel".into(),
            config: cfg.clone(),
        },
        T,
    )
    .unwrap();
    assert_eq!(s.list_import_profiles(T).unwrap().len(), 1);
    let mut next = budget_ua();
    next.push(vec![
        "618500".into(),
        "Fournitures".into(),
        "1".into(),
        "2".into(),
        "3".into(),
    ]);
    let staged = s
        .stage_import(
            StageRequest {
                file_name: "budget-ua-v2.xlsx".into(),
                file_sha256: SHA.replace('0', "1"),
                sheet: "Budget".into(),
                rows: next,
            },
            T,
        )
        .unwrap();
    let m = staged.profile.expect("profile recognised");
    assert_eq!(m.name, "Budget UA mensuel");
    assert_eq!(m.config.last_row, 6);
    assert_eq!(m.config.entity.as_deref(), Some("UA"));
    s.delete_import_profile("budget ua MENSUEL", T).unwrap();
    assert!(s.list_import_profiles(T).unwrap().is_empty());
    let actions: Vec<String> = s
        .repository_mut()
        .audit_all()
        .unwrap()
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert!(actions.contains(&"PROFILE_SAVE".to_owned()) && actions.contains(&"PROFILE_DELETE".to_owned()));
}

#[test]
fn reference_tables_are_imported_whole_and_cannot_be_cancelled() {
    use crate::import::table::TableKind;
    let mut s = open_demo(T).unwrap();
    stage(
        &mut s,
        sheet(&[
            &["Code", "Nom", "Secteur", "Début d'exercice"],
            &["EN", "École du Nord", "Enseignement supérieur", "7"],
        ]),
        SHA,
    );
    let cfg = s.analyze_table(TableKind::Entities, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!((check.created, check.errors), (1, 0));
    let done = s.commit_table(&cfg, T).unwrap();
    assert_eq!(done.batch.kind, "ENTITIES");
    assert!(s
        .repository_mut()
        .entities()
        .unwrap()
        .iter()
        .any(|e| e.code == "EN" && e.fy_start_month == 7));
    assert!(s.cancel_import(done.batch.id, T).is_err());

    // A wrong row blocks the whole sheet.
    stage(
        &mut s,
        sheet(&[
            &["Code BU", "Libellé", "Entité"],
            &["ENA", "Admissions", "EN"],
            &["ENB", "Bis", "ZZ"],
        ]),
        SHA,
    );
    let cfg = s.analyze_table(TableKind::Bus, T).unwrap();
    assert!(s.check_table(&cfg, T).unwrap().blocking);
    assert!(s.commit_table(&cfg, T).is_err());
    assert!(!s
        .repository_mut()
        .business_units()
        .unwrap()
        .iter()
        .any(|b| b.code == "ENA"));
}

#[test]
fn an_auditor_cannot_import_reference_tables() {
    use crate::import::table::TableKind;
    let mut s = open_demo(T).unwrap();
    stage(
        &mut s,
        sheet(&[&["Devise", "Période", "Taux"], &["EUR", "2026-07", "10,9"]]),
        SHA,
    );
    s.lock(T);
    s.login("auditeur", DEMO_PASSWORD, T).unwrap();
    assert!(s.analyze_table(TableKind::Rates, T).is_err());
}

#[test]
fn an_entity_balance_without_bu_goes_to_its_unallocated_bu() {
    let mut s = open_demo(T).unwrap();
    let mut cfg = stage(&mut s, budget_ua(), SHA);
    cfg.bu = Some(crate::import::UNALLOCATED.into());
    let check = s.check_import(&cfg, T).unwrap();
    assert!(!check.blocking, "{:?}", check.issues);
    assert_eq!(check.bus, ["UA-NR"]);
    let batch = commit(&mut s, cfg.clone(), "ADD");
    assert_eq!(batch.summary.bus, ["UA-NR"]);
    // Created once, for the entity, with an audited trace.
    let bus = s.repository_mut().business_units().unwrap();
    let nr: Vec<_> = bus.iter().filter(|b| b.code == "UA-NR").collect();
    assert_eq!(nr.len(), 1);
    assert_eq!(
        (nr[0].entity.as_str(), nr[0].name.as_str()),
        ("UA", "Non réparti")
    );
    let entries = s.repository_mut().audit_all().unwrap();
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.action == "BU_CREATE" && e.object_id == "UA-NR")
            .count(),
        1
    );
    // A second import reuses the BU.
    let cfg = {
        let mut c = stage(&mut s, budget_ua(), SHA);
        c.bu = Some(crate::import::UNALLOCATED.into());
        c
    };
    commit(&mut s, cfg, "REPLACE");
    let bus = s.repository_mut().business_units().unwrap();
    assert_eq!(bus.iter().filter(|b| b.code == "UA-NR").count(), 1);
}
