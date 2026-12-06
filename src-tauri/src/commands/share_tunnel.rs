//! Shares through the Internet (PRD §12 channel 2, v0.9.2). The embedded
//! `cloudflared` opens a Cloudflare quick tunnel (no account) towards a
//! share server listening on the loopback address only. Only the sealed
//! snapshot crosses the tunnel; its key stays in the fragment of the link.
//! The tunnel closes with its share: expiry, revocation, channel disabled
//! by the administrator, or closing of the application.

use std::path::PathBuf;
use std::time::Duration;

use consolida_core::project::service::{ShareFileRequest, ShareLanLink};
use consolida_core::share::lan::qr_matrix;
use consolida_core::AppError;
use consolida_share_server::{start_tunnel, tunnel, tunnel_share_url, ServedShare};
use tauri::{AppHandle, State};

use super::project::AppState;
use super::share::{poisoned, unavailable, ShareState};
use crate::desktop::backup::now_ms;

/// Longest wait for the public address of a new tunnel.
const OPEN_TIMEOUT: Duration = Duration::from_secs(45);

fn tunnel_error(detail: String) -> AppError {
    AppError::new("UNAVAILABLE", "share.errors.tunnel", Some(detail))
}

/// The `cloudflared` installed next to the application (Tauri
/// `externalBin`: same folder as the executable once installed).
fn binary() -> Result<PathBuf, AppError> {
    let exe = std::env::current_exe().map_err(|e| tunnel_error(e.to_string()))?;
    let dir = exe.parent().ok_or_else(|| tunnel_error("no folder".into()))?;
    let name = if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    };
    let path = dir.join(name);
    if path.is_file() {
        Ok(path)
    } else {
        Err(tunnel_error(format!("{} missing", path.display())))
    }
}

/// Creates a share and serves it through a new quick tunnel.
#[tauri::command]
pub async fn share_tunnel_create(
    app: AppHandle,
    state: State<'_, AppState>,
    shares: State<'_, ShareState>,
    request: ShareFileRequest,
) -> Result<ShareLanLink, AppError> {
    // Checked before starting anything: the channel must be enabled.
    {
        let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
        if !ws.service()?.share_settings(now_ms())?.tunnel_enabled {
            return Err(AppError::new("FORBIDDEN", "share.errors.tunnelDisabled", None));
        }
    }
    let hub = shares.hub(&app)?;
    let current = state.host.lock().map_err(|_| poisoned())?.current.clone();
    shares.sync_project(current.as_ref());
    let running = shares
        .tunnel_server
        .lock()
        .map_err(|_| poisoned())?
        .as_ref()
        .map(|s| s.addr.port());
    let port = match running {
        Some(port) => port,
        None => {
            let server = start_tunnel(hub.clone())
                .await
                .map_err(|e| AppError::new("IO", "share.errors.network", Some(e.to_string())))?;
            let port = server.addr.port();
            *shares.tunnel_server.lock().map_err(|_| poisoned())? = Some(server);
            port
        }
    };
    let bin = binary()?;
    let opened = tauri::async_runtime::spawn_blocking(move || tunnel::open(&bin, port, OPEN_TIMEOUT))
        .await
        .map_err(|e| tunnel_error(e.to_string()))?
        .map_err(|e| tunnel_error(e.to_string()))?;
    // Recorded once the tunnel is up; a refusal drops (stops) the tunnel.
    let secrets = {
        let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
        ws.service()?.share_tunnel_create(request, now_ms())?
    };
    let url = tunnel_share_url(&opened.url, &secrets.token, &secrets.key);
    hub.add(ServedShare {
        id: secrets.share.id.clone(),
        token: secrets.token.clone(),
        envelope: secrets.envelope,
        pin_hash: secrets.pin_hash,
        expires_ms: secrets.share.expires_ms,
        tunnel: true,
    });
    shares
        .tunnels
        .lock()
        .map_err(|_| poisoned())?
        .insert(secrets.share.id.clone(), opened);
    let qr = qr_matrix(&url).ok_or_else(unavailable)?;
    Ok(ShareLanLink {
        share: secrets.share,
        url,
        pin: secrets.pin,
        qr,
    })
}

/// Whether this installation carries `cloudflared` (the interface offers
/// the Internet channel only then).
#[tauri::command]
pub fn share_tunnel_available() -> bool {
    binary().is_ok()
}
