//! Import operations (PRD §4.3): the sheet sent by the interface is kept
//! in memory while the wizard runs (staging), checked as often as the user
//! changes the configuration, then written as one batch. Every row is
//! revalidated here (ARCHITECTURE §4), whatever the interface did.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};

use super::{err, forbidden, store, ProjectService, ServiceResult};
use crate::import::profile::{self, ImportProfile, MAX_PROFILES};
use crate::import::unallocated_bu;
use crate::import::{
    self, prepare, ImportCheck, ImportConfig, ImportContext, ImportTarget, Issue, IssueCount, Prepared,
    Record, Severity, SheetAnalysis, MAX_CELL_BYTES, MAX_ROWS,
};
use crate::project::data::{BatchSummary, Fact, ImportBatch, NewFact};
use crate::project::time::iso8601;
use crate::security::permissions::{access, allowed, Access, Permission, Target};

/// The sheet being imported (kept in memory only).
pub struct Staged {
    pub(super) file_name: String,
    pub(super) file_sha256: String,
    pub(super) sheet: String,
    pub(super) grid: Vec<Vec<String>>,
}

/// Name of the BU created for figures imported without a BU.
pub(super) const UNALLOCATED_NAME: &str = "Non réparti";

/// Catalog kind of the import profiles (EX-I11).
const PROFILE_KIND: &str = "IMPORT_PROFILE";

