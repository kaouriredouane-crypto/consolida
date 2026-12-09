//! Statutory consolidation through the service (v1.9.0).

use super::demo_project::{open_demo, DEMO_PASSWORD};
use super::service::{
    ParticipationKey, ParticipationSaveRequest, ProjectService, StageRequest, StatementsRequest,
};
use crate::import::table::TableKind;
use crate::statutory::{Link, Method};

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

fn net(lines: &[super::service::StatementLine], key: &str) -> i64 {
    lines.iter().find(|l| l.key == key).map(|l| l.net).unwrap()
}

fn link(holder: &str, subsidiary: &str, bps: u32) -> Link {
    Link {
        holder: holder.into(),
        subsidiary: subsidiary.into(),
        interest_bps: bps,
        control_bps: bps,
        joint: false,
        acquired: "2020-01-01".into(),
        cost_cents: 100_000,
        equity_cents: 100_000,
        goodwill_years: 0,
    }
}

#[test]
fn the_demo_statutory_statements_balance_with_minorities() {
    let mut s = demo_as("cg.groupe");
    let v = s.statutory(req(), T).unwrap();
    assert_eq!(v.links.len(), 3);
    let ub = v.perimeter.iter().find(|r| r.entity == "UB").unwrap();
    assert_eq!((ub.method, ub.interest_bps), (Method::Full, 8_500));
    let ho = v.perimeter.iter().find(|r| r.entity == "HO").unwrap();
    assert_eq!(ho.method, Method::Parent);
    assert_eq!(
        net(&v.assets, "totalAssets"),
        net(&v.liabilities, "totalLiabilities")
    );
    assert!(net(&v.assets, "goodwill") > 0);
    assert!(net(&v.liabilities, "minorityInterests") > 0);
    assert!(net(&v.income, "minorityResult") != 0);
    assert_eq!(
        net(&v.income, "groupResult"),
        net(&v.income, "consolidatedResult") - net(&v.income, "minorityResult")
    );
    // The register matches the shares booked by the holding.
    assert!(v.shares.iter().all(|c| c.gap_cents == 0), "{:?}", v.shares);
    assert_eq!(v.journal.iter().map(|l| l.cents).sum::<i64>(), 0);
    assert!(v.compare.is_some());
    assert!(v.can_edit);
    assert!(!v.warnings.iter().any(|w| w.key == "sheetUnbalanced"));
}

#[test]
fn entity_users_cannot_see_the_statutory_consolidation() {
    let mut s = demo_as("ctrl.ua");
    let e = s.statutory(req(), T).unwrap_err();
    assert_eq!(e.code, "FORBIDDEN");
}

#[test]
fn the_register_is_validated_and_journaled() {
    let mut s = demo_as("admin");
    let save = |s: &mut ProjectService, previous: Option<ParticipationKey>, l: Link| {
        s.participation_save(ParticipationSaveRequest { previous, link: l }, T)
    };
    // A second link on UB would exceed 100 %.
    let e = save(&mut s, None, link("UA", "UB", 2_000)).unwrap_err();
    assert_eq!(e.message_key, "statutory.errors.overHeld");
    let e = save(&mut s, None, link("UA", "HO", 1_000)).unwrap_err();
    assert_eq!(e.message_key, "statutory.errors.cycle");
    let e = save(&mut s, None, link("HO", "UB", 8_500)).unwrap_err();
    assert_eq!(e.message_key, "statutory.errors.duplicate");
    // Editing UB down to 40 %: equity method.
    let key = ParticipationKey {
        holder: "HO".into(),
        subsidiary: "UB".into(),
    };
    save(&mut s, Some(key.clone()), link("HO", "UB", 4_000)).unwrap();
    let v = s.statutory(req(), T).unwrap();
    let ub = v.perimeter.iter().find(|r| r.entity == "UB").unwrap();
    assert_eq!(ub.method, Method::Equity);
    assert!(net(&v.assets, "equityMethod") > 0);
    assert_eq!(
        net(&v.assets, "totalAssets"),
        net(&v.liabilities, "totalLiabilities")
    );
    s.participation_delete(key, T).unwrap();
    let v = s.statutory(req(), T).unwrap();
    assert_eq!(v.links.len(), 2);
    let actions: Vec<String> = s
        .audit_page(0, 10, T)
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert!(actions.contains(&"PARTICIPATION_SAVE".to_owned()));
    assert!(actions.contains(&"PARTICIPATION_DELETE".to_owned()));
    // Readers cannot change the register.
    let mut d = demo_as("direction");
    assert!(save(&mut d, None, link("UA", "CC", 1_000)).is_err());
}

#[test]
fn the_register_is_imported_from_a_sheet() {
    let mut s = demo_as("admin");
    let rows: Vec<Vec<String>> = [
        vec![
            "Société détentrice",
            "Filiale",
            "% intérêt",
            "Date d'acquisition",
            "Coût des titres",
            "Capitaux propres",
            "Contrôle conjoint",
        ],
        vec!["HO", "UB", "60 %", "01/09/2021", "1 000 000", "1 200 000", "non"],
        vec!["UA", "CC", "10", "2024-01-15", "50 000", "", ""],
    ]
    .iter()
    .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
    .collect();
    s.stage_import(
        StageRequest {
            file_name: "participations.xlsx".into(),
            file_sha256: "ab".repeat(32),
            sheet: "Registre".into(),
            rows,
        },
        T,
    )
    .unwrap();
    let cfg = s.analyze_table(TableKind::Participations, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    // UA → CC: CC would be held at 110 %.
    assert_eq!(check.errors, 1, "{:?}", check.rows);
    assert_eq!(check.rows[0].error.as_deref(), Some("statutory.errors.overHeld"));

    let rows: Vec<Vec<String>> = [
        vec![
            "Détentrice",
            "Filiale",
            "% intérêt",
            "Date d'acquisition",
            "Coût des titres",
        ],
        vec!["HO", "UB", "60 %", "01/09/2021", "1 000 000"],
    ]
    .iter()
    .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
    .collect();
    s.stage_import(
        StageRequest {
            file_name: "participations.xlsx".into(),
            file_sha256: "ab".repeat(32),
            sheet: "Registre".into(),
            rows,
        },
        T,
    )
    .unwrap();
    let cfg = s.analyze_table(TableKind::Participations, T).unwrap();
    let check = s.check_table(&cfg, T).unwrap();
    assert_eq!((check.updated, check.errors), (1, 0), "{:?}", check.rows);
    let done = s.commit_table(&cfg, T).unwrap();
    assert_eq!(done.batch.kind, "PARTICIPATIONS");
    let v = s.statutory(req(), T).unwrap();
    let ub = v.links.iter().find(|l| l.subsidiary == "UB").unwrap();
    assert_eq!(
        (ub.interest_bps, ub.cost_cents, ub.acquired.as_str()),
        (6_000, 100_000_000, "2021-09-01")
    );
}
