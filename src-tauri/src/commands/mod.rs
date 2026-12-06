//! IPC commands (allow-list). Inputs are validated in `consolida_core`
//! before any computation.

pub mod project;
pub mod share;
pub mod share_tunnel;

use consolida_core::demo::DemoSnapshot;
use consolida_core::{AppError, AppInfo, Money};

/// Returns the identity of the application core.
#[tauri::command]
pub fn app_info() -> Result<AppInfo, AppError> {
    Ok(consolida_core::app_info())
}

/// Opens the system browser on one prepared search of the KPI library
/// (EX-K04). The interface gives only the sector and the index of the
/// search: the URL is built by the core from fixed words, so no other
/// address can be opened (ARCHITECTURE §6, allow-list).
#[tauri::command]
pub fn kpi_search_open(app: tauri::AppHandle, sector: String, index: usize) -> Result<(), AppError> {
    use consolida_core::project::settings::kpi_file::kpi_searches;
    use tauri_plugin_opener::OpenerExt;
    let invalid = || AppError::new("INVALID_INPUT", "validation.sector", None);
    let url = kpi_searches(&sector)
        .and_then(|s| s.into_iter().nth(index))
        .map(|s| s.url)
        .filter(|u| u.starts_with("https://www.google.com/search?q="))
        .ok_or_else(invalid)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| AppError::new("IO", "kpiSearch.errors.open", Some(e.to_string())))
}

/// Demo data of the fictitious holding (mock-up, EX-F05).
#[tauri::command]
pub fn demo_snapshot() -> Result<DemoSnapshot, AppError> {
    Ok(consolida_core::api::demo_snapshot())
}

/// Splits an amount proportionally to decimal weights (largest remainder).
#[tauri::command]
pub fn money_allocate(total_cents: i64, weights: Vec<String>) -> Result<Vec<Money>, AppError> {
    consolida_core::api::allocate(total_cents, &weights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_command_matches_core() {
        assert_eq!(app_info().ok(), Some(consolida_core::app_info()));
    }

    #[test]
    fn money_allocate_command_validates_input() {
        assert!(money_allocate(100, vec!["x".into()]).is_err());
        assert_eq!(
            money_allocate(100, vec!["1".into(), "1".into()])
                .map(|v| v.len())
                .ok(),
            Some(2)
        );
    }
}
