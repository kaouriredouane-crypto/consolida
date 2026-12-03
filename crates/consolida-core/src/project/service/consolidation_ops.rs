//! Consolidation queries (ARCHITECTURE §4): the dataset is interned once
//! and kept with the last results; both are dropped at every write (every
//! write is journalled, so the audit hook is the single invalidation point).

use std::collections::HashMap;

use super::settings_ops::err_internal;
use super::{store, ProjectService, ServiceResult};
use crate::consolidation::{
    self, ConsolidationRequest, Dataset, DrillRequest, DrillResult, LandingReport, LandingRequest, Prepared,
    ResultCube, VarianceReport, VarianceRequest,
};
use crate::error::AppError;
use crate::security::permissions::{access, Access, Permission, Scope};

/// Results kept at most (a dashboard sends a handful of queries).
const MAX_RESULTS: usize = 64;

#[derive(Default)]
pub(crate) struct Cache {
    prepared: Option<Prepared>,
    results: HashMap<String, ResultCube>,
}

impl Cache {
    pub(crate) fn clear(&mut self) {
        self.prepared = None;
        self.results.clear();
    }
}

impl ProjectService {
    /// Data scope of the current user for the dashboards (PRD §13.1).
    pub(super) fn view_scope(&mut self, now_ms: i64) -> ServiceResult<Scope> {
        let user = self.guard(now_ms, false)?;
        match access(user.role, Permission::ViewDashboards) {
            Access::All => Ok(Scope::all()),
            Access::OwnScope | Access::ReadAndReply => Ok(user.scope),
            Access::Denied => Err(super::forbidden()),
        }
    }

    pub(super) fn dataset(&mut self) -> ServiceResult<&Prepared> {
        if self.cache.prepared.is_none() {
            let settings = self.load_settings()?;
            let mut amounts = Vec::new();
            let mut drivers = Vec::new();
            for v in &settings.versions {
                amounts.extend(self.repo.active_facts("AMOUNTS", &v.code).map_err(store)?);
                drivers.extend(self.repo.active_facts("DRIVERS", &v.code).map_err(store)?);
            }
            let meta = self
                .repo
                .meta()
                .map_err(store)?
                .ok_or_else(|| AppError::new("INTERNAL", "errors.internal", None))?;
            let data = Dataset {
                currency: meta.currency,
                entities: self.repo.entities().map_err(store)?,
                bus: self.repo.business_units().map_err(store)?,
                settings,
                amounts,
                drivers,
            };
            self.cache.prepared = Some(Prepared::new(data));
        }
        self.cache
            .prepared
            .as_ref()
            .ok_or_else(|| AppError::new("INTERNAL", "errors.internal", None))
    }

    /// Runs a consolidation query within the user's scope (cached).
    pub fn consolidate(&mut self, req: ConsolidationRequest, now_ms: i64) -> ServiceResult<ResultCube> {
        let scope = self.view_scope(now_ms)?;
        let key = serde_json::to_string(&(&req, &scope)).map_err(|e| err_internal(&e))?;
        if let Some(cube) = self.cache.results.get(&key) {
            return Ok(cube.clone());
        }
        let cube = consolidation::consolidate(self.dataset()?, &req, &scope)?;
        if self.cache.results.len() >= MAX_RESULTS {
            self.cache.results.clear();
        }
        self.cache.results.insert(key, cube.clone());
        Ok(cube)
    }

    /// Source lines of one cell (CLAUDE.md §6.8).
    pub fn drill(&mut self, req: DrillRequest, now_ms: i64) -> ServiceResult<DrillResult> {
        let scope = self.view_scope(now_ms)?;
        consolidation::drill(self.dataset()?, &req, &scope)
    }

    /// Variances between two versions, with thresholds and volume, mix
    /// and price effects (EX-A01 to EX-A03).
    pub fn variance_report(&mut self, req: VarianceRequest, now_ms: i64) -> ServiceResult<VarianceReport> {
        let scope = self.view_scope(now_ms)?;
        consolidation::variance_report(self.dataset()?, &req, &scope)
    }

    /// Landing of the fiscal year by the three methods (EX-V04).
    pub fn landing_report(&mut self, req: LandingRequest, now_ms: i64) -> ServiceResult<LandingReport> {
        let scope = self.view_scope(now_ms)?;
        consolidation::landing_report(self.dataset()?, &req, &scope)
    }
}
