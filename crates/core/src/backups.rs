//! Backups of the database (R22, R24, R26, R27) and restore from them.
//!
//! contaman recognises its own backups in a folder by a strict file-name pattern:
//! `contaman-YYYY-MM-DD.db`, or `contaman-YYYY-MM-DD-N.db` (N >= 2) when another backup of the
//! same day already exists (a restore saves the current database whatever the day's state).
//! Any other file in the folder is never listed, read or deleted.

use crate::database::{Database, Error, SCHEMA_VERSION, migrate};
use crate::movements::validate_date;
use rusqlite::backup::Backup;
use rusqlite::{Connection, OpenFlags};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// How many backups contaman keeps in the folder (R24).
const KEPT_BACKUPS: usize = 7;

/// Pages copied per step of the online backup; the other writers get the lock in between.
const PAGES_PER_STEP: i32 = 100;

/// A backup made by contaman, as found in the backup folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    /// File name inside the backup folder; pass it back to `restore_backup`.
    pub file_name: String,
    /// Local date (`YYYY-MM-DD`) the backup was made for.
    pub date: String,
}

/// Parses a contaman backup file name into its date and same-day sequence (1 = no suffix).
/// Returns `None` for any other name, including look-alikes such as `contaman-2026-3-5.db`,
/// `contaman-2026-03-05-1.db` or a suffix with leading zeros.
fn parse_name(name: &str) -> Option<(String, u32)> {
    let rest = name.strip_prefix("contaman-")?.strip_suffix(".db")?;
    let date = rest.get(..10)?;
    validate_date(date).ok()?;
    let sequence = match &rest[10..] {
        "" => 1,
        suffix => {
            let digits = suffix.strip_prefix('-')?;
            let valid = !digits.starts_with('0')
                && digits.bytes().all(|b| b.is_ascii_digit())
                && !digits.is_empty();
            let n: u32 = digits.parse().ok().filter(|_| valid)?;
            if n < 2 {
                return None;
            }
            n
        }
    };
    Some((date.to_string(), sequence))
}

fn file_name(date: &str, sequence: u32) -> String {
    if sequence == 1 {
        format!("contaman-{date}.db")
    } else {
        format!("contaman-{date}-{sequence}.db")
    }
}

/// Copies `source` into a new file at `destination` with SQLite's online backup, leaving one
/// self-contained file (no -wal/-shm beside it) that is easy to sync or move (R27). Shared by
/// the daily backups and the copy made before migrating (R55).
pub(crate) fn copy_connection(source: &Connection, destination: &Path) -> Result<(), Error> {
    let mut target = Connection::open(destination)?;
    Backup::new(source, &mut target)?.run_to_completion(PAGES_PER_STEP, Duration::ZERO, None)?;
    target.pragma_update(None, "journal_mode", "DELETE")?;
    Ok(())
}

/// Lists the backups contaman made in `folder`, newest first. Other files are ignored.
pub fn list_backups(folder: impl AsRef<Path>) -> Result<Vec<BackupInfo>, Error> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if let Some((date, sequence)) = parse_name(&name)
            && entry.file_type()?.is_file()
        {
            found.push((date, sequence, name));
        }
    }
    // Dates are fixed-width, so comparing them as text is chronological.
    found.sort_by(|a, b| (&b.0, b.1).cmp(&(&a.0, a.1)));
    Ok(found
        .into_iter()
        .map(|(date, _, file_name)| BackupInfo { file_name, date })
        .collect())
}

/// Opens `path` read-only and checks it is an intact contaman database this build understands.
fn validate_backup(path: &Path) -> Result<Connection, Error> {
    let invalid = |_| Error::InvalidBackup;
    let conn =
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(invalid)?;
    let version: usize = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(invalid)?;
    if version > SCHEMA_VERSION {
        return Err(Error::UnsupportedSchemaVersion {
            found: version,
            supported: SCHEMA_VERSION,
        });
    }
    let tables: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master
             WHERE type = 'table' AND name IN ('accounts', 'categories', 'movements')",
            [],
            |row| row.get(0),
        )
        .map_err(invalid)?;
    if version == 0 || tables != 3 {
        return Err(Error::InvalidBackup);
    }
    let check: String = conn
        .pragma_query_value(None, "quick_check", |row| row.get(0))
        .map_err(invalid)?;
    if check != "ok" {
        return Err(Error::InvalidBackup);
    }
    Ok(conn)
}

