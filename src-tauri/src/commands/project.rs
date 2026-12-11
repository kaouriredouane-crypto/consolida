//! Project commands: the typed `rpc` allow-list (shared with the browser
//! demo) and the desktop-only file and backup operations.

use std::sync::Mutex;

use consolida_core::project::rpc::{Request, Workspace};
use consolida_core::project::service::ProjectService;
use consolida_core::security::crypto::KdfParams;
use consolida_core::AppError;
use consolida_store::backups::BackupFile;
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::desktop::backup::{self, now_ms, BackupState, BackupStatus};
use crate::desktop::host::DesktopHost;

pub struct AppState {
    pub workspace: Mutex<Workspace>,
    pub host: Mutex<DesktopHost>,
}

fn poisoned() -> AppError {
    AppError::new("INTERNAL", "errors.internal", Some("state lock".into()))
}

/// Every project operation (see `consolida_core::project::rpc::Request`).
/// Async so that key derivation (Argon2id, ~1 s) never blocks the window.
#[tauri::command]
pub async fn rpc(
    state: State<'_, AppState>,
    shares: State<'_, crate::commands::share::ShareState>,
    request: Request,
) -> Result<Value, AppError> {
    // A revocation or an unblocking also reaches the share server.
    let follow = match &request {
        Request::ShareRevoke { id } => Some((id.clone(), true)),
        Request::ShareUnblock { id } => Some((id.clone(), false)),
        _ => None,
    };
    // Disabling the tunnel closes the tunnels already open.
    let stop_tunnels = matches!(&request, Request::ShareSetTunnel(r) if !r.enabled);
    let value = {
        let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
        let mut host = state.host.lock().map_err(|_| poisoned())?;
        ws.handle(request, now_ms(), &mut *host)?
    };
    if let Some((id, revoke)) = follow {
        shares.follow(&id, revoke);
    }
    if stop_tunnels {
        shares.stop_tunnels();
    }
    Ok(value)
}

/// Native « Save as » dialog for a new project. Returns the file name.
#[tauri::command]
pub async fn project_choose_new(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let default_dir = state.host.lock().map_err(|_| poisoned())?.documents.clone();
    let picked = app
        .dialog()
        .file()
        .add_filter("Consolida", &["cbh"])
        .set_directory(default_dir)
        .set_file_name("Mon groupe.cbh")
        .blocking_save_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let path = if path.extension().is_some_and(|e| e == "cbh") {
        path
    } else {
        path.with_extension("cbh")
    };
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    state.host.lock().map_err(|_| poisoned())?.pending_new = Some(path);
    Ok(name)
}

fn open_path(state: &State<'_, AppState>, path: &std::path::Path) -> Result<Value, AppError> {
    let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
    let mut host = state.host.lock().map_err(|_| poisoned())?;
    ws.close(now_ms(), &mut *host);
    let repo = host.open_file(path)?;
    ws.service = Some(ProjectService::open(Box::new(repo), KdfParams::PRODUCTION));
    serde_json::to_value(ws.status())
        .map_err(|e| AppError::new("INTERNAL", "errors.internal", Some(e.to_string())))
}

/// Native « Open » dialog; the project opens locked.
#[tauri::command]
pub async fn project_choose_open(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<Value>, AppError> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Consolida", &["cbh"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    open_path(&state, &path).map(Some)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentProject {
    pub index: usize,
    pub name: String,
    pub folder: String,
}

#[tauri::command]
pub async fn project_recent(state: State<'_, AppState>) -> Result<Vec<RecentProject>, AppError> {
    let host = state.host.lock().map_err(|_| poisoned())?;
    Ok(host
        .settings
        .recent
        .iter()
        .enumerate()
        .filter(|(_, p)| p.exists())
        .map(|(index, p)| RecentProject {
            index,
            name: p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            folder: p.parent().map(|d| d.display().to_string()).unwrap_or_default(),
        })
        .collect())
}

