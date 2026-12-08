//! Consolidation engine (ARCHITECTURE §5.2, PRD §6): perimeters, currency
//! conversion, aggregation, intragroup eliminations with the reciprocity
//! table, step-down allocations, coverage of margins and drill-down keys.
//!
//! Pure functions over a [`Prepared`] dataset (facts interned once, kept
//! in the service cache). Amounts are signed by impact on the result:
//! income positive, charges negative (CLAUDE.md C5: integer cents only).

mod aggregate;
mod allocate;
mod analysis;
mod coverage;
pub mod dashboard;
pub(crate) mod dataset;
mod eliminate;
pub mod formula;
pub(crate) mod fx;
mod rows;
mod types;
mod vpm;

#[cfg(test)]
mod analysis_tests;
#[cfg(test)]
mod invariants_tests;
#[cfg(test)]
mod tests;

pub use analysis::{
    landing_report, variance_report, LandingMethod, LandingReport, LandingRequest, LandingRow,
    VarianceReport, VarianceRequest, VarianceRow, VpmSplit,
};
pub use dataset::{Dataset, Prepared};
pub use types::*;

use crate::error::AppError;
use crate::security::permissions::Scope;

/// Hard limits of a request (protects the interface and the cache).
pub const MAX_VERSIONS: usize = 6;
pub const MAX_DIMS: usize = 4;
pub const MAX_MONTHS: i32 = 60;
pub const MAX_DRILL_LINES: usize = 500;

pub(crate) fn invalid(key: &str, detail: impl Into<String>) -> AppError {
    AppError::new("INVALID", key, Some(detail.into()))
}

/// Runs a consolidation query for a user whose data scope is `scope`.
pub fn consolidate(
    data: &Prepared,
    req: &ConsolidationRequest,
    scope: &Scope,
) -> Result<ResultCube, AppError> {
    let q = rows::Query::new(data, req, scope)?;
    let ledger = rows::Ledger::build(data, &q);
    let coverage = coverage::compute(data, &q, &ledger);
    let cells = aggregate::cells(data, &q, &ledger)?;
    Ok(ResultCube {
        currency: data.currency.clone(),
        versions: req.versions.clone(),
        dims: req.dims.clone(),
        periods: q.period_codes(),
        totals: aggregate::totals(&q, &ledger),
        cells,
        coverage,
        reciprocity: ledger.reciprocity.clone(),
        allocations: ledger.allocations.clone(),
        warnings: ledger.warnings.clone(),
        to_classify: ledger.to_classify.clone(),
    })
}

/// Source lines of one cell of a cube (CLAUDE.md §6.8): the facts, and the
/// eliminations, reclassifications and allocations that make up its value.
pub fn drill(data: &Prepared, req: &DrillRequest, scope: &Scope) -> Result<DrillResult, AppError> {
    let q = rows::Query::new(data, &req.query, scope)?;
    let version = q
        .version_index(&req.version)
        .ok_or_else(|| invalid("consolidation.errors.version", req.version.clone()))?;
    if req.key.len() != req.query.dims.len() {
        return Err(invalid("consolidation.errors.key", req.key.join("|")));
    }
    let ledger = rows::Ledger::build(data, &q);
    Ok(aggregate::drill(data, &q, &ledger, version, &req.key))
}
