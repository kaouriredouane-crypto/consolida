//! Version workflow (PRD EX-V02, EX-V03): statuses by entity, mandatory
//! comments, locking, unlocking and duplication. Every change is journalled;
//! a refused write on a locked version is journalled as `DENIED_LOCKED`.

use std::collections::BTreeSet;

use super::{err, store, ProjectService, ServiceResult, Target};
use crate::consolidation::{self, ConsolidationMode, Perimeter, VarianceRequest};
use crate::error::AppError;
use crate::project::data::{ImportBatch, NewFact};
use crate::project::settings::{SettingRecord, Version};
use crate::project::time::iso8601;
use crate::project::workflow::{
    self, can_lock, entity_status, fiscal_range, missing_comments, reference_of, transition,
    DuplicateRequest, EntityState, PendingComments, StatusAction, StatusRequest, VersionState,
    MIN_REASON_LEN, VALIDATED,
};
use crate::security::permissions::{Permission, Scope};

impl ProjectService {
    /// Entities with active amounts in a version, sorted.
    fn entities_with_data(&self, version: &str) -> ServiceResult<Vec<String>> {
        let set: BTreeSet<String> = self
            .repo
            .active_facts("AMOUNTS", version)
            .map_err(store)?
            .into_iter()
            .map(|f| f.data.entity)
            .collect();
        Ok(set.into_iter().collect())
    }

    pub(super) fn find_version(&self, code: &str) -> ServiceResult<(Version, Vec<Version>)> {
        let versions = self.load_settings()?.versions;
        let v = versions
            .iter()
            .find(|v| v.code == code)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        Ok((v, versions))
    }

    fn version_state(&self, v: &Version, versions: &[Version], scope: &Scope) -> ServiceResult<VersionState> {
        let with_data = self.entities_with_data(&v.code)?;
        let entities = self
            .repo
            .entities()
            .map_err(store)?
            .into_iter()
            .filter(|e| scope.covers_entity(&e.code))
            .map(|e| EntityState {
                status: entity_status(v, &e.code).to_owned(),
                has_data: with_data.contains(&e.code),
                entity: e.code,
            })
            .collect();
        Ok(VersionState {
            version: v.clone(),
            status: workflow::version_status(v, &with_data),
            reference: reference_of(v, versions).map(|r| r.code.clone()),
            entities,
        })
    }

    /// Versions with their status by entity (entities of the user's scope).
    pub fn versions_overview(&mut self, now_ms: i64) -> ServiceResult<Vec<VersionState>> {
        let scope = self.view_scope(now_ms)?;
        let versions = self.load_settings()?.versions;
        versions
            .iter()
            .map(|v| self.version_state(v, &versions, &scope))
            .collect()
    }

    fn store_version(&mut self, v: &Version) -> ServiceResult<()> {
        self.write(&SettingRecord::Version(v.clone()))
    }

    fn denied_locked(&mut self, now_ms: i64, code: &str) -> ServiceResult<()> {
        let _ = self.audit(now_ms, "DENIED_LOCKED", "version", code, None::<&()>, None::<&()>);
        Err(err("INVALID_INPUT", "workflow.errors.locked"))
    }

