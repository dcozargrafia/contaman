mod commands;
mod dto;
mod error;
mod settings;
mod state;

#[cfg(test)]
mod api_tests;

use tauri::Manager;

use state::AppState;

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // A startup failure is stored in the state, not returned: see `AppState`.
            let state = match (app.path().app_data_dir(), app.path().app_config_dir()) {
                (Ok(data), Ok(config)) => AppState::open(&data, &config, &commands::local_today()),
                (Err(err), _) | (_, Err(err)) => AppState::unavailable(err),
            };
            app.manage(state);
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