impl Database {
    /// Writes a consistent copy of the open database into `folder` (R27), named for `date`
    /// (`YYYY-MM-DD`, the caller's local date). A second backup of the same day gets a
    /// numbered name; nothing is ever overwritten. Does not delete old backups.
    ///
    /// Uses SQLite's online backup, so it is safe while the app writes. The copy is built
    /// under a temporary name and renamed, so a failure never leaves a half-written file
    /// that looks like a backup.
    pub fn create_backup(&self, folder: impl AsRef<Path>, date: &str) -> Result<BackupInfo, Error> {
        validate_date(date)?;
        let folder = folder.as_ref();
        let taken: Vec<u32> = list_backups(folder)?
            .iter()
            .filter_map(|b| parse_name(&b.file_name))
            .filter(|(d, _)| d == date)
            .map(|(_, n)| n)
            .collect();
        let sequence = (1..).find(|n| !taken.contains(n)).unwrap_or(1);
        let name = file_name(date, sequence);
        let temporary = folder.join(format!("{name}.tmp"));

        let result = self.copy_to(&temporary);
        if result.is_err() {
            // Best effort: the leftover is not a backup name, but it should not pile up.
            let _ = fs::remove_file(&temporary);
        }
        result?;
        fs::rename(&temporary, folder.join(&name))?;
        Ok(BackupInfo {
            file_name: name,
            date: date.to_string(),
        })
    }

    fn copy_to(&self, destination: &Path) -> Result<(), Error> {
        copy_connection(&self.conn, destination)
    }

    /// Makes today's backup unless one for `today` already exists in `folder` (R22), then
    /// keeps only the 7 most recent (R24). Returns the backup it made, if any.
    pub fn daily_backup(
        &self,
        folder: impl AsRef<Path>,
        today: &str,
    ) -> Result<Option<BackupInfo>, Error> {
        validate_date(today)?;
        let folder = folder.as_ref();
        if list_backups(folder)?.iter().any(|b| b.date == today) {
            return Ok(None);
        }
        let made = self.create_backup(folder, today)?;
        for old in list_backups(folder)?.into_iter().skip(KEPT_BACKUPS) {
            // The new backup exists (R39): a stuck old one is retried by the next daily backup.
            if let Err(error) = fs::remove_file(folder.join(&old.file_name)) {
                eprintln!("could not delete the old backup {}: {error}", old.file_name);
            }
        }
        Ok(Some(made))
    }

    /// Replaces the contents of the open database with the backup `file_name` from `folder`
    /// (R26). The backup is validated first (a contaman name, an intact contaman database
    /// of a supported version); only then is the current database saved as a new backup
    /// dated `today`, and returned. The connection stays open and usable, and an older
    /// schema is migrated.
    ///
    /// Restore never prunes: the saved copy makes 8 backups, and pruning here could delete
    /// the very backup being restored. The next `daily_backup` trims back to 7.
    pub fn restore_backup(
        &mut self,
        folder: impl AsRef<Path>,
        file_name: &str,
        today: &str,
    ) -> Result<BackupInfo, Error> {
        validate_date(today)?;
        parse_name(file_name).ok_or(Error::InvalidBackup)?;
        let folder = folder.as_ref();
        let path = folder.join(file_name);
        if !path.is_file() {
            return Err(Error::NotFound);
        }
        let source = validate_backup(&path)?;

        // R40: a backup with rows that break a foreign key is not restored.
        let mut orphans = source.prepare("PRAGMA foreign_key_check")?;
        if orphans.query([])?.next()?.is_some() {
            return Err(Error::InvalidBackup);
        }
        drop(orphans);

        // Migrate a scratch copy first: if the migration fails (for example duplicate names
        // that the unique index rejects), the live database has not been touched and no
        // pre-restore backup was made. The name is not a backup name, so it is never listed
        // or pruned.
        let scratch = folder.join(format!("{file_name}.restore.tmp"));
        let result = self.restore_through(&source, &scratch, folder, today);
        drop(source);
        // Best effort on every path; the file is only a scratch copy.
        let _ = fs::remove_file(&scratch);
        result
    }

