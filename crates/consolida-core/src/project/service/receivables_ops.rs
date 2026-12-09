//! Customer data (v1.8.0): the ledger of each entity (`receivable_ledger`
//! in the catalog, key `entity`) and the aged balances computed elsewhere
//! (`receivable_aged`, key `entity|date`). A new import replaces the
//! ledger of the entities it holds, or the aged balance of the same
//! entity and date.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::import::table::TableRecord;
use crate::receivables::{AgedSnapshot, Ledger};
use crate::security::permissions::{Permission, Target};

pub(crate) const LEDGERS: &str = "receivable_ledger";
pub(crate) const AGED: &str = "receivable_aged";

/// Which customer data: the ledger, or an aged balance at a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ReceivableSourceKind {
    Ledger,
    Aged,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ReceivablesDeleteRequest {
    pub entity: String,
    pub kind: ReceivableSourceKind,
    /// Date of the aged balance (`YYYY-MM-DD`).
    pub date: Option<String>,
}

fn aged_key(entity: &str, date: &str) -> String {
    format!("{entity}|{date}")
}

impl ProjectService {
    pub(crate) fn ledgers(&self) -> ServiceResult<Vec<Ledger>> {
        Ok(self
            .repo
            .catalog(LEDGERS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Ledger>(j).ok())
            .collect())
    }

    pub(crate) fn aged_snapshots(&self) -> ServiceResult<Vec<AgedSnapshot>> {
        let mut out: Vec<AgedSnapshot> = self
            .repo
            .catalog(AGED)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<AgedSnapshot>(j).ok())
            .collect();
        out.sort_by(|a, b| (&a.entity, &a.date).cmp(&(&b.entity, &b.date)));
        Ok(out)
    }

    pub(crate) fn put_ledger(&mut self, l: &Ledger) -> ServiceResult<()> {
        let json = serde_json::to_string(l).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(LEDGERS, &l.entity, 0, &json).map_err(store)
    }

    pub(crate) fn put_aged(&mut self, a: &AgedSnapshot) -> ServiceResult<()> {
        let json = serde_json::to_string(a).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(AGED, &aged_key(&a.entity, &a.date), 0, &json)
            .map_err(store)
    }

    /// `L|entity` and `A|entity|date` of the customer data already there.
    pub(crate) fn receivable_keys(&self) -> ServiceResult<HashSet<String>> {
        let mut out: HashSet<String> = self
            .ledgers()?
            .iter()
            .map(|l| format!("L|{}", l.entity))
            .collect();
        out.extend(
            self.aged_snapshots()?
                .iter()
                .map(|a| format!("A|{}|{}", a.entity, a.date)),
        );
        Ok(out)
    }

    /// Writes the customer rows of an import (batch `batch`): one ledger
    /// per entity, one aged balance per entity and date.
    pub(crate) fn write_receivables(&mut self, records: &[TableRecord], batch: i64) -> ServiceResult<()> {
        let mut ledgers: BTreeMap<String, Ledger> = BTreeMap::new();
        let mut aged: BTreeMap<(String, String), AgedSnapshot> = BTreeMap::new();
        for r in records {
            match r {
                TableRecord::LedgerEntry { entity, name, entry } => {
                    let l = ledgers.entry(entity.clone()).or_insert_with(|| Ledger {
                        entity: entity.clone(),
                        batch,
                        ..Ledger::default()
                    });
                    if !name.is_empty() {
                        l.names.insert(entry.customer.clone(), name.clone());
                    }
                    l.entries.push(entry.clone());
                }
                TableRecord::AgedLine {
                    entity,
                    date,
                    name,
                    line,
                } => {
                    let a = aged
                        .entry((entity.clone(), date.clone()))
                        .or_insert_with(|| AgedSnapshot {
                            entity: entity.clone(),
                            date: date.clone(),
                            batch,
                            ..AgedSnapshot::default()
                        });
                    if !name.is_empty() {
                        a.names.insert(line.customer.clone(), name.clone());
                    }
                    // A customer listed twice adds up.
                    match a.lines.iter_mut().find(|x| x.customer == line.customer) {
                        Some(x) => x.add(line),
                        None => a.lines.push(line.clone()),
                    }
                }
                _ => {}
            }
        }
        for l in ledgers.values() {
            self.put_ledger(l)?;
        }
        for a in aged.values() {
            self.put_aged(a)?;
        }
        Ok(())
    }

    /// Removes the ledger of an entity, or one of its aged balances.
    pub fn receivables_delete(&mut self, req: ReceivablesDeleteRequest, now_ms: i64) -> ServiceResult<()> {
        self.require(now_ms, Permission::EditData, Target::Entity(&req.entity))?;
        let (kind, key) = match req.kind {
            ReceivableSourceKind::Ledger => (LEDGERS, req.entity.clone()),
            ReceivableSourceKind::Aged => {
                let date = req
                    .date
                    .as_deref()
                    .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
                (AGED, aged_key(&req.entity, date))
            }
        };
        let exists = match req.kind {
            ReceivableSourceKind::Ledger => self.ledgers()?.iter().any(|l| l.entity == req.entity),
            ReceivableSourceKind::Aged => self
                .aged_snapshots()?
                .iter()
                .any(|a| aged_key(&a.entity, &a.date) == key),
        };
        if !exists {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        self.repo.delete_catalog(kind, &key).map_err(store)?;
        self.audit(now_ms, "RECEIVABLES_DELETE", kind, &key, Some(&req), None::<&()>)
    }
}
