//! Typed error shared by every backend (Tauri IPC and WASM). The interface
//! translates `message_key` with i18n; secrets never appear in `details`.

use serde::{Deserialize, Serialize};

use crate::money::{AllocationError, MoneyError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[error("{code}: {message_key}")]
pub struct AppError {
    /// Stable machine-readable code (e.g. `INVALID_INPUT`).
    pub code: String,
    /// i18n key of the user-facing message.
    pub message_key: String,
    /// Optional technical details (never secrets).
    pub details: Option<String>,
}

impl AppError {
    pub fn new(code: &str, message_key: &str, details: Option<String>) -> Self {
        Self {
            code: code.to_owned(),
            message_key: message_key.to_owned(),
            details,
        }
    }

    pub fn invalid_input(details: impl Into<String>) -> Self {
        Self::new("INVALID_INPUT", "errors.invalidInput", Some(details.into()))
    }
}

impl From<MoneyError> for AppError {
    fn from(error: MoneyError) -> Self {
        Self::new("MONEY", "errors.money", Some(error.to_string()))
    }
}

impl From<AllocationError> for AppError {
    fn from(error: AllocationError) -> Self {
        Self::new("ALLOCATION", "errors.allocation", Some(error.to_string()))
    }
}
