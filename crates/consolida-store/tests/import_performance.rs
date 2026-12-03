//! Acceptance criterion of phase 2: 100 000 rows imported in less than
//! 30 seconds, natively, into a real encrypted project file (read, mapped,
//! checked, written and the file rewritten).

use std::fs;
use std::time::Instant;

use consolida_core::import::{ColumnSpec, Field, ImportConfig};
use consolida_core::project::model::{BusinessUnit, Entity, ProjectMode};
use consolida_core::project::service::{CommitRequest, NewProject, ProjectService, StageRequest};
use consolida_core::project::settings::templates::ChartTemplate;
use consolida_core::project::settings::{SettingRecord, Version};
use consolida_core::security::crypto::KdfParams;
use consolida_store::SqlRepository;

const T: i64 = 1_798_761_600_000;
const ROWS: usize = 100_000;
const MONTHS: [&str; 12] = [
    "Juil", "Août", "Sept", "Oct", "Nov", "Déc", "Janv", "Févr", "Mars", "Avr", "Mai", "Juin",
];
const ACCOUNTS: [&str; 6] = ["6131", "6125", "6142", "6171", "6174", "7124"];

#[test]
fn one_hundred_thousand_rows_in_less_than_thirty_seconds() {
    let dir = std::env::temp_dir().join(format!("consolida-perf-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Perf.cbh");
    let repo = SqlRepository::create(&file, &dir.join("work")).unwrap();
    let (mut s, _) = ProjectService::create(
        Box::new(repo),
        NewProject {
            holding_name: "Groupe fictif".into(),
            mode: ProjectMode::Full,
            currency: "MAD".into(),
            language: "fr".into(),
            admin_login: "admin".into(),
            admin_name: "Admin".into(),
            password: "Perf-Atlas-2027!".into(),
        },
        KdfParams::TEST,
        T,
    )
    .unwrap();
    s.save_entity(
        Entity {
            code: "UA".into(),
            name: "Université fictive".into(),
            sector: "HIGHER_EDUCATION".into(),
            currency: "MAD".into(),
            fy_start_month: 7,
            ownership_bps: 10_000,
            in_scope_from: None,
            in_scope_to: None,
            active: true,
        },
        T,
    )
    .unwrap();
    for i in 0..20 {
        s.save_business_unit(
            BusinessUnit {
                code: format!("BU{i:02}"),
                name: format!("Unité {i}"),
                entity: "UA".into(),
                budget_type: "MIXTE".into(),
                role: "PRODUCTIVE".into(),
                owner: String::new(),
                active: true,
            },
            T,
        )
        .unwrap();
    }
    s.save_setting(
        SettingRecord::Version(Version {
            code: "R2027".into(),
            kind: "REALISE".into(),
            label: "Réalisé 2027".into(),
            fiscal_year: 2027,
            locked: false,
            fx_rate_type: None,
            reference: None,
            statuses: Default::default(),
        }),
        T,
    )
    .unwrap();
    s.apply_chart_template(ChartTemplate::CgncSimplified, T).unwrap();

    // A ledger-like extract: one row per BU, account and month.
    let mut rows = vec![vec![
        "BU".to_owned(),
        "Compte".into(),
        "Libellé".into(),
        "Mois".into(),
        "Montant".into(),
    ]];
    for i in 0..ROWS {
        rows.push(vec![
            format!("BU{:02}", i % 20),
            ACCOUNTS[(i / 20) % ACCOUNTS.len()].into(),
            format!("Pièce {i}"),
            MONTHS[(i / 120) % 12].into(),
            format!("{} {:03},{:02}", 1 + i % 97, i % 1000, i % 100),
        ]);
    }
    let started = Instant::now();
    s.stage_import(
        StageRequest {
            file_name: "grand-livre.csv".into(),
            file_sha256: "cd".repeat(32),
            sheet: "grand-livre".into(),
            rows,
        },
        T,
    )
    .unwrap();
    let col = |index: u32, header: &str, field: Field| ColumnSpec {
        index,
        header: header.into(),
        field,
        period: None,
    };
    let config = ImportConfig {
        target: Default::default(),
        header_row: 1,
        first_row: 2,
        last_row: u32::try_from(ROWS + 1).unwrap(),
        columns: vec![
            col(0, "BU", Field::Bu),
            col(1, "Compte", Field::AccountCode),
            col(2, "Libellé", Field::AccountLabel),
            col(3, "Mois", Field::Period),
            col(4, "Montant", Field::Amount),
        ],
        start_period: "2026-07".into(),
        entity: Some("UA".into()),
        bu: None,
        version: Some("R2027".into()),
    };
    let check = s.check_import(&config, T).unwrap();
    assert!(!check.blocking, "{:?}", check.issues);
    let batch = s
        .commit_import(
            CommitRequest {
                config,
                mode: "ADD".into(),
            },
            T,
        )
        .unwrap();
    let elapsed = started.elapsed();
    eprintln!("100 000 lignes : {elapsed:?}");
    assert_eq!(batch.rows_read as usize, ROWS);
    assert_eq!(batch.facts as usize, ROWS);
    assert!(elapsed.as_secs() < 30, "{elapsed:?}");
    let _ = fs::remove_dir_all(&dir);
}
