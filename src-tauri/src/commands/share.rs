//! Shares on the local network (PRD §12, channel 1). The project records
//! the share and seals its snapshot (`consolida-core`); this module serves
//! it with the embedded read-only server (`consolida-share-server`),
//! started on demand on one address of the local network, and reports the
//! accesses to the project in the background. The Internet tunnel
//! (v0.9.2) is in [`super::share_tunnel`].

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use consolida_core::project::service::{
    ShareChannel, ShareLanLink, ShareLanRequest, ShareNetwork, ShareStatus, ShareView,
};
use consolida_core::share::lan::qr_matrix;
use consolida_core::AppError;
use consolida_share_server::network::{is_lan_address, lan_addresses};
use consolida_share_server::tunnel::Tunnel;
use consolida_share_server::{share_url, start, Hub, ServedShare, Server};
use tauri::{AppHandle, Manager, State};

use super::project::AppState;
use crate::desktop::backup::now_ms;

/// The viewer, written by the web build next to the interface.
const VIEWER_ASSET: &str = "share-viewer.txt";
/// How often the accesses are recorded in the project.
const REPORT_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct ShareState {
    hub: Mutex<Option<Hub>>,
    servers: Mutex<HashMap<IpAddr, Server>>,
    /// Loopback server reached by `cloudflared` (tunnel shares only).
    pub(super) tunnel_server: Mutex<Option<Server>>,
    /// One `cloudflared` per tunnel share, by share id.
    pub(super) tunnels: Mutex<HashMap<String, Tunnel>>,
    /// Project whose shares are served (a share never outlives its project).
    project: Mutex<Option<PathBuf>>,
}

pub(super) fn poisoned() -> AppError {
    AppError::new("INTERNAL", "errors.internal", Some("state lock".into()))
}

pub(super) fn unavailable() -> AppError {
    AppError::new("UNAVAILABLE", "share.errors.network", None)
}

impl ShareState {
    pub(super) fn hub(&self, app: &AppHandle) -> Result<Hub, AppError> {
        let mut hub = self.hub.lock().map_err(|_| poisoned())?;
        if let Some(h) = hub.as_ref() {
            return Ok(h.clone());
        }
        let viewer = app
            .asset_resolver()
            .get(VIEWER_ASSET.to_string())
            .ok_or_else(unavailable)?;
        let h = Hub::new(viewer.bytes().to_vec());
        *hub = Some(h.clone());
        Ok(h)
    }

    /// Forgets the shares of another project and stops idle servers.
    pub(super) fn sync_project(&self, current: Option<&PathBuf>) {
        let (Ok(mut project), Ok(hub), Ok(mut servers)) =
            (self.project.lock(), self.hub.lock(), self.servers.lock())
        else {
            return;
        };
        if project.as_ref() != current {
            if let Some(h) = hub.as_ref() {
                h.clear();
            }
            *project = current.cloned();
        }
        // Tunnels whose share is no longer served (expired, revoked,
        // project closed) or whose `cloudflared` stopped are closed.
        if let Ok(mut tunnels) = self.tunnels.lock() {
            tunnels.retain(|id, t| t.running() && hub.as_ref().is_some_and(|h| h.serves(id)));
            if tunnels.is_empty() {
                if let Ok(mut server) = self.tunnel_server.lock() {
                    *server = None;
                }
            }
        }
        if !hub.as_ref().is_some_and(Hub::any_live) {
            servers.clear(); // dropping a server stops it
        }
    }

    /// Stops every tunnel (channel disabled, application closed).
    pub fn stop_tunnels(&self) {
        if let Ok(mut tunnels) = self.tunnels.lock() {
            tunnels.clear(); // dropping a tunnel stops `cloudflared`
        }
        if let Ok(mut server) = self.tunnel_server.lock() {
            *server = None;
        }
    }

    /// Applies a revocation (or an unblocking) recorded in the project.
    pub fn follow(&self, id: &str, revoke: bool) {
        if let Some(hub) = self.hub.lock().ok().and_then(|h| h.clone()) {
            if revoke {
                hub.revoke(id);
                if let Ok(mut tunnels) = self.tunnels.lock() {
                    tunnels.remove(id);
                }
            } else {
                hub.unblock(id);
            }
        }
    }

