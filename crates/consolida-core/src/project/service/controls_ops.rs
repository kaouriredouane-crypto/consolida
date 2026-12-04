//! EX-D09: controls and quality of the figures — the data controls of the
//! engine (reciprocity, BU coverage, lines « à classer »), then the imports
//! in anomaly, the versions not validated, the missing comments and the
//! integrity of the audit log.

use serde::{Deserialize, Serialize};

use super::{ProjectService, ServiceResult};
use crate::audit::{self, AuditCheck};
use crate::consolidation::dashboard::{self, ControlStatus, DashboardRequest, DataControls, Headline};
use crate::project::workflow::{PendingComments, VersionState, LOCKED, VALIDATED};
use crate::security::permissions::{access, Access, Permission};

/// An import batch that needs a look.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportAnomaly {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub batch: i64,
    pub file_name: String,
    pub created_at: String,
    pub created_by: String,
    /// `TO_CLASSIFY` (lines without a group account) or `EMPTY` (no line).
    pub reason: String,
    pub count: u32,
}

/// One line of the control summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ControlCheck {
    /// `RECIPROCITY`, `COVERAGE`, `TO_CLASSIFY`, `IMPORTS`, `VERSIONS`,
    /// `COMMENTS` or `AUDIT`.
    pub code: String,
    pub status: ControlStatus,
    /// Items found (gaps, BUs, lines, batches, versions, accounts…).
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ControlsReport {
    pub checks: Vec<ControlCheck>,
    pub headline: Headline,
    pub data: DataControls,
    pub imports: Vec<ImportAnomaly>,
    /// Versions with figures that are neither validated nor locked.
    pub versions: Vec<VersionState>,
    /// Entities of the compared version with accounts beyond their
    /// threshold and no comment.
    pub missing_comments: Vec<PendingComments>,
    /// `None` when the user may not read the audit log.
    pub audit: Option<AuditCheck>,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn warn_if(found: bool) -> ControlStatus {
    if found {
        ControlStatus::Warning
    } else {
        ControlStatus::Ok
    }
}

impl ProjectService {
    /// Controls and quality of the dashboard filters (EX-D09).
    pub fn controls_report(&mut self, req: DashboardRequest, now_ms: i64) -> ServiceResult<ControlsReport> {
        let scope = self.view_scope(now_ms)?;
        let data = dashboard::data_controls(self.dataset()?, &req, &scope)?;

        let imports: Vec<ImportAnomaly> = self
            .list_imports(now_ms)?
            .into_iter()
            .filter(|b| b.status == "ACTIVE")
            .filter_map(|b| {
                let (reason, n) = if b.facts == 0 {
                    ("EMPTY", b.rows_read)
                } else if b.summary.to_classify > 0 {
                    ("TO_CLASSIFY", b.summary.to_classify)
                } else {
                    return None;
                };
                Some(ImportAnomaly {
                    batch: b.id,
                    file_name: b.file_name,
                    created_at: b.created_at,
                    created_by: b.created_by,
                    reason: reason.to_owned(),
                    count: n,
                })
            })
            .collect();

        let versions: Vec<VersionState> = self
            .versions_overview(now_ms)?
            .into_iter()
            .filter(|v| v.entities.iter().any(|e| e.has_data))
            .filter(|v| v.status != VALIDATED && v.status != LOCKED)
            .collect();
        let compared_open = versions
            .iter()
            .any(|v| v.version.code == req.reference || v.version.code == req.compare);

        let mut missing_comments = Vec::new();
        if let Ok((v, all)) = self.find_version(&req.compare) {
            let entities = self
                .versions_overview(now_ms)?
                .into_iter()
                .find(|s| s.version.code == req.compare)
                .map(|s| s.entities)
                .unwrap_or_default();
            for e in entities.iter().filter(|e| e.has_data) {
                let pending = self.compute_pending(&v, &all, &e.entity)?;
                if !pending.accounts.is_empty() {
                    missing_comments.push(pending);
                }
            }
        }
        let missing: usize = missing_comments.iter().map(|p| p.accounts.len()).sum();

        let user = self.guard(now_ms, false)?;
        let audit = if access(user.role, Permission::ViewAudit) == Access::Denied {
            None
        } else {
            Some(audit::verify(&self.repo.audit_all().map_err(super::store)?))
        };

        let coverage = data
            .coverage
            .as_ref()
            .map_or(0, |c| c.charges_only.len() + c.revenue_only.len());
        let checks = vec![
            ControlCheck {
                code: "RECIPROCITY".into(),
                status: data.reciprocity_status,
                count: count(data.reciprocity.iter().filter(|r| r.gap != 0).count()),
            },
            ControlCheck {
                code: "COVERAGE".into(),
                status: data.coverage_status,
                count: count(coverage),
            },
            ControlCheck {
                code: "TO_CLASSIFY".into(),
                status: data.to_classify_status,
                count: data.to_classify.lines,
            },
            ControlCheck {
                code: "IMPORTS".into(),
                status: warn_if(!imports.is_empty()),
                count: count(imports.len()),
            },
            ControlCheck {
                code: "VERSIONS".into(),
                status: warn_if(compared_open),
                count: count(versions.len()),
            },
            ControlCheck {
                code: "COMMENTS".into(),
                status: if missing > 0 {
                    ControlStatus::Alert
                } else {
                    ControlStatus::Ok
                },
                count: count(missing),
            },
            ControlCheck {
                code: "AUDIT".into(),
                status: match &audit {
                    None => ControlStatus::Unavailable,
                    Some(a) if a.intact => ControlStatus::Ok,
                    Some(_) => ControlStatus::Alert,
                },
                count: audit.as_ref().map_or(0, |a| a.entries),
            },
        ];
        let issues = checks
            .iter()
            .filter(|c| matches!(c.status, ControlStatus::Warning | ControlStatus::Alert))
            .count();
        let alerts = checks.iter().filter(|c| c.status == ControlStatus::Alert).count();
        let headline = match (issues, alerts) {
            (0, _) => Headline::new("dashboard.controls.headline.allGood"),
            (n, 0) => {
                Headline::new("dashboard.controls.headline.warnings").count("count", i64::from(count(n)))
            }
            (n, a) => Headline::new("dashboard.controls.headline.alerts")
                .count("count", i64::from(count(n)))
                .count("alerts", i64::from(count(a))),
        };
        Ok(ControlsReport {
            checks,
            headline,
            data,
            imports,
            versions,
            missing_comments,
            audit,
        })
    }
}
