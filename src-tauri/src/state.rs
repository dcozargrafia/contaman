//! The database the commands share, opened once at startup.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use contaman_core::{Database, Error as CoreError, list_backups};

use crate::dto::{AutomaticBackup, BackupInfo, BackupStatus};
use crate::error::ApiError;
use crate::settings::{SETTINGS_FILE, Settings};

/// File name of the SQLite database inside the app data directory.
const DB_FILE: &str = "contaman.db";

/// Managed Tauri state. One `Database` behind a `Mutex`: its operations take `&mut self`
/// and the app has a single user, so serializing commands costs nothing.
///
/// Opening can fail (unwritable directory, a file from a newer contaman, a database that
/// could not be copied before migrating). Panicking in `setup` would close a GUI app with
/// nothing on screen, and a native dialog would need a plugin. So the failure is kept here
/// instead: the window still opens and every command answers with the error the UI can show
/// `startup_failed`, or `premigration_backup`/`migration_failed`), besides the log on stderr.
///
/// The backup folder lives in a settings file in the config directory, not in the database
/// (L3). It is read once at startup and kept here; the file is rewritten when it changes.
pub struct AppState {
    database: Result<Mutex<Database>, ApiError>,
    /// `None` when the config directory could not be located: the folder then lasts only
    /// for this run.
    settings_path: Option<PathBuf>,
    backups: Mutex<BackupState>,
}

#[derive(Default)]
struct BackupState {
    folder: Option<PathBuf>,
    last_automatic: Option<AutomaticBackup>,
}

impl AppState {
    /// Creates `data_dir` if needed, opens `contaman.db` inside it, reads the settings from
    /// `config_dir` and, when a backup folder is set, makes the daily backup for `today`
    /// (`YYYY-MM-DD`, local date). A failed backup never stops the app: it is logged and kept
    /// for the UI.
    pub fn open(data_dir: &Path, config_dir: &Path, today: &str) -> Self {
        let database = std::fs::create_dir_all(data_dir)
            .map_err(|err| {
                eprintln!("contaman: cannot create the data directory: {err}");
                ApiError::startup_failed("the data directory could not be created")
            })
            .and_then(|()| {
                Database::open_upgrading(data_dir.join(DB_FILE), today).map_err(|error| {
                    eprintln!("contaman: cannot open the database: {error}");
                    startup_error(error)
                })
            })
            .map(Mutex::new);
        let settings_path = config_dir.join(SETTINGS_FILE);
        let folder = Settings::load(&settings_path).backup_folder;
        let state = Self {
            database,
            settings_path: Some(settings_path),
            backups: Mutex::new(BackupState {
                folder: folder.clone(),
                last_automatic: None,
            }),
        };
        if let Some(folder) = folder {
            let outcome = state.run_daily_backup(&folder, today);
            if let AutomaticBackup::Failed { error } = &outcome {
                eprintln!("contaman: the startup backup failed: {error:?}");
            }
            state.lock_backups().last_automatic = Some(outcome);
        }
        state
    }

    /// Records that the data directory itself could not be resolved.
    pub fn unavailable(reason: impl std::fmt::Display) -> Self {
        eprintln!("contaman: cannot locate the data directory: {reason}");
        Self {
            database: Err(ApiError::startup_failed(
                "the data directory could not be located",
            )),
            settings_path: None,
            backups: Mutex::new(BackupState::default()),
        }
    }

    fn lock_backups(&self) -> MutexGuard<'_, BackupState> {
        // The data is plain values, so a poisoned lock is still usable.
        self.backups.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn run_daily_backup(&self, folder: &Path, today: &str) -> AutomaticBackup {
        match self.with_database(|db| db.daily_backup(folder, today)) {
            Ok(Some(backup)) => AutomaticBackup::Created {
                backup: backup.into(),
            },
            Ok(None) => AutomaticBackup::AlreadyMade,
            Err(error) => AutomaticBackup::Failed { error },
        }
    }

    fn current_folder(&self) -> Result<PathBuf, ApiError> {
        self.lock_backups()
            .folder
            .clone()
            .ok_or_else(ApiError::no_backup_folder)
    }

