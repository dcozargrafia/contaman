mod commands;
mod dto;
mod error;
mod settings;
mod state;

#[cfg(test)]
mod api_tests;

use tauri::Manager;

use state::{AppState, PendingUpdate};

/// Bundle identifier of the installed app. The development configuration
/// (`src-tauri/tauri.dev.conf.json`) replaces it with `com.contaman.app.dev`, which gives
/// development its own data and config directories.
const RELEASE_IDENTIFIER: &str = "com.contaman.app";

/// Title of a development build's window, so it is never mistaken for the installed app.
const DEV_TITLE: &str = "contaman (desarrollo)";

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Driven from the `check_update`/`install_update` commands only: the capability grants
        // the webview none of its own commands.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            mark_development_build(app);
            // A startup failure is stored in the state, not returned: see `AppState`.
            let state = match (app.path().app_data_dir(), app.path().app_config_dir()) {
                (Ok(data), Ok(config)) => AppState::open(&data, &config, &commands::local_today()),
                (Err(err), _) | (_, Err(err)) => AppState::unavailable(err),
            };
            app.manage(state);
            app.manage(PendingUpdate::default());
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Marks a development build (`cargo` with debug assertions, what `pnpm dev:app` builds).
///
/// A development build must run with `src-tauri/tauri.dev.conf.json`, or it reads and writes
/// the real database of the installed app. That cannot be prevented, because the identifier
/// is compiled in, so it is made visible instead: the window title says it is a development
/// build, and when it is using the installed app's folder the log says so too. Such a build
/// starts with `cargo run` or `pnpm tauri dev`; `pnpm dev:app` takes the separate folder.
fn mark_development_build(app: &tauri::App) {
    if !cfg!(debug_assertions) {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(DEV_TITLE);
    }
    if app.config().identifier == RELEASE_IDENTIFIER {
        eprintln!(
            "contaman: this development build uses the installed app's data (identifier \
             {RELEASE_IDENTIFIER}); `pnpm dev:app` runs it on a separate one"
        );
    }
}
