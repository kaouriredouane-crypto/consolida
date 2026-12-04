//! EX-D09 (data part): reciprocity of the intragroup flows, coverage of the
//! BUs and lines « à classer » of the filters. The project service adds the
//! imports, the workflow, the missing comments and the audit log.

use serde::{Deserialize, Serialize};

use super::super::dataset::Prepared;
use super::super::types::{ConsolidationMode, MarginCoverage, ReciprocityRow, ReciprocityStatus, ToClassify};
use super::super::{consolidate, invalid};
use super::DashboardRequest;
use crate::error::AppError;
use crate::security::permissions::Scope;

/// Reading of one control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ControlStatus {
    Ok,
    Warning,
    Alert,
    /// The user may not run this control (audit log…).
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DataControls {
    pub currency: String,
    /// Reciprocity of the compared version (consolidated mode).
    pub reciprocity: Vec<ReciprocityRow>,
    pub reciprocity_status: ControlStatus,
    pub coverage: Option<MarginCoverage>,
    pub coverage_status: ControlStatus,
    pub to_classify: ToClassify,
    pub to_classify_status: ControlStatus,
}

pub(crate) fn reciprocity_status(rows: &[ReciprocityRow]) -> ControlStatus {
    if rows.iter().any(|r| r.status == ReciprocityStatus::OverThreshold) {
        ControlStatus::Alert
    } else if rows.iter().any(|r| r.gap != 0) {
        ControlStatus::Warning
    } else {
        ControlStatus::Ok
    }
}

/// Data controls of the dashboard filters, on the compared version.
pub fn data_controls(
    data: &Prepared,
    req: &DashboardRequest,
    scope: &Scope,
) -> Result<DataControls, AppError> {
    if req.compare.is_empty() {
        return Err(invalid("consolidation.errors.version", String::new()));
    }
    // Eliminations, hence the reciprocity table, need the consolidated mode.
    let mut q = req.query(vec![req.compare.clone()], vec![]);
    q.mode = ConsolidationMode::Consolidated;
    let cube = consolidate(data, &q, scope)?;
    let reciprocity: Vec<ReciprocityRow> = cube.reciprocity;
    let coverage = cube.coverage.into_iter().find(|c| c.version == req.compare);
    let partial = coverage
        .as_ref()
        .is_some_and(|c| !c.charges_only.is_empty() || !c.revenue_only.is_empty());
    Ok(DataControls {
        currency: cube.currency,
        reciprocity_status: reciprocity_status(&reciprocity),
        reciprocity,
        coverage_status: if partial {
            ControlStatus::Warning
        } else {
            ControlStatus::Ok
        },
        coverage,
        to_classify_status: if cube.to_classify.lines > 0 {
            ControlStatus::Warning
        } else {
            ControlStatus::Ok
        },
        to_classify: cube.to_classify,
    })
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    fn row(gap: i64, status: ReciprocityStatus) -> ReciprocityRow {
        ReciprocityRow {
            version: "R".into(),
            seller: "HO".into(),
            buyer: "UA".into(),
            revenue: 100,
            charge: 100 - gap,
            gap,
            eliminated: 100 - gap,
            status,
            gap_periods: Vec::new(),
        }
    }

    #[test]
    fn the_worst_reciprocity_line_gives_the_status() {
        assert_eq!(reciprocity_status(&[]), ControlStatus::Ok);
        assert_eq!(
            reciprocity_status(&[row(0, ReciprocityStatus::Matched)]),
            ControlStatus::Ok
        );
        assert_eq!(
            reciprocity_status(&[row(3, ReciprocityStatus::WithinThreshold)]),
            ControlStatus::Warning
        );
        assert_eq!(
            reciprocity_status(&[
                row(3, ReciprocityStatus::WithinThreshold),
                row(60, ReciprocityStatus::OverThreshold)
            ]),
            ControlStatus::Alert
        );
    }
}
