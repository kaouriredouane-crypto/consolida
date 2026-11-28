//! IPC commands (allow-list). One command per use case.

use consolida_core::AppInfo;

use crate::error::AppError;

/// Returns the identity of the application core.
#[tauri::command]
pub fn app_info() -> Result<AppInfo, AppError> {
    Ok(consolida_core::app_info())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_command_matches_core() {
        assert_eq!(app_info().ok(), Some(consolida_core::app_info()));
    }
}
