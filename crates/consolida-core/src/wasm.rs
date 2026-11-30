//! WebAssembly bindings (browser demo mode and share viewer). They call the
//! same use cases as the Tauri commands (`crate::api`).
//!
//! Values cross the boundary as JSON strings; amounts are integer cents
//! bounded by `JS_MAX_SAFE_CENTS`. Errors are serialized `AppError`s.

use wasm_bindgen::prelude::*;

use crate::error::AppError;

fn to_js_error(error: AppError) -> JsError {
    match serde_json::to_string(&error) {
        Ok(json) => JsError::new(&json),
        Err(_) => JsError::new(r#"{"code":"INTERNAL","messageKey":"errors.internal","details":null}"#),
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value)
        .map_err(|e| to_js_error(AppError::new("INTERNAL", "errors.internal", Some(e.to_string()))))
}

/// Returns [`crate::AppInfo`] serialized as JSON.
#[wasm_bindgen(js_name = appInfo)]
pub fn app_info_json() -> Result<String, JsError> {
    to_json(&crate::app_info())
}

/// Returns the demo snapshot (mock-up data) serialized as JSON.
#[wasm_bindgen(js_name = demoSnapshot)]
pub fn demo_snapshot_json() -> Result<String, JsError> {
    to_json(&crate::api::demo_snapshot())
}

/// Allocates `total_cents` proportionally to `weights` (decimal strings).
/// Returns the parts, in cents, as a JSON array.
#[wasm_bindgen(js_name = allocateLargestRemainder)]
pub fn allocate_json(total_cents: f64, weights: Vec<String>) -> Result<String, JsError> {
    let cents = cents_from_js(total_cents).map_err(to_js_error)?;
    let parts = crate::api::allocate(cents, &weights).map_err(to_js_error)?;
    to_json(&parts)
}

/// Converts a JavaScript number to cents, refusing non-integers (no float
/// ever reaches the business logic).
fn cents_from_js(value: f64) -> Result<i64, AppError> {
    let text = format!("{value}");
    text.parse::<i64>()
        .map_err(|_| AppError::invalid_input("amount must be an integer number of cents"))
}
