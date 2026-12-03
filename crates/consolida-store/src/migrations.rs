//! Versioned schema migrations (ARCHITECTURE §3, PRD EX-F07). Each
//! migration runs once, in a transaction; the version is recorded in
//! `schema_migration`. Older files are upgraded in place on opening (the
//! host makes a backup first).

use rusqlite::Connection;

use crate::StoreFailure;

/// (version, SQL). Never edit a published migration: add a new one.
const MIGRATIONS: &[(u32, &str)] = &[
    (
        1,
        "
    CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE app_user (
        login TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        role TEXT NOT NULL,
        scope_json TEXT NOT NULL,
        is_active INTEGER NOT NULL DEFAULT 1,
        must_change_password INTEGER NOT NULL DEFAULT 0,
        created_at TEXT NOT NULL
    );
    CREATE TABLE user_scope (
        login TEXT NOT NULL REFERENCES app_user(login),
        entity_code TEXT,
        bu_code TEXT
    );
    CREATE TABLE audit_log (
        seq INTEGER PRIMARY KEY,
        ts TEXT NOT NULL,
        user_login TEXT NOT NULL,
        action TEXT NOT NULL,
        object_type TEXT NOT NULL,
        object_id TEXT NOT NULL,
        before_json TEXT,
        after_json TEXT,
        prev_hash TEXT NOT NULL,
        hash TEXT NOT NULL
    );
    CREATE TABLE setting (key TEXT PRIMARY KEY, value_json TEXT NOT NULL);
    CREATE TABLE entity (
        code TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        sector TEXT NOT NULL,
        currency TEXT NOT NULL,
        fy_start_month INTEGER NOT NULL,
        ownership_bps INTEGER NOT NULL,
        in_scope_from TEXT,
        in_scope_to TEXT,
        active INTEGER NOT NULL DEFAULT 1,
        sort INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE business_unit (
        code TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        entity_code TEXT NOT NULL REFERENCES entity(code),
        budget_type TEXT NOT NULL CHECK (budget_type IN ('CHARGES', 'PRODUITS', 'MIXTE')),
        role TEXT NOT NULL CHECK (role IN ('PRODUCTIVE', 'SUPPORT')),
        owner TEXT NOT NULL DEFAULT '',
        active INTEGER NOT NULL DEFAULT 1,
        sort INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX business_unit_entity ON business_unit(entity_code);
    ",
    ),
    (
        2,
        // Reference data (phase 1, part 2): small, read in full by the
        // core, stored as validated JSON records (ARCHITECTURE §3.2).
        "
    CREATE TABLE catalog (
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        sort INTEGER NOT NULL DEFAULT 0,
        data TEXT NOT NULL,
        PRIMARY KEY (kind, key)
    );
    ",
    ),
    (
        3,
        // Imported data (phase 2): batches and amount facts, traced to
        // their source row (EX-I14). Amounts in cents.
        "
    CREATE TABLE import_batch (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL,
        file_name TEXT NOT NULL,
        file_sha256 TEXT NOT NULL,
        sheet TEXT NOT NULL,
        mode TEXT NOT NULL CHECK (mode IN ('ADD', 'REPLACE')),
        rows_read INTEGER NOT NULL,
        facts INTEGER NOT NULL,
        status TEXT NOT NULL CHECK (status IN ('ACTIVE', 'CANCELLED')),
        created_at TEXT NOT NULL,
        created_by TEXT NOT NULL,
        cancelled_at TEXT,
        cancelled_by TEXT,
        summary_json TEXT NOT NULL
    );
    CREATE INDEX import_batch_sha ON import_batch(file_sha256);
    CREATE TABLE fact_amount (
        id INTEGER PRIMARY KEY,
        batch_id INTEGER NOT NULL REFERENCES import_batch(id),
        version TEXT NOT NULL,
        entity TEXT NOT NULL,
        bu TEXT NOT NULL,
        account TEXT,
        period TEXT NOT NULL,
        amount_cents INTEGER NOT NULL,
        partner TEXT,
        source_code TEXT NOT NULL,
        source_label TEXT NOT NULL,
        source_row INTEGER NOT NULL,
        superseded_by INTEGER REFERENCES import_batch(id)
    );
    CREATE INDEX fact_amount_query ON fact_amount(version, period, entity, bu, account);
    CREATE INDEX fact_amount_batch ON fact_amount(batch_id);
    CREATE INDEX fact_amount_superseded ON fact_amount(superseded_by);
    ",
    ),
];

pub const LATEST: u32 = 3;

pub fn current_version(conn: &Connection) -> Result<u32, StoreFailure> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS schema_migration (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP)")
        .map_err(|e| StoreFailure::Io(e.to_string()))?;
    conn.query_row(
        "SELECT coalesce(max(version), 0) FROM schema_migration",
        [],
        |r| r.get(0),
    )
    .map_err(|e| StoreFailure::Io(e.to_string()))
}

/// Applies the missing migrations; refuses a file newer than this build.
pub fn run(conn: &Connection) -> Result<u32, StoreFailure> {
    let current = current_version(conn)?;
    if current > LATEST {
        return Err(StoreFailure::TooNew(current));
    }
    for (version, script) in MIGRATIONS.iter().filter(|(v, _)| *v > current) {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| StoreFailure::Io(e.to_string()))?;
        tx.execute_batch(script)
            .map_err(|e| StoreFailure::Io(format!("migration {version}: {e}")))?;
        tx.execute("INSERT INTO schema_migration(version) VALUES(?1)", [version])
            .map_err(|e| StoreFailure::Io(e.to_string()))?;
        tx.commit().map_err(|e| StoreFailure::Io(e.to_string()))?;
    }
    Ok(LATEST)
}
