//! Performance audit (phase 9, PRD EX-NF02): a real encrypted project file
//! holding one million facts is opened (decrypted, signed in) and its first
//! dashboard pages are computed, the facts being read from SQLCipher.
//! Thresholds: opening (decryption, sign-in and reading of the facts) in
//! less than 3 s, then each page in less than 2 s.

use std::fs;
use std::time::{Duration, Instant};

use consolida_core::consolidation::dashboard::DashboardRequest;
use consolida_core::consolidation::{ConsolidationMode, Perimeter};
use consolida_core::project::data::{BatchSummary, ImportBatch, NewFact};
use consolida_core::project::model::{BusinessUnit, Entity, ProjectMode};
use consolida_core::project::service::{NewProject, ProjectService};
use consolida_core::project::settings::templates::ChartTemplate;
use consolida_core::project::settings::{SettingRecord, Version};
use consolida_core::security::crypto::KdfParams;
use consolida_store::SqlRepository;

const T: i64 = 1_798_761_600_000;
const FACTS_PER_VERSION: usize = 500_000;
const PASSWORD: &str = "Perf-Atlas-2027!";
const ACCOUNTS: [&str; 6] = ["6131", "6125", "6142", "6171", "6174", "7124"];
const VERSIONS: [(&str, &str); 2] = [("B2027", "BUDGET_INITIAL"), ("R2027", "REALISE")];

fn version(code: &str, kind: &str) -> SettingRecord {
    SettingRecord::Version(Version {
        code: code.into(),
        kind: kind.into(),
        label: code.into(),
        fiscal_year: 2027,
        locked: false,
        fx_rate_type: None,
        reference: None,
        statuses: Default::default(),
    })
}

/// A project with one entity, 20 BUs, 2 versions and one million facts.
fn build(file: &std::path::Path, work: &std::path::Path) {
    let repo = SqlRepository::create(file, work).unwrap();
    let (mut s, _) = ProjectService::create(
        Box::new(repo),
        NewProject {
            holding_name: "Groupe fictif".into(),
            mode: ProjectMode::Full,
            currency: "MAD".into(),
            language: "fr".into(),
            admin_login: "admin".into(),
            admin_name: "Admin".into(),
            password: PASSWORD.into(),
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
    for (code, kind) in VERSIONS {
        s.save_setting(version(code, kind), T).unwrap();
    }
    s.apply_chart_template(ChartTemplate::CgncSimplified, T).unwrap();

    for (code, _) in VERSIONS {
        // A ledger-like extract: many lines per BU, account and month.
        let facts: Vec<NewFact> = (0..FACTS_PER_VERSION)
            .map(|i| {
                let month = (i / 120) % 12;
                let (year, m) = if month < 6 {
                    (2026, month + 7)
                } else {
                    (2027, month - 5)
                };
                NewFact {
                    version: code.into(),
                    entity: "UA".into(),
                    bu: format!("BU{:02}", i % 20),
                    account: Some(ACCOUNTS[(i / 20) % ACCOUNTS.len()].into()),
                    period: format!("{year}-{m:02}"),
                    cents: 10_000 + i64::try_from(i % 9_973).unwrap() * 100,
                    partner: None,
                    source_code: ACCOUNTS[(i / 20) % ACCOUNTS.len()].into(),
                    source_label: format!("Pièce {i}"),
                    row: u32::try_from(i + 2).unwrap(),
                }
            })
            .collect();
        let batch = ImportBatch {
            id: 0,
            kind: "AMOUNTS".into(),
            file_name: format!("{code}.csv"),
            file_sha256: "ab".repeat(32),
            sheet: code.into(),
            mode: "ADD".into(),
            rows_read: u32::try_from(FACTS_PER_VERSION).unwrap(),
            facts: u32::try_from(FACTS_PER_VERSION).unwrap(),
            status: "ACTIVE".into(),
            created_at: "2027-01-01T00:00:00Z".into(),
            created_by: "admin".into(),
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: vec![code.into()],
                entities: vec!["UA".into()],
                bus: vec![],
                periods: vec![],
                total_cents: 0,
                replaced: 0,
                to_classify: 0,
            },
        };
        s.repository_mut().insert_import(&batch, &facts, &[]).unwrap();
    }
    s.lock(T);
}

#[test]
fn a_project_of_one_million_facts_opens_and_shows_its_pages_in_time() {
    let dir = std::env::temp_dir().join(format!("consolida-read-perf-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Perf.cbh");
    let started = Instant::now();
    build(&file, &dir.join("work"));
    eprintln!(
        "préparation du fichier (1 million de faits) : {:?}",
        started.elapsed()
    );

    // Opening: the container is decrypted, the user signs in, the facts are
    // read into memory.
    let started = Instant::now();
    let repo = SqlRepository::open(&file, &dir.join("work2")).unwrap();
    let mut s = ProjectService::open(Box::new(repo), KdfParams::TEST);
    s.login("admin", PASSWORD, T).unwrap();
    let opening = started.elapsed();

    let req = DashboardRequest {
        perimeter: Perimeter::Holding,
        from: "2026-07".into(),
        to: "2027-06".into(),
        reference: "B2027".into(),
        compare: "R2027".into(),
        prior: None,
        fiscal_from: "2026-07".into(),
        fiscal_to: "2027-06".into(),
        mode: ConsolidationMode::Consolidated,
        allocation: false,
        alignment: Default::default(),
    };
    // First page after opening.
    let started = Instant::now();
    let summary = s.summary_report(req.clone(), T).unwrap();
    let first_page = started.elapsed();
    let started = Instant::now();
    let pnl = s.pnl_statement(req, T).unwrap();
    let next_page = started.elapsed();
    eprintln!(
        "ouverture (avec lecture des faits) : {opening:?} ; synthèse : {first_page:?} ; compte de résultat : {next_page:?}"
    );
    assert_eq!(summary.kpis.len(), 6);
    assert!(!pnl.rows.is_empty());
    // Measured in release mode by the CI; a debug build is several times
    // slower, hence the wider bound when the optimisations are off.
    let factor = if cfg!(debug_assertions) { 4 } else { 1 };
    assert!(opening < Duration::from_secs(3) * factor, "{opening:?}");
    assert!(first_page < Duration::from_secs(2) * factor, "{first_page:?}");
    assert!(next_page < Duration::from_secs(2) * factor, "{next_page:?}");
    let _ = fs::remove_dir_all(&dir);
}