    /// Steps of `restore_backup` once the backup is validated; see there.
    fn restore_through(
        &mut self,
        source: &Connection,
        scratch: &Path,
        folder: &Path,
        today: &str,
    ) -> Result<BackupInfo, Error> {
        let mut migrated = Connection::open(scratch)?;
        Backup::new(source, &mut migrated)?.run_to_completion(
            PAGES_PER_STEP,
            Duration::ZERO,
            None,
        )?;
        migrate(&mut migrated)?;

        let saved = self.create_backup(folder, today)?;
        Backup::new(&migrated, &mut self.conn)?.run_to_completion(
            PAGES_PER_STEP,
            Duration::ZERO,
            None,
        )?;
        drop(migrated);
        // The copied file header carries the scratch file's journal mode; WAL is a property
        // of the file (see `open`), so it is set again.
        self.conn.pragma_update(None, "journal_mode", "WAL")?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Database, Error, list_backups};
    use rusqlite::{Connection, OpenFlags};
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;

    struct Fixture {
        _dir: TempDir,
        folder: std::path::PathBuf,
        db: Database,
    }

    fn fixture() -> Fixture {
        let dir = TempDir::new().unwrap();
        let folder = dir.path().join("backups");
        fs::create_dir(&folder).unwrap();
        let db = Database::open(dir.path().join("contaman.db")).unwrap();
        Fixture {
            _dir: dir,
            folder,
            db,
        }
    }

    fn names(folder: &Path) -> Vec<String> {
        list_backups(folder)
            .unwrap()
            .into_iter()
            .map(|b| b.file_name)
            .collect()
    }

    fn account_names(db: &Database) -> Vec<String> {
        db.list_accounts(crate::Listing::All)
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect()
    }

    #[test]
    fn a_backup_is_a_valid_database_with_the_same_data() {
        let mut f = fixture();
        f.db.create_account("Cuenta", 1000).unwrap();

        let info = f.db.create_backup(&f.folder, "2026-03-05").unwrap();

        assert_eq!(info.file_name, "contaman-2026-03-05.db");
        assert_eq!(info.date, "2026-03-05");
        let copy = Database::open(f.folder.join(&info.file_name)).unwrap();
        assert_eq!(account_names(&copy), ["Cuenta"]);
    }

