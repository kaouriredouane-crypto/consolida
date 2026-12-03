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
    let second = commit(&mut s, cfg, "REPLACE");
    assert_eq!(second.summary.replaced, 3);
    let active = s.repository_mut().active_facts("B2027").unwrap();
    assert_eq!(active.len(), 9 - 3 + 1);
    // The first batch cannot be cancelled while the second replaces it.
    let e = s.cancel_import(first.id, T).unwrap_err();
    assert_eq!(e.message_key, "import.errors.replacedLater");
    s.cancel_import(second.id, T).unwrap();
    assert_eq!(s.repository_mut().active_facts("B2027").unwrap().len(), 9);
    s.cancel_import(first.id, T).unwrap();
    assert!(s.repository_mut().active_facts("B2027").unwrap().is_empty());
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
