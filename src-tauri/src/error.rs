//! The error every command sends to the UI: a stable machine code plus a display message.

use contaman_core::Error as CoreError;
use serde::Serialize;

/// Serialized as `{ "code": ..., "message": ... }`. The UI branches on `code`, which never
/// changes once released; `message` is only for display and may be reworded.
#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    code: &'static str,
    message: String,
}

impl ApiError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The database could not be opened at startup, so no command can work.
    pub fn startup_failed(message: impl Into<String>) -> Self {
        Self::new("startup_failed", message)
    }

    /// A backup operation was asked for before the user chose a backup folder.
    pub fn no_backup_folder() -> Self {
        Self::new("no_backup_folder", "no backup folder has been chosen")
    }

    /// The settings file could not be written; the detail stays in the log.
    pub fn settings_io(detail: &std::io::Error) -> Self {
        eprintln!("contaman: cannot save the settings: {detail}");
        Self::new("settings_io", "the settings could not be saved")
    }

    /// The copy of the database made before migrating it failed, so the data was not touched
    /// (R57). The detail (it can name paths) stays in the log; the UI has its own text.
    pub fn premigration_backup(detail: &dyn std::fmt::Display) -> Self {
        eprintln!("contaman: cannot copy the database before migrating: {detail}");
        Self::new(
            "premigration_backup",
            "the database could not be copied before migrating",
        )
    }

    /// A migration failed after its pre-migration copy was saved (R57); the detail stays in
    /// the log and the UI says the copy exists.
    pub fn migration_failed(detail: &dyn std::fmt::Display) -> Self {
        eprintln!("contaman: cannot migrate the database: {detail}");
        Self::new(
            "migration_failed",
            "the database could not be migrated; a copy was saved before migrating",
        )
    }

    /// The exported file could not be written; the detail (it can name the path) stays in the log.
    pub fn export_io(detail: &std::io::Error) -> Self {
        eprintln!("contaman: cannot write the export: {detail}");
        Self::new("export_io", "the file could not be saved")
    }

    /// The update check failed (offline, no release yet, a malformed manifest); the detail
    /// stays in the log. The UI shows nothing for it (R47).
    pub fn update_check(detail: &dyn std::fmt::Display) -> Self {
        eprintln!("contaman: cannot check for updates: {detail}");
        Self::new("update_check", "the update check failed")
    }

    /// The update could not be downloaded, verified or installed (or there is none to
    /// install); the detail stays in the log.
    pub fn update_install(detail: &dyn std::fmt::Display) -> Self {
        eprintln!("contaman: cannot install the update: {detail}");
        Self::new("update_install", "the update could not be installed")
    }

    /// A bug on our side (a poisoned lock); nothing the user can act on.
    pub fn internal() -> Self {
        Self::new("internal", "an internal error occurred")
    }
}

// No wildcard arm: a new core error must get its own code before this compiles.
impl From<CoreError> for ApiError {
    fn from(error: CoreError) -> Self {
        let code = match &error {
            CoreError::Sqlite(detail) => {
                // The detail can name files and SQL; it stays in the log, not in the response.
                eprintln!("contaman: database error: {detail}");
                return Self::new("database", "the database could not complete the operation");
            }
            CoreError::UnsupportedSchemaVersion { .. } => "unsupported_schema_version",
            CoreError::EmptyName => "empty_name",
            CoreError::DuplicateName => "duplicate_name",
            CoreError::NotFound => "not_found",
            CoreError::InvalidAmount => "invalid_amount",
            CoreError::InvalidDate => "invalid_date",
            CoreError::WrongCategoryKind => "wrong_category_kind",
            CoreError::SameAccount => "same_account",
            CoreError::Archived => "archived",
            CoreError::AdjustmentNotEditable => "adjustment_not_editable",
            CoreError::AdjustmentNotAllowed => "adjustment_not_allowed",
            CoreError::InvalidMonth => "invalid_month",
            CoreError::AmountOutOfRange => "amount_out_of_range",
            CoreError::InvalidBackup => "invalid_backup",
            CoreError::BackupIo(detail) => {
                // The detail can name folders; it stays in the log, not in the response.
                eprintln!("contaman: backup folder error: {detail}");
                return Self::new(
                    "backup_io",
                    "the backup folder could not be read or written",
                );
            }
            CoreError::PreMigrationBackup(detail) => return Self::premigration_backup(detail),
            CoreError::MigrationFailed(detail) => return Self::migration_failed(detail),
        };
        Self::new(code, error.to_string())
    }
}
