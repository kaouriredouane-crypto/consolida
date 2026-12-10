//! Import of reference tables (exchange rates, entities, business units)
//! from the staged sheet. The whole sheet is refused while one row is
//! wrong: nothing is half-imported.

use serde::{Deserialize, Serialize};

use super::{err, store, ProjectService, ServiceResult};
use crate::import::table::{
    analyze_table, prepare_table, TableCheck, TableConfig, TableContext, TableKind, TablePrepared,
    TableRecord,
};
use crate::project::data::{BatchSummary, ImportBatch};
use crate::project::settings::SettingRecord;
use crate::project::time::iso8601;
use std::collections::HashSet;

use crate::security::permissions::{allowed, Permission, Target};

/// What a reference import wrote (recorded in the list of imports).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TableResult {
    pub batch: ImportBatch,
    pub created: u32,
    pub updated: u32,
}

fn invalid(key: &str) -> crate::error::AppError {
    err("INVALID_INPUT", key)
}

impl ProjectService {
    /// Reference tables need the structure right; the register of fixed
    /// assets, the right to enter data on each row's entity.
    fn table_right(&mut self, kind: TableKind, now_ms: i64) -> ServiceResult<Option<HashSet<String>>> {
        if kind == TableKind::Employees {
            self.require(now_ms, Permission::ViewSalaries, Target::Global)?;
            return Ok(None);
        }
        if !matches!(
            kind,
            TableKind::Leases
                | TableKind::Assets
                | TableKind::Investments
                | TableKind::Receivables
                | TableKind::AgedReceivables
        ) {
            self.require(now_ms, Permission::ManageStructure, Target::Global)?;
            return Ok(None);
        }
        let user = self.guard(now_ms, false)?;
        let editable: HashSet<String> = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .filter(|e| {
                allowed(
                    user.role,
                    &user.scope,
                    Permission::EditData,
                    Target::Entity(&e.code),
                )
            })
            .map(|e| e.code)
            .collect();
        if editable.is_empty() {
            return Err(err("FORBIDDEN", "errors.forbidden"));
        }
        Ok(Some(editable))
    }

    fn table_prepared(&mut self, config: &TableConfig, now_ms: i64) -> ServiceResult<TablePrepared> {
        let editable = self.table_right(config.kind, now_ms)?;
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let settings = self.load_settings()?;
        let meta = self.meta_required()?;
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        let register = self.register()?;
        let planned = self.planned()?;
        let receivables = self.receivable_keys()?;
        let participations = self.participations()?;
        let ifrs_keys = self.ifrs_keys()?;
        let ctx = TableContext {
            settings: &settings,
            entities: &entities,
            bus: &bus,
            currency: &meta.currency,
            register: &register,
            planned: &planned,
            receivables: &receivables,
            participations: &participations,
            ifrs_keys: &ifrs_keys,
            editable: editable.as_ref(),
        };
        prepare_table(&staged.grid, config, &ctx).map_err(invalid)
    }

    /// Columns detected in the staged sheet for a kind of table.
    pub fn analyze_table(&mut self, kind: TableKind, now_ms: i64) -> ServiceResult<TableConfig> {
        self.table_right(kind, now_ms)?;
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        Ok(analyze_table(kind, &staged.grid))
    }

    pub fn check_table(&mut self, config: &TableConfig, now_ms: i64) -> ServiceResult<TableCheck> {
        Ok(self.table_prepared(config, now_ms)?.check)
    }

    /// Writes the records of the sheet (created or updated) and records
    /// the import in the list (it is not cancellable: the records are
    /// corrected in the reference pages).
    pub fn commit_table(&mut self, config: &TableConfig, now_ms: i64) -> ServiceResult<TableResult> {
        let p = self.table_prepared(config, now_ms)?;
        if p.check.blocking {
            return Err(invalid("import.errors.blocking"));
        }
        if p.records.is_empty() {
            return Err(invalid("import.errors.nothing"));
        }
        let mut entities = std::collections::BTreeSet::new();
        let mut periods = std::collections::BTreeSet::new();
        let mut versions = std::collections::BTreeSet::new();
        for record in &p.records {
            match record {
                TableRecord::Rate(r) => {
                    periods.insert(r.period.clone());
                    self.write(&SettingRecord::Rate(r.clone()))?;
                }
                TableRecord::Entity(e) => {
                    entities.insert(e.code.clone());
                    self.repo.upsert_entity(e).map_err(store)?;
                }
                TableRecord::Bu(b) => {
                    entities.insert(b.entity.clone());
                    self.repo.upsert_business_unit(b).map_err(store)?;
                }
                TableRecord::Asset(a) => {
                    entities.insert(a.entity.clone());
                    self.put_asset(a)?;
                }
                TableRecord::Investment(i) => {
                    entities.insert(i.entity.clone());
                    versions.insert(i.version.clone());
                    self.put_investment(i)?;
                }
                TableRecord::LedgerEntry { entity, entry, .. } => {
                    entities.insert(entity.clone());
                    if let Some(p) = entry.date.get(..7) {
                        periods.insert(p.to_owned());
                    }
                }
                TableRecord::Link(l) => {
                    entities.insert(l.subsidiary.clone());
                    self.put_participation(l)?;
                }
                TableRecord::Lease(l) => {
                    entities.insert(l.entity.clone());
                    self.put_lease(l)?;
                }
                TableRecord::Employee(e) => {
                    entities.insert(e.entity.clone());
                    self.put_employee(e)?;
                }
                TableRecord::AgedLine { entity, date, .. } => {
                    entities.insert(entity.clone());
                    if let Some(p) = date.get(..7) {
                        periods.insert(p.to_owned());
                    }
                }
            }
        }
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let login = self
            .session
            .as_ref()
            .map(|s| s.user.login.clone())
            .unwrap_or_default();
        let count = u32::try_from(p.records.len()).unwrap_or(u32::MAX);
        let mut batch = ImportBatch {
            id: 0,
            kind: config.kind.batch_kind().into(),
            file_name: staged.file_name.clone(),
            file_sha256: staged.file_sha256.clone(),
            sheet: staged.sheet.clone(),
            mode: "ADD".into(),
            rows_read: p.check.rows_read,
            facts: count,
            status: "ACTIVE".into(),
            created_at: iso8601(now_ms),
            created_by: login,
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: versions.into_iter().collect(),
                entities: entities.into_iter().collect(),
                periods: periods.into_iter().collect(),
                ..BatchSummary::default()
            },
        };
        batch.id = self.repo.insert_import(&batch, &[], &[]).map_err(store)?;
        if matches!(config.kind, TableKind::Receivables | TableKind::AgedReceivables) {
            self.write_receivables(&p.records, batch.id)?;
        }
        self.staged = None;
        let detail = (&batch, p.check.created, p.check.updated);
        self.audit(
            now_ms,
            "IMPORT_TABLE",
            "import_batch",
            &batch.id.to_string(),
            None::<&()>,
            Some(&detail),
        )?;
        Ok(TableResult {
            batch,
            created: p.check.created,
            updated: p.check.updated,
        })
    }
}