    /// R27: a backup is one self-contained file in `DELETE` journal mode, so syncing or moving
    /// it needs no `-wal`/`-shm` beside it. Only implicit before, and the copy is the part the
    /// SQLite driver bump could silently change.
    #[test]
    fn a_backup_is_a_single_file_without_sidecars() {
        let mut f = fixture();
        f.db.create_account("Cuenta", 1000).unwrap();

        let info = f.db.create_backup(&f.folder, "2026-03-05").unwrap();

        let mut entries: Vec<String> = fs::read_dir(&f.folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        entries.sort();
        assert_eq!(entries, std::slice::from_ref(&info.file_name));
        let copy = Connection::open_with_flags(
            f.folder.join(&info.file_name),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let mode: String = copy
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(mode, "delete");
    }

    #[test]
    fn a_second_backup_of_the_same_day_gets_its_own_name() {
        let f = fixture();
        f.db.create_backup(&f.folder, "2026-03-05").unwrap();
        let second = f.db.create_backup(&f.folder, "2026-03-05").unwrap();

        assert_eq!(second.file_name, "contaman-2026-03-05-2.db");
    }

    #[test]
    fn an_invalid_date_is_rejected_and_nothing_is_written() {
        let f = fixture();

        let result = f.db.create_backup(&f.folder, "2026-02-30");

        assert!(matches!(result, Err(Error::InvalidDate)));
        assert!(names(&f.folder).is_empty());
        assert_eq!(fs::read_dir(&f.folder).unwrap().count(), 0);
    }

    #[test]
    fn a_missing_folder_is_an_io_error() {
        let f = fixture();

        let result = f.db.create_backup(f.folder.join("nope"), "2026-03-05");

        assert!(matches!(result, Err(Error::BackupIo(_))));
    }

    #[test]
    fn the_daily_backup_is_made_once_per_date() {
        let f = fixture();

        let first = f.db.daily_backup(&f.folder, "2026-03-05").unwrap();
        let again = f.db.daily_backup(&f.folder, "2026-03-05").unwrap();
        let next_day = f.db.daily_backup(&f.folder, "2026-03-06").unwrap();

        assert_eq!(first.unwrap().file_name, "contaman-2026-03-05.db");
        assert!(again.is_none());
        assert_eq!(next_day.unwrap().file_name, "contaman-2026-03-06.db");
        assert_eq!(
            names(&f.folder),
            ["contaman-2026-03-06.db", "contaman-2026-03-05.db"]
        );
    }

    #[test]
    fn the_daily_backup_keeps_the_seven_newest_and_leaves_other_files_alone() {
        let f = fixture();
        fs::write(f.folder.join("notes.txt"), "mine").unwrap();
        fs::write(f.folder.join("contaman-2026-03-01.db.bak"), "mine").unwrap();
        fs::write(f.folder.join("other-2026-03-01.db"), "mine").unwrap();
        for day in 1..=9 {
            f.db.daily_backup(&f.folder, &format!("2026-03-0{day}"))
                .unwrap();
        }

        let kept = names(&f.folder);

        assert_eq!(kept.len(), 7);
        assert_eq!(kept[0], "contaman-2026-03-09.db");
        assert_eq!(kept[6], "contaman-2026-03-03.db");
        for other in [
            "notes.txt",
            "contaman-2026-03-01.db.bak",
            "other-2026-03-01.db",
        ] {
            assert_eq!(fs::read_to_string(f.folder.join(other)).unwrap(), "mine");
        }
    }

    #[test]
    fn backups_are_listed_newest_first_ignoring_other_files() {
        let f = fixture();
        for name in [
            "contaman-2026-03-05.db",
            "contaman-2026-03-05-2.db",
            "contaman-2026-03-05-10.db",
            "contaman-2026-04-01.db",
            "contaman-2026-02-30.db",
            "contaman-2026-3-05.db",
            "contaman-2026-03-05-1.db",
            "contaman-2026-03-05-x.db",
            "readme.md",
        ] {
            fs::write(f.folder.join(name), "x").unwrap();
        }

        let listed = list_backups(&f.folder).unwrap();

        let got: Vec<_> = listed.iter().map(|b| b.file_name.as_str()).collect();
        assert_eq!(
            got,
            [
                "contaman-2026-04-01.db",
                "contaman-2026-03-05-10.db",
                "contaman-2026-03-05-2.db",
                "contaman-2026-03-05.db",
            ]
        );
        assert_eq!(listed[1].date, "2026-03-05");
    }

    #[test]
    fn restore_replaces_the_data_after_saving_the_current_database() {
        let mut f = fixture();
        f.db.create_account("Antes", 0).unwrap();
        let old = f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        f.db.create_account("Despues", 0).unwrap();

        let saved =
            f.db.restore_backup(&f.folder, &old.file_name, "2026-03-05")
                .unwrap();

        assert_eq!(account_names(&f.db), ["Antes"]);
        assert_eq!(saved.file_name, "contaman-2026-03-05.db");
        let pre = Database::open(f.folder.join(&saved.file_name)).unwrap();
        assert_eq!(account_names(&pre), ["Antes", "Despues"]);
    }

    #[test]
    fn the_connection_keeps_working_after_a_restore() {
        let mut f = fixture();
        let old = f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        f.db.create_account("Despues", 0).unwrap();

        f.db.restore_backup(&f.folder, &old.file_name, "2026-03-05")
            .unwrap();
        f.db.create_account("Nueva", 5).unwrap();

        assert_eq!(account_names(&f.db), ["Nueva"]);
        let fk: i64 =
            f.db.connection()
                .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
                .unwrap();
        assert_eq!(fk, 1);
    }

    #[test]
    fn restoring_the_oldest_of_seven_backups_does_not_delete_it() {
        let mut f = fixture();
        for day in 1..=7 {
            f.db.daily_backup(&f.folder, &format!("2026-03-0{day}"))
                .unwrap();
        }

        f.db.restore_backup(&f.folder, "contaman-2026-03-01.db", "2026-03-08")
            .unwrap();

        assert!(f.folder.join("contaman-2026-03-01.db").exists());
        assert_eq!(names(&f.folder).len(), 8);
        // The next daily backup brings the folder back to the 7 newest.
        f.db.daily_backup(&f.folder, "2026-03-09").unwrap();
        assert_eq!(names(&f.folder).len(), 7);
    }

    #[test]
    fn restore_rejects_files_that_are_not_contaman_backups_and_changes_nothing() {
        let mut f = fixture();
        f.db.create_account("Actual", 0).unwrap();
        // Right name, but a SQLite file without contaman's schema.
        Connection::open(f.folder.join("contaman-2026-03-01.db"))
            .unwrap()
            .execute_batch("CREATE TABLE t (x)")
            .unwrap();
        // Right name, not a database at all.
        fs::write(
            f.folder.join("contaman-2026-03-02.db"),
            "garbage ".repeat(1000),
        )
        .unwrap();
        // A valid contaman database, but not named like a backup.
        fs::copy(
            f.folder.join("contaman-2026-03-01.db"),
            f.folder.join("x.db"),
        )
        .unwrap();
        let before = names(&f.folder);

        for name in [
            "contaman-2026-03-01.db",
            "contaman-2026-03-02.db",
            "x.db",
            "../contaman.db",
        ] {
            let result = f.db.restore_backup(&f.folder, name, "2026-03-05");
            assert!(matches!(result, Err(Error::InvalidBackup)), "{name}");
        }
        let missing =
            f.db.restore_backup(&f.folder, "contaman-2026-03-03.db", "2026-03-05");
        assert!(matches!(missing, Err(Error::NotFound)));

        assert_eq!(account_names(&f.db), ["Actual"]);
        assert_eq!(names(&f.folder), before);
    }

    #[test]
    fn restore_rejects_a_truncated_backup_and_changes_nothing() {
        let mut f = fixture();
        f.db.create_account("Actual", 0).unwrap();
        let good = f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        let bytes = fs::read(f.folder.join(&good.file_name)).unwrap();
        fs::write(
            f.folder.join("contaman-2026-03-02.db"),
            &bytes[..bytes.len() / 2],
        )
        .unwrap();

        let result =
            f.db.restore_backup(&f.folder, "contaman-2026-03-02.db", "2026-03-05");

        assert!(matches!(result, Err(Error::InvalidBackup)));
        assert_eq!(account_names(&f.db), ["Actual"]);
        assert_eq!(names(&f.folder).len(), 2);
    }

    #[test]
    fn restore_refuses_a_backup_from_a_newer_version() {
        let mut f = fixture();
        let path = f.folder.join("contaman-2026-03-01.db");
        f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", 99)
            .unwrap();

        let result =
            f.db.restore_backup(&f.folder, "contaman-2026-03-01.db", "2026-03-05");

        assert!(matches!(
            result,
            Err(Error::UnsupportedSchemaVersion { found: 99, .. })
        ));
    }

    #[test]
    fn restoring_a_backup_from_an_older_schema_migrates_it() {
        let mut f = fixture();
        // Turn a current backup into a v1 one: no unique-name index or key column, version 1.
        f.db.create_account("Vieja", 7).unwrap();
        let path = f.folder.join("contaman-2026-03-01.db");
        f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        let v1 = Connection::open(&path).unwrap();
        v1.execute_batch("DROP INDEX accounts_name_key; DROP INDEX categories_name_key;
             ALTER TABLE accounts DROP COLUMN name_key; ALTER TABLE categories DROP COLUMN name_key;")
            .unwrap();
        v1.pragma_update(None, "user_version", 1).unwrap();
        drop(v1);

        f.db.restore_backup(&f.folder, "contaman-2026-03-01.db", "2026-03-05")
            .unwrap();

        let version: i64 =
            f.db.connection()
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
        assert!(version > 1);
        assert_eq!(account_names(&f.db), ["Vieja"]);
        // The v2 unique index exists, so the migration really ran.
        assert!(matches!(
            f.db.create_account("vieja", 0),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn a_restore_whose_migration_fails_leaves_the_current_data_untouched() {
        let mut f = fixture();
        f.db.create_account("Actual", 0).unwrap();
        let path = f.folder.join("contaman-2026-03-01.db");
        f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        let v1 = Connection::open(&path).unwrap();
        v1.execute_batch(
            "DROP INDEX accounts_name_key; DROP INDEX categories_name_key;
             ALTER TABLE accounts DROP COLUMN name_key; ALTER TABLE categories DROP COLUMN name_key;
             INSERT INTO accounts(name, opening_balance) VALUES ('actual', 2);",
        )
        .unwrap();
        v1.pragma_update(None, "user_version", 1).unwrap();
        drop(v1);
        let before: Vec<_> = fs::read_dir(&f.folder)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();

        let result =
            f.db.restore_backup(&f.folder, "contaman-2026-03-01.db", "2026-03-05");

        assert!(result.is_err());
        assert_eq!(account_names(&f.db), ["Actual"]);
        assert!(Database::open(f._dir.path().join("contaman.db")).is_ok());
        let mut after: Vec<_> = fs::read_dir(&f.folder)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        let mut before = before;
        before.sort();
        after.sort();
        assert_eq!(after, before, "no new backup and no .restore.tmp left");
    }

    /// Marks `path` immutable (macOS user flag) so deleting it fails even for its owner;
    /// the guard clears the flag so the temporary folder can be removed.
    #[cfg(target_os = "macos")]
    struct Immutable<'a>(&'a Path);

    #[cfg(target_os = "macos")]
    impl<'a> Immutable<'a> {
        fn new(path: &'a Path) -> Self {
            let status = std::process::Command::new("chflags")
                .arg("uchg")
                .arg(path)
                .status()
                .unwrap();
            assert!(status.success());
            Immutable(path)
        }
    }

    #[cfg(target_os = "macos")]
    impl Drop for Immutable<'_> {
        fn drop(&mut self) {
            let _ = std::process::Command::new("chflags")
                .arg("nouchg")
                .arg(self.0)
                .status();
        }
    }

    // Deleting a file fails only for special reasons (an immutable flag), and the flag is
    // macOS-specific, so this test runs there only.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_daily_backup_succeeds_when_an_old_backup_cannot_be_deleted() {
        let f = fixture();
        for day in 1..=7 {
            f.db.daily_backup(&f.folder, &format!("2026-03-0{day}"))
                .unwrap();
        }
        let oldest = f.folder.join("contaman-2026-03-01.db");
        let _locked = Immutable::new(&oldest);

        let made = f.db.daily_backup(&f.folder, "2026-03-08").unwrap();

        assert_eq!(made.unwrap().file_name, "contaman-2026-03-08.db");
        assert!(f.folder.join("contaman-2026-03-08.db").is_file());
        assert!(oldest.is_file(), "the stuck backup is left in place");
    }

    #[test]
    fn restore_rejects_a_backup_that_breaks_foreign_keys_and_changes_nothing() {
        let mut f = fixture();
        f.db.create_account("Actual", 0).unwrap();
        f.db.create_backup(&f.folder, "2026-03-01").unwrap();
        let path = f.folder.join("contaman-2026-03-01.db");
        let broken = Connection::open(&path).unwrap();
        // An orphan row: a movement pointing to an account and category that do not exist.
        broken.pragma_update(None, "foreign_keys", "OFF").unwrap();
        broken
            .execute_batch(
                "INSERT INTO movements (type, amount, date, account_id, category_id)
                 VALUES ('gasto', 100, '2026-03-01', 999, 999);",
            )
            .unwrap();
        drop(broken);
        let before = names(&f.folder);

        let result =
            f.db.restore_backup(&f.folder, "contaman-2026-03-01.db", "2026-03-05");

        assert!(matches!(result, Err(Error::InvalidBackup)));
        assert_eq!(account_names(&f.db), ["Actual"]);
        assert!(f.db.list_movements().unwrap().is_empty());
        assert_eq!(names(&f.folder), before, "no pre-restore copy was made");
    }
}
