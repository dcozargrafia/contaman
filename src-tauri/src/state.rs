//! The database the commands share, opened once at startup.

use std::path::Path;
use std::sync::Mutex;

use contaman_core::{Database, Error as CoreError};

use crate::error::ApiError;

/// File name of the SQLite database inside the app data directory.
const DB_FILE: &str = "contaman.db";

/// Managed Tauri state. One `Database` behind a `Mutex`: its operations take `&mut self`
/// and the app has a single user, so serializing commands costs nothing.
///
/// Opening can fail (unwritable directory, a file from a newer contaman). Panicking in
/// `setup` would close a GUI app with nothing on screen, and a native dialog would need a
/// plugin. So the failure is kept here instead: the window still opens and every command
/// answers with a `startup_failed` error the UI can show, besides the log on stderr.
pub struct AppState {
    database: Result<Mutex<Database>, String>,
}

impl AppState {
    /// Creates `data_dir` if needed and opens `contaman.db` inside it.
    pub fn open(data_dir: &Path) -> Self {
        let database = std::fs::create_dir_all(data_dir)
            .map_err(|err| {
                eprintln!("contaman: cannot create the data directory: {err}");
                "the data directory could not be created".to_string()
            })
            .and_then(|()| {
                Database::open(data_dir.join(DB_FILE)).map_err(|err| {
                    eprintln!("contaman: cannot open the database: {err}");
                    startup_message(&err)
                })
            })
            .map(Mutex::new);
        Self { database }
    }

    /// Records that the data directory itself could not be resolved.
    pub fn unavailable(reason: impl std::fmt::Display) -> Self {
        eprintln!("contaman: cannot locate the data directory: {reason}");
        Self {
            database: Err("the data directory could not be located".to_string()),
        }
    }

    /// Runs `operation` with exclusive access to the database.
    pub fn with_database<T>(
        &self,
        operation: impl FnOnce(&mut Database) -> Result<T, CoreError>,
    ) -> Result<T, ApiError> {
        let database = self
            .database
            .as_ref()
            .map_err(|message| ApiError::startup_failed(message.clone()))?;
        let mut database = database.lock().map_err(|_| ApiError::internal())?;
        Ok(operation(&mut database)?)
    }
}

/// Only an unsupported schema version is something the user can act on (update the app);
/// any other failure keeps the generic text, the detail went to the log.
fn startup_message(error: &CoreError) -> String {
    match error {
        CoreError::UnsupportedSchemaVersion { .. } => error.to_string(),
        _ => "the database could not be opened".to_string(),
    }
}