    /// Submits, validates or sends back the figures of one entity.
    pub fn set_entity_status(&mut self, req: StatusRequest, now_ms: i64) -> ServiceResult<VersionState> {
        let permission = match req.action {
            StatusAction::Submit => Permission::SubmitVersion,
            StatusAction::Validate | StatusAction::Reject => Permission::ValidateVersion,
        };
        self.require(now_ms, permission, Target::Entity(&req.entity))?;
        let (mut v, versions) = self.find_version(&req.version)?;
        if v.locked {
            self.denied_locked(now_ms, &v.code)?;
        }
        if !self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .any(|e| e.code == req.entity)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let current = entity_status(&v, &req.entity).to_owned();
        let next = transition(&current, req.action).map_err(|k| err("INVALID_INPUT", k))?;
        if req.action == StatusAction::Validate {
            let pending = self.compute_pending(&v, &versions, &req.entity)?;
            if !pending.accounts.is_empty() {
                return Err(AppError::new(
                    "MISSING_COMMENTS",
                    "workflow.errors.missingComments",
                    Some(pending.accounts.join(", ")),
                ));
            }
        }
        let before = v.clone();
        v.statuses.insert(req.entity.clone(), next.to_owned());
        self.store_version(&v)?;
        let id = format!("{}/{}", v.code, req.entity);
        self.audit(
            now_ms,
            &format!("VERSION_{:?}", req.action).to_uppercase(),
            "version",
            &id,
            Some(&before),
            Some(&v),
        )?;
        let scope = self.view_scope(now_ms)?;
        self.version_state(&v, &versions, &scope)
    }

    /// Accounts above their threshold, year to date, without a comment.
    pub(super) fn compute_pending(
        &mut self,
        v: &Version,
        versions: &[Version],
        entity: &str,
    ) -> ServiceResult<PendingComments> {
        let reference = reference_of(v, versions).map(|r| r.code.clone());
        let start = self
            .repo
            .entities()
            .map_err(store)?
            .iter()
            .find(|e| e.code == entity)
            .map_or(1, |e| e.fy_start_month);
        let (from, end) = fiscal_range(v.fiscal_year, start);
        let last = self
            .repo
            .active_facts("AMOUNTS", &v.code)
            .map_err(store)?
            .into_iter()
            .filter(|f| f.data.entity == entity && f.data.period >= from && f.data.period <= end)
            .map(|f| f.data.period)
            .max();
        let mut pending = PendingComments {
            version: v.code.clone(),
            entity: entity.to_owned(),
            reference: reference.clone(),
            from: from.clone(),
            to: last.clone().unwrap_or_else(|| end.clone()),
            accounts: Vec::new(),
        };
        let (Some(reference), Some(to)) = (reference, last) else {
            return Ok(pending);
        };
        let report = consolidation::variance_report(
            self.dataset()?,
            &VarianceRequest {
                perimeter: Perimeter::Entities {
                    codes: vec![entity.to_owned()],
                },
                from,
                to,
                reference,
                compare: v.code.clone(),
                mode: ConsolidationMode::Aggregated,
                allocation: false,
                alignment: Default::default(),
            },
            &Scope::all(),
        )?;
        let over: Vec<String> = report
            .rows
            .iter()
            .filter(|r| r.over_threshold)
            .filter_map(|r| r.account.clone())
            .collect();
        let comments = self.load_comments()?;
        pending.accounts = missing_comments(&over, &comments, &v.code, entity);
        Ok(pending)
    }

    /// What blocks the validation of an entity.
    pub fn pending_comments(
        &mut self,
        version: &str,
        entity: &str,
        now_ms: i64,
    ) -> ServiceResult<PendingComments> {
        let scope = self.view_scope(now_ms)?;
        if !scope.covers_entity(entity) {
            return Err(super::forbidden());
        }
        let (v, versions) = self.find_version(version)?;
        self.compute_pending(&v, &versions, entity)
    }

    /// Locks a version once every entity with data is validated (§6.9).
    pub fn lock_version(&mut self, code: &str, now_ms: i64) -> ServiceResult<VersionState> {
        self.require(now_ms, Permission::LockVersion, Target::Global)?;
        let (mut v, versions) = self.find_version(code)?;
        let with_data = self.entities_with_data(code)?;
        can_lock(&v, &with_data).map_err(|k| err("INVALID_INPUT", k))?;
        let before = v.clone();
        v.locked = true;
        self.store_version(&v)?;
        self.audit(now_ms, "VERSION_LOCK", "version", code, Some(&before), Some(&v))?;
        self.version_state(&v, &versions, &Scope::all())
    }

