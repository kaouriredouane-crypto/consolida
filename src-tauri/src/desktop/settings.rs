//! Local preferences of the desktop app (recent projects, backup folder).
//! Stored in the OS configuration folder; no business data.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSettings {
    pub recent: Vec<PathBuf>,
    pub backup_folder: Option<PathBuf>,
}

impl LocalSettings {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, text);
        }
    }

    /// Most recent first, at most 8, existing files only.
    pub fn remember(&mut self, file: &Path) {
        self.recent.retain(|p| p != file && p.exists());
        self.recent.insert(0, file.to_owned());
        self.recent.truncate(8);
    }
}