    fn serves(&self, id: &str, channel: ShareChannel) -> bool {
        let served = self
            .hub
            .lock()
            .ok()
            .and_then(|h| h.as_ref().map(|h| h.serves(id)))
            .unwrap_or(false);
        let tunnel_up = channel != ShareChannel::Tunnel
            || self.tunnels.lock().is_ok_and(|t| t.contains_key(id));
        served && tunnel_up
    }
}

/// Records the accesses reported by the server; puts them back when the
/// project is locked. Also stops the servers once nothing is served.
pub(super) fn report(app: &AppHandle) {
    let state = app.state::<AppState>();
    let shares = app.state::<ShareState>();
    let current = state.host.lock().ok().and_then(|h| h.current.clone());
    shares.sync_project(current.as_ref());
    let Some(hub) = shares.hub.lock().ok().and_then(|h| h.clone()) else {
        return;
    };
    let reports = hub.drain_accesses();
    if reports.is_empty() {
        return;
    }
    let Ok(mut ws) = state.workspace.lock() else {
        hub.restore(reports);
        return;
    };
    let now = now_ms();
    let mut unsaved = Vec::new();
    for r in reports {
        let saved = ws
            .service
            .as_mut()
            .map(|s| s.share_record_accesses(&r.id, &r.accesses, r.blocked, now));
        match saved {
            Some(Ok(())) => {}
            // Locked: kept for later. Unknown share: dropped.
            Some(Err(e)) if e.code == "NOT_FOUND" => {}
            _ => unsaved.push(r),
        }
    }
    hub.restore(unsaved);
}

pub fn reporter(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(REPORT_INTERVAL);
        report(&app);
    });
}

/// Addresses of this computer on the local network.
#[tauri::command]
pub fn share_network() -> ShareNetwork {
    ShareNetwork {
        addresses: lan_addresses().iter().map(ToString::to_string).collect(),
    }
}

/// Creates a share and serves it on the chosen address.
#[tauri::command]
pub async fn share_lan_create(
    app: AppHandle,
    state: State<'_, AppState>,
    shares: State<'_, ShareState>,
    request: ShareLanRequest,
) -> Result<ShareLanLink, AppError> {
    let ip: IpAddr = request
        .address
        .parse()
        .ok()
        .filter(|ip| is_lan_address(*ip))
        .ok_or_else(|| AppError::new("INVALID_INPUT", "share.errors.address", None))?;
    let hub = shares.hub(&app)?;
    let current = state.host.lock().map_err(|_| poisoned())?.current.clone();
    shares.sync_project(current.as_ref());
    // The server is started before the share is recorded.
    let running = shares
        .servers
        .lock()
        .map_err(|_| poisoned())?
        .get(&ip)
        .map(|s| s.addr);
    let addr = match running {
        Some(addr) => addr,
        None => {
            let server = start(hub.clone(), ip)
                .await
                .map_err(|e| AppError::new("IO", "share.errors.network", Some(e.to_string())))?;
            let addr = server.addr;
            shares.servers.lock().map_err(|_| poisoned())?.insert(ip, server);
            addr
        }
    };
    let secrets = {
        let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
        ws.service()?.share_lan_create(request.share, now_ms())?
    };
    hub.add(ServedShare {
        id: secrets.share.id.clone(),
        token: secrets.token.clone(),
        envelope: secrets.envelope,
        pin_hash: secrets.pin_hash,
        expires_ms: secrets.share.expires_ms,
        tunnel: false,
    });
    let url = share_url(addr, &secrets.token, &secrets.key);
    let qr = qr_matrix(&url).ok_or_else(unavailable)?;
    Ok(ShareLanLink {
        share: secrets.share,
        url,
        pin: secrets.pin,
        qr,
    })
}

fn served_status(shares: &ShareState, mut view: ShareView) -> ShareView {
    let live = matches!(view.status, ShareStatus::Active | ShareStatus::Blocked);
    let channel = view.share.channel;
    if channel != ShareChannel::File && live && !shares.serves(&view.share.id, channel) {
        view.status = ShareStatus::Stopped;
    }
    view
}

/// Shares of the project; a share of a previous run is « Arrêté ».
#[tauri::command]
pub async fn share_list(
    app: AppHandle,
    state: State<'_, AppState>,
    shares: State<'_, ShareState>,
) -> Result<Vec<ShareView>, AppError> {
    report(&app);
    let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
    let list = ws.service()?.list_shares(now_ms())?;
    Ok(list.into_iter().map(|v| served_status(&shares, v)).collect())
}
