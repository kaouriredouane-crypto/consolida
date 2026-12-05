//! Dashboards (PRD §8): executive summary and income statement, and the
//! message titles edited by the controllers (DESIGN §6.1). An edited title
//! is kept in the catalog (kind `TITLE`, key = page and filters) and
//! journalled; the generated title stays available.

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::consolidation::dashboard::{
    self, AxisReport, AxisRequest, BridgeReport, BridgeRequest, DashboardRequest, HeatmapReport,
    HeatmapRequest, KpiDetail, KpiDetailRequest, KpiPreview, KpiPreviewRequest, KpiReport, LineReport,
    LineReportRequest, PnlStatement, SummaryReport, TrendReport, TrendRequest, ViewRequest, ViewResult,
};
use crate::project::time::iso8601;
use crate::security::permissions::{access, Access, Permission};

const KIND: &str = "TITLE";
/// DESIGN §6.1: a message title is a sentence of at most 90 characters.
pub const MAX_TITLE_LEN: usize = 90;
const MAX_KEY_LEN: usize = 300;

/// A message title written by a user for one page and set of filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DashboardTitle {
    pub key: String,
    pub text: String,
    pub author: String,
    pub author_name: String,
    pub updated_at: String,
}

fn clean_title(text: &str) -> Result<String, &'static str> {
    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() {
        return Err("dashboard.errors.titleEmpty");
    }
    if t.chars().count() > MAX_TITLE_LEN {
        return Err("dashboard.errors.titleLength");
    }
    Ok(t)
}

fn key_ok(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY_LEN
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "|:-_.,".contains(c))
}

impl ProjectService {
    /// Executive summary (EX-D01) on the user's data scope.
    pub fn summary_report(&mut self, req: DashboardRequest, now_ms: i64) -> ServiceResult<SummaryReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::summary_report(self.dataset()?, &req, &scope)
    }

    /// Income statement by intermediate balances (EX-D02).
    pub fn pnl_statement(&mut self, req: DashboardRequest, now_ms: i64) -> ServiceResult<PnlStatement> {
        let scope = self.view_scope(now_ms)?;
        dashboard::pnl_statement(self.dataset()?, &req, &scope)
    }

    /// Variance cascade (EX-D03).
    pub fn bridge_report(&mut self, req: BridgeRequest, now_ms: i64) -> ServiceResult<BridgeReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::bridge_report(self.dataset()?, &req, &scope)
    }

    /// Heat map of the variances (EX-D04).
    pub fn heatmap_report(&mut self, req: HeatmapRequest, now_ms: i64) -> ServiceResult<HeatmapReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::heatmap_report(self.dataset()?, &req, &scope)
    }

    /// Trends and projected landing (EX-D05).
    pub fn trend_report(&mut self, req: TrendRequest, now_ms: i64) -> ServiceResult<TrendReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::trend_report(self.dataset()?, &req, &scope)
    }

    /// Values of a transverse axis (EX-D06).
    pub fn axis_report(&mut self, req: AxisRequest, now_ms: i64) -> ServiceResult<AxisReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::axis_report(self.dataset()?, &req, &scope)
    }

    /// Sector indicators (EX-D07, first version).
    pub fn kpi_report(&mut self, req: DashboardRequest, now_ms: i64) -> ServiceResult<KpiReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::kpi_report(self.dataset()?, &req, &scope)
    }

    /// One KPI by entity and BU (KPI card).
    pub fn kpi_detail(&mut self, req: KpiDetailRequest, now_ms: i64) -> ServiceResult<KpiDetail> {
        let scope = self.view_scope(now_ms)?;
        dashboard::kpi_detail(self.dataset()?, &req, &scope)
    }

    /// Check and value of a formula being written (KPI editor, EX-K03).
    pub fn kpi_preview(&mut self, req: KpiPreviewRequest, now_ms: i64) -> ServiceResult<KpiPreview> {
        let scope = self.view_scope(now_ms)?;
        dashboard::kpi_preview(self.dataset()?, &req, &scope)
    }

    /// Reporting on one account or family (EX-D12).
    pub fn line_report(&mut self, req: LineReportRequest, now_ms: i64) -> ServiceResult<LineReport> {
        let scope = self.view_scope(now_ms)?;
        dashboard::line_report(self.dataset()?, &req, &scope)
    }

    /// Values of a view of the view builder (EX-D11).
    pub fn view_report(&mut self, req: ViewRequest, now_ms: i64) -> ServiceResult<ViewResult> {
        let scope = self.view_scope(now_ms)?;
        dashboard::view_report(self.dataset()?, &req, &scope)
    }

    fn load_titles(&self) -> ServiceResult<Vec<DashboardTitle>> {
        Ok(self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<DashboardTitle>(j).ok())
            .collect())
    }

    /// Edited titles (every user who sees the dashboards reads them).
    pub fn list_titles(&mut self, now_ms: i64) -> ServiceResult<Vec<DashboardTitle>> {
        self.guard(now_ms, false)?;
        self.load_titles()
    }

    /// Writes (or with `None`, removes) the title of a page: group roles
    /// that may comment, not the direction (replies only).
    pub fn set_title(
        &mut self,
        key: String,
        text: Option<String>,
        now_ms: i64,
    ) -> ServiceResult<Option<DashboardTitle>> {
        let user = self.require(now_ms, Permission::Comment, Target::Global)?;
        if access(user.role, Permission::Comment) == Access::ReadAndReply {
            return Err(super::forbidden());
        }
        if !key_ok(&key) {
            return Err(err("INVALID_INPUT", "dashboard.errors.titleKey"));
        }
        let before = self.load_titles()?.into_iter().find(|t| t.key == key);
        let after = match text {
            Some(text) => {
                let text = clean_title(&text).map_err(|k| err("INVALID_INPUT", k))?;
                let title = DashboardTitle {
                    key: key.clone(),
                    text,
                    author: user.login.clone(),
                    author_name: user.display_name.clone(),
                    updated_at: iso8601(now_ms),
                };
                let json = serde_json::to_string(&title).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(KIND, &key, 0, &json).map_err(store)?;
                Some(title)
            }
            None => {
                self.repo.delete_catalog(KIND, &key).map_err(store)?;
                None
            }
        };
        self.audit(
            now_ms,
            "TITLE_SET",
            "title",
            &key,
            before.as_ref(),
            after.as_ref(),
        )?;
        Ok(after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_trimmed_and_limited_to_90_characters() {
        assert_eq!(
            clean_title("  Le  résultat\n dépasse "),
            Ok("Le résultat dépasse".into())
        );
        assert_eq!(clean_title("   "), Err("dashboard.errors.titleEmpty"));
        assert_eq!(clean_title(&"é".repeat(90)).map(|t| t.chars().count()), Ok(90));
        assert_eq!(clean_title(&"é".repeat(91)), Err("dashboard.errors.titleLength"));
    }

    #[test]
    fn title_keys_are_plain_codes() {
        assert!(key_ok("D01|HOLDING|2026-09|2027-02|B2027|R2027"));
        assert!(!key_ok(""));
        assert!(!key_ok("D01 <script>"));
        assert!(!key_ok(&"a".repeat(301)));
    }
}
