//! Helpers shared by the account and category operations.

use rusqlite::{Transaction, ffi};

use crate::Error;

/// Which accounts or categories a list contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Only the active ones: what the UI offers when creating a new movement (R4, R6).
    ActiveOnly,
    /// Active and archived: what the management views show.
    All,
}

/// Trims surrounding whitespace and rejects a name left empty. The trimmed text is what is
/// stored, so the unique index only has to deal with letter case.
pub(crate) fn normalize_name(name: &str) -> Result<&str, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Err(Error::EmptyName)
    } else {
        Ok(trimmed)
    }
}

/// Turns a violation of a unique name index (R21) into the domain error; any other
/// SQLite error is passed through.
pub(crate) fn map_write_error(err: rusqlite::Error) -> Error {
    match &err {
        rusqlite::Error::SqliteFailure(failure, _)
            if failure.extended_code == ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            Error::DuplicateName
        }
        _ => Error::Sqlite(err),
    }
}

/// Sets the archived flag of row `id` in `table` (always a literal chosen by the caller,
/// never user input). Idempotent: archiving an archived row, or unarchiving an active one,
/// succeeds and changes nothing, because the caller asked for a state and the row is
/// already in it (a double click or a retry must not fail). Only a missing row is an error.
pub(crate) fn set_archived(
    tx: &Transaction<'_>,
    table: &'static str,
    id: i64,
    archived: bool,
) -> Result<(), Error> {
    let matched = tx.execute(
        &format!("UPDATE {table} SET archived = ?1 WHERE id = ?2"),
        rusqlite::params![archived, id],
    )?;
    if matched == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}
