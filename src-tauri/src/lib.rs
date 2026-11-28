//! Tauri shell of Consolida. Business logic lives in `consolida-core`.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod commands;

/// Starts the desktop application.
pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::money_allocate
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        // No panic: report and exit with a failure code.
        eprintln!("Consolida failed to start: {error}");
        std::process::exit(1);
    }
}
