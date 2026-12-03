//! Desktop implementation of the core `Host`: projects are `.cbh` files
//! chosen by the user through native dialogs (the webview never sends a
//! path), opened in a private working folder.

use std::path::{Path, PathBuf};

use consolida_core::project::repository::Repository;
use consolida_core::project::rpc::Host;
use consolida_core::AppError;
use consolida_store::SqlRepository;

use super::settings::LocalSettings;

pub struct DesktopHost {
    pub config_dir: PathBuf,
    pub work_root: PathBuf,
    pub documents: PathBuf,
    /// File chosen for the next project creation.
    pub pending_new: Option<PathBuf>,
    /// File of the open project.
    pub current: Option<PathBuf>,
    pub settings: LocalSettings,
}

pub fn store_error(e: consolida_store::StoreFailure) -> AppError {
    match e {
        consolida_store::StoreFailure::NotAProject => {
            AppError::new("NOT_A_PROJECT", "errors.notAProject", None)
        }
        consolida_store::StoreFailure::TooNew(v) => {
            AppError::new("STORE", "errors.version", Some(v.to_string()))
        }
        other => AppError::new("STORE", "errors.store", Some(other.to_string())),
    }
}

impl DesktopHost {
    pub fn new(config_dir: PathBuf, work_root: PathBuf, documents: PathBuf) -> Self {
        let settings = LocalSettings::load(&config_dir.join("settings.json"));
        Self {
            config_dir,
            work_root,
            documents,
            pending_new: None,
            current: None,
            settings,
        }
    }

    fn settings_path(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    pub fn save_settings(&self) {
        self.settings.save(&self.settings_path());
    }

    /// Fresh private working folder.
    pub fn work_dir(&self) -> Result<PathBuf, AppError> {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).map_err(|_| AppError::new("CRYPTO", "errors.crypto", None))?;
        Ok(self.work_root.join(data_encoding::HEXLOWER.encode(&bytes)))
    }

    pub fn open_file(&mut self, file: &Path) -> Result<SqlRepository, AppError> {
        let mut repo = SqlRepository::open(file, &self.work_dir()?).map_err(store_error)?;
        // EX-F07: if unlocking requires a schema conversion, the file as it
        // was is first kept as a named backup (never rotated).
        let dir = consolida_store::backups::project_dir(&self.backup_root(), file);
        if let Ok(target) = consolida_store::backups::manual_path(
            &dir,
            super::backup::now_ms() / 1_000,
            "Avant conversion du format",
        ) {
            repo.set_migration_backup(target);
        }
        self.current = Some(file.to_owned());
        self.settings.remember(file);
        self.save_settings();
        Ok(repo)
    }

    pub fn backup_root(&self) -> PathBuf {
        self.settings
            .backup_folder
            .clone()
            .unwrap_or_else(|| self.documents.join("Consolida").join("Sauvegardes"))
    }
}

impl Host for DesktopHost {
    fn new_repository(&mut self) -> Result<Box<dyn Repository>, AppError> {
        let file = self
            .pending_new
            .take()
            .ok_or_else(|| AppError::new("NO_FILE", "errors.noFileChosen", None))?;
        let repo = SqlRepository::create(&file, &self.work_dir()?).map_err(store_error)?;
        self.current = Some(file.clone());
        self.settings.remember(&file);
        self.save_settings();
        Ok(Box::new(repo))
    }

    fn closed(&mut self) {
        self.current = None;
    }
}
