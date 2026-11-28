//! Typed errors returned to the interface. The interface translates
//! `message_key` with i18n; no raw internal message is shown to users.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, export_to = "AppError.ts"))]
#[error("{code}: {message_key}")]
pub struct AppError {
    /// Stable machine-readable code (e.g. `INTERNAL`).
    pub code: String,
    /// i18n key of the user-facing message.
    pub message_key: String,
    /// Optional technical details (never secrets).
    pub details: Option<String>,
}

impl AppError {
    pub fn internal(details: impl Into<String>) -> Self {
        Self {
            code: "INTERNAL".to_owned(),
            message_key: "errors.internal".to_owned(),
            details: Some(details.into()),
        }
    }
}
