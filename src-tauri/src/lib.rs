//! Tauri shell of Consolida. Business logic lives in `consolida-core`;
//! the encrypted project file in `consolida-store`.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod commands;
pub mod desktop;

use std::sync::Mutex;
use std::time::Duration;

use consolida_core::project::rpc::Workspace;
use tauri::Manager;

use commands::project::AppState;
use desktop::host::DesktopHost;

/// Backup check interval (EX-B01: every 3 minutes, only if modified).
const BACKUP_INTERVAL: Duration = Duration::from_secs(180);

fn backup_scheduler(app: tauri::AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(BACKUP_INTERVAL);
        let state = app.state::<AppState>();
        let (Ok(mut ws), Ok(host)) = (state.workspace.lock(), state.host.lock()) else {
            continue;
        };
        desktop::backup::tick(&mut ws, &host);
    });
}

/// Starts the desktop application.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let config = app.path().app_config_dir()?;
            let work = app.path().app_local_data_dir()?.join("work");
            let documents = app.path().document_dir().unwrap_or_else(|_| config.clone());
            // Working copies left by a previous crash are encrypted; they
            // are removed at start-up (the project file is the reference).
            let _ = std::fs::remove_dir_all(&work);
            app.manage(AppState {
                workspace: Mutex::new(Workspace::default()),
                host: Mutex::new(DesktopHost::new(config, work, documents)),
            });
            app.manage(commands::share::ShareState::default());
            backup_scheduler(app.handle().clone());
            commands::share::reporter(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::demo_snapshot,
            commands::kpi_search_open,
            commands::money_allocate,
            commands::project::rpc,
            commands::project::project_choose_new,
            commands::project::project_choose_open,
            commands::project::project_recent,
            commands::project::project_open_recent,
            commands::project::backup_list,
            commands::project::backup_status,
            commands::project::backup_now,
            commands::project::backup_restore,
            commands::project::backup_choose_folder,
            commands::project::file_save,
            commands::share::share_network,
            commands::share::share_lan_create,
            commands::share::share_list,
            commands::share_tunnel::share_tunnel_create,
            commands::share_tunnel::share_tunnel_available,
        ])
        .build(tauri::generate_context!());
    let app = match result {
        Ok(app) => app,
        Err(error) => {
            eprintln!("Consolida failed to start: {error}");
            std::process::exit(1);
        }
    };
    app.run(|handle, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            // No tunnel outlives the application.
            handle.state::<commands::share::ShareState>().stop_tunnels();
            // Backup on close (EX-B01), then lock (the key is wiped).
            let state = handle.state::<AppState>();
            if let (Ok(mut ws), Ok(mut host)) = (state.workspace.lock(), state.host.lock()) {
                desktop::backup::tick(&mut ws, &host);
                ws.close(desktop::backup::now_ms(), &mut *host);
            };
        }
    });
}
