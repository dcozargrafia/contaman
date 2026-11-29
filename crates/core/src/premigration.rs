//! The copy of the database made before it is migrated (R54–R57).
//!
//! It lives next to the database in the app data directory, under names of its own, and not
//! in the backup folder: that folder may not be chosen yet, or may be unplugged, exactly when
//! the data must not be touched. Its names do not match the backup pattern, so the Copias
//! view never lists it and the daily retention (R24) never deletes it.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::backups::copy_connection;
use crate::database::{Error, SCHEMA_VERSION};
use crate::movements::validate_date;

/// How many pre-migration copies are kept next to the database (R56).
const KEPT_COPIES: usize = 3;

/// File-name prefix; the rest is `{from}-to-v{to}-{date}[-{sequence}].db`.
const PREFIX: &str = "contaman-premigration-v";

/// A pre-migration copy found next to the database.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Copy {
    file_name: String,
    from: usize,
    to: usize,
    date: String,
    sequence: usize,
}

/// A plain count: `usize` alone would also accept a sign or leading zeros.
fn count(text: &str) -> Option<usize> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

/// Parses `contaman-premigration-v{from}-to-v{to}-{date}[-{n}].db` (`n` >= 2); `None` for any
/// other name.
fn parse_name(name: &str) -> Option<Copy> {
    let rest = name.strip_prefix(PREFIX)?.strip_suffix(".db")?;
    let (from, rest) = rest.split_once("-to-v")?;
    let from = count(from)?;
    let (to, rest) = rest.split_once('-')?;
    let to = count(to)?;
    let date = rest.get(..10)?;
    validate_date(date).ok()?;
    let sequence = match &rest[10..] {
        "" => 1,
        suffix => {
            let sequence = count(suffix.strip_prefix('-')?)?;
            if sequence < 2 {
                return None;
            }
            sequence
        }
    };
    Some(Copy {
        file_name: name.to_string(),
        from,
        to,
        date: date.to_string(),
        sequence,
    })
}

fn file_name(from: usize, to: usize, date: &str, sequence: usize) -> String {
    let base = format!("{PREFIX}{from}-to-v{to}-{date}");
    if sequence == 1 {
        format!("{base}.db")
    } else {
        format!("{base}-{sequence}.db")
    }
}

/// The pre-migration copies in `dir`, oldest first. Other files are ignored.
fn copies_in(dir: &Path) -> Result<Vec<Copy>, Error> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if let Some(copy) = parse_name(&name)
            && entry.file_type()?.is_file()
        {
            found.push(copy);
        }
    }
    // Dates are fixed-width, so comparing them as text is chronological; the sequence and then
    // the name keep copies made on the same day in a stable order.
    found.sort_by(|a, b| {
        (&a.date, a.sequence, &a.file_name).cmp(&(&b.date, b.sequence, &b.file_name))
    });
    Ok(found)
}

/// Copies the database at `path`, open as `conn` and not yet written to, next to itself before
/// it is migrated from version `from` (R54–R57), then keeps that copy and the newest others up
/// to `KEPT_COPIES` (R56). `date` is the caller's local date (`YYYY-MM-DD`, already validated).
///
/// The copy is built under a temporary name and renamed, so a failure never leaves a
/// half-written file that looks like a copy (the same care as `create_backup`).
pub(crate) fn copy_before_migrating(
    conn: &Connection,
    path: &Path,
    from: usize,
    date: &str,
) -> Result<PathBuf, Error> {
    let dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let taken: Vec<usize> = copies_in(dir)
        .map_err(failed)?
        .into_iter()
        .filter(|copy| copy.from == from && copy.to == SCHEMA_VERSION && copy.date == date)
        .map(|copy| copy.sequence)
        .collect();
    let sequence = (1..).find(|n| !taken.contains(n)).unwrap_or(1);
    let name = file_name(from, SCHEMA_VERSION, date, sequence);
    let temporary = dir.join(format!("{name}.tmp"));

    let result = copy_connection(conn, &temporary);
    if result.is_err() {
        // Best effort: the leftover is not a copy name, but it should not pile up.
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(failed)?;
    fs::rename(&temporary, dir.join(&name)).map_err(|err| failed(err.into()))?;
    prune(dir, &name);
    Ok(dir.join(name))
}

/// The copy itself failed, so startup must not go on (R57).
fn failed(error: Error) -> Error {
    Error::PreMigrationBackup(Box::new(error))
}

/// Deletes the pre-migration copies older than the newest `KEPT_COPIES` (R56), always keeping
/// the copy `made` just now: its date can be older than the others (a clock set back), and a
/// retention by date alone would then delete exactly the copy the data is protected by. Best
/// effort, like the backup retention of R39: a copy that cannot be deleted is left in place and
/// never fails startup.
fn prune(dir: &Path, made: &str) {
    let copies = match copies_in(dir) {
        Ok(copies) => copies,
        Err(error) => {
            eprintln!("contaman: could not list the pre-migration copies: {error}");
            return;
        }
    };
    // Oldest first, the new copy left out so it can never be one of the deleted ones.
    let others: Vec<Copy> = copies
        .into_iter()
        .filter(|copy| copy.file_name != made)
        .collect();
    let extra = others.len().saturating_sub(KEPT_COPIES - 1);
    for copy in others.into_iter().take(extra) {
        if let Err(error) = fs::remove_file(dir.join(&copy.file_name)) {
            eprintln!(
                "contaman: could not delete the old pre-migration copy {}: {error}",
                copy.file_name
            );
        }
    }
}