/// A saved profile recognised in the staged sheet, with its settings
/// adapted to this file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProfileMatch {
    pub name: String,
    pub config: ImportConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SaveProfileRequest {
    pub name: String,
    pub config: ImportConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StageRequest {
    pub file_name: String,
    /// SHA-256 of the file, in hexadecimal (computed by the interface).
    pub file_sha256: String,
    pub sheet: String,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StageResult {
    pub analysis: SheetAnalysis,
    /// Active batches of the same file (step 1 warning).
    pub duplicates: Vec<ImportBatch>,
    /// Saved profile whose header matches this sheet (EX-I11).
    pub profile: Option<ProfileMatch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CommitRequest {
    pub config: ImportConfig,
    /// `ADD` or `REPLACE`.
    pub mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BatchDetail {
    pub batch: ImportBatch,
    /// First rows of the batch, for the trace back to the file.
    pub facts: Vec<Fact>,
}

const SHA_LEN: usize = 64;

fn batch_kind(target: ImportTarget) -> &'static str {
    match target {
        ImportTarget::Amounts => "AMOUNTS",
        ImportTarget::Drivers => "DRIVERS",
    }
}

/// Kind of the batches of balance-sheet positions (classes 1 to 5 of a
/// trial balance), signed debit − credit.
pub const POSITIONS_KIND: &str = "POSITIONS";

/// What the sibling batches of one file share.
struct BatchHeader {
    file_name: String,
    file_sha256: String,
    sheet: String,
    mode: String,
    rows_read: u32,
    created_at: String,
    created_by: String,
}

impl BatchHeader {
    fn batch(&self, kind: &str, records: &[Record], replaced: usize) -> ImportBatch {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let set = |f: fn(&Record) -> &String| -> Vec<String> {
            records
                .iter()
                .map(f)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .cloned()
                .collect()
        };
        ImportBatch {
            id: 0,
            kind: kind.into(),
            file_name: self.file_name.clone(),
            file_sha256: self.file_sha256.clone(),
            sheet: self.sheet.clone(),
            mode: self.mode.clone(),
            rows_read: self.rows_read,
            facts: count(records.len()),
            status: "ACTIVE".into(),
            created_at: self.created_at.clone(),
            created_by: self.created_by.clone(),
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: set(|r| &r.version),
                entities: set(|r| &r.entity),
                bus: set(|r| &r.bu),
                periods: set(|r| &r.period),
                total_cents: records.iter().map(|r| r.cents).sum(),
                replaced: count(replaced),
                to_classify: if kind == POSITIONS_KIND {
                    0
                } else {
                    count(records.iter().filter(|r| r.account.is_none()).count())
                },
            },
        }
    }
}

/// Another active batch written from the same file at the same commit
/// (the result and balance-sheet halves of a trial balance).
fn is_sibling(of: &ImportBatch, b: &ImportBatch) -> bool {
    let halves = |k: &str| k == "AMOUNTS" || k == POSITIONS_KIND;
    b.id != of.id
        && b.kind != of.kind
        && b.status == "ACTIVE"
        && halves(&b.kind)
        && halves(&of.kind)
        && b.file_sha256 == of.file_sha256
        && b.sheet == of.sheet
        && b.created_at == of.created_at
        && b.created_by == of.created_by
}

fn new_fact(r: Record) -> NewFact {
    NewFact {
        version: r.version,
        entity: r.entity,
        bu: r.bu,
        account: r.account,
        period: r.period,
        cents: r.cents,
        partner: r.partner,
        source_code: r.source_code,
        source_label: r.source_label,
        row: r.row,
    }
}

fn invalid(key: &str) -> crate::error::AppError {
    err("INVALID_INPUT", key)
}

fn mark_blocking(check: &mut ImportCheck, key: &str, value: &str) {
    let found = check.counts.iter_mut().find(|c| c.key == key);
    match found {
        Some(c) => c.count += 1,
        None => check.counts.push(IssueCount {
            severity: Severity::Error,
            key: key.to_owned(),
            count: 1,
        }),
    }
    check.issues.push(Issue {
        severity: Severity::Error,
        key: key.to_owned(),
        row: None,
        column: None,
        value: value.to_owned(),
    });
    check.blocking = true;
}

impl ProjectService {
    /// Receives a sheet, checks its size and detects its layout.
    pub fn stage_import(&mut self, req: StageRequest, now_ms: i64) -> ServiceResult<StageResult> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::EditData) == Access::Denied {
            return Err(forbidden());
        }
        let sha_ok =
            req.file_sha256.len() == SHA_LEN && req.file_sha256.chars().all(|c| c.is_ascii_hexdigit());
        if !sha_ok || req.file_name.trim().is_empty() || req.file_name.len() > 255 || req.sheet.len() > 120 {
            return Err(invalid("import.errors.file"));
        }
        if req.rows.len() > MAX_ROWS {
            return Err(invalid("import.errors.tooManyRows"));
        }
        if req.rows.iter().flatten().any(|c| c.len() > MAX_CELL_BYTES) {
            return Err(invalid("import.errors.cellTooLarge"));
        }
        if req.rows.iter().all(|r| r.iter().all(|c| c.trim().is_empty())) {
            return Err(invalid("import.errors.emptySheet"));
        }
        let analysis = import::analyze(&req.rows);
        let profiles = self.profiles()?;
        let profile = profile::find(&profiles, &req.rows).map(|p| ProfileMatch {
            name: p.name.clone(),
            config: profile::apply(p, &analysis),
        });
        let sha = req.file_sha256.to_lowercase();
        let duplicates = self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .filter(|b| b.status == "ACTIVE" && b.file_sha256 == sha)
            .collect();
        self.staged = Some(Staged {
            file_name: req.file_name.trim().to_owned(),
            file_sha256: sha,
            sheet: req.sheet,
            grid: req.rows,
        });
        Ok(StageResult {
            analysis,
            duplicates,
            profile,
        })
    }

    fn prepared(&mut self, config: &ImportConfig, now_ms: i64) -> ServiceResult<Prepared> {
        let user = self.guard(now_ms, false)?;
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let settings = self.load_settings()?;
        let meta = self.meta_required()?;
        let entities = self.repo.entities().map_err(store)?;
        let bus = self.repo.business_units().map_err(store)?;
        let ctx = ImportContext {
            settings: &settings,
            entities: &entities,
            bus: &bus,
            unmapped_policy: &meta.unmapped_policy,
        };
        let mut p = prepare(&staged.grid, config, &ctx).map_err(invalid)?;
        // Scope: an entity controller imports for their entities and BUs only.
        let pairs: BTreeSet<(&str, &str)> = p
            .records
            .iter()
            .map(|r| (r.entity.as_str(), r.bu.as_str()))
            .collect();
        let denied: Vec<String> = pairs
            .into_iter()
            .filter(|(e, b)| {
                !allowed(
                    user.role,
                    &user.scope,
                    Permission::EditData,
                    Target::Bu { entity: e, bu: b },
                )
            })
            .map(|(e, b)| format!("{e} · {b}"))
            .collect();
        for d in denied {
            mark_blocking(&mut p.check, "import.issues.outOfScope", &d);
        }
        Ok(p)
    }

    /// Steps 6 to 8: mapping, controls and preview for a configuration.
    pub fn check_import(&mut self, config: &ImportConfig, now_ms: i64) -> ServiceResult<ImportCheck> {
        Ok(self.prepared(config, now_ms)?.check)
    }

    /// Creates the « Non réparti » BU of each entity that receives figures
    /// without a BU (`UNALLOCATED`), before the batch is written.
    fn create_unallocated_bus(&mut self, p: &Prepared, now_ms: i64) -> ServiceResult<()> {
        let entities: BTreeSet<&str> = p
            .records
            .iter()
            .filter(|r| r.bu == unallocated_bu(&r.entity))
            .map(|r| r.entity.as_str())
            .collect();
        for entity in entities {
            self.ensure_unallocated_bu(entity, now_ms)?;
        }
        Ok(())
    }

    /// Step 9: writes the batch (`ADD`), or replaces the data of the same
    /// version, entity and BU on the periods concerned (`REPLACE`).
    pub fn commit_import(&mut self, req: CommitRequest, now_ms: i64) -> ServiceResult<ImportBatch> {
        if req.mode != "ADD" && req.mode != "REPLACE" {
            return Err(invalid("import.errors.mode"));
        }
        let p = self.prepared(&req.config, now_ms)?;
        let settings = self.load_settings()?;
        if let Some(v) = settings
            .versions
            .iter()
            .find(|v| v.locked && p.check.versions.contains(&v.code))
        {
            let code = v.code.clone();
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &code,
                None::<&()>,
                None::<&()>,
            );
            return Err(invalid("import.errors.locked"));
        }
        if p.check.blocking {
            return Err(invalid("import.errors.blocking"));
        }
        if p.records.is_empty() && p.positions.is_empty() {
            return Err(invalid("import.errors.nothing"));
        }
        self.create_unallocated_bus(&p, now_ms)?;
        let login = self
            .session
            .as_ref()
            .map(|s| s.user.login.clone())
            .unwrap_or_default();
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let header = BatchHeader {
            file_name: staged.file_name.clone(),
            file_sha256: staged.file_sha256.clone(),
            sheet: staged.sheet.clone(),
            mode: req.mode.clone(),
            rows_read: p.check.rows_read,
            created_at: iso8601(now_ms),
            created_by: login,
        };
        // The result accounts first, then the balance-sheet positions of
        // the same file (a trial balance): two sibling batches, written,
        // shown and cancelled together.
        let mut parts = Vec::new();
        if !p.records.is_empty() {
            parts.push((batch_kind(req.config.target), p.records));
        }
        if !p.positions.is_empty() {
            parts.push((POSITIONS_KIND, p.positions));
        }
        let mut written: Vec<ImportBatch> = Vec::new();
        for (kind, records) in parts {
            let supersede = if req.mode == "REPLACE" {
                self.replaced_facts(kind, &records)?
            } else {
                Vec::new()
            };
            let mut batch = header.batch(kind, &records, supersede.len());
            let facts: Vec<NewFact> = records.into_iter().map(new_fact).collect();
            match self.repo.insert_import(&batch, &facts, &supersede) {
                Ok(id) => batch.id = id,
                Err(e) => {
                    // Never leave half of a file: the batch already
                    // written is withdrawn.
                    for b in &written {
                        let _ = self
                            .repo
                            .cancel_import(b.id, &header.created_at, &header.created_by);
                    }
                    return Err(store(e));
                }
            }
            written.push(batch);
        }
        self.staged = None;
        for batch in &written {
            self.audit(
                now_ms,
                "IMPORT",
                "import_batch",
                &batch.id.to_string(),
                None::<&()>,
                Some(batch),
            )?;
        }
        written
            .into_iter()
            .next()
            .ok_or_else(|| invalid("import.errors.nothing"))
    }

    /// Active facts of `kind` that a `REPLACE` of `records` supersedes:
    /// same version, entity and BU, on the periods concerned.
    fn replaced_facts(&self, kind: &str, records: &[Record]) -> ServiceResult<Vec<i64>> {
        let mut scope: BTreeMap<(&str, &str, &str), HashSet<&str>> = BTreeMap::new();
        for r in records {
            scope
                .entry((r.version.as_str(), r.entity.as_str(), r.bu.as_str()))
                .or_default()
                .insert(r.period.as_str());
        }
        let versions: BTreeSet<&str> = records.iter().map(|r| r.version.as_str()).collect();
        let mut out = Vec::new();
        for version in versions {
            for f in self.repo.active_facts(kind, version).map_err(store)? {
                let key = (
                    f.data.version.as_str(),
                    f.data.entity.as_str(),
                    f.data.bu.as_str(),
                );
                if scope
                    .get(&key)
                    .is_some_and(|periods| periods.contains(f.data.period.as_str()))
                {
                    out.push(f.id);
                }
            }
        }
        Ok(out)
    }

    /// Forgets the sheet being imported (wizard closed).
    pub fn discard_import(&mut self, now_ms: i64) -> ServiceResult<()> {
        self.guard(now_ms, false)?;
        self.staged = None;
        Ok(())
    }

    /// Import batches, newest first, within the user's scope.
    pub fn list_imports(&mut self, now_ms: i64) -> ServiceResult<Vec<ImportBatch>> {
        let user = self.guard(now_ms, false)?;
        let mut out: Vec<ImportBatch> = self
            .repo
            .batches()
            .map_err(store)?
            .into_iter()
            .filter(|b| {
                user.scope.all
                    || b.summary.entities.iter().any(|e| {
                        allowed(
                            user.role,
                            &user.scope,
                            Permission::ViewDashboards,
                            Target::Entity(e),
                        )
                    })
            })
            .collect();
        out.reverse();
        Ok(out)
    }

    pub fn import_detail(&mut self, id: i64, now_ms: i64) -> ServiceResult<BatchDetail> {
        let batch = self
            .list_imports(now_ms)?
            .into_iter()
            .find(|b| b.id == id)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let facts = self.repo.batch_facts(id, 500).map_err(store)?;
        Ok(BatchDetail { batch, facts })
    }

    /// Cancels a batch (EX-I12): refused on a locked version, or when a
    /// later batch replaced some of its facts (cancel that one first).
    pub fn cancel_import(&mut self, id: i64, now_ms: i64) -> ServiceResult<ImportBatch> {
        let user = self.guard(now_ms, false)?;
        let batches = self.repo.batches().map_err(store)?;
        let batch = batches
            .iter()
            .find(|b| b.id == id)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        for e in &batch.summary.entities {
            if !allowed(user.role, &user.scope, Permission::EditData, Target::Entity(e)) {
                let _ = self.audit(
                    now_ms,
                    "DENIED",
                    "import_batch",
                    &id.to_string(),
                    None::<&()>,
                    None::<&()>,
                );
                return Err(forbidden());
            }
        }
        if batch.status != "ACTIVE" {
            return Err(invalid("import.errors.alreadyCancelled"));
        }
        // Reference tables (rates, structure) are corrected where they live.
        if !matches!(batch.kind.as_str(), "AMOUNTS" | "DRIVERS" | POSITIONS_KIND) {
            return Err(invalid("import.errors.notCancellable"));
        }
        // The result and balance-sheet batches of one trial balance go
        // together.
        let group: Vec<ImportBatch> = batches
            .iter()
            .filter(|b| b.id == id || is_sibling(&batch, b))
            .cloned()
            .collect();
        let settings = self.load_settings()?;
        if settings
            .versions
            .iter()
            .any(|v| v.locked && group.iter().any(|b| b.summary.versions.contains(&v.code)))
        {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "import_batch",
                &id.to_string(),
                None::<&()>,
                None::<&()>,
            );
            return Err(invalid("import.errors.locked"));
        }
        let mut later = BTreeSet::new();
        for b in &group {
            later.extend(
                self.repo
                    .batch_facts(b.id, 0)
                    .map_err(store)?
                    .iter()
                    .filter_map(|f| f.superseded_by)
                    .filter(|l| batches.iter().any(|x| x.id == *l && x.status == "ACTIVE")),
            );
        }
        if let Some(first) = later.iter().next() {
            return Err(crate::error::AppError::new(
                "INVALID_INPUT",
                "import.errors.replacedLater",
                Some(first.to_string()),
            ));
        }
        let at = iso8601(now_ms);
        let login = user.login.clone();
        let mut out = None;
        for b in group {
            self.repo.cancel_import(b.id, &at, &login).map_err(store)?;
            let after = ImportBatch {
                status: "CANCELLED".into(),
                cancelled_at: Some(at.clone()),
                cancelled_by: Some(login.clone()),
                ..b.clone()
            };
            self.audit(
                now_ms,
                "IMPORT_CANCEL",
                "import_batch",
                &b.id.to_string(),
                Some(&b),
                Some(&after),
            )?;
            if b.id == id {
                out = Some(after);
            }
        }
        out.ok_or_else(|| err("NOT_FOUND", "errors.notFound"))
    }

    fn profiles(&self) -> ServiceResult<Vec<ImportProfile>> {
        Ok(self
            .repo
            .catalog(PROFILE_KIND)
            .map_err(store)?
            .iter()
            .filter_map(|json| serde_json::from_str(json).ok())
            .collect())
    }

    /// Saved import profiles, by name.
    pub fn list_import_profiles(&mut self, now_ms: i64) -> ServiceResult<Vec<ImportProfile>> {
        self.guard(now_ms, false)?;
        let mut list = self.profiles()?;
        list.sort_by_key(|a| a.name.to_lowercase());
        Ok(list)
    }

    /// Saves the settings of the staged sheet as a profile (EX-I11); a
    /// profile of the same name is replaced.
    pub fn save_import_profile(
        &mut self,
        req: SaveProfileRequest,
        now_ms: i64,
    ) -> ServiceResult<ImportProfile> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::EditData) == Access::Denied {
            return Err(forbidden());
        }
        let login = user.login.clone();
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let profile = ImportProfile {
            name: req.name.trim().to_owned(),
            headers: profile::signature(&staged.grid, req.config.header_row),
            config: req.config,
            created_at: iso8601(now_ms),
            created_by: login,
        };
        profile::validate(&profile).map_err(invalid)?;
        let existing = self.profiles()?;
        let key = profile.name.to_lowercase();
        if existing.len() >= MAX_PROFILES && !existing.iter().any(|p| p.name.to_lowercase() == key) {
            return Err(invalid("import.profiles.tooMany"));
        }
        let json = serde_json::to_string(&profile).map_err(|e| super::settings_ops::err_internal(&e))?;
        self.repo
            .put_catalog(PROFILE_KIND, &key, 0, &json)
            .map_err(store)?;
        self.audit(
            now_ms,
            "PROFILE_SAVE",
            "import_profile",
            &profile.name,
            None::<&()>,
            Some(&profile),
        )?;
        Ok(profile)
    }

    pub fn delete_import_profile(&mut self, name: &str, now_ms: i64) -> ServiceResult<()> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::EditData) == Access::Denied {
            return Err(forbidden());
        }
        let key = name.trim().to_lowercase();
        let before = self
            .profiles()?
            .into_iter()
            .find(|p| p.name.to_lowercase() == key);
        let Some(before) = before else {
            return Err(err("NOT_FOUND", "errors.notFound"));
        };
        self.repo.delete_catalog(PROFILE_KIND, &key).map_err(store)?;
        self.audit(
            now_ms,
            "PROFILE_DELETE",
            "import_profile",
            &before.name,
            Some(&before),
            None::<&()>,
        )?;
        Ok(())
    }

    /// A version cannot be deleted while active batches hold its data.
    pub(super) fn version_in_use(&self, code: &str) -> ServiceResult<bool> {
        Ok(self
            .repo
            .batches()
            .map_err(store)?
            .iter()
            .any(|b| b.status == "ACTIVE" && b.summary.versions.iter().any(|v| v == code)))
    }
}
