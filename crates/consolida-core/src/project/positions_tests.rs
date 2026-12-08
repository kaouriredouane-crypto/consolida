//! Balance-sheet positions of a trial balance (v1.5.0): kept as a sibling
//! batch of kind POSITIONS, replaced and cancelled with the result half.

use super::demo_project::open_demo;
use super::service::{CommitRequest, ProjectService, StageRequest, POSITIONS_KIND};
use crate::import::ImportConfig;
use crate::project::data::ImportBatch;

const T: i64 = 1_798_761_600_000;
const SHA: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

fn trial_balance(with_result: bool) -> Vec<Vec<String>> {
    let mut rows: Vec<&[&str]> = vec![
        &["Balance 2027 — Université Atlas"],
        &["Compte", "Libellé", "Débit", "Crédit"],
        &["1111", "Capital social", "", "1 000 000"],
        &["2332", "Matériel", "600 000", ""],
        &["3421", "Clients", "250 000", "50 000"],
        &["5141", "Banque", "200 000", ""],
    ];
    if with_result {
        rows.push(&["6131", "Loyers", "100 000", ""]);
        rows.push(&["7111", "Ventes", "", "100 000"]);
    }
    rows.iter()
        .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
        .collect()
}

fn stage(s: &mut ProjectService, rows: Vec<Vec<String>>, at: i64) -> ImportConfig {
    let a = s
        .stage_import(
            StageRequest {
                file_name: "balance-ua.xlsx".into(),
                file_sha256: SHA.into(),
                sheet: "Balance".into(),
                rows,
            },
            at,
        )
        .unwrap()
        .analysis;
    ImportConfig {
        target: Default::default(),
        header_row: a.header_row,
        first_row: a.first_row,
        last_row: a.last_row,
        columns: a.columns,
        start_period: "2027-01".into(),
        entity: Some("UA".into()),
        bu: Some("MED".into()),
        version: Some("R2027".into()),
    }
}

fn commit(s: &mut ProjectService, config: ImportConfig, mode: &str, at: i64) -> ImportBatch {
    s.commit_import(
        CommitRequest {
            config,
            mode: mode.into(),
        },
        at,
    )
    .unwrap()
}

fn own_positions(s: &mut ProjectService) -> Vec<(String, i64, String)> {
    let mut out: Vec<_> = s
        .repository_mut()
        .active_facts(POSITIONS_KIND, "R2027")
        .unwrap()
        .into_iter()
        .filter(|f| f.data.entity == "UA" && f.data.bu == "MED")
        .map(|f| (f.data.source_code, f.data.cents, f.data.period))
        .collect();
    out.sort();
    out
}

#[test]
fn a_trial_balance_writes_a_result_batch_and_a_positions_batch() {
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, trial_balance(true), T);
    let check = s.check_import(&cfg, T).unwrap();
    assert!(!check.blocking, "{:?}", check.issues);
    assert_eq!(check.positions, 4);
    let result = commit(&mut s, cfg, "ADD", T);
    assert_eq!(result.kind, "AMOUNTS");
    let batches = s.list_imports(T).unwrap();
    let positions = batches
        .iter()
        .find(|b| b.kind == POSITIONS_KIND)
        .cloned()
        .unwrap();
    assert_eq!(positions.facts, 4);
    assert_eq!(positions.summary.periods, ["2027-12"]);
    // Debit − credit: the balance of a trial balance is zero overall.
    assert_eq!(
        own_positions(&mut s),
        [
            ("1111".into(), -100_000_000, "2027-12".into()),
            ("2332".into(), 60_000_000, "2027-12".into()),
            ("3421".into(), 20_000_000, "2027-12".into()),
            ("5141".into(), 20_000_000, "2027-12".into()),
        ]
    );
    // Cancelling either half cancels both.
    let cancelled = s.cancel_import(positions.id, T + 1).unwrap();
    assert_eq!(cancelled.status, "CANCELLED");
    let after = s.list_imports(T + 1).unwrap();
    for id in [result.id, positions.id] {
        assert_eq!(after.iter().find(|b| b.id == id).unwrap().status, "CANCELLED");
    }
    assert!(own_positions(&mut s).is_empty());
    let entries = s.repository_mut().audit_all().unwrap();
    assert_eq!(entries.iter().filter(|e| e.action == "IMPORT_CANCEL").count(), 2);
}

#[test]
fn a_balance_sheet_only_file_is_imported_and_replaced() {
    let mut s = open_demo(T).unwrap();
    let cfg = stage(&mut s, trial_balance(false), T);
    let first = commit(&mut s, cfg, "ADD", T);
    assert_eq!((first.kind.as_str(), first.facts), (POSITIONS_KIND, 4));
    // The same positions again, replacing: the first ones are superseded.
    let cfg = stage(&mut s, trial_balance(false), T + 10);
    let second = commit(&mut s, cfg, "REPLACE", T + 10);
    assert_eq!(second.summary.replaced, 4);
    assert_eq!(own_positions(&mut s).len(), 4);
    // The result facts of the demo are untouched by a positions batch.
    assert!(!s
        .repository_mut()
        .active_facts("AMOUNTS", "R2027")
        .unwrap()
        .is_empty());
    // Cancelling the replacement restores the first batch alone.
    s.cancel_import(second.id, T + 20).unwrap();
    let list = s.list_imports(T + 20).unwrap();
    assert_eq!(list.iter().find(|b| b.id == first.id).unwrap().status, "ACTIVE");
    assert_eq!(own_positions(&mut s).len(), 4);
}
