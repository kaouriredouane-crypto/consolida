//! IPC commands (allow-list). One command per use case; inputs are
//! validated by `consolida_core::api` before any computation.

use consolida_core::demo::DemoSnapshot;
use consolida_core::{AppError, AppInfo, Money};

/// Returns the identity of the application core.
#[tauri::command]
pub fn app_info() -> Result<AppInfo, AppError> {
    Ok(consolida_core::app_info())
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
