//! SQLite database: opening, connection settings, versioned schema and transactions.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::common::backfill_name_keys;
use crate::movements::validate_date;
use crate::premigration;

/// How long a connection waits for another process holding the write lock (the v1.1 MCP
/// server will share the file) before failing with "database is locked".
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// One schema migration: plain SQL, or code for a step SQL cannot express (v3 computes
/// a Unicode-aware key in Rust).
enum Migration {
    Sql(&'static str),
    Code(fn(&Transaction<'_>) -> Result<(), Error>),
}

/// The v1 schema, kept apart so tests can build a v1 file.
const V1_SQL: &str =
    // v1: initial schema (spec §3).
    //
    // - Amounts are INTEGER cents (R2); `typeof(...) = 'integer'` stops SQLite's type
    //   affinity from silently storing a float.
    // - Dates are ISO `YYYY-MM-DD` text: it sorts chronologically, month filtering is a
    //   prefix match, and it carries no timezone (a movement is a calendar day, not an
    //   instant). SQLite has no native date type anyway.
    // - No ON DELETE CASCADE and no deletes of accounts/categories: they are archived (R4, R6).
    // - R18 (category kind must match the movement type) spans two tables, so it is
    //   enforced by the movement operations, not here.
    // - `ajuste` amounts are only constrained to be integers: whether a zero adjustment is
    //   allowed is a balance-operation decision.
    "
    CREATE TABLE accounts (
        id              INTEGER PRIMARY KEY,
        name            TEXT NOT NULL,
        opening_balance INTEGER NOT NULL CHECK (typeof(opening_balance) = 'integer'),
        archived        INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
    );

    CREATE TABLE categories (
        id       INTEGER PRIMARY KEY,
        name     TEXT NOT NULL,
        kind     TEXT NOT NULL CHECK (kind IN ('expense', 'income')),
        archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
    );

    CREATE TABLE movements (
        id                     INTEGER PRIMARY KEY,
        type                   TEXT NOT NULL
            CHECK (type IN ('gasto', 'ingreso', 'transferencia', 'ajuste')),
        date                   TEXT NOT NULL
            CHECK (date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
        amount                 INTEGER NOT NULL CHECK (typeof(amount) = 'integer'),
        account_id             INTEGER NOT NULL REFERENCES accounts (id),
        destination_account_id INTEGER REFERENCES accounts (id),
        category_id            INTEGER REFERENCES categories (id),
        note                   TEXT,
        -- R9, R17: positive amounts, except the signed `ajuste`.
        CHECK (type = 'ajuste' OR amount > 0),
        -- R7: gasto/ingreso need a category; transferencia/ajuste have none.
        CHECK ((type IN ('gasto', 'ingreso')) = (category_id IS NOT NULL)),
        -- R9: only a transfer has a destination, and it differs from the origin.
        CHECK (
            CASE type
                WHEN 'transferencia'
                    THEN destination_account_id IS NOT NULL
                         AND destination_account_id <> account_id
                ELSE destination_account_id IS NULL
            END
        )
    );

    CREATE INDEX movements_date ON movements (date);
    CREATE INDEX movements_account ON movements (account_id);
    CREATE INDEX movements_destination ON movements (destination_account_id);
    ";

/// Ordered schema migrations. `PRAGMA user_version` stores how many have been applied, so
/// migration N+1 is appended here and never edits an earlier entry.
const MIGRATIONS: &[Migration] = &[
    Migration::Sql(V1_SQL),
    // v2: unique names (R21). NOCASE makes "Bank" and "bank" collide (ASCII letters only);
    // archived rows are indexed too, so unarchiving never creates a duplicate. The
    // operations store the trimmed name, so surrounding spaces never reach the index.
    // Fails on a file that already holds duplicates; none exist before the account and
    // category operations (v1 had no way to create them).
    Migration::Sql(
        "
    CREATE UNIQUE INDEX accounts_name ON accounts (name COLLATE NOCASE);
    CREATE UNIQUE INDEX categories_name ON categories (name COLLATE NOCASE);
    ",
    ),
    // v3: unique names ignoring accents too (R21). NOCASE only folds ASCII, so the unique
    // index moves to a stored `name_key` (see `name_key`) that the operations compute in
    // Rust. A custom SQLite collation was rejected: every connection would have to
    // register it, and the plain `sqlite3` CLI or a backup check could not open the file.
    // Existing duplicates never block startup: the later row is renamed (see
    // `backfill_name_keys`).
    Migration::Code(add_name_keys),
];

/// Migration v3: adds `name_key`, fills it, resolves duplicates and swaps the indexes.
fn add_name_keys(tx: &Transaction<'_>) -> Result<(), Error> {
    for table in ["accounts", "categories"] {
        // The default only lets the column be added to a table with rows; every row is
        // given its real key right below.
        tx.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN name_key TEXT NOT NULL DEFAULT ''"
        ))?;
        backfill_name_keys(tx, table)?;
    }
    tx.execute_batch(
        "
        DROP INDEX accounts_name;
        DROP INDEX categories_name;
        CREATE UNIQUE INDEX accounts_name_key ON accounts (name_key);
        CREATE UNIQUE INDEX categories_name_key ON categories (name_key);
        ",
    )?;
    Ok(())
}

/// The schema version this build writes and understands.
pub(crate) const SCHEMA_VERSION: usize = MIGRATIONS.len();

/// Error returned by the database layer.
#[derive(Debug)]
pub enum Error {
    /// SQLite reported an error (constraint violation, I/O, lock timeout...).
    Sqlite(rusqlite::Error),
    /// The file was written by a newer contaman than this build understands.
    UnsupportedSchemaVersion { found: usize, supported: usize },
    /// An account or category name is empty once surrounding whitespace is trimmed.
    EmptyName,
    /// Another account (or category) already has this name, ignoring case and accents (R21).
    DuplicateName,
    /// No account, category or movement has the given id.
    NotFound,
    /// A movement amount is not a positive number of cents (R9, R17).
    InvalidAmount,
    /// A movement date is not a real calendar date written as `YYYY-MM-DD`.
    InvalidDate,
    /// The category's kind does not fit the movement type (R18).
    WrongCategoryKind,
    /// A transfer names the same account as origin and destination (R9).
    SameAccount,
    /// A movement would start using an archived account or category (R4, R6).
    Archived,
    /// `ajuste` movements cannot be edited (R19).
    AdjustmentNotEditable,
    /// An `ajuste` can only come from entering the real balance, never from creating or
    /// editing a movement (R8, R19).
    AdjustmentNotAllowed,
    /// A summary month is not 1-12 or its year is not 0-9999.
    InvalidMonth,
    /// A computed amount does not fit in an `i64` number of cents.
    AmountOutOfRange,
    /// The file or name chosen for a restore is not an intact contaman backup.
    InvalidBackup,
    /// The backup folder could not be read or written.
    BackupIo(std::io::Error),
    /// The copy of the database made before migrating it failed, so the file was not
    /// migrated and not opened (R57).
    PreMigrationBackup(Box<Error>),
    /// A migration failed after the copy made before migrating was saved (R57); the migration
    /// rolled back and the copy is still next to the database.
    MigrationFailed(Box<Error>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Sqlite(err) => write!(f, "database error: {err}"),
            Error::UnsupportedSchemaVersion { found, supported } => write!(
                f,
                "database schema version {found} is newer than the supported version {supported}"
            ),
            Error::EmptyName => write!(f, "the name cannot be empty"),
            Error::DuplicateName => write!(f, "that name is already in use"),
            Error::NotFound => write!(f, "not found"),
            Error::InvalidAmount => write!(f, "the amount must be greater than zero"),
            Error::InvalidDate => write!(f, "the date must be a real date as YYYY-MM-DD"),
            Error::WrongCategoryKind => {
                write!(f, "the category type does not match the movement type")
            }
            Error::SameAccount => write!(f, "origin and destination must be different accounts"),
            Error::Archived => write!(f, "archived accounts and categories cannot be used"),
            Error::AdjustmentNotEditable => write!(f, "an adjustment cannot be edited"),
            Error::AdjustmentNotAllowed => {
                write!(f, "an adjustment is created by entering the real balance")
            }
            Error::InvalidMonth => write!(f, "the month must be 1-12 of a year from 0 to 9999"),
            Error::AmountOutOfRange => write!(f, "the amount is too large"),
            Error::InvalidBackup => write!(f, "the file is not a valid contaman backup"),
            Error::BackupIo(err) => write!(f, "backup folder error: {err}"),
            Error::PreMigrationBackup(err) => {
                write!(
                    f,
                    "the database could not be copied before migrating: {err}"
                )
            }
            Error::MigrationFailed(err) => {
                write!(f, "the database could not be migrated: {err}")
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Sqlite(err) => Some(err),
            Error::BackupIo(err) => Some(err),
            Error::PreMigrationBackup(err) => Some(err.as_ref()),
            Error::MigrationFailed(err) => Some(err.as_ref()),
            Error::UnsupportedSchemaVersion { .. }
            | Error::EmptyName
            | Error::DuplicateName
            | Error::NotFound
            | Error::InvalidAmount
            | Error::InvalidDate
            | Error::WrongCategoryKind
            | Error::SameAccount
            | Error::Archived
            | Error::AdjustmentNotEditable
            | Error::AdjustmentNotAllowed
            | Error::InvalidMonth
            | Error::AmountOutOfRange
            | Error::InvalidBackup => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::BackupIo(err)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        Error::Sqlite(err)
    }
}

/// An open contaman database with its schema up to date.
pub struct Database {
    pub(crate) conn: Connection,
}

impl Database {
    /// Opens (creating it if missing) the database at `path`, configures the connection and
    /// applies any pending migrations. It makes no pre-migration copy: that is
    /// `open_upgrading`, which the app uses at startup (R54).
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::open_inner(path.as_ref(), None)
    }

    /// The app's startup open: like `open`, but an existing database with pending migrations
    /// is first copied next to itself, as it is on disk, and only then migrated (R54–R57).
    /// `today` (`YYYY-MM-DD`, local date) names the copy. If the copy cannot be made the
    /// result is `PreMigrationBackup` and the file is neither migrated nor opened.
    pub fn open_upgrading(path: impl AsRef<Path>, today: &str) -> Result<Self, Error> {
        validate_date(today)?;
        Self::open_inner(path.as_ref(), Some(today))
    }

    fn open_inner(path: &Path, today: Option<&str>) -> Result<Self, Error> {
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(BUSY_TIMEOUT)?;
        // Before anything writes to the file: the WAL mode below is stored in its header.
        let copied = match today {
            Some(today) => copy_if_pending(&conn, path, today)?,
            None => false,
        };
        // WAL lets a reader and a writer (two processes) work at once. The mode is stored in
        // the file and cannot be changed inside a transaction, so it is set before migrating.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        // SQLite does not enforce foreign keys unless asked, per connection.
        conn.pragma_update(None, "foreign_keys", true)?;
        // The copy exists, so the error can say the data is safe (R57).
        migrate(&mut conn).map_err(|error| match copied {
            true => Error::MigrationFailed(Box::new(error)),
            false => error,
        })?;
        Ok(Self { conn })
    }

    /// Read access to the connection, for queries.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Runs `work` in a transaction: committed if it returns `Ok`, rolled back if it returns
    /// `Err` (or panics). The transaction takes the write lock up front (`IMMEDIATE`) so a
    /// concurrent process waits on the busy timeout instead of failing midway when upgrading
    /// from read to write.
    pub fn transaction<T, E>(
        &mut self,
        work: impl FnOnce(&Transaction<'_>) -> Result<T, E>,
    ) -> Result<T, E>
    where
        E: From<Error>,
    {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| E::from(Error::from(err)))?;
        let value = work(&tx)?;
        tx.commit().map_err(|err| E::from(Error::from(err)))?;
        Ok(value)
    }
}

/// Copies an existing file that still needs migrations before anything writes to it (R54),
/// and tells whether it did. Only a file with no table at all is brand new; a newer version is
/// refused by `migrate`. So neither has migrations to protect.
fn copy_if_pending(conn: &Connection, path: &Path, today: &str) -> Result<bool, Error> {
    let version: usize = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version >= SCHEMA_VERSION || (version == 0 && !has_tables(conn)?) {
        return Ok(false);
    }
    premigration::copy_before_migrating(conn, path, version, today)?;
    Ok(true)
}

/// Whether the file holds any table, the sign that version 0 still has data to protect: a file
/// can hold tables without a recorded `user_version`.
fn has_tables(conn: &Connection) -> Result<bool, Error> {
    let tables: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table'",
        [],
        |row| row.get(0),
    )?;
    Ok(tables > 0)
}

/// Applies the migrations newer than the file's `user_version`, atomically.
pub(crate) fn migrate(conn: &mut Connection) -> Result<(), Error> {
    // IMMEDIATE and reading the version inside the transaction: if two processes open a
    // fresh file together, the second waits, then sees the first one's work and skips it.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current: usize = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > MIGRATIONS.len() {
        return Err(Error::UnsupportedSchemaVersion {
            found: current,
            supported: MIGRATIONS.len(),
        });
    }
    for migration in &MIGRATIONS[current..] {
        match migration {
            Migration::Sql(sql) => tx.execute_batch(sql)?,
            Migration::Code(run) => run(&tx)?,
        }
    }
    // Writes the new version, which is the count of migrations.
    tx.pragma_update(None, "user_version", MIGRATIONS.len())?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// A database in a fresh temp dir; the dir is deleted when the guard drops.
    fn open_temp() -> (TempDir, Database) {
        let dir = TempDir::new().unwrap();
        let db = Database::open(dir.path().join("contaman.db")).unwrap();
        (dir, db)
    }

