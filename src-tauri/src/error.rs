//! The error every command sends to the UI: a stable machine code plus a display message.

use contaman_core::Error as CoreError;
use serde::Serialize;

/// Serialized as `{ "code": ..., "message": ... }`. The UI branches on `code`, which never
/// changes once released; `message` is only for display and may be reworded.
#[derive(Debug, Serialize)]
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
        };
        Self::new(code, error.to_string())
    }
}
