//! Read-only shares (PRD §12). The interface builds the snapshot from the
//! pages the user reads (figures computed by this crate, names masked);
//! this module grants the share (`ShareExport`), seals the snapshot
//! ([`crate::share`]), keeps the list of shares in the catalog (kind
//! `SHARE`) and journals each one. The code is returned once and never
//! stored nor journalled.
//!
//! Channel 3, the encrypted HTML file, came with v0.9.0. Channel 1, the
//! local network (v0.9.1), seals the snapshot with a random key and a PIN
//! ([`crate::share::lan`]); the desktop shell serves it and reports the
//! accesses, recorded here. The tunnel (v0.9.2) reuses the same records.

use serde::{Deserialize, Serialize};

use super::export_ops::{ExportContext, ExportPage, MAX_PAGES};
use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult};
use crate::project::time::iso8601;
use crate::security::crypto::KdfParams;
use crate::security::permissions::{access, Access, Permission};
use crate::share::lan::{self, PinHash};
use crate::share::{self, ShareError};

const KIND: &str = "SHARE";
pub const MAX_SHARE_TITLE: usize = 80;
/// Longest validity of a share: one year.
pub const MAX_SHARE_DAYS: i64 = 366;
const DAY_MS: i64 = 86_400_000;
/// Shortest validity: a few minutes are needed to send the file.
const MIN_SHARE_MS: i64 = 5 * 60_000;
/// Accesses kept per share (the oldest are dropped first).
pub const MAX_SHARE_ACCESSES: usize = 500;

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
    /// Set after too many wrong PINs, until the author unblocks the share.
    #[serde(default)]
    pub blocked_at: Option<String>,
    /// Journal of accesses (EX-S03): date, address, PIN right or wrong.
    #[serde(default)]
    pub accesses: Vec<ShareAccess>,
}

/// Result of one request of a reader (local network, tunnel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ShareAccessOutcome {
    /// Right PIN: the sealed snapshot was delivered.
    Opened,
    WrongPin,
    /// The PIN was not checked: the share is blocked.
    Blocked,
}

/// One access to a share, as reported by the share server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareAccess {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub at_ms: i64,
    /// Address of the reader on the network.
    pub ip: String,
    pub outcome: ShareAccessOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ShareStatus {
    Active,
    Expired,
    Revoked,
    /// Too many wrong PINs: nothing is served until the author unblocks it.
    Blocked,
    /// Local network or tunnel: the application was closed since; the
    /// link no longer answers (set by the desktop shell).
    Stopped,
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

/// Secrets of a share for the local network, handed to the desktop shell
/// that serves it. Never stored, never sent to the interface as such.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareLanSecrets {
    pub share: ShareRecord,
    pub token: String,
    /// Key of the snapshot, for the fragment of the link (base64url).
    pub key: String,
    pub pin: String,
    pub pin_hash: PinHash,
    pub envelope: String,
}

/// What the interface shows once a share is served on the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareLanLink {
    pub share: ShareRecord,
    /// `http://<address>:<port>/s/<token>#k=<key>`
    pub url: String,
    pub pin: String,
    pub qr: lan::QrMatrix,
}

