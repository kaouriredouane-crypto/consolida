//! SQLCipher implementation of the project repository.

use std::fs;
use std::path::{Path, PathBuf};

use consolida_core::audit::AuditEntry;
use consolida_core::project::data::{BatchSummary, Fact, ImportBatch, NewFact};
use consolida_core::project::model::{BusinessUnit, Entity, ProjectMeta, User};
use consolida_core::project::repository::{Repository, StoreError, StoreResult};
use consolida_core::security::crypto::{Envelope, EnvelopeKind, SecretKey};
use consolida_core::security::permissions::{Role, Scope};
use rusqlite::{params, Connection, OptionalExtension};
use zeroize::Zeroizing;

use crate::container::{self, Header};
use crate::migrations;
use crate::StoreFailure;

fn sql(e: rusqlite::Error) -> StoreError {
    StoreError::Io(e.to_string())
}

fn failure(e: StoreFailure) -> StoreError {
    match e {
        StoreFailure::TooNew(v) => StoreError::Version(v),
        other => StoreError::Io(other.to_string()),
    }
}

/// Applies the SQLCipher key (raw 256-bit key, no extra derivation).
fn apply_key(conn: &Connection, key: &SecretKey) -> rusqlite::Result<()> {
    let hex = Zeroizing::new(format!("x'{}'", data_encoding::HEXLOWER.encode(key.as_ref())));
    conn.pragma_update(None, "key", hex.as_str())
}

pub struct SqlRepository {
    container: PathBuf,
    work_db: PathBuf,
    header: Header,
    conn: Option<Connection>,
    /// Kept while unlocked (encrypted backups need it); wiped on lock.
    key: Option<SecretKey>,
    dirty: u64,
    initialized: bool,
    /// Where to copy the file before a schema conversion (EX-F07).
    migration_backup: Option<PathBuf>,
    /// Schema version the file had before the last conversion.
    migrated_from: Option<u32>,
}

impl SqlRepository {
    /// New project file at `container` (written once initialized).
    pub fn create(container: &Path, work_dir: &Path) -> Result<Self, StoreFailure> {
        fs::create_dir_all(work_dir).map_err(|e| StoreFailure::Io(e.to_string()))?;
        Ok(Self {
            container: container.to_owned(),
            work_db: work_dir.join("db.sqlcipher"),
            header: Header::new(),
            conn: None,
            key: None,
            dirty: 0,
            initialized: false,
            migration_backup: None,
            migrated_from: None,
        })
    }

    /// Existing project file: header read, database copied to `work_dir`.
    pub fn open(container: &Path, work_dir: &Path) -> Result<Self, StoreFailure> {
        fs::create_dir_all(work_dir).map_err(|e| StoreFailure::Io(e.to_string()))?;
        let work_db = work_dir.join("db.sqlcipher");
        let header = container::read(container, &work_db)?;
        Ok(Self {
            container: container.to_owned(),
            work_db,
            header,
            conn: None,
            key: None,
            dirty: 0,
            initialized: true,
            migration_backup: None,
            migrated_from: None,
        })
    }

    /// Copy target used if opening the file requires a conversion.
    pub fn set_migration_backup(&mut self, target: PathBuf) {
        self.migration_backup = Some(target);
    }

    pub fn container_path(&self) -> &Path {
        &self.container
    }

    fn conn(&self) -> StoreResult<&Connection> {
        self.conn.as_ref().ok_or(StoreError::Locked)
    }

    /// Rewrites the container (after every change).
    fn save(&mut self) -> StoreResult<()> {
        if !self.initialized {
            return Ok(());
        }
        container::write(&self.container, &self.header, &self.work_db).map_err(failure)
    }

    fn changed(&mut self) -> StoreResult<()> {
        self.dirty += 1;
        self.save()
    }

