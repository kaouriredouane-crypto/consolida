//! Share through the Internet (EX-S02 channel 2, v0.9.2): a Cloudflare
//! quick tunnel run by the desktop shell. Decisions of 06/12/2026:
//! the Administrateur groupe enables the channel once, in the settings,
//! after accepting a warning (journaled); a tunnel share lasts 24 hours
//! at most. Sealing, PIN and records are those of the local network.

use serde::{Deserialize, Serialize};

use super::settings_ops::err_internal;
use super::share_ops::{ShareChannel, ShareFileRequest, ShareLanSecrets};
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::project::time::iso8601;
use crate::security::permissions::{access, Access, Permission};

const KIND: &str = "SHARE_TUNNEL";
const KEY: &str = "settings";
/// Longest validity of a share through the tunnel: 24 hours.
pub const MAX_TUNNEL_MS: i64 = 24 * 3_600_000;

/// Activation of the tunnel, as kept in the project file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TunnelSetting {
    enabled: bool,
    /// Login of the administrator who last changed it.
    changed_by: String,
    changed_at: String,
}

/// What the interface shows of the share settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareSettings {
    pub tunnel_enabled: bool,
    /// Display name of the administrator who last changed the setting.
    pub tunnel_changed_by: Option<String>,
    pub tunnel_changed_at: Option<String>,
    /// Only the Administrateur groupe may change the setting.
    pub can_manage: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ShareTunnelRequest {
    pub enabled: bool,
    /// The warning on the tunnel was read and accepted (required to enable).
    pub warning_accepted: bool,
}

impl ProjectService {
    fn tunnel_setting(&self) -> ServiceResult<Option<TunnelSetting>> {
        Ok(self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .into_iter()
            .find_map(|json| serde_json::from_str::<TunnelSetting>(&json).ok()))
    }

    fn settings_view(
        &self,
        setting: Option<TunnelSetting>,
        can_manage: bool,
    ) -> ServiceResult<ShareSettings> {
        let name = match &setting {
            Some(s) => Some(
                self.repo
                    .users()
                    .map_err(store)?
                    .into_iter()
                    .find(|u| u.login == s.changed_by)
                    .map_or_else(|| s.changed_by.clone(), |u| u.display_name),
            ),
            None => None,
        };
        Ok(ShareSettings {
            tunnel_enabled: setting.as_ref().is_some_and(|s| s.enabled),
            tunnel_changed_by: name,
            tunnel_changed_at: setting.map(|s| s.changed_at),
            can_manage,
        })
    }

    /// Share settings (any signed-in user may read them).
    pub fn share_settings(&mut self, now_ms: i64) -> ServiceResult<ShareSettings> {
        let user = self.guard(now_ms, false)?;
        let can_manage = access(user.role, Permission::ManageUsers) == Access::All;
        let setting = self.tunnel_setting()?;
        self.settings_view(setting, can_manage)
    }

    /// Enables or disables the tunnel (Administrateur groupe only). Enabling
    /// requires the warning to be accepted; each change is journaled.
    pub fn share_set_tunnel(&mut self, req: ShareTunnelRequest, now_ms: i64) -> ServiceResult<ShareSettings> {
        let user = self.require(now_ms, Permission::ManageUsers, Target::Global)?;
        if req.enabled && !req.warning_accepted {
            return Err(err("INVALID_INPUT", "share.errors.tunnelWarning"));
        }
        let before = self.tunnel_setting()?;
        if before.as_ref().is_some_and(|s| s.enabled) == req.enabled {
            return self.settings_view(before, true);
        }
        let after = TunnelSetting {
            enabled: req.enabled,
            changed_by: user.login.clone(),
            changed_at: iso8601(now_ms),
        };
        let json = serde_json::to_string(&after).map_err(|e| err_internal(&e))?;
        self.repo.put_catalog(KIND, KEY, 0, &json).map_err(store)?;
        let action = if req.enabled {
            "SHARE_TUNNEL_ENABLE"
        } else {
            "SHARE_TUNNEL_DISABLE"
        };
        self.audit(now_ms, action, "share", KEY, before.as_ref(), Some(&after))?;
        self.settings_view(Some(after), true)
    }

    /// Seals a snapshot for the tunnel (channel 2): refused while the
    /// administrator has not enabled it, and beyond 24 hours.
    pub fn share_tunnel_create(
        &mut self,
        req: ShareFileRequest,
        now_ms: i64,
    ) -> ServiceResult<ShareLanSecrets> {
        self.share_export_guard(now_ms)?;
        if !self.tunnel_setting()?.is_some_and(|s| s.enabled) {
            return Err(err("FORBIDDEN", "share.errors.tunnelDisabled"));
        }
        if req.expires_ms > now_ms + MAX_TUNNEL_MS {
            return Err(err("INVALID_INPUT", "share.errors.tunnelExpiry"));
        }
        self.share_network_create(req, ShareChannel::Tunnel, now_ms)
    }
}