    fn count(db: &Database, table: &str) -> i64 {
        db.connection()
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    fn pragma_i64(db: &Database, name: &str) -> i64 {
        db.connection()
            .pragma_query_value(None, name, |r| r.get(0))
            .unwrap()
    }

    /// Two accounts (ids 1, 2) and one category per kind (ids 1 expense, 2 income).
    fn seed(db: &Database) {
        db.connection()
            .execute_batch(
                "INSERT INTO accounts (name, name_key, opening_balance)
                     VALUES ('Bank', 'bank', 0), ('Cash', 'cash', 0);
                 INSERT INTO categories (name, name_key, kind)
                     VALUES ('Food', 'food', 'expense'), ('Salary', 'salary', 'income');",
            )
            .unwrap();
    }

    /// Inserts a movement; NULL columns are passed as `None`.
    fn insert_movement(
        db: &Database,
        kind: &str,
        amount: i64,
        account: i64,
        destination: Option<i64>,
        category: Option<i64>,
    ) -> rusqlite::Result<usize> {
        db.connection().execute(
            "INSERT INTO movements (type, date, amount, account_id, destination_account_id, category_id)
             VALUES (?1, '2026-01-31', ?2, ?3, ?4, ?5)",
            rusqlite::params![kind, amount, account, destination, category],
        )
    }

    #[test]
    fn open_creates_the_schema_and_records_its_version() {
        let (_dir, db) = open_temp();

        assert_eq!(pragma_i64(&db, "user_version"), MIGRATIONS.len() as i64);
        assert_eq!(count(&db, "accounts"), 0);
        assert_eq!(count(&db, "categories"), 0);
        assert_eq!(count(&db, "movements"), 0);
    }

    #[test]
    fn reopening_keeps_the_data_and_does_not_reapply_migrations() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let db = Database::open(&path).unwrap();
        seed(&db);
        drop(db);

        // Re-running the initial CREATE TABLEs would fail, so success proves they were skipped.
        let db = Database::open(&path).unwrap();

        assert_eq!(count(&db, "accounts"), 2);
        assert_eq!(pragma_i64(&db, "user_version"), MIGRATIONS.len() as i64);
    }