    /// Consistent encrypted copy of the project to `target` (same format),
    /// through the SQLite online backup API.
    pub fn backup_to(&self, target: &Path) -> Result<(), StoreFailure> {
        let conn = self.conn.as_ref().ok_or(StoreFailure::Locked)?;
        let key = self.key.as_ref().ok_or(StoreFailure::Locked)?;
        let tmp_db = target.with_extension("db.tmp");
        let _ = fs::remove_file(&tmp_db);
        {
            let mut dest = Connection::open(&tmp_db).map_err(|e| StoreFailure::Io(e.to_string()))?;
            // The copy is encrypted with the same key: an encrypted backup
            // of an encrypted database.
            apply_key(&dest, key).map_err(|e| StoreFailure::Io(e.to_string()))?;
            let backup = rusqlite::backup::Backup::new(conn, &mut dest)
                .map_err(|e| StoreFailure::Io(e.to_string()))?;
            backup
                .run_to_completion(64, std::time::Duration::from_millis(0), None)
                .map_err(|e| StoreFailure::Io(e.to_string()))?;
        }
        let result = container::write(target, &self.header, &tmp_db);
        let _ = fs::remove_file(&tmp_db);
        result
    }

    /// Deletes the working copy (project closed).
    pub fn discard_work(&mut self) {
        self.conn = None;
        if let Some(dir) = self.work_db.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

impl Drop for SqlRepository {
    fn drop(&mut self) {
        self.discard_work();
    }
}

fn read_user(row: &rusqlite::Row<'_>) -> rusqlite::Result<User> {
    let role: String = row.get(2)?;
    let scope: String = row.get(3)?;
    Ok(User {
        login: row.get(0)?,
        display_name: row.get(1)?,
        role: serde_json::from_value(serde_json::Value::String(role)).unwrap_or(Role::Direction),
        scope: serde_json::from_str::<Scope>(&scope).unwrap_or_default(),
        active: row.get(4)?,
        must_change_password: row.get(5)?,
        created_at: row.get(6)?,
    })
}

fn role_text(role: Role) -> String {
    serde_json::to_value(role)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl Repository for SqlRepository {
    fn envelopes(&self) -> Vec<Envelope> {
        self.header.envelopes.clone()
    }

    fn put_envelope(&mut self, envelope: Envelope) -> StoreResult<()> {
        let list = &mut self.header.envelopes;
        list.retain(|e| !(e.kind == envelope.kind && e.owner.eq_ignore_ascii_case(&envelope.owner)));
        list.push(envelope);
        self.save()
    }

    fn remove_envelope(&mut self, kind: EnvelopeKind, owner: &str) -> StoreResult<()> {
        self.header
            .envelopes
            .retain(|e| !(e.kind == kind && e.owner.eq_ignore_ascii_case(owner)));
        self.save()
    }

    fn initialize(&mut self, key: &SecretKey) -> StoreResult<()> {
        let _ = fs::remove_file(&self.work_db);
        let conn = Connection::open(&self.work_db).map_err(sql)?;
        apply_key(&conn, key).map_err(sql)?;
        migrations::run(&conn).map_err(failure)?;
        self.conn = Some(conn);
        self.key = Some(key.clone());
        self.initialized = true;
        self.save()
    }

    fn unlock(&mut self, key: &SecretKey) -> StoreResult<()> {
        let conn = Connection::open(&self.work_db).map_err(sql)?;
        apply_key(&conn, key).map_err(sql)?;
        // A wrong key only shows up on the first read.
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0))
            .map_err(|_| StoreError::Locked)?;
        let before = migrations::current_version(&conn).map_err(failure)?;
        if before < migrations::LATEST {
            // EX-F07: the file as it was is kept before any conversion.
            if let Some(target) = &self.migration_backup {
                fs::copy(&self.container, target).map_err(|e| StoreError::Io(e.to_string()))?;
            }
        }
        migrations::run(&conn).map_err(failure)?;
        self.conn = Some(conn);
        self.key = Some(key.clone());
        if before < migrations::LATEST {
            self.migrated_from = Some(before);
            self.save()?;
        }
        Ok(())
    }

    fn lock(&mut self) {
        self.conn = None; // closes the connection; SQLCipher wipes its key
        self.key = None; // zeroized on drop
    }

    fn is_unlocked(&self) -> bool {
        self.conn.is_some()
    }

    fn meta(&self) -> StoreResult<Option<ProjectMeta>> {
        let text: Option<String> = self
            .conn()?
            .query_row("SELECT value FROM meta WHERE key = 'project'", [], |r| r.get(0))
            .optional()
            .map_err(sql)?;
        Ok(text.and_then(|t| serde_json::from_str(&t).ok()))
    }

    fn set_meta(&mut self, meta: &ProjectMeta) -> StoreResult<()> {
        let text = serde_json::to_string(meta).map_err(|e| StoreError::Io(e.to_string()))?;
        self.conn()?
            .execute("INSERT INTO meta(key, value) VALUES('project', ?1) ON CONFLICT(key) DO UPDATE SET value = ?1", [text])
            .map_err(sql)?;
        self.changed()
    }

    fn users(&self) -> StoreResult<Vec<User>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT login, display_name, role, scope_json, is_active, must_change_password, created_at FROM app_user ORDER BY login")
            .map_err(sql)?;
        let rows = stmt.query_map([], read_user).map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn upsert_user(&mut self, u: &User) -> StoreResult<()> {
        let scope = serde_json::to_string(&u.scope).map_err(|e| StoreError::Io(e.to_string()))?;
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO app_user(login, display_name, role, scope_json, is_active, must_change_password, created_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(login) DO UPDATE SET display_name = ?2, role = ?3, scope_json = ?4, is_active = ?5,
               must_change_password = ?6",
            params![u.login, u.display_name, role_text(u.role), scope, u.active, u.must_change_password, u.created_at],
        )
        .map_err(sql)?;
        // Scope also kept as rows (user_scope, ARCHITECTURE §3.1).
        conn.execute("DELETE FROM user_scope WHERE login = ?1", [&u.login])
            .map_err(sql)?;
        for e in &u.scope.entities {
            conn.execute(
                "INSERT INTO user_scope(login, entity_code, bu_code) VALUES(?1, ?2, NULL)",
                params![u.login, e],
            )
            .map_err(sql)?;
        }
        for b in &u.scope.bus {
            conn.execute(
                "INSERT INTO user_scope(login, entity_code, bu_code) VALUES(?1, NULL, ?2)",
                params![u.login, b],
            )
            .map_err(sql)?;
        }
        self.changed()
    }

    fn entities(&self) -> StoreResult<Vec<Entity>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT code, name, sector, currency, fy_start_month, ownership_bps, in_scope_from, in_scope_to, active
                 FROM entity ORDER BY sort, code",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Entity {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    sector: r.get(2)?,
                    currency: r.get(3)?,
                    fy_start_month: r.get(4)?,
                    ownership_bps: r.get(5)?,
                    in_scope_from: r.get(6)?,
                    in_scope_to: r.get(7)?,
                    active: r.get(8)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn upsert_entity(&mut self, e: &Entity) -> StoreResult<()> {
        self.conn()?
            .execute(
                "INSERT INTO entity(code, name, sector, currency, fy_start_month, ownership_bps, in_scope_from, in_scope_to, active, sort)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, (SELECT coalesce(max(sort), 0) + 1 FROM entity))
                 ON CONFLICT(code) DO UPDATE SET name = ?2, sector = ?3, currency = ?4, fy_start_month = ?5,
                   ownership_bps = ?6, in_scope_from = ?7, in_scope_to = ?8, active = ?9",
                params![e.code, e.name, e.sector, e.currency, e.fy_start_month, e.ownership_bps, e.in_scope_from, e.in_scope_to, e.active],
            )
            .map_err(sql)?;
        self.changed()
    }

    fn business_units(&self) -> StoreResult<Vec<BusinessUnit>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT code, name, entity_code, budget_type, role, owner, active FROM business_unit ORDER BY sort, code")
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(BusinessUnit {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    entity: r.get(2)?,
                    budget_type: r.get(3)?,
                    role: r.get(4)?,
                    owner: r.get(5)?,
                    active: r.get(6)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn upsert_business_unit(&mut self, b: &BusinessUnit) -> StoreResult<()> {
        self.conn()?
            .execute(
                "INSERT INTO business_unit(code, name, entity_code, budget_type, role, owner, active, sort)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, (SELECT coalesce(max(sort), 0) + 1 FROM business_unit))
                 ON CONFLICT(code) DO UPDATE SET name = ?2, budget_type = ?4, role = ?5, owner = ?6, active = ?7",
                params![b.code, b.name, b.entity, b.budget_type, b.role, b.owner, b.active],
            )
            .map_err(sql)?;
        self.changed()
    }

    fn take_migration(&mut self) -> Option<u32> {
        self.migrated_from.take()
    }

    fn catalog(&self, kind: &str) -> StoreResult<Vec<String>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare("SELECT data FROM catalog WHERE kind = ?1 ORDER BY sort, key")
            .map_err(sql)?;
        let rows = stmt.query_map([kind], |r| r.get(0)).map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn put_catalog(&mut self, kind: &str, key: &str, sort: i64, json: &str) -> StoreResult<()> {
        self.conn()?
            .execute(
                "INSERT INTO catalog(kind, key, sort, data) VALUES(?1, ?2, ?3, ?4)
                 ON CONFLICT(kind, key) DO UPDATE SET sort = ?3, data = ?4",
                params![kind, key, sort, json],
            )
            .map_err(sql)?;
        self.changed()
    }

    fn delete_catalog(&mut self, kind: &str, key: &str) -> StoreResult<()> {
        self.conn()?
            .execute(
                "DELETE FROM catalog WHERE kind = ?1 AND key = ?2",
                params![kind, key],
            )
            .map_err(sql)?;
        self.changed()
    }

    fn audit_entries(&self, offset: u32, limit: u32) -> StoreResult<Vec<AuditEntry>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT seq, ts, user_login, action, object_type, object_id, before_json, after_json, prev_hash, hash
                 FROM audit_log ORDER BY seq DESC LIMIT ?1 OFFSET ?2",
            )
            .map_err(sql)?;
        let rows = stmt.query_map(params![limit, offset], audit_row).map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn audit_all(&self) -> StoreResult<Vec<AuditEntry>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT seq, ts, user_login, action, object_type, object_id, before_json, after_json, prev_hash, hash
                 FROM audit_log ORDER BY seq",
            )
            .map_err(sql)?;
        let rows = stmt.query_map([], audit_row).map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn audit_last(&self) -> StoreResult<Option<AuditEntry>> {
        Ok(self.audit_entries(0, 1)?.into_iter().next())
    }

    fn audit_count(&self) -> StoreResult<u32> {
        self.conn()?
            .query_row("SELECT count(*) FROM audit_log", [], |r| r.get(0))
            .map_err(sql)
    }

    fn append_audit(&mut self, e: &AuditEntry) -> StoreResult<()> {
        self.conn()?
            .execute(
                "INSERT INTO audit_log(seq, ts, user_login, action, object_type, object_id, before_json, after_json, prev_hash, hash)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![e.seq, e.ts, e.user, e.action, e.object_type, e.object_id, e.before, e.after, e.prev_hash, e.hash],
            )
            .map_err(sql)?;
        self.changed()
    }

    fn batches(&self) -> StoreResult<Vec<ImportBatch>> {
        let conn = self.conn()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, kind, file_name, file_sha256, sheet, mode, rows_read, facts, status, created_at, created_by,
                        cancelled_at, cancelled_by, summary_json FROM import_batch ORDER BY id",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                let summary: String = r.get(13)?;
                Ok(ImportBatch {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    file_name: r.get(2)?,
                    file_sha256: r.get(3)?,
                    sheet: r.get(4)?,
                    mode: r.get(5)?,
                    rows_read: r.get(6)?,
                    facts: r.get(7)?,
                    status: r.get(8)?,
                    created_at: r.get(9)?,
                    created_by: r.get(10)?,
                    cancelled_at: r.get(11)?,
                    cancelled_by: r.get(12)?,
                    summary: serde_json::from_str::<BatchSummary>(&summary).unwrap_or_default(),
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn insert_import(&mut self, b: &ImportBatch, facts: &[NewFact], supersede: &[i64]) -> StoreResult<i64> {
        let summary = serde_json::to_string(&b.summary).map_err(|e| StoreError::Io(e.to_string()))?;
        let conn = self.conn()?;
        let tx = conn.unchecked_transaction().map_err(sql)?;
        tx.execute(
            "INSERT INTO import_batch(kind, file_name, file_sha256, sheet, mode, rows_read, facts, status, created_at,
                                      created_by, cancelled_at, cancelled_by, summary_json)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                b.kind, b.file_name, b.file_sha256, b.sheet, b.mode, b.rows_read, b.facts, b.status, b.created_at,
                b.created_by, b.cancelled_at, b.cancelled_by, summary
            ],
        )
        .map_err(sql)?;
        let id = tx.last_insert_rowid();
        {
            let mut mark = tx
                .prepare("UPDATE fact_amount SET superseded_by = ?1 WHERE id = ?2")
                .map_err(sql)?;
            for fact in supersede {
                mark.execute(params![id, fact]).map_err(sql)?;
            }
            let mut insert = tx
                .prepare(
                    "INSERT INTO fact_amount(batch_id, version, entity, bu, account, period, amount_cents, partner,
                                             source_code, source_label, source_row)
                     VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                )
                .map_err(sql)?;
            for f in facts {
                insert
                    .execute(params![
                        id,
                        f.version,
                        f.entity,
                        f.bu,
                        f.account,
                        f.period,
                        f.cents,
                        f.partner,
                        f.source_code,
                        f.source_label,
                        f.row
                    ])
                    .map_err(sql)?;
            }
        }
        tx.commit().map_err(sql)?;
        self.changed()?;
        Ok(id)
    }

    fn batch_facts(&self, batch: i64, limit: u32) -> StoreResult<Vec<Fact>> {
        let limit = if limit == 0 { -1 } else { i64::from(limit) };
        self.facts_where(
            "batch_id = ?1 ORDER BY source_row, id LIMIT ?2",
            params![batch, limit],
        )
    }

    fn active_facts(&self, kind: &str, version: &str) -> StoreResult<Vec<Fact>> {
        if !self.has_active_batch(kind)? {
            return Ok(Vec::new());
        }
        query_facts(self.conn()?, ACTIVE_FACTS, params![version, kind])
    }

    fn cancel_import(&mut self, batch: i64, at: &str, by: &str) -> StoreResult<()> {
        let conn = self.conn()?;
        let tx = conn.unchecked_transaction().map_err(sql)?;
        let n = tx
            .execute(
                "UPDATE import_batch SET status = 'CANCELLED', cancelled_at = ?2, cancelled_by = ?3 WHERE id = ?1",
                params![batch, at, by],
            )
            .map_err(sql)?;
        if n != 1 {
            return Err(StoreError::Io("unknown batch".into()));
        }
        tx.execute(
            "UPDATE fact_amount SET superseded_by = NULL WHERE superseded_by = ?1",
            params![batch],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        self.changed()
    }

    fn take_dirty(&mut self) -> u64 {
        std::mem::take(&mut self.dirty)
    }

    fn pending_changes(&self) -> u64 {
        self.dirty
    }

    fn label(&self) -> String {
        self.container
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl SqlRepository {
    fn facts_where(&self, clause: &str, args: &[&dyn rusqlite::ToSql]) -> StoreResult<Vec<Fact>> {
        query_facts(self.conn()?, clause, args)
    }

    /// Whether an import batch of `kind` is active (no drivers imported:
    /// nothing to read).
    fn has_active_batch(&self, kind: &str) -> StoreResult<bool> {
        self.conn()?
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM import_batch WHERE status = 'ACTIVE' AND kind = ?1)",
                params![kind],
                |r| r.get(0),
            )
            .map_err(sql)
    }
}

/// Active facts of a version from the batches of a kind. `+version`: SQLite
/// starts from the active batches (batch index), not from every fact of the
/// version; `ORDER BY batch_id, id` is that index's order (no sort) and,
/// facts being appended, the id order (performance audit v0.9.3).
const ACTIVE_FACTS: &str = "+version = ?1 AND superseded_by IS NULL
     AND batch_id IN (SELECT id FROM import_batch WHERE status = 'ACTIVE' AND kind = ?2)
     ORDER BY batch_id, id";

fn query_facts(conn: &Connection, clause: &str, args: &[&dyn rusqlite::ToSql]) -> StoreResult<Vec<Fact>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT id, batch_id, version, entity, bu, account, period, amount_cents, partner, source_code,
                        source_label, source_row, superseded_by FROM fact_amount WHERE {clause}"
        ))
        .map_err(sql)?;
    let rows = stmt
        .query_map(args, |r| {
            Ok(Fact {
                id: r.get(0)?,
                batch: r.get(1)?,
                data: NewFact {
                    version: r.get(2)?,
                    entity: r.get(3)?,
                    bu: r.get(4)?,
                    account: r.get(5)?,
                    period: r.get(6)?,
                    cents: r.get(7)?,
                    partner: r.get(8)?,
                    source_code: r.get(9)?,
                    source_label: r.get(10)?,
                    row: r.get(11)?,
                },
                superseded_by: r.get(12)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<Result<_, _>>().map_err(sql)
}

fn audit_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<AuditEntry> {
    Ok(AuditEntry {
        seq: r.get(0)?,
        ts: r.get(1)?,
        user: r.get(2)?,
        action: r.get(3)?,
        object_type: r.get(4)?,
        object_id: r.get(5)?,
        before: r.get(6)?,
        after: r.get(7)?,
        prev_hash: r.get(8)?,
        hash: r.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use consolida_core::project::repository::Repository;

    #[test]
    fn an_older_file_is_backed_up_before_conversion() {
        let dir = std::env::temp_dir().join(format!("consolida-migration-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Ancien.cbh");
        let key: SecretKey = zeroize::Zeroizing::new([7u8; 32]);
        let mut repo = SqlRepository::create(&file, &dir.join("w1")).unwrap();
        repo.initialize(&key).unwrap();
        // Simulate a file written by v0.2.1 (schema 1).
        repo.conn()
            .unwrap()
            .execute_batch(
                "DROP TABLE catalog; DROP TABLE fact_amount; DROP TABLE import_batch;
                 DELETE FROM schema_migration WHERE version >= 2;",
            )
            .unwrap();
        repo.save().unwrap();
        repo.lock();
        drop(repo);

        let backup = dir.join("avant.cbh.bak");
        let mut reopened = SqlRepository::open(&file, &dir.join("w2")).unwrap();
        reopened.set_migration_backup(backup.clone());
        reopened.unlock(&key).unwrap();
        assert!(backup.is_file(), "the old file is kept before conversion");
        assert_eq!(reopened.take_migration(), Some(1));
        assert_eq!(reopened.take_migration(), None);
        reopened.put_catalog("driver_unit", "FTE", 0, "{}").unwrap();
        assert_eq!(reopened.catalog("driver_unit").unwrap().len(), 1);
        assert!(reopened.batches().unwrap().is_empty());

        // A current file is not copied again.
        reopened.lock();
        drop(reopened);
        fs::remove_file(&backup).unwrap();
        let mut current = SqlRepository::open(&file, &dir.join("w3")).unwrap();
        current.set_migration_backup(backup.clone());
        current.unlock(&key).unwrap();
        assert!(!backup.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
