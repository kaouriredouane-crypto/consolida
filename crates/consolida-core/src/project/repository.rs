//! Storage abstraction. Two implementations: in memory (WASM demo mode
//! and tests) and SQLCipher (desktop, crate `consolida-store`).

use thiserror::Error;

use super::data::{Fact, ImportBatch, NewFact};
use super::model::{BusinessUnit, Entity, ProjectMeta, User};
use crate::audit::AuditEntry;
use crate::security::crypto::{Envelope, EnvelopeKind, SecretKey};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StoreError {
    #[error("the project store is locked")]
    Locked,
    #[error("storage failure: {0}")]
    Io(String),
    #[error("unsupported project file version {0}")]
    Version(u32),
}

pub type StoreResult<T> = Result<T, StoreError>;

/// Persistence of a project. Envelopes live in the clear header and are
/// readable while the store is locked; everything else needs the key.
pub trait Repository: Send {
    // --- header (readable while locked) ---
    fn envelopes(&self) -> Vec<Envelope>;
    fn put_envelope(&mut self, envelope: Envelope) -> StoreResult<()>;
    fn remove_envelope(&mut self, kind: EnvelopeKind, owner: &str) -> StoreResult<()>;

    // --- encryption state ---
    /// Creates an empty encrypted store protected by `key`.
    fn initialize(&mut self, key: &SecretKey) -> StoreResult<()>;
    /// Opens the encrypted store (fails if `key` is wrong).
    fn unlock(&mut self, key: &SecretKey) -> StoreResult<()>;
    /// Closes the store and wipes the key from memory.
    fn lock(&mut self);
    fn is_unlocked(&self) -> bool;

    // --- data (needs the key) ---
    fn meta(&self) -> StoreResult<Option<ProjectMeta>>;
    fn set_meta(&mut self, meta: &ProjectMeta) -> StoreResult<()>;
    fn users(&self) -> StoreResult<Vec<User>>;
    fn upsert_user(&mut self, user: &User) -> StoreResult<()>;
    fn entities(&self) -> StoreResult<Vec<Entity>>;
    fn upsert_entity(&mut self, entity: &Entity) -> StoreResult<()>;
    fn business_units(&self) -> StoreResult<Vec<BusinessUnit>>;
    fn upsert_business_unit(&mut self, bu: &BusinessUnit) -> StoreResult<()>;
    fn audit_entries(&self, offset: u32, limit: u32) -> StoreResult<Vec<AuditEntry>>;
    fn audit_all(&self) -> StoreResult<Vec<AuditEntry>>;
    fn audit_last(&self) -> StoreResult<Option<AuditEntry>>;
    fn audit_count(&self) -> StoreResult<u32>;
    fn append_audit(&mut self, entry: &AuditEntry) -> StoreResult<()>;
    /// Reference data (`catalog` table): JSON records by kind and key,
    /// returned in (sort, key) order.
    fn catalog(&self, kind: &str) -> StoreResult<Vec<String>>;
    fn put_catalog(&mut self, kind: &str, key: &str, sort: i64, json: &str) -> StoreResult<()>;
    fn delete_catalog(&mut self, kind: &str, key: &str) -> StoreResult<()>;

    /// Import batches, oldest first.
    fn batches(&self) -> StoreResult<Vec<ImportBatch>>;
    /// Writes a batch and its facts, and marks `supersede` (facts of
    /// earlier batches) as replaced by it, atomically. Returns its id.
    fn insert_import(
        &mut self,
        batch: &ImportBatch,
        facts: &[NewFact],
        supersede: &[i64],
    ) -> StoreResult<i64>;
    /// Facts of a batch, in row order (`limit` 0: all).
    fn batch_facts(&self, batch: i64, limit: u32) -> StoreResult<Vec<Fact>>;
    /// Active facts (batch not cancelled, not replaced) of a version, from
    /// the batches of one kind (`AMOUNTS` in cents, `DRIVERS` in hundredths).
    fn active_facts(&self, kind: &str, version: &str) -> StoreResult<Vec<Fact>>;
    /// Cancels a batch (logical deletion) and restores the facts it had
    /// replaced, atomically.
    fn cancel_import(&mut self, batch: i64, at: &str, by: &str) -> StoreResult<()>;

    /// Schema version before a conversion done when unlocking, once.
    fn take_migration(&mut self) -> Option<u32> {
        None
    }
    /// Number of writes since the last call (backup scheduler, EX-B01).
    fn take_dirty(&mut self) -> u64 {
        0
    }
    /// Writes not yet covered by a backup, without resetting the counter
    /// (save indicator of the top bar).
    fn pending_changes(&self) -> u64 {
        0
    }
    /// Human name of the store (file name or « démonstration »).
    fn label(&self) -> String;
    /// Downcasting hook (tests simulate a manual alteration of the file).
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}
