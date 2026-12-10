//! Exports of the dashboards (PRD §14). The figures come from the reports
//! the user already reads, on the user's data scope; this module grants
//! the export (`ShareExport`, EX-E04), journals it (EX-SEC02) and returns
//! what every file carries: holding, author, date and, when names are
//! masked (CNDP, option on by default), the codes that replace the logins.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{forbidden, store, ProjectService, ServiceResult};
use crate::project::time::iso8601;
use crate::security::permissions::{access, Access, Permission};

/// Page exported (PRD §8 and §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ExportPage {
    Summary,
    Pnl,
    Bridge,
    Heatmap,
    Trends,
    Axes,
    Kpis,
    Pedagogy,
    Controls,
    Views,
    Lines,
    /// Customer accounts: provisions and collection follow-up (v1.8.1).
    Receivables,
    Statutory,
    /// IFRS restatements proposed and validated (v1.9.1).
    Ifrs,
    /// Consolidated IFRS statements and bridge from CGNC (v1.9.2).
    IfrsStatements,
    /// Consolidated trial balance and reciprocal eliminations (v1.5.0).
    Balance,
    /// Consolidated CGNC statements (v1.5.1).
    Statements,
    /// Consolidated dashboard: SIG, structure, ESG, contribution (v1.5.2).
    CgncDashboard,
    /// Treasury indicators (v1.6.0).
    Treasury,
    /// Cash plan (v1.6.1).
    TreasuryPlan,
    /// Fixed assets and depreciation (v1.7.0).
    Assets,
}

/// File format (EX-E01 to EX-E03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ExportFormat {
    Xlsx,
    Pptx,
    Pdf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ExportRequest {
    pub pages: Vec<ExportPage>,
    pub format: ExportFormat,
    /// Replaces the names of people by codes (on by default in the UI).
    pub mask_names: bool,
}

/// What every exported file carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ExportContext {
    pub holding_name: String,
    pub currency: String,
    pub accent: Option<String>,
    pub logo: Option<String>,
    /// Display name of the author, or the author's code when masked.
    pub author: String,
    pub generated_at: String,
    pub mask_names: bool,
    /// Login → code (`U01`…), in the order users were created; empty when
    /// names are not masked.
    pub aliases: BTreeMap<String, String>,
}

pub(super) const MAX_PAGES: usize = 20;

/// Stable code of each login: `U01`, `U02`… in creation order.
pub(crate) fn aliases_of(logins: &[String]) -> BTreeMap<String, String> {
    let width = logins.len().to_string().len().max(2);
    logins
        .iter()
        .enumerate()
        .map(|(i, l)| (l.clone(), format!("U{:0width$}", i + 1)))
        .collect()
}

impl ProjectService {
    /// Grants an export and journals it. Direction and auditors may not
    /// export (PRD §13.1); an entity controller exports its own scope,
    /// which the reports already enforce.
    pub fn export_start(&mut self, req: ExportRequest, now_ms: i64) -> ServiceResult<ExportContext> {
        let user = self.share_export_guard(now_ms)?;
        if req.pages.is_empty() || req.pages.len() > MAX_PAGES {
            return Err(crate::error::AppError::invalid_input("export pages"));
        }
        let ctx = self.export_context(&user, req.mask_names, now_ms)?;
        self.audit(
            now_ms,
            "EXPORT",
            "export",
            &format!("{:?}", req.format).to_uppercase(),
            None::<&()>,
            Some(&req),
        )?;
        Ok(ctx)
    }

    /// The user, when allowed to share or export (PRD §13.1); a refusal is
    /// journalled.
    pub(super) fn share_export_guard(&mut self, now_ms: i64) -> ServiceResult<crate::project::model::User> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::ShareExport) == Access::Denied {
            let _ = self.audit(
                now_ms,
                "DENIED",
                "permission",
                "ShareExport",
                None::<&()>,
                None::<&()>,
            );
            return Err(forbidden());
        }
        Ok(user)
    }

    /// Holding, author and name codes carried by an export or a share.
    pub(super) fn export_context(
        &mut self,
        user: &crate::project::model::User,
        mask_names: bool,
        now_ms: i64,
    ) -> ServiceResult<ExportContext> {
        let meta = self.meta_required()?;
        let holding = self.holding(&meta)?;
        let aliases = if mask_names {
            let mut users = self.repo.users().map_err(store)?;
            users.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.login.cmp(&b.login)));
            aliases_of(&users.into_iter().map(|u| u.login).collect::<Vec<_>>())
        } else {
            BTreeMap::new()
        };
        let author = if mask_names {
            aliases.get(&user.login).cloned().unwrap_or_default()
        } else {
            user.display_name.clone()
        };
        Ok(ExportContext {
            holding_name: holding.holding_name,
            currency: holding.currency,
            accent: holding.accent,
            logo: holding.logo,
            author,
            generated_at: iso8601(now_ms),
            mask_names,
            aliases,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_follow_the_creation_order_and_keep_their_width() {
        let a = aliases_of(&["admin".into(), "ctrl".into()]);
        assert_eq!(a.get("admin").map(String::as_str), Some("U01"));
        assert_eq!(a.get("ctrl").map(String::as_str), Some("U02"));
        let many: Vec<String> = (0..120).map(|i| format!("u{i}")).collect();
        assert_eq!(aliases_of(&many).get("u0").map(String::as_str), Some("U001"));
    }
}