/// Addresses of this computer on the local network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareNetwork {
    /// Private IPv4 addresses, the most likely first; empty when the
    /// channel is unavailable (browser demo, no network).
    pub addresses: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareLanRequest {
    pub share: ShareFileRequest,
    /// Address chosen among [`ShareNetwork::addresses`].
    pub address: String,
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
    } else if share.blocked_at.is_some() {
        ShareStatus::Blocked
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

    /// Checks a new share and gives it the next identifier.
    fn new_share(
        &mut self,
        req: &ShareFileRequest,
        channel: ShareChannel,
        now_ms: i64,
    ) -> ServiceResult<ShareRecord> {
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
        let next = self
            .load_shares()?
            .iter()
            .filter_map(|s| s.id.get(1..)?.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        Ok(ShareRecord {
            id: format!("S{next:04}"),
            channel,
            title,
            pages: req.pages.clone(),
            views: req.views,
            mask_names: req.mask_names,
            author: user.login.clone(),
            author_name: user.display_name.clone(),
            created_at: iso8601(now_ms),
            created_ms: now_ms,
            expires_ms: req.expires_ms,
            revoked_at: None,
            blocked_at: None,
            accesses: Vec::new(),
        })
    }

    fn save_share(&mut self, record: &ShareRecord) -> ServiceResult<()> {
        let json = serde_json::to_string(record).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(KIND, &record.id, 0, &json).map_err(store)
    }

    /// Seals a snapshot for an HTML file (channel 3) and records the share.
    pub fn share_file_create(
        &mut self,
        req: ShareFileRequest,
        now_ms: i64,
    ) -> ServiceResult<ShareFileResult> {
        let record = self.new_share(&req, ShareChannel::File, now_ms)?;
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
        self.save_share(&record)?;
        self.audit(
            now_ms,
            "SHARE_CREATE",
            "share",
            &record.id,
            None::<&()>,
            Some(&record),
        )?;
        Ok(ShareFileResult {
            share: record,
            code,
            envelope,
        })
    }

    /// Seals a snapshot for the local network (channel 1) with a random
    /// key, draws its PIN and records the share. The desktop shell serves
    /// it; the key and the PIN are never stored.
    pub fn share_lan_create(&mut self, req: ShareFileRequest, now_ms: i64) -> ServiceResult<ShareLanSecrets> {
        self.share_network_create(req, ShareChannel::Lan, now_ms)
    }

    /// Seals and records a share served by the desktop shell (local
    /// network or tunnel).
    pub(super) fn share_network_create(
        &mut self,
        req: ShareFileRequest,
        channel: ShareChannel,
        now_ms: i64,
    ) -> ServiceResult<ShareLanSecrets> {
        let record = self.new_share(&req, channel, now_ms)?;
        let key = lan::generate_key().map_err(share_error)?;
        let envelope = share::seal_with_key(req.snapshot.as_bytes(), &key, now_ms, req.expires_ms)
            .map_err(share_error)?;
        let pin = lan::generate_pin().map_err(share_error)?;
        let pin_hash = lan::hash_pin(&pin).map_err(share_error)?;
        let token = lan::generate_token().map_err(share_error)?;
        self.save_share(&record)?;
        self.audit(
            now_ms,
            "SHARE_CREATE",
            "share",
            &record.id,
            None::<&()>,
            Some(&record),
        )?;
        Ok(ShareLanSecrets {
            share: record,
            token,
            key: lan::key_text(&key).to_string(),
            pin: pin.to_string(),
            pin_hash,
            envelope,
        })
    }

    /// A share the user may manage: any for the group roles, their own
    /// for an entity controller.
    fn managed_share(&mut self, id: &str, now_ms: i64) -> ServiceResult<ShareRecord> {
        let user = self.share_export_guard(now_ms)?;
        let all = access(user.role, Permission::ShareExport) == Access::All;
        self.load_shares()?
            .into_iter()
            .find(|s| s.id == id && (all || s.author == user.login))
            .ok_or_else(|| err("NOT_FOUND", "share.errors.notFound"))
    }

    /// Revokes a share served on the network: its link answers « Lien
    /// expiré » at once. A file already handed over cannot be revoked.
    pub fn share_revoke(&mut self, id: &str, now_ms: i64) -> ServiceResult<ShareView> {
        let before = self.managed_share(id, now_ms)?;
        if before.channel == ShareChannel::File {
            return Err(err("INVALID_INPUT", "share.errors.fileRevoke"));
        }
        let mut record = before.clone();
        if record.revoked_at.is_none() {
            record.revoked_at = Some(iso8601(now_ms));
            self.save_share(&record)?;
            self.audit(now_ms, "SHARE_REVOKE", "share", id, Some(&before), Some(&record))?;
        }
        Ok(ShareView {
            status: status_of(&record, now_ms),
            share: record,
        })
    }

    /// Unblocks a share after too many wrong PINs (decision of
    /// 06/12/2026): the count of wrong PINs starts again from zero.
    pub fn share_unblock(&mut self, id: &str, now_ms: i64) -> ServiceResult<ShareView> {
        let before = self.managed_share(id, now_ms)?;
        let mut record = before.clone();
        if record.blocked_at.is_some() {
            record.blocked_at = None;
            self.save_share(&record)?;
            self.audit(now_ms, "SHARE_UNBLOCK", "share", id, Some(&before), Some(&record))?;
        }
        Ok(ShareView {
            status: status_of(&record, now_ms),
            share: record,
        })
    }

    /// Records accesses reported by the share server (EX-S03). Called by
    /// the desktop shell in the background: it needs an open session but
    /// does not count as activity (the idle lock still applies).
    pub fn share_record_accesses(
        &mut self,
        id: &str,
        accesses: &[ShareAccess],
        blocked: bool,
        now_ms: i64,
    ) -> ServiceResult<()> {
        if self.session.is_none() || now_ms - self.last_activity > self.idle_ms {
            return Err(err("LOCKED", "errors.locked"));
        }
        let Some(before) = self.load_shares()?.into_iter().find(|s| s.id == id) else {
            return Err(err("NOT_FOUND", "share.errors.notFound"));
        };
        let mut record = before.clone();
        record.accesses.extend(accesses.iter().cloned());
        let excess = record.accesses.len().saturating_sub(MAX_SHARE_ACCESSES);
        record.accesses.drain(..excess);
        let newly_blocked = blocked && record.blocked_at.is_none();
        if newly_blocked {
            record.blocked_at = Some(iso8601(now_ms));
        }
        if record == before {
            return Ok(());
        }
        self.save_share(&record)?;
        if newly_blocked {
            self.audit(
                now_ms,
                "SHARE_BLOCKED",
                "share",
                id,
                Some(&before.blocked_at),
                Some(&record.blocked_at),
            )?;
        }
        Ok(())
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
