//! WebAssembly bindings (browser demo mode and share viewer).
//!
//! Values cross the boundary as JSON strings; amounts are integer cents
//! bounded by `JS_MAX_SAFE_CENTS`.

use std::str::FromStr;

use rust_decimal::Decimal;
use wasm_bindgen::prelude::*;

use crate::money::{allocate_largest_remainder, Money};

fn to_js_error<E: std::fmt::Display>(error: E) -> JsError {
    JsError::new(&error.to_string())
}

/// Returns [`crate::AppInfo`] serialized as JSON.
#[wasm_bindgen(js_name = appInfo)]
pub fn app_info_json() -> Result<String, JsError> {
    serde_json::to_string(&crate::app_info()).map_err(to_js_error)
}

/// Allocates `total_cents` proportionally to `weights` (decimal strings).
/// Returns the parts, in cents, as a JSON array.
#[wasm_bindgen(js_name = allocateLargestRemainder)]
pub fn allocate_json(total_cents: f64, weights: Vec<String>) -> Result<String, JsError> {
    let total = cents_from_js(total_cents)?;
    let weights = weights
        .iter()
        .map(|w| Decimal::from_str(w).map_err(to_js_error))
        .collect::<Result<Vec<_>, _>>()?;
    let parts = allocate_largest_remainder(total, &weights).map_err(to_js_error)?;
    serde_json::to_string(&parts).map_err(to_js_error)
}

/// Converts a JavaScript number to cents, refusing non-integers and values
/// outside the exactly representable range (no float ever reaches the
/// business logic).
fn cents_from_js(value: f64) -> Result<Money, JsError> {
    let text = format!("{value}");
    let cents =
        i64::from_str(&text).map_err(|_| JsError::new("amount must be an integer number of cents"))?;
    Money::from_cents(cents)
        .ensure_interface_safe()
        .map_err(to_js_error)
}
