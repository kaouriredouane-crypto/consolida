//! In-memory repository (browser demo mode, end-to-end tests, unit tests).
//! Data is kept only while the key is known, to mirror encryption at rest:
//! locking keeps an opaque copy that `unlock` restores with the same key.

use std::collections::BTreeMap;

use super::data::{Fact, ImportBatch, NewFact};
use super::model::{BusinessUnit, Entity, ProjectMeta, User};
use super::repository::{Repository, StoreError, StoreResult};
use crate::audit::AuditEntry;
use crate::security::crypto::{Envelope, EnvelopeKind, SecretKey};

#[derive(Debug, Clone, Default)]
struct Data {
    meta: Option<ProjectMeta>,
    users: Vec<User>,
    entities: Vec<Entity>,
    bus: Vec<BusinessUnit>,
    audit: Vec<AuditEntry>,
    /// (kind, key) → (sort, JSON).
    catalog: BTreeMap<(String, String), (i64, String)>,
    batches: Vec<ImportBatch>,
    facts: Vec<Fact>,
}

#[derive(Default)]
pub struct MemoryRepository {
    envelopes: Vec<Envelope>,
    /// Data and the key that protects it.
    sealed: Option<(SecretKey, Data)>,
    unlocked: bool,
    dirty: u64,
}

impl MemoryRepository {
    pub fn new() -> Self {
        Self::default()
    }

    fn data(&self) -> StoreResult<&Data> {
        match (&self.sealed, self.unlocked) {
            (Some((_, d)), true) => Ok(d),
            _ => Err(StoreError::Locked),
        }
    }

    fn data_mut(&mut self) -> StoreResult<&mut Data> {
        self.dirty += 1;
        match (&mut self.sealed, self.unlocked) {
            (Some((_, d)), true) => Ok(d),
            _ => Err(StoreError::Locked),
        }
    }

    /// Test helper: direct access to the stored audit log (to simulate a
    /// manual alteration of the file).
    pub fn audit_mut(&mut self) -> StoreResult<&mut Vec<AuditEntry>> {
        Ok(&mut self.data_mut()?.audit)
    }
}

fn upsert<T: Clone>(items: &mut Vec<T>, item: &T, same: impl Fn(&T) -> bool) {
    match items.iter_mut().find(|x| same(x)) {
        Some(existing) => *existing = item.clone(),
        None => items.push(item.clone()),
    }
}

impl Repository for MemoryRepository {
    fn envelopes(&self) -> Vec<Envelope> {
        self.envelopes.clone()
    }

    fn put_envelope(&mut self, envelope: Envelope) -> StoreResult<()> {
        let (kind, owner) = (envelope.kind, envelope.owner.clone());
        upsert(&mut self.envelopes, &envelope, |e| {
            e.kind == kind && e.owner.eq_ignore_ascii_case(&owner)
        });
        Ok(())
    }

    fn remove_envelope(&mut self, kind: EnvelopeKind, owner: &str) -> StoreResult<()> {
        self.envelopes
            .retain(|e| !(e.kind == kind && e.owner.eq_ignore_ascii_case(owner)));
        Ok(())
    }

    fn initialize(&mut self, key: &SecretKey) -> StoreResult<()> {
        self.sealed = Some((key.clone(), Data::default()));
        self.unlocked = true;
        Ok(())
    }

    fn unlock(&mut self, key: &SecretKey) -> StoreResult<()> {
        match &self.sealed {
            Some((k, _)) if **k == **key => {
                self.unlocked = true;
                Ok(())
            }
            _ => Err(StoreError::Locked),
        }
    }

    fn lock(&mut self) {
        self.unlocked = false;
    }

    fn is_unlocked(&self) -> bool {
        self.unlocked
    }

    fn meta(&self) -> StoreResult<Option<ProjectMeta>> {
        Ok(self.data()?.meta.clone())
    }

    fn set_meta(&mut self, meta: &ProjectMeta) -> StoreResult<()> {
        self.data_mut()?.meta = Some(meta.clone());
        Ok(())
    }

    fn users(&self) -> StoreResult<Vec<User>> {
        Ok(self.data()?.users.clone())
    }

    fn upsert_user(&mut self, user: &User) -> StoreResult<()> {
        let login = user.login.clone();
        upsert(&mut self.data_mut()?.users, user, |u| {
            u.login.eq_ignore_ascii_case(&login)
        });
        Ok(())
    }

    fn entities(&self) -> StoreResult<Vec<Entity>> {
        Ok(self.data()?.entities.clone())
    }

    fn upsert_entity(&mut self, entity: &Entity) -> StoreResult<()> {
        let code = entity.code.clone();
        upsert(&mut self.data_mut()?.entities, entity, |e| e.code == code);
        Ok(())
    }

