//! Backup operations and the 3-minute scheduler (EX-B01, ARCHITECTURE §7).

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use consolida_core::project::rpc::Workspace;
use consolida_core::security::permissions::Permission;
use consolida_core::AppError;
use consolida_store::backups::{self, BackupFile};
use consolida_store::SqlRepository;
use serde::Serialize;

use super::host::{store_error, DesktopHost};

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupState {
    pub folder: String,
    pub folder_available: bool,
    pub backups: Vec<BackupFile>,
}

/// What the top bar shows (« Sauvegardé il y a 2 min »). Read-only: it
/// neither resets the change counter nor counts as user activity, so the
/// idle lock still applies while the indicator refreshes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    /// Date of the last backup, in seconds; none yet if absent.
    pub last_at: Option<i64>,
    /// Changes not yet copied (the next copy comes within 3 minutes).
    pub pending: bool,
    pub folder_available: bool,
}

pub fn status(ws: &Workspace, host: &DesktopHost) -> Result<BackupStatus, AppError> {
    let service = ws
        .service
        .as_ref()
        .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))?;
    if !service.is_open() {
        return Err(AppError::new("LOCKED", "errors.locked", None));
    }
    let dir = folder(host)?;
    Ok(BackupStatus {
        last_at: backups::last_backup_at(&dir),
        pending: service.pending_changes() > 0,
        folder_available: std::fs::create_dir_all(host.backup_root()).is_ok(),
    })
}

fn folder(host: &DesktopHost) -> Result<PathBuf, AppError> {
    let file = host
        .current
        .as_ref()
        .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))?;
    Ok(backups::project_dir(&host.backup_root(), file))
}

fn sql_repo(ws: &mut Workspace) -> Result<&mut SqlRepository, AppError> {
    ws.service
        .as_mut()
        .and_then(|s| s.repository_mut().as_any_mut().downcast_mut::<SqlRepository>())
        .ok_or_else(|| AppError::new("DESKTOP_ONLY", "errors.desktopOnly", None))
}

pub fn state(ws: &mut Workspace, host: &DesktopHost) -> Result<BackupState, AppError> {
    let service = ws
        .service
        .as_mut()
        .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))?;
    service.authorize(Permission::ManageStructure, now_ms())?;
    let dir = folder(host)?;
    let root = host.backup_root();
    let available = std::fs::create_dir_all(&root).is_ok();
    Ok(BackupState {
        folder: root.display().to_string(),
        folder_available: available,
        backups: backups::list(&dir),
    })
}

/// Manual (named) or automatic backup, journaled.
pub fn create(ws: &mut Workspace, host: &DesktopHost, name: Option<&str>) -> Result<BackupFile, AppError> {
    let now = now_ms();
    if let Some(service) = ws.service.as_mut() {
        if name.is_some() {
            service.authorize(Permission::ManageStructure, now)?;
        }
    }
    let dir = folder(host)?;
    let file = backups::create(sql_repo(ws)?, &dir, now / 1_000, name).map_err(store_error)?;
    if let Some(service) = ws.service.as_mut() {
        let action = if name.is_some() {
            "BACKUP_MANUAL"
        } else {
            "BACKUP_AUTO"
        };
        let _ = service.record(now, action, &file.id);
        // The journal entry above must not trigger another backup.
        let _ = service.take_dirty();
    }
    Ok(file)
}

/// Scheduler tick: backup only if something changed (EX-B01).
pub fn tick(ws: &mut Workspace, host: &DesktopHost) {
    let open = ws.service.as_ref().map(|s| s.is_open()).unwrap_or(false);
    if !open {
        return;
    }
    let dirty = ws.service.as_mut().map(|s| s.take_dirty()).unwrap_or(0);
    if dirty > 0 {
        let _ = create(ws, host, None);
    }
}

/// Restore (EX-B04): the current state is saved first, then the backup
/// replaces the project file; the project reopens locked and asks for the
/// password in force at the date of the backup.
pub fn restore(ws: &mut Workspace, host: &mut DesktopHost, id: &str) -> Result<(), AppError> {
    let now = now_ms();
    let service = ws
        .service
        .as_mut()
        .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))?;
    service.authorize(Permission::ManageUsers, now)?;
    let dir = folder(host)?;
    let source =
        backups::resolve(&dir, id).ok_or_else(|| AppError::new("NOT_FOUND", "errors.notFound", None))?;
    create(ws, host, Some("Avant restauration"))?;
    if let Some(s) = ws.service.as_mut() {
        let _ = s.record(now, "BACKUP_RESTORE", id);
        s.lock(now);
    }
    let file = host
        .current
        .clone()
        .ok_or_else(|| AppError::new("NO_PROJECT", "errors.noProject", None))?;
    ws.service = None; // closes the working copy
    let tmp = file.with_extension("cbh.restore");
    std::fs::copy(&source, &tmp).map_err(|e| AppError::new("STORE", "errors.store", Some(e.to_string())))?;
    std::fs::rename(&tmp, &file).map_err(|e| AppError::new("STORE", "errors.store", Some(e.to_string())))?;
    let repo = host.open_file(&file)?;
    ws.service = Some(consolida_core::project::service::ProjectService::open(
        Box::new(repo),
        consolida_core::security::crypto::KdfParams::PRODUCTION,
    ));
    Ok(())
}
