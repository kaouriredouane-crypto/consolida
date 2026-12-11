//! Phase 1 acceptance tests of the encrypted project file.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use consolida_core::project::model::{Entity, ProjectMode};
use consolida_core::project::service::{NewProject, ProjectService};
use consolida_core::security::crypto::KdfParams;
use consolida_store::{backups, SqlRepository};

const T: i64 = 1_798_761_600_000;
const PW: &str = "Budget-Atlas-2027!";
const SECRET_NAME: &str = "Holding Confidentielle Zeta";

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("consolida-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn create(dir: &std::path::Path) -> (ProjectService, String, PathBuf) {
    let file = dir.join("Groupe Test.cbh");
    let repo = SqlRepository::create(&file, &dir.join("work1")).unwrap();
    let p = NewProject {
        holding_name: SECRET_NAME.into(),
        mode: ProjectMode::Full,
        currency: "MAD".into(),
        language: "fr".into(),
        admin_login: "admin".into(),
        admin_name: "Admin".into(),
        password: PW.into(),
    };
    let (mut s, recovery) = ProjectService::create(Box::new(repo), p, KdfParams::TEST, T).unwrap();
    s.save_entity(
        Entity {
            code: "UA".into(),
            name: "Université Secrète".into(),
            sector: "HIGHER_EDUCATION".into(),
            currency: "MAD".into(),
            fy_start_month: 9,
            ownership_bps: 10_000,
            in_scope_from: None,
            in_scope_to: None,
            active: true,
        },
        T,
    )
    .unwrap();
    (s, recovery.to_string(), file)
}

fn extract_db(file: &std::path::Path, out: &std::path::Path) {
    let mut zip = zip::ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    let mut entry = zip.by_name("db.sqlcipher").unwrap();
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).unwrap();
    fs::write(out, bytes).unwrap();
}

#[test]
fn project_file_is_unreadable_without_the_password() {
    let dir = temp("unreadable");
    let (s, _, file) = create(&dir);
    drop(s);
    // 1. No clear-text business data anywhere in the file.
    let raw = fs::read(&file).unwrap();
    let text = String::from_utf8_lossy(&raw);
    assert!(!text.contains(SECRET_NAME) && !text.contains("Université Secrète"));
    // 2. SQLite without the key cannot read the database.
    let db = dir.join("extracted.db");
    extract_db(&file, &db);
    let conn = rusqlite::Connection::open(&db).unwrap();
    let err = conn
        .query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0))
        .unwrap_err();
    assert!(err.to_string().contains("not a database"), "{err}");
}

#[test]
fn reopening_requires_the_password_and_keeps_the_data() {
    let dir = temp("reopen");
    let (s, recovery, file) = create(&dir);
    drop(s);
    let mut s = ProjectService::open(
        Box::new(SqlRepository::open(&file, &dir.join("work2")).unwrap()),
        KdfParams::TEST,
    );
    assert_eq!(
        s.login("admin", "pas le bon mot de passe", T).unwrap_err().code,
        "AUTH_FAILED"
    );
    s.login("admin", PW, T + 2_000).unwrap();
    let view = s.structure(T + 2_000).unwrap();
    assert_eq!(view.holding_name, SECRET_NAME);
    assert_eq!(view.entities[0].entity.name, "Université Secrète");
    assert!(s.audit_verify(T + 2_000).unwrap().intact);
    // Recovery key on a reopened file.
    drop(s);
    let mut s = ProjectService::open(
        Box::new(SqlRepository::open(&file, &dir.join("work3")).unwrap()),
        KdfParams::TEST,
    );
    s.recover("admin", &recovery, "Nouveau-Secret-2028!", T).unwrap();
    drop(s);
    let mut s = ProjectService::open(
        Box::new(SqlRepository::open(&file, &dir.join("work4")).unwrap()),
        KdfParams::TEST,
    );
    s.login("admin", "Nouveau-Secret-2028!", T).unwrap();
}

#[test]
fn backups_are_encrypted_copies_and_open_with_the_password() {
    let dir = temp("backup");
    let (mut s, _, file) = create(&dir);
    let folder = backups::project_dir(&dir.join("Sauvegardes"), &file);
    let repo = s
        .repository_mut()
        .as_any_mut()
        .downcast_mut::<SqlRepository>()
        .unwrap();
    let manual = backups::create(repo, &folder, T / 1_000, Some("Avant COMEX")).unwrap();
    let auto = backups::create(repo, &folder, T / 1_000 + 180, None).unwrap();
    assert!(manual.manual && !auto.manual);
    assert_eq!(manual.name, "Avant COMEX");
    assert_eq!(backups::list(&folder).len(), 2);
    let path = backups::resolve(&folder, &auto.id).unwrap();
    let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
    assert!(!text.contains(SECRET_NAME));
    let mut restored = ProjectService::open(
        Box::new(SqlRepository::open(&path, &dir.join("work-restore")).unwrap()),
        KdfParams::TEST,
    );
    restored.login("admin", PW, T).unwrap();
    assert_eq!(restored.structure(T).unwrap().entities.len(), 1);
}