    #[test]
    fn opening_a_v1_file_upgrades_it_to_the_current_version_keeping_its_data() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        conn.execute(
            "INSERT INTO accounts (name, opening_balance) VALUES ('Bank', 100)",
            [],
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);

        let db = Database::open(&path).unwrap();

        assert_eq!(pragma_i64(&db, "user_version"), 3);
        assert_eq!(count(&db, "accounts"), 1);
    }

    #[test]
    fn an_upgraded_v1_file_rejects_a_duplicate_account_name() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        conn.execute(
            "INSERT INTO accounts (name, opening_balance) VALUES ('Bank', 100)",
            [],
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);
        let mut db = Database::open(&path).unwrap();

        let result = db.create_account("bank", 5);

        assert!(matches!(result, Err(Error::DuplicateName)));
        assert_eq!(count(&db, "accounts"), 1);
    }

    #[test]
    fn foreign_keys_stay_enforced_after_a_transaction() {
        let (_dir, mut db) = open_temp();

        db.transaction(|_tx| Ok::<(), Error>(())).unwrap();

        assert_eq!(pragma_i64(&db, "foreign_keys"), 1);
    }

    #[test]
    fn open_refuses_a_database_from_a_newer_version() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let future = MIGRATIONS.len() + 1;
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", future)
            .unwrap();

        let result = Database::open(&path);

        assert!(matches!(
            result,
            Err(Error::UnsupportedSchemaVersion { found, .. }) if found == future
        ));
    }

    #[test]
    fn connection_uses_wal_foreign_keys_and_a_busy_timeout() {
        let (_dir, db) = open_temp();

        let mode: String = db
            .connection()
            .pragma_query_value(None, "journal_mode", |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        assert_eq!(pragma_i64(&db, "foreign_keys"), 1);
        assert_eq!(
            pragma_i64(&db, "busy_timeout"),
            BUSY_TIMEOUT.as_millis() as i64
        );
    }

    #[test]
    fn valid_movements_of_every_type_are_accepted() {
        let (_dir, db) = open_temp();
        seed(&db);

        insert_movement(&db, "gasto", 1250, 1, None, Some(1)).unwrap();
        insert_movement(&db, "ingreso", 100000, 1, None, Some(2)).unwrap();
        insert_movement(&db, "transferencia", 500, 1, Some(2), None).unwrap();
        insert_movement(&db, "ajuste", -300, 1, None, None).unwrap();

        assert_eq!(count(&db, "movements"), 4);
    }

    #[test]
    fn invalid_movements_are_rejected_and_leave_the_table_unchanged() {
        let (_dir, db) = open_temp();
        seed(&db);
        insert_movement(&db, "gasto", 100, 1, None, Some(1)).unwrap();

        let cases = [
            (
                "zero amount on gasto",
                insert_movement(&db, "gasto", 0, 1, None, Some(1)),
            ),
            (
                "negative amount on gasto",
                insert_movement(&db, "gasto", -5, 1, None, Some(1)),
            ),
            (
                "negative amount on ingreso",
                insert_movement(&db, "ingreso", -5, 1, None, Some(2)),
            ),
            (
                "zero amount on transferencia",
                insert_movement(&db, "transferencia", 0, 1, Some(2), None),
            ),
            (
                "transferencia to the same account",
                insert_movement(&db, "transferencia", 500, 1, Some(1), None),
            ),
            (
                "transferencia without destination",
                insert_movement(&db, "transferencia", 500, 1, None, None),
            ),
            (
                "transferencia with category",
                insert_movement(&db, "transferencia", 500, 1, Some(2), Some(1)),
            ),
            (
                "gasto without category",
                insert_movement(&db, "gasto", 100, 1, None, None),
            ),
            (
                "ingreso without category",
                insert_movement(&db, "ingreso", 100, 1, None, None),
            ),
            (
                "ajuste with category",
                insert_movement(&db, "ajuste", 100, 1, None, Some(1)),
            ),
            (
                "ajuste with destination",
                insert_movement(&db, "ajuste", 100, 1, Some(2), None),
            ),
            (
                "gasto with destination",
                insert_movement(&db, "gasto", 100, 1, Some(2), Some(1)),
            ),
            (
                "unknown type",
                insert_movement(&db, "regalo", 100, 1, None, Some(1)),
            ),
            (
                "unknown account",
                insert_movement(&db, "gasto", 100, 99, None, Some(1)),
            ),
            (
                "unknown category",
                insert_movement(&db, "gasto", 100, 1, None, Some(99)),
            ),
        ];

        for (name, result) in cases {
            assert!(result.is_err(), "{name} should be rejected");
        }
        assert_eq!(count(&db, "movements"), 1);
    }

    #[test]
    fn amounts_must_be_integer_cents_not_floats() {
        let (_dir, db) = open_temp();
        seed(&db);

        let float_amount = db.connection().execute(
            "INSERT INTO movements (type, date, amount, account_id, category_id)
             VALUES ('gasto', '2026-01-31', 12.5, 1, 1)",
            [],
        );

        assert!(float_amount.is_err());
        assert_eq!(count(&db, "movements"), 0);
    }

    #[test]
    fn movement_dates_must_be_iso_calendar_dates() {
        let (_dir, db) = open_temp();
        seed(&db);

        let bad_date = db.connection().execute(
            "INSERT INTO movements (type, date, amount, account_id, category_id)
             VALUES ('gasto', '31/01/2026', 100, 1, 1)",
            [],
        );

        assert!(bad_date.is_err());
        assert_eq!(count(&db, "movements"), 0);
    }

    #[test]
    fn an_account_with_movements_cannot_be_hard_deleted() {
        let (_dir, db) = open_temp();
        seed(&db);
        insert_movement(&db, "gasto", 100, 1, None, Some(1)).unwrap();

        let delete = db
            .connection()
            .execute("DELETE FROM accounts WHERE id = 1", []);

        assert!(delete.is_err());
        assert_eq!(count(&db, "accounts"), 2);
        assert_eq!(count(&db, "movements"), 1);
    }

    #[test]
    fn transaction_commits_when_the_work_succeeds() {
        let (_dir, mut db) = open_temp();

        let result: Result<(), Error> = db.transaction(|tx| {
            tx.execute(
                "INSERT INTO accounts (name, name_key, opening_balance) VALUES ('Bank', 'bank', 0)",
                [],
            )?;
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(count(&db, "accounts"), 1);
    }

    #[test]
    fn transaction_rolls_back_every_change_when_the_work_fails() {
        let (_dir, mut db) = open_temp();

        let result: Result<(), Error> = db.transaction(|tx| {
            tx.execute(
                "INSERT INTO accounts (name, name_key, opening_balance) VALUES ('Bank', 'bank', 0)",
                [],
            )?;
            // Violates the movements CHECKs, after a successful insert in the same transaction.
            tx.execute(
                "INSERT INTO movements (type, date, amount, account_id, category_id)
                 VALUES ('gasto', '2026-01-31', -1, 1, NULL)",
                [],
            )?;
            Ok(())
        });

        assert!(matches!(result, Err(Error::Sqlite(_))));
        assert_eq!(count(&db, "accounts"), 0);
    }

    #[test]
    fn foreign_keys_are_still_enforced_after_a_committed_and_a_rolled_back_transaction() {
        let (_dir, mut db) = open_temp();
        let orphan_movement = "INSERT INTO movements (type, date, amount, account_id)
                               VALUES ('ingreso', '2026-01-31', 1, 999)";

        db.transaction(|_tx| Ok::<(), Error>(())).unwrap();
        let _: Result<(), Error> = db.transaction(|_tx| Err(Error::EmptyName));

        assert_eq!(pragma_i64(&db, "foreign_keys"), 1);
        assert!(db.connection().execute(orphan_movement, []).is_err());
        assert_eq!(count(&db, "movements"), 0);
    }

    #[test]
    fn a_failing_migration_rolls_back_and_leaves_the_v1_file_untouched() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        // Distinct accounts, but duplicate categories: the migration creates the accounts
        // index first and then fails on the categories one.
        conn.execute_batch(
            "INSERT INTO accounts (name, opening_balance) VALUES ('Bank', 100), ('Cash', 0);
             INSERT INTO categories (name, kind) VALUES ('Food', 'expense'), ('food', 'expense');",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);

        let result = Database::open(&path);

        assert!(matches!(result, Err(Error::Sqlite(_))));
        let conn = Connection::open(&path).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, 1);
        let indexes: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master
                 WHERE type = 'index' AND name IN ('accounts_name', 'categories_name', 'accounts_name_key', 'categories_name_key')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(indexes, 0);
        let rows: (i64, i64) = conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM accounts), (SELECT COUNT(*) FROM categories)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(rows, (2, 2));
    }

    /// A v2 file (v1 schema plus the NOCASE indexes) holding the given account and category
    /// names, with one movement per account.
    fn v2_file(path: &Path, accounts: &[&str], categories: &[&str]) {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        for name in accounts {
            conn.execute(
                "INSERT INTO accounts (name, opening_balance) VALUES (?1, 100)",
                [name],
            )
            .unwrap();
        }
        for name in categories {
            conn.execute(
                "INSERT INTO categories (name, kind) VALUES (?1, 'expense')",
                [name],
            )
            .unwrap();
        }
        conn.execute_batch(
            "INSERT INTO movements (type, date, amount, account_id, category_id)
             SELECT 'gasto', '2026-01-31', 5, 1, 1 WHERE EXISTS (SELECT 1 FROM categories);",
        )
        .unwrap();
        // v2 differs from v1 only by its two indexes, so apply them by hand.
        if let Migration::Sql(sql) = &MIGRATIONS[1] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 2).unwrap();
    }

    #[test]
    fn migrating_a_v2_file_renames_the_later_accent_duplicate_and_keeps_all_data() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v2_file(
            &path,
            &["Café", "Cafe", "CAFÉ", "Cafe (2)", "Bank"],
            &["Comida", "Comída"],
        );

        let mut db = Database::open(&path).unwrap();

        // Ids 1..5 in order: ids 2 and 3 collide with id 1; "Cafe (2)" (id 4) is a keeper, so
        // the renamed rows skip to "(3)" and "(4)".
        let by_id: Vec<String> = {
            let mut stmt = db
                .connection()
                .prepare("SELECT name FROM accounts ORDER BY id")
                .unwrap();
            stmt.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        assert_eq!(by_id, ["Café", "Cafe (3)", "CAFÉ (4)", "Cafe (2)", "Bank"]);
        let categories: Vec<String> = db
            .list_categories(crate::Listing::All, None)
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(categories, ["Comida", "Comída (2)"]);
        assert_eq!(pragma_i64(&db, "user_version"), 3);
        assert_eq!(count(&db, "movements"), 1);
        assert!(matches!(
            db.create_account("cafe", 0),
            Err(Error::DuplicateName)
        ));
        assert!(matches!(
            db.create_category("COMIDA (2)", crate::CategoryKind::Expense),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn migrating_a_v2_file_without_duplicates_changes_no_name() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v2_file(&path, &["Café", "Bank"], &["Comida"]);

        let db = Database::open(&path).unwrap();

        let accounts: Vec<String> = db
            .list_accounts(crate::Listing::All)
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(accounts, ["Bank", "Café"]);
    }

    fn account_names_by_id(db: &Database) -> Vec<String> {
        let mut stmt = db
            .connection()
            .prepare("SELECT name FROM accounts ORDER BY id")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    #[test]
    fn migrating_many_accent_variants_renames_each_later_one_to_the_first_free_number() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        // Ids 1..7. Ids 1, 6 and 7 keep their names (distinct keys); ids 2..5 collide with id 1.
        v2_file(
            &path,
            &[
                "Café", "Cafe", "CAFÉ", "Cafè", "Câfe", "Cafe (2)", "Cafe (3)",
            ],
            &["Comida"],
        );

        let db = Database::open(&path).unwrap();

        // Duplicates are handled in id order; "(2)" and "(3)" are taken by keepers, and
        // each rename takes a number the earlier renames did not.
        assert_eq!(
            account_names_by_id(&db),
            [
                "Café",
                "Cafe (4)",
                "CAFÉ (5)",
                "Cafè (6)",
                "Câfe (7)",
                "Cafe (2)",
                "Cafe (3)",
            ]
        );
        let keys: Vec<String> = {
            let mut stmt = db
                .connection()
                .prepare("SELECT name_key FROM accounts ORDER BY id")
                .unwrap();
            stmt.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let unique: std::collections::HashSet<_> = keys.iter().collect();
        assert_eq!(unique.len(), keys.len());
        let ids: Vec<i64> = {
            let mut stmt = db
                .connection()
                .prepare("SELECT id FROM accounts ORDER BY id")
                .unwrap();
            stmt.query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(pragma_i64(&db, "user_version"), 3);
    }

    #[test]
    fn a_migration_failing_at_the_second_table_leaves_the_v2_file_untouched() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v2_file(&path, &["Café", "Bank"], &["Comida"]);
        // A stray `name_key` column makes the ADD COLUMN on categories fail, after the
        // accounts table was already migrated inside the same transaction.
        Connection::open(&path)
            .unwrap()
            .execute_batch("ALTER TABLE categories ADD COLUMN name_key TEXT")
            .unwrap();

        let result = Database::open(&path);

        assert!(matches!(result, Err(Error::Sqlite(_))));
        let conn = Connection::open(&path).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, 2);
        let account_key_columns: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('accounts') WHERE name = 'name_key'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(account_key_columns, 0);
        let mut stmt = conn
            .prepare("SELECT name FROM accounts ORDER BY id")
            .unwrap();
        let names: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(names, ["Café", "Bank"]);
        let category: String = conn
            .query_row("SELECT name FROM categories", [], |r| r.get(0))
            .unwrap();
        assert_eq!(category, "Comida");
    }

    #[test]
    fn a_decomposed_enye_collides_with_the_precomposed_one_and_not_with_plain_n() {
        let (_dir, mut db) = open_temp();
        db.create_account("A\u{f1}o", 0).unwrap();
        db.create_account("Ano", 0).unwrap();

        // "An" + combining tilde + "o" is the same name as "Año", and not "Ano".
        assert!(matches!(
            db.create_account("An\u{303}o", 0),
            Err(Error::DuplicateName)
        ));
        assert_eq!(count(&db, "accounts"), 2);
    }

    #[test]
    fn an_uppercase_decomposed_enye_collides_with_the_uppercase_precomposed_one() {
        let (_dir, mut db) = open_temp();
        db.create_account("A\u{d1}O", 0).unwrap();
        db.create_account("ANO", 0).unwrap();

        assert!(matches!(
            db.create_account("AN\u{303}O", 0),
            Err(Error::DuplicateName)
        ));
        assert_eq!(count(&db, "accounts"), 2);
    }

    /// A v1 file at `path` holding one account, as an older contaman left it.
    fn v1_file(path: &Path) {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        conn.execute(
            "INSERT INTO accounts (name, opening_balance) VALUES ('Bank', 100)",
            [],
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
    }

    /// File names of the pre-migration copies in `dir`, sorted.
    fn pre_migration_copies(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("contaman-premigration-") && name.ends_with(".db"))
            .collect();
        names.sort();
        names
    }

    fn version_of(path: &Path) -> i64 {
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn the_startup_open_copies_a_v1_file_before_migrating_it() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v1_file(&path);

        let db = Database::open_upgrading(&path, "2026-03-05").unwrap();

        assert_eq!(
            pre_migration_copies(dir.path()),
            ["contaman-premigration-v1-to-v3-2026-03-05.db"]
        );
        // The copy is the database exactly as the older version left it.
        let copy = Connection::open_with_flags(
            dir.path()
                .join("contaman-premigration-v1-to-v3-2026-03-05.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            copy.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
                .unwrap(),
            1
        );
        let (name, opening): (String, i64) = copy
            .query_row("SELECT name, opening_balance FROM accounts", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!((name.as_str(), opening), ("Bank", 100));
        // And the file itself was migrated.
        assert_eq!(pragma_i64(&db, "user_version"), 3);
        assert_eq!(count(&db, "accounts"), 1);
    }

    #[test]
    fn a_new_database_is_not_copied_before_migrating() {
        let dir = TempDir::new().unwrap();

        let db = Database::open_upgrading(dir.path().join("contaman.db"), "2026-03-05").unwrap();

        // A file with no table holds nothing to protect (R54), so it is migrated directly.
        assert!(pre_migration_copies(dir.path()).is_empty());
        assert_eq!(pragma_i64(&db, "user_version"), 3);
    }

    #[test]
    fn a_file_with_tables_and_no_recorded_version_is_copied_before_migrating() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        // Tables but no `user_version`: not a brand-new file, so its data is copied first (R54).
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE accounts (id INTEGER PRIMARY KEY)")
            .unwrap();
        conn.execute("INSERT INTO accounts (id) VALUES (1)", [])
            .unwrap();
        drop(conn);

        let result = Database::open_upgrading(&path, "2026-03-05");

        // The v1 schema cannot be created over existing tables, so the migration fails: the
        // copy made before it is what keeps the data.
        assert!(matches!(result, Err(Error::MigrationFailed(_))));
        assert_eq!(
            pre_migration_copies(dir.path()),
            ["contaman-premigration-v0-to-v3-2026-03-05.db"]
        );
        let copy = Connection::open_with_flags(
            dir.path()
                .join("contaman-premigration-v0-to-v3-2026-03-05.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            copy.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
        let rows: i64 = copy
            .query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn an_up_to_date_database_is_not_copied_before_migrating() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        drop(Database::open_upgrading(&path, "2026-03-05").unwrap());

        let db = Database::open_upgrading(&path, "2026-03-06").unwrap();

        assert!(pre_migration_copies(dir.path()).is_empty());
        assert_eq!(pragma_i64(&db, "user_version"), 3);
    }

    #[test]
    fn a_database_from_a_newer_version_is_not_copied() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        let future = MIGRATIONS.len() + 1;
        Connection::open(&path)
            .unwrap()
            .pragma_update(None, "user_version", future)
            .unwrap();

        let result = Database::open_upgrading(&path, "2026-03-05");

        assert!(matches!(
            result,
            Err(Error::UnsupportedSchemaVersion { found, .. }) if found == future
        ));
        assert!(pre_migration_copies(dir.path()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_failure_to_list_the_copies_reports_the_pre_migration_backup() {
        use std::os::unix::fs::PermissionsExt;

        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v1_file(&path);
        // Execute-only: SQLite still opens the database by its name, but listing the directory
        // to find the copies already there fails (EACCES), before anything is copied.
        let original = std::fs::metadata(dir.path()).unwrap().permissions();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o111)).unwrap();
        let listing_fails = std::fs::read_dir(dir.path()).is_err();
        let result = Database::open_upgrading(&path, "2026-03-05");
        std::fs::set_permissions(dir.path(), original).unwrap();
        // Running as root reads the directory anyway, so there is no failure to report.
        if !listing_fails {
            eprintln!("skipped: this user can list a 0o111 directory (running as root?)");
            return;
        }

        assert!(matches!(result, Err(Error::PreMigrationBackup(_))));
        assert_eq!(version_of(&path), 1, "no migration ran");
        assert!(pre_migration_copies(dir.path()).is_empty());
    }

    #[test]
    fn a_failing_copy_leaves_the_data_unmigrated_and_unchanged() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v1_file(&path);
        // A directory where the copy is built makes SQLite refuse to write it.
        std::fs::create_dir(
            dir.path()
                .join("contaman-premigration-v1-to-v3-2026-03-05.db.tmp"),
        )
        .unwrap();
        let before = std::fs::read(&path).unwrap();

        let result = Database::open_upgrading(&path, "2026-03-05");

        assert!(matches!(result, Err(Error::PreMigrationBackup(_))));
        // This fixture is not in WAL mode, so no checkpoint can rewrite the file on close; the
        // bytes are extra evidence here, the rule is that no migration ran (R57).
        assert_eq!(
            std::fs::read(&path).unwrap(),
            before,
            "no migration ran, so the file was not rewritten"
        );
        assert_eq!(version_of(&path), 1, "no migration ran");
        assert!(pre_migration_copies(dir.path()).is_empty());
    }

    #[test]
    fn the_copy_holds_rows_that_were_only_in_the_wal_sidecar() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        // A v1 file in WAL mode whose last row is committed only into the -wal sidecar: the
        // writer stays open, so the row is never checkpointed into the main file.
        let writer = Connection::open(&path).unwrap();
        writer.pragma_update(None, "journal_mode", "WAL").unwrap();
        writer.execute_batch(V1_SQL).unwrap();
        writer.pragma_update(None, "user_version", 1).unwrap();
        writer
            .execute_batch("INSERT INTO accounts (name, opening_balance) VALUES ('Bank', 100);")
            .unwrap();
        let wal = dir.path().join("contaman.db-wal");
        assert!(
            wal.metadata().unwrap().len() > 0,
            "the row sits in the -wal sidecar"
        );

        let db = Database::open_upgrading(&path, "2026-03-05").unwrap();

        assert_eq!(
            pre_migration_copies(dir.path()),
            ["contaman-premigration-v1-to-v3-2026-03-05.db"]
        );
        let copy = Connection::open_with_flags(
            dir.path()
                .join("contaman-premigration-v1-to-v3-2026-03-05.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            copy.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
                .unwrap(),
            1
        );
        let (name, opening): (String, i64) = copy
            .query_row("SELECT name, opening_balance FROM accounts", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!((name.as_str(), opening), ("Bank", 100));
        assert_eq!(pragma_i64(&db, "user_version"), 3);
        drop(writer);
    }

    #[test]
    fn a_failing_migration_after_the_copy_reports_the_copy_and_keeps_the_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        // Two categories that the v2 unique index rejects, so the migration fails after the copy.
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(V1_SQL).unwrap();
        conn.execute_batch(
            "INSERT INTO categories (name, kind)
             VALUES ('Food', 'expense'), ('food', 'expense');",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        drop(conn);

        let result = Database::open_upgrading(&path, "2026-03-05");

        assert!(matches!(result, Err(Error::MigrationFailed(_))));
        assert_eq!(version_of(&path), 1, "the migration rolled back");
        assert_eq!(
            pre_migration_copies(dir.path()),
            ["contaman-premigration-v1-to-v3-2026-03-05.db"]
        );
        let copy = Connection::open_with_flags(
            dir.path()
                .join("contaman-premigration-v1-to-v3-2026-03-05.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let categories: i64 = copy
            .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            categories, 2,
            "the copy holds the data of before the migration"
        );
    }

    #[test]
    fn a_second_copy_of_the_same_day_gets_its_own_name() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        v1_file(&path);
        Database::open_upgrading(&path, "2026-03-05").unwrap();
        // The app still finds the old file, e.g. because it was opened again after a failure.
        std::fs::remove_file(&path).unwrap();
        v1_file(&path);

        Database::open_upgrading(&path, "2026-03-05").unwrap();

        assert_eq!(
            pre_migration_copies(dir.path()),
            [
                "contaman-premigration-v1-to-v3-2026-03-05-2.db",
                "contaman-premigration-v1-to-v3-2026-03-05.db",
            ]
        );
    }

    #[test]
    fn the_copy_just_made_is_kept_even_when_the_others_carry_later_dates() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        // Three copies dated after today, as a clock set back leaves them: date order alone
        // would make the copy made now the oldest and delete it (R56).
        for day in [10, 11, 12] {
            std::fs::write(
                dir.path()
                    .join(format!("contaman-premigration-v1-to-v3-2026-03-{day}.db")),
                "an older copy",
            )
            .unwrap();
        }
        v1_file(&path);

        Database::open_upgrading(&path, "2026-03-05").unwrap();

        assert_eq!(
            pre_migration_copies(dir.path()),
            [
                "contaman-premigration-v1-to-v3-2026-03-05.db",
                "contaman-premigration-v1-to-v3-2026-03-11.db",
                "contaman-premigration-v1-to-v3-2026-03-12.db",
            ]
        );
    }

    #[test]
    fn the_three_newest_pre_migration_copies_are_kept_and_other_files_are_untouched() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("contaman.db");
        std::fs::write(dir.path().join("notes.txt"), "mine").unwrap();
        std::fs::write(dir.path().join("contaman-2026-03-01.db"), "a backup").unwrap();
        for day in 1..=5 {
            // Every run starts again from an older database, as after installing another version.
            if path.exists() {
                std::fs::remove_file(&path).unwrap();
            }
            v1_file(&path);
            Database::open_upgrading(&path, &format!("2026-03-0{day}")).unwrap();
        }

        assert_eq!(
            pre_migration_copies(dir.path()),
            [
                "contaman-premigration-v1-to-v3-2026-03-03.db",
                "contaman-premigration-v1-to-v3-2026-03-04.db",
                "contaman-premigration-v1-to-v3-2026-03-05.db",
            ]
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("notes.txt")).unwrap(),
            "mine"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("contaman-2026-03-01.db")).unwrap(),
            "a backup"
        );
    }
}