    /// The chosen folder, its backups (newest first) and the last automatic backup. It does
    /// not need the database, so it works even after a startup failure.
    pub fn backup_status(&self) -> Result<BackupStatus, ApiError> {
        let (folder, last_automatic) = {
            let backups = self.lock_backups();
            (backups.folder.clone(), backups.last_automatic.clone())
        };
        let (backups, list_error) = match &folder {
            None => (Vec::new(), None),
            Some(folder) => match list_backups(folder) {
                Ok(found) => (found.into_iter().map(Into::into).collect(), None),
                Err(error) => (Vec::new(), Some(ApiError::from(error))),
            },
        };
        Ok(BackupStatus {
            folder: folder.map(|f| f.to_string_lossy().into_owned()),
            backups,
            list_error,
            last_automatic,
        })
    }

    pub fn list_backups(&self) -> Result<Vec<BackupInfo>, ApiError> {
        let folder = self.current_folder()?;
        Ok(list_backups(folder)?.into_iter().map(Into::into).collect())
    }

    /// Restores `file_name` from the chosen folder; returns the copy of the current data
    /// saved first. The folder setting is not touched: it is not in the database.
    pub fn restore_backup(&self, file_name: &str, today: &str) -> Result<BackupInfo, ApiError> {
        let folder = self.current_folder()?;
        self.with_database(|db| db.restore_backup(&folder, file_name, today))
            .map(Into::into)
    }

    /// Makes `folder` the backup folder. Today's backup is made at once (R22: protection
    /// starts as soon as a folder is set), and that doubles as the check that the folder
    /// works: if it fails nothing is stored and the previous setting stays.
    pub fn set_backup_folder(
        &self,
        folder: PathBuf,
        today: &str,
    ) -> Result<BackupStatus, ApiError> {
        let outcome = self.run_daily_backup(&folder, today);
        if let AutomaticBackup::Failed { error } = outcome {
            return Err(error);
        }
        if let Some(path) = &self.settings_path {
            Settings {
                backup_folder: Some(folder.clone()),
            }
            .save(path)
            .map_err(|err| ApiError::settings_io(&err))?;
        }
        {
            let mut backups = self.lock_backups();
            backups.folder = Some(folder);
            backups.last_automatic = Some(outcome);
        }
        self.backup_status()
    }

    /// Runs `operation` with exclusive access to the database.
    pub fn with_database<T>(
        &self,
        operation: impl FnOnce(&mut Database) -> Result<T, CoreError>,
    ) -> Result<T, ApiError> {
        let database = self.database.as_ref().map_err(|error| error.clone())?;
        let mut database = database.lock().map_err(|_| ApiError::internal())?;
        Ok(operation(&mut database)?)
    }
}

/// The error every command answers with when the database did not open. The two cases the
/// user can act on keep their own code; any other failure keeps the generic text, the detail
/// went to the log.
fn startup_error(error: CoreError) -> ApiError {
    match &error {
        CoreError::UnsupportedSchemaVersion { .. } => ApiError::startup_failed(error.to_string()),
        CoreError::PreMigrationBackup(detail) => ApiError::premigration_backup(detail),
        CoreError::MigrationFailed(detail) => ApiError::migration_failed(detail),
        _ => ApiError::startup_failed("the database could not be opened"),
    }
}

/// The update the last check found, kept so `install_update` installs exactly what the user
/// was told about (R48) without a second request. Empty until a check finds one.
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<tauri_plugin_updater::Update>>);

impl PendingUpdate {
    pub fn set(&self, update: Option<tauri_plugin_updater::Update>) -> Result<(), ApiError> {
        *self.0.lock().map_err(|_| ApiError::internal())? = update;
        Ok(())
    }

    /// A copy, so a failed install leaves the update in place for a retry.
    pub fn get(&self) -> Result<Option<tauri_plugin_updater::Update>, ApiError> {
        Ok(self.0.lock().map_err(|_| ApiError::internal())?.clone())
    }
}
