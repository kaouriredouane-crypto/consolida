//! Read-only shares (PRD §12). The interface builds the snapshot from the
//! pages the user reads (figures computed by this crate, names masked);
//! this module grants the share (`ShareExport`), seals the snapshot
//! ([`crate::share`]), keeps the list of shares in the catalog (kind
//! `SHARE`) and journals each one. The code is returned once and never
//! stored nor journalled.
//!
//! v0.9.0 delivers channel 3, the encrypted HTML file; the local network
//! and the tunnel (v0.9.1, v0.9.2) reuse the same records.

use serde::{Deserialize, Serialize};

use super::export_ops::{ExportContext, ExportPage, MAX_PAGES};
use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::project::time::iso8601;
use crate::security::crypto::KdfParams;
use crate::security::permissions::{access, Access, Permission};
use crate::share::{self, ShareError};

const KIND: &str = "SHARE";
pub const MAX_SHARE_TITLE: usize = 80;
/// Longest validity of a share: one year.
pub const MAX_SHARE_DAYS: i64 = 366;
const DAY_MS: i64 = 86_400_000;
/// Shortest validity: a few minutes are needed to send the file.
const MIN_SHARE_MS: i64 = 5 * 60_000;

/// How a share reaches its readers (EX-S02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ShareChannel {
    /// Encrypted HTML file, opened offline with a code.
    File,
    /// Embedded server on the local network (v0.9.1).
    Lan,
    /// Cloudflare quick tunnel (v0.9.2).
    Tunnel,
}

/// One share, as kept in the project file (never the code nor the key).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareRecord {
    /// `S0001`…
    pub id: String,
    pub channel: ShareChannel,
    pub title: String,
    pub pages: Vec<ExportPage>,
    /// Number of views (pages and saved views) in the snapshot.
    pub views: u32,
    pub mask_names: bool,
    pub author: String,
    pub author_name: String,
    pub created_at: String,
    /// Milliseconds since 1970 (UTC).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub created_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub expires_ms: i64,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ShareStatus {
    Active,
    Expired,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareView {
    pub share: ShareRecord,
    pub status: ShareStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareStartRequest {
    pub pages: Vec<ExportPage>,
    pub mask_names: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareFileRequest {
    pub title: String,
    pub pages: Vec<ExportPage>,
    pub views: u32,
    pub mask_names: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub expires_ms: i64,
    /// Snapshot JSON built by the interface.
    pub snapshot: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareFileResult {
    pub share: ShareRecord,
    /// Code to give the readers by another channel; shown once.
    pub code: String,
    /// Sealed snapshot, embedded in the viewer file.
    pub envelope: String,
}

fn clean_title(title: &str) -> Result<String, &'static str> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        return Err("share.errors.titleEmpty");
    }
    if title.chars().count() > MAX_SHARE_TITLE || title.chars().any(char::is_control) {
        return Err("share.errors.titleLength");
    }
    Ok(title)
}

fn status_of(share: &ShareRecord, now_ms: i64) -> ShareStatus {
    if share.revoked_at.is_some() {
        ShareStatus::Revoked
    } else if now_ms >= share.expires_ms {
        ShareStatus::Expired
    } else {
        ShareStatus::Active
    }
}

fn share_error(e: ShareError) -> crate::error::AppError {
    match e {
        ShareError::TooLarge => err("INVALID_INPUT", "share.errors.tooLarge"),
        _ => err("INTERNAL", "share.errors.seal"),
    }
}

impl ProjectService {
    fn load_shares(&self) -> ServiceResult<Vec<ShareRecord>> {
        let mut shares: Vec<ShareRecord> = self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<ShareRecord>(j).ok())
            .collect();
        shares.sort_by(|a, b| b.created_ms.cmp(&a.created_ms).then(b.id.cmp(&a.id)));
        Ok(shares)
    }

    /// What a share carries (holding, author, name codes), before the
    /// interface builds its snapshot. Nothing is written yet.
    pub fn share_start(&mut self, req: ShareStartRequest, now_ms: i64) -> ServiceResult<ExportContext> {
        let user = self.share_export_guard(now_ms)?;
        if req.pages.is_empty() || req.pages.len() > MAX_PAGES {
            return Err(err("INVALID_INPUT", "share.errors.pages"));
        }
        self.export_context(&user, req.mask_names, now_ms)
    }

    /// Seals a snapshot for an HTML file (channel 3) and records the share.
    pub fn share_file_create(
        &mut self,
        req: ShareFileRequest,
        now_ms: i64,
    ) -> ServiceResult<ShareFileResult> {
        let user = self.share_export_guard(now_ms)?;
        let title = clean_title(&req.title).map_err(|k| err("INVALID_INPUT", k))?;
        let views_ok = req.views >= 1 && req.views as usize <= MAX_PAGES * 4;
        if req.pages.is_empty() || req.pages.len() > MAX_PAGES || !views_ok {
            return Err(err("INVALID_INPUT", "share.errors.pages"));
        }
        if req.expires_ms < now_ms + MIN_SHARE_MS || req.expires_ms > now_ms + MAX_SHARE_DAYS * DAY_MS {
            return Err(err("INVALID_INPUT", "share.errors.expiry"));
        }
        if serde_json::from_str::<serde_json::Value>(&req.snapshot).is_err() {
            return Err(err("INVALID_INPUT", "share.errors.snapshot"));
        }
        let shares = self.load_shares()?;
        let next = shares
            .iter()
            .filter_map(|s| s.id.get(1..)?.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let id = format!("S{next:04}");
        // Unit tests of this crate use fast parameters; every real file,
        // the browser demo's included, gets the full count.
        let iterations = if cfg!(test) && self.kdf == KdfParams::TEST {
            1_000
        } else {
            share::FILE_ITERATIONS
        };
        let code = share::generate_code().map_err(share_error)?;
        let envelope =
            share::seal_with_code(req.snapshot.as_bytes(), &code, now_ms, req.expires_ms, iterations)
                .map_err(share_error)?;
        let record = ShareRecord {
            id: id.clone(),
            channel: ShareChannel::File,
            title,
            pages: req.pages,
            views: req.views,
            mask_names: req.mask_names,
            author: user.login.clone(),
            author_name: user.display_name.clone(),
            created_at: iso8601(now_ms),
            created_ms: now_ms,
            expires_ms: req.expires_ms,
            revoked_at: None,
        };
        let json = serde_json::to_string(&record).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(KIND, &id, 0, &json).map_err(store)?;
        self.audit(now_ms, "SHARE_CREATE", "share", &id, None::<&()>, Some(&record))?;
        Ok(ShareFileResult {
            share: record,
            code,
            envelope,
        })
    }

    /// Shares of the project, newest first: all of them for the group
    /// roles, the user's own for an entity controller (PRD §13.1).
    pub fn list_shares(&mut self, now_ms: i64) -> ServiceResult<Vec<ShareView>> {
        let user = self.share_export_guard(now_ms)?;
        let all = access(user.role, Permission::ShareExport) == Access::All;
        Ok(self
            .load_shares()?
            .into_iter()
            .filter(|s| all || s.author == user.login)
            .map(|s| ShareView {
                status: status_of(&s, now_ms),
                share: s,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_are_trimmed_and_bounded() {
        assert_eq!(clean_title("  Synthèse   COMEX "), Ok("Synthèse COMEX".into()));
        assert_eq!(clean_title(" "), Err("share.errors.titleEmpty"));
        assert_eq!(clean_title(&"x".repeat(81)), Err("share.errors.titleLength"));
    }
}