    fn business_units(&self) -> StoreResult<Vec<BusinessUnit>> {
        Ok(self.data()?.bus.clone())
    }

    fn upsert_business_unit(&mut self, bu: &BusinessUnit) -> StoreResult<()> {
        let code = bu.code.clone();
        upsert(&mut self.data_mut()?.bus, bu, |b| b.code == code);
        Ok(())
    }

    fn audit_entries(&self, offset: u32, limit: u32) -> StoreResult<Vec<AuditEntry>> {
        let all = &self.data()?.audit;
        Ok(all
            .iter()
            .rev()
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    fn audit_all(&self) -> StoreResult<Vec<AuditEntry>> {
        Ok(self.data()?.audit.clone())
    }

    fn audit_last(&self) -> StoreResult<Option<AuditEntry>> {
        Ok(self.data()?.audit.last().cloned())
    }

    fn audit_count(&self) -> StoreResult<u32> {
        Ok(self.data()?.audit.len() as u32)
    }

    fn append_audit(&mut self, entry: &AuditEntry) -> StoreResult<()> {
        self.data_mut()?.audit.push(entry.clone());
        Ok(())
    }

    fn take_dirty(&mut self) -> u64 {
        std::mem::take(&mut self.dirty)
    }

    fn pending_changes(&self) -> u64 {
        self.dirty
    }

    fn catalog(&self, kind: &str) -> StoreResult<Vec<String>> {
        let mut rows: Vec<(&i64, &String, &String)> = self
            .data()?
            .catalog
            .iter()
            .filter(|((k, _), _)| k == kind)
            .map(|((_, key), (sort, json))| (sort, key, json))
            .collect();
        rows.sort();
        Ok(rows.into_iter().map(|(_, _, json)| json.clone()).collect())
    }

    fn put_catalog(&mut self, kind: &str, key: &str, sort: i64, json: &str) -> StoreResult<()> {
        self.data_mut()?
            .catalog
            .insert((kind.to_owned(), key.to_owned()), (sort, json.to_owned()));
        Ok(())
    }

    fn delete_catalog(&mut self, kind: &str, key: &str) -> StoreResult<()> {
        self.data_mut()?
            .catalog
            .remove(&(kind.to_owned(), key.to_owned()));
        Ok(())
    }

    fn batches(&self) -> StoreResult<Vec<ImportBatch>> {
        Ok(self.data()?.batches.clone())
    }

    fn insert_import(
        &mut self,
        batch: &ImportBatch,
        facts: &[NewFact],
        supersede: &[i64],
    ) -> StoreResult<i64> {
        let d = self.data_mut()?;
        let id = d.batches.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        d.batches.push(ImportBatch { id, ..batch.clone() });
        for f in d.facts.iter_mut().filter(|f| supersede.contains(&f.id)) {
            f.superseded_by = Some(id);
        }
        let first = d.facts.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        for (next, data) in (first..).zip(facts) {
            d.facts.push(Fact {
                id: next,
                batch: id,
                data: data.clone(),
                superseded_by: None,
            });
        }
        Ok(id)
    }

    fn batch_facts(&self, batch: i64, limit: u32) -> StoreResult<Vec<Fact>> {
        let mut out: Vec<Fact> = self
            .data()?
            .facts
            .iter()
            .filter(|f| f.batch == batch)
            .cloned()
            .collect();
        out.sort_by_key(|f| (f.data.row, f.id));
        if limit > 0 {
            out.truncate(limit as usize);
        }
        Ok(out)
    }

    fn active_facts(&self, kind: &str, version: &str) -> StoreResult<Vec<Fact>> {
        let d = self.data()?;
        let active: Vec<i64> = d
            .batches
            .iter()
            .filter(|b| b.status == "ACTIVE" && b.kind == kind)
            .map(|b| b.id)
            .collect();
        Ok(d.facts
            .iter()
            .filter(|f| f.data.version == version && f.superseded_by.is_none() && active.contains(&f.batch))
            .cloned()
            .collect())
    }

    fn cancel_import(&mut self, batch: i64, at: &str, by: &str) -> StoreResult<()> {
        let d = self.data_mut()?;
        let b = d
            .batches
            .iter_mut()
            .find(|b| b.id == batch)
            .ok_or_else(|| StoreError::Io("unknown batch".into()))?;
        b.status = "CANCELLED".into();
        b.cancelled_at = Some(at.to_owned());
        b.cancelled_by = Some(by.to_owned());
        for f in d.facts.iter_mut().filter(|f| f.superseded_by == Some(batch)) {
            f.superseded_by = None;
        }
        Ok(())
    }

    fn label(&self) -> String {
        "demo".to_owned()
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
