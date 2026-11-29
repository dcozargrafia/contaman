//! Helpers shared by the account and category operations.

use std::collections::HashSet;

use rusqlite::{Transaction, ffi};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::Error;

/// Which accounts or categories a list contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Only the active ones: what the UI offers when creating a new movement (R4, R6).
    ActiveOnly,
    /// Active and archived: what the management views show.
    All,
}

/// Trims surrounding whitespace and rejects a name left empty, or whose comparison key is
/// empty (only combining marks, R38: it looks empty and every such name would collide). The
/// trimmed text is what is stored; `name_key` takes care of letter case and accents.
pub(crate) fn normalize_name(name: &str) -> Result<&str, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() || name_key(trimmed).is_empty() {
        Err(Error::EmptyName)
    } else {
        Ok(trimmed)
    }
}

/// The comparison key of a name: Unicode NFD, accents removed, lowercased. Two names are the
/// same (R21) when their keys are equal, so "Alimentación", "alimentacion" and
/// "ALIMENTACIÓN" collide. It is stored in `name_key`, under a unique index, because
/// SQLite can only fold ASCII on its own.
///
/// "ñ" is the exception: in Spanish it is a letter of its own ("año" is not "ano"), so the
/// tilde that follows an "n" is kept. Decomposing first and keeping that one mark is
/// clearer than special-casing the precomposed characters, and it also covers a name
/// typed already decomposed.
pub(crate) fn name_key(name: &str) -> String {
    let mut key = String::new();
    let mut after_n = false;
    for c in name.nfd() {
        let keeps_tilde = c == COMBINING_TILDE && after_n;
        if is_combining_mark(c) && !keeps_tilde {
            continue;
        }
        key.extend(c.to_lowercase());
        // A kept tilde is not a base letter, so a second tilde would be dropped.
        after_n = matches!(c, 'n' | 'N');
    }
    key
}

const COMBINING_TILDE: char = '\u{0303}';

/// Fills `name_key` of every row in `table` (a literal chosen by the caller) during the v3
/// migration. A later row (higher id) whose key is already taken is renamed by appending
/// " (2)", " (3)"... until its key is free, so an existing file never fails to open.
pub(crate) fn backfill_name_keys(tx: &Transaction<'_>, table: &'static str) -> Result<(), Error> {
    let rows = tx
        .prepare(&format!("SELECT id, name FROM {table} ORDER BY id"))?
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    // First pass: the first row of each key keeps its name, so a duplicate is never
    // renamed onto a key some other row already has.
    let mut used = HashSet::new();
    let mut duplicates = Vec::new();
    for (id, name) in rows {
        let key = name_key(&name);
        if used.insert(key.clone()) {
            tx.execute(
                &format!("UPDATE {table} SET name_key = ?1 WHERE id = ?2"),
                rusqlite::params![key, id],
            )?;
        } else {
            duplicates.push((id, name));
        }
    }
    for (id, name) in duplicates {
        let (new_name, key) = (2..)
            .map(|n| format!("{name} ({n})"))
            .map(|candidate| {
                let key = name_key(&candidate);
                (candidate, key)
            })
            .find(|(_, key)| !used.contains(key))
            .expect("an unbounded range always yields a free name");
        used.insert(key.clone());
        tx.execute(
            &format!("UPDATE {table} SET name = ?1, name_key = ?2 WHERE id = ?3"),
            rusqlite::params![new_name, key, id],
        )?;
    }
    Ok(())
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
