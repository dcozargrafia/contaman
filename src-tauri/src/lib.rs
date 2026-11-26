mod commands;
mod dto;
mod error;
mod state;

#[cfg(test)]
mod api_tests;

use tauri::Manager;

use state::AppState;

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // A startup failure is stored in the state, not returned: see `AppState`.
            let state = match app.path().app_data_dir() {
                Ok(dir) => AppState::open(&dir),
                Err(err) => AppState::unavailable(err),
            };
            app.manage(state);
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
