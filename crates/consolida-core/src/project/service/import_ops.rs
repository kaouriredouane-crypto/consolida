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
    Severity, SheetAnalysis, MAX_CELL_BYTES, MAX_ROWS,
};
use crate::project::data::{BatchSummary, Fact, ImportBatch, NewFact};
use crate::project::model::BusinessUnit;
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
const UNALLOCATED_NAME: &str = "Non réparti";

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
        let existing: BTreeSet<String> = self
            .repo
            .business_units()
            .map_err(store)?
            .into_iter()
            .map(|b| b.code)
            .collect();
        let missing: BTreeSet<(&str, &str)> = p
            .records
            .iter()
            .filter(|r| r.bu == unallocated_bu(&r.entity) && !existing.contains(&r.bu))
            .map(|r| (r.entity.as_str(), r.bu.as_str()))
            .collect();
        for (entity, code) in missing {
            let bu = BusinessUnit {
                code: code.to_owned(),
                name: UNALLOCATED_NAME.to_owned(),
                entity: entity.to_owned(),
                budget_type: "MIXTE".into(),
                role: "SUPPORT".into(),
                owner: String::new(),
                active: true,
            };
            bu.validate().map_err(invalid)?;
            self.repo.upsert_business_unit(&bu).map_err(store)?;
            self.audit(now_ms, "BU_CREATE", "bu", &bu.code, None::<&()>, Some(&bu))?;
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
        if p.records.is_empty() {
            return Err(invalid("import.errors.nothing"));
        }
        self.create_unallocated_bus(&p, now_ms)?;
        let login = self
            .session
            .as_ref()
            .map(|s| s.user.login.clone())
            .unwrap_or_default();
        let mut supersede = Vec::new();
        if req.mode == "REPLACE" {
            let mut scope: BTreeMap<(&str, &str, &str), HashSet<&str>> = BTreeMap::new();
            for r in &p.records {
                scope
                    .entry((r.version.as_str(), r.entity.as_str(), r.bu.as_str()))
                    .or_default()
                    .insert(r.period.as_str());
            }
            for version in &p.check.versions {
                let kind = batch_kind(req.config.target);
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
                        supersede.push(f.id);
                    }
                }
            }
        }
        let facts: Vec<NewFact> = p
            .records
            .into_iter()
            .map(|r| NewFact {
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
            })
            .collect();
        let staged = self
            .staged
            .as_ref()
            .ok_or_else(|| invalid("import.errors.noFile"))?;
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let mut batch = ImportBatch {
            id: 0,
            kind: batch_kind(req.config.target).into(),
            file_name: staged.file_name.clone(),
            file_sha256: staged.file_sha256.clone(),
            sheet: staged.sheet.clone(),
            mode: req.mode.clone(),
            rows_read: p.check.rows_read,
            facts: count(facts.len()),
            status: "ACTIVE".into(),
            created_at: iso8601(now_ms),
            created_by: login,
            cancelled_at: None,
            cancelled_by: None,
            summary: BatchSummary {
                versions: p.check.versions.clone(),
                entities: p.check.entities.clone(),
                bus: p.check.bus.clone(),
                periods: p.check.periods.clone(),
                total_cents: p.check.imported_total,
                replaced: count(supersede.len()),
                to_classify: count(facts.iter().filter(|f| f.account.is_none()).count()),
            },
        };
        batch.id = self
            .repo
            .insert_import(&batch, &facts, &supersede)
            .map_err(store)?;
        self.staged = None;
        self.audit(
            now_ms,
            "IMPORT",
            "import_batch",
            &batch.id.to_string(),
            None::<&()>,
            Some(&batch),
        )?;
        Ok(batch)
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
        if batch.kind != "AMOUNTS" && batch.kind != "DRIVERS" {
            return Err(invalid("import.errors.notCancellable"));
        }
        let settings = self.load_settings()?;
        if settings
            .versions
            .iter()
            .any(|v| v.locked && batch.summary.versions.contains(&v.code))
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
        let later: BTreeSet<i64> = self
            .repo
            .batch_facts(id, 0)
            .map_err(store)?
            .iter()
            .filter_map(|f| f.superseded_by)
            .filter(|b| batches.iter().any(|x| x.id == *b && x.status == "ACTIVE"))
            .collect();
        if let Some(first) = later.iter().next() {
            return Err(crate::error::AppError::new(
                "INVALID_INPUT",
                "import.errors.replacedLater",
                Some(first.to_string()),
            ));
        }
        let at = iso8601(now_ms);
        let login = user.login.clone();
        self.repo.cancel_import(id, &at, &login).map_err(store)?;
        let after = ImportBatch {
            status: "CANCELLED".into(),
            cancelled_at: Some(at),
            cancelled_by: Some(login),
            ..batch.clone()
        };
        self.audit(
            now_ms,
            "IMPORT_CANCEL",
            "import_batch",
            &id.to_string(),
            Some(&batch),
            Some(&after),
        )?;
        Ok(after)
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