    /// Unlocks a version, with a reason; it comes back as validated.
    pub fn unlock_version(&mut self, code: &str, reason: &str, now_ms: i64) -> ServiceResult<VersionState> {
        self.require(now_ms, Permission::LockVersion, Target::Global)?;
        let reason = reason.trim();
        if reason.chars().count() < MIN_REASON_LEN || reason.chars().count() > workflow::MAX_COMMENT_LEN {
            return Err(err("INVALID_INPUT", "workflow.errors.reason"));
        }
        let (mut v, versions) = self.find_version(code)?;
        if !v.locked {
            return Err(err("INVALID_INPUT", "workflow.errors.notLocked"));
        }
        let before = v.clone();
        v.locked = false;
        for e in self.entities_with_data(code)? {
            v.statuses.insert(e, VALIDATED.to_owned());
        }
        self.store_version(&v)?;
        let after = serde_json::json!({ "version": &v, "reason": reason });
        self.audit(
            now_ms,
            "VERSION_UNLOCK",
            "version",
            code,
            Some(&before),
            Some(&after),
        )?;
        self.version_state(&v, &versions, &Scope::all())
    }

    /// Copies a version and its active data into a new draft (EX-V03).
    pub fn duplicate_version(&mut self, req: DuplicateRequest, now_ms: i64) -> ServiceResult<VersionState> {
        let user = self.require(now_ms, Permission::ManageStructure, Target::Global)?;
        let (source, _) = self.find_version(&req.source)?;
        let copy = Version {
            code: req.code.trim().to_uppercase(),
            kind: req.kind.clone(),
            label: req.label.trim().to_owned(),
            fiscal_year: source.fiscal_year,
            locked: false,
            fx_rate_type: source.fx_rate_type.clone(),
            reference: source.reference.clone(),
            statuses: Default::default(),
        };
        // Validates and journals the new version like any other.
        let saved = self.save_setting(SettingRecord::Version(copy), now_ms)?;
        let SettingRecord::Version(copy) = saved else {
            return Err(err("INTERNAL", "errors.internal"));
        };
        let batches = self.repo.batches().map_err(store)?;
        for kind in ["AMOUNTS", "DRIVERS", super::import_ops::POSITIONS_KIND] {
            let facts = self.repo.active_facts(kind, &source.code).map_err(store)?;
            for b in batches.iter().filter(|b| b.kind == kind) {
                let rows: Vec<NewFact> = facts
                    .iter()
                    .filter(|f| f.batch == b.id)
                    .map(|f| NewFact {
                        version: copy.code.clone(),
                        ..f.data.clone()
                    })
                    .collect();
                if rows.is_empty() {
                    continue;
                }
                let mut summary = b.summary.clone();
                summary.versions = vec![copy.code.clone()];
                summary.replaced = 0;
                summary.total_cents = rows.iter().map(|f| f.cents).sum();
                let mut batch = ImportBatch {
                    id: 0,
                    kind: b.kind.clone(),
                    file_name: format!("{} ({} → {})", b.file_name, source.code, copy.code),
                    file_sha256: b.file_sha256.clone(),
                    sheet: b.sheet.clone(),
                    mode: "ADD".into(),
                    rows_read: b.rows_read,
                    facts: u32::try_from(rows.len()).unwrap_or(u32::MAX),
                    status: "ACTIVE".into(),
                    created_at: iso8601(now_ms),
                    created_by: user.login.clone(),
                    cancelled_at: None,
                    cancelled_by: None,
                    summary,
                };
                batch.id = self.repo.insert_import(&batch, &rows, &[]).map_err(store)?;
                self.audit(
                    now_ms,
                    "VERSION_DUPLICATE",
                    "import_batch",
                    &batch.id.to_string(),
                    None::<&()>,
                    Some(&batch),
                )?;
            }
        }
        let versions = self.load_settings()?.versions;
        self.version_state(&copy, &versions, &Scope::all())
    }
}