#[test]
fn pending_changes_are_read_without_reset_and_last_backup_is_dated() {
    let dir = temp("pending");
    let (mut s, _, file) = create(&dir);
    let folder = backups::project_dir(&dir.join("Sauvegardes"), &file);
    assert_eq!(backups::last_backup_at(&folder), None);
    let pending = s.pending_changes();
    assert!(pending > 0, "the entity written must be pending");
    assert_eq!(s.pending_changes(), pending, "reading must not reset the counter");
    assert_eq!(s.take_dirty(), pending);
    assert_eq!(s.pending_changes(), 0);
    let repo = s
        .repository_mut()
        .as_any_mut()
        .downcast_mut::<SqlRepository>()
        .unwrap();
    backups::create(repo, &folder, T / 1_000, None).unwrap();
    backups::create(repo, &folder, T / 1_000 + 180, Some("Avant COMEX")).unwrap();
    assert_eq!(backups::last_backup_at(&folder), Some(T / 1_000 + 180));
}

#[test]
fn not_a_project_is_refused() {
    let dir = temp("junk");
    let junk = dir.join("faux.cbh");
    fs::write(&junk, b"ceci n'est pas un projet").unwrap();
    assert!(SqlRepository::open(&junk, &dir.join("w")).is_err());
}

#[test]
fn import_batches_survive_reopening_and_cancellation_is_persisted() {
    use consolida_core::import::ImportConfig;
    use consolida_core::project::model::BusinessUnit;
    use consolida_core::project::service::{CommitRequest, StageRequest};
    use consolida_core::project::settings::{SettingRecord, Version};

    let dir = temp("imports");
    let (mut s, _, file) = create(&dir);
    s.save_business_unit(
        BusinessUnit {
            code: "MED".into(),
            name: "Médecine".into(),
            entity: "UA".into(),
            budget_type: "MIXTE".into(),
            role: "PRODUCTIVE".into(),
            owner: String::new(),
            active: true,
        },
        T,
    )
    .unwrap();
    s.save_setting(
        SettingRecord::Version(Version {
            code: "B2027".into(),
            kind: "BUDGET_INITIAL".into(),
            label: "Budget 2027".into(),
            fiscal_year: 2027,
            locked: false,
            fx_rate_type: None,
            reference: None,
            statuses: Default::default(),
        }),
        T,
    )
    .unwrap();
    s.apply_chart_template(
        consolida_core::project::settings::templates::ChartTemplate::CgncSimplified,
        T,
    )
    .unwrap();
    let rows: Vec<Vec<String>> = [["Compte", "Sept", "Oct"], ["6131", "1 000,50", "(200)"]]
        .iter()
        .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
        .collect();
    let a = s
        .stage_import(
            StageRequest {
                file_name: "budget.csv".into(),
                file_sha256: "ab".repeat(32),
                sheet: "budget".into(),
                rows,
            },
            T,
        )
        .unwrap()
        .analysis;
    let config = ImportConfig {
        target: Default::default(),
        header_row: a.header_row,
        first_row: a.first_row,
        last_row: a.last_row,
        columns: a.columns,
        start_period: "2026-09".into(),
        entity: Some("UA".into()),
        bu: Some("MED".into()),
        version: Some("B2027".into()),
    };
    let batch = s
        .commit_import(
            CommitRequest {
                config,
                mode: "ADD".into(),
            },
            T,
        )
        .unwrap();
    drop(s);

    let mut s = ProjectService::open(
        Box::new(SqlRepository::open(&file, &dir.join("work2")).unwrap()),
        KdfParams::TEST,
    );
    s.login("admin", PW, T).unwrap();
    let detail = s.import_detail(batch.id, T).unwrap();
    let cents: Vec<(String, i64)> = detail
        .facts
        .iter()
        .map(|f| (f.data.period.clone(), f.data.cents))
        .collect();
    assert_eq!(
        cents,
        [("2026-09".to_owned(), 100_050), ("2026-10".to_owned(), -20_000)]
    );
    assert_eq!(detail.batch.summary.total_cents, 80_050);
    s.cancel_import(batch.id, T).unwrap();
    drop(s);

    let mut s = ProjectService::open(
        Box::new(SqlRepository::open(&file, &dir.join("work3")).unwrap()),
        KdfParams::TEST,
    );
    s.login("admin", PW, T).unwrap();
    assert_eq!(s.list_imports(T).unwrap()[0].status, "CANCELLED");
    assert!(s
        .repository_mut()
        .active_facts("AMOUNTS", "B2027")
        .unwrap()
        .is_empty());
    assert!(s.audit_verify(T).unwrap().intact);
}
