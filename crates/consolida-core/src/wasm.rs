//! WebAssembly bindings (browser demo mode and share viewer). They call the
//! same use cases as the Tauri commands (`crate::api`).
//!
//! Values cross the boundary as JSON strings; amounts are integer cents
//! bounded by `JS_MAX_SAFE_CENTS`. Errors are serialized `AppError`s.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;

use crate::error::AppError;
use crate::project::memory::MemoryRepository;
use crate::project::repository::Repository;
use crate::project::rpc::{Host, Request, Workspace};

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

thread_local! {
    /// The browser keeps the project in memory (demo mode, tests).
    static WORKSPACE: RefCell<Workspace> = RefCell::new(Workspace::default());
}

struct BrowserHost;

impl Host for BrowserHost {
    fn new_repository(&mut self) -> Result<Box<dyn Repository>, AppError> {
        Ok(Box::new(MemoryRepository::new()))
    }
}

/// Project operations (same allow-list as the Tauri `rpc` command).
/// `now_ms` is the browser clock (`Date.now()`).
#[wasm_bindgen(js_name = rpc)]
pub fn rpc_json(request: &str, now_ms: f64) -> Result<String, JsError> {
    let request: Request =
        serde_json::from_str(request).map_err(|e| to_js_error(AppError::invalid_input(e.to_string())))?;
    let result = WORKSPACE.with(|ws| ws.borrow_mut().handle(request, now_ms as i64, &mut BrowserHost));
    to_json(&result.map_err(to_js_error)?)
}