#[tauri::command]
pub async fn project_open_recent(state: State<'_, AppState>, index: usize) -> Result<Value, AppError> {
    let path = state
        .host
        .lock()
        .map_err(|_| poisoned())?
        .settings
        .recent
        .get(index)
        .cloned()
        .ok_or_else(|| AppError::new("NOT_FOUND", "errors.notFound", None))?;
    open_path(&state, &path)
}

#[tauri::command]
pub async fn backup_list(state: State<'_, AppState>) -> Result<BackupState, AppError> {
    let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
    let host = state.host.lock().map_err(|_| poisoned())?;
    backup::state(&mut ws, &host)
}

/// Save indicator of the top bar (date of the last copy, changes pending).
#[tauri::command]
pub async fn backup_status(state: State<'_, AppState>) -> Result<BackupStatus, AppError> {
    let ws = state.workspace.lock().map_err(|_| poisoned())?;
    let host = state.host.lock().map_err(|_| poisoned())?;
    backup::status(&ws, &host)
}

#[tauri::command]
pub async fn backup_now(state: State<'_, AppState>, name: String) -> Result<BackupFile, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::invalid_input("backup name"));
    }
    let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
    let host = state.host.lock().map_err(|_| poisoned())?;
    backup::create(&mut ws, &host, Some(name))
}

#[tauri::command]
pub async fn backup_restore(state: State<'_, AppState>, id: String) -> Result<Value, AppError> {
    let mut ws = state.workspace.lock().map_err(|_| poisoned())?;
    let mut host = state.host.lock().map_err(|_| poisoned())?;
    backup::restore(&mut ws, &mut host, &id)?;
    serde_json::to_value(ws.status())
        .map_err(|e| AppError::new("INTERNAL", "errors.internal", Some(e.to_string())))
}

/// Native folder picker for the backup destination (EX-B04).
#[tauri::command]
pub async fn backup_choose_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let mut host = state.host.lock().map_err(|_| poisoned())?;
    host.settings.backup_folder = Some(path.clone());
    host.save_settings();
    Ok(Some(path.display().to_string()))
}

/// Largest file the interface may ask to save (Excel templates, exports).
const MAX_SAVE_BYTES: usize = 50 * 1024 * 1024;
/// Extensions the interface may save, with the label of the dialog filter.
const SAVE_EXTENSIONS: [(&str, &str); 5] = [
    ("xlsx", "Excel"),
    ("pptx", "PowerPoint"),
    ("pdf", "PDF"),
    ("json", "JSON"),
    ("html", "HTML"),
];

/// Native « Save as » dialog for a file produced by the interface (an
/// Excel template, EX-I13). The interface never gives a path: only a
/// suggested file name, checked here. Returns false if cancelled.
#[tauri::command]
pub async fn file_save(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    bytes: Vec<u8>,
) -> Result<bool, AppError> {
    let invalid = || AppError::new("INVALID_INPUT", "errors.fileName", None);
    let path = std::path::Path::new(&name);
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(invalid)?;
    let plain = path.file_name().is_some_and(|f| f == name.as_str())
        && !name.contains(['/', '\\', ':'])
        && name.chars().count() <= 120;
    let filter = SAVE_EXTENSIONS
        .iter()
        .find(|(ext, _)| *ext == extension.as_str())
        .map(|(_, label)| *label);
    let Some(filter) = filter.filter(|_| plain && bytes.len() <= MAX_SAVE_BYTES) else {
        return Err(invalid());
    };
    let default_dir = state.host.lock().map_err(|_| poisoned())?.documents.clone();
    let picked = app
        .dialog()
        .file()
        .add_filter(filter, &[extension.as_str()])
        .set_directory(default_dir)
        .set_file_name(&name)
        .blocking_save_file();
    let Some(target) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(false);
    };
    let target = if target
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(&extension))
    {
        target
    } else {
        target.with_extension(&extension)
    };
    std::fs::write(&target, &bytes)
        .map_err(|e| AppError::new("IO", "errors.fileWrite", Some(e.to_string())))?;
    Ok(true)
}
