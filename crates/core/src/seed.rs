//! Invented sample data for the development build (`pnpm dev:seed`, S2).
//!
//! The development build has its own bundle identifier (`src-tauri/tauri.dev.conf.json`), so
//! it reads and writes its own data directory. This module fills that directory with sample
//! accounts, categories and movements of every type so Inicio, Movimientos, the filters, the
//! summary and the CSV export can be tried with something on screen.
//!
//! Two rules make it safe. The data is written through the same `Database` operations the app
//! uses, so every business rule applies. And any path that belongs to the installed app's
//! data directory is refused before anything is created or deleted: a seed runs in
//! development and must never touch the real data. A path with a `..` component is refused as
//! well, because it hides which folder it really reaches.

use std::ffi::OsStr;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use crate::{CategoryKind, Database, Error, Listing, MovementData, MovementKind};

/// Bundle identifier of the development build; its folder is the only place the sample data
/// belongs.
pub const DEV_IDENTIFIER: &str = "com.contaman.app.dev";

/// Bundle identifier of the installed app, whose data this module never writes.
pub const REAL_IDENTIFIER: &str = "com.contaman.app";

/// File name of the SQLite database inside the app data directory, as the app names it.
pub const DB_FILE: &str = "contaman.db";

/// What a run of [`seed`] left in the development database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seeded {
    /// The database file that was filled.
    pub database: PathBuf,
    pub accounts: usize,
    pub categories: usize,
    pub movements: usize,
}

/// Why a seed did not run.
#[derive(Debug)]
pub enum SeedError {
    /// The OS data directory could not be located (no `HOME`, `XDG_DATA_HOME` or `APPDATA`).
    UnknownDataDir,
    /// The path holds a `..` component, so there is no telling where it really leads.
    UnsafePath(PathBuf),
    /// The path belongs to the installed app's data directory, which holds the real data.
    RealDataDirectory(PathBuf),
    /// The database already has accounts, categories or movements and `--force` was not given.
    ExistingData,
    /// `today` is not a real `YYYY-MM-DD` date.
    InvalidToday(String),
    /// A database operation rejected the sample data.
    Database(Error),
    /// The directory or the files in it could not be created or removed.
    Io(std::io::Error),
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeedError::UnknownDataDir => {
                write!(f, "the data directory could not be located")
            }
            SeedError::UnsafePath(path) => write!(
                f,
                "refusing a path with a `..` component: {}",
                path.display()
            ),
            SeedError::RealDataDirectory(path) => write!(
                f,
                "refusing to seed the real data directory of the installed app: {}",
                path.display()
            ),
            SeedError::ExistingData => {
                write!(
                    f,
                    "the database already has data; pass --force to replace it"
                )
            }
            SeedError::InvalidToday(date) => {
                write!(f, "the date must be a real date as YYYY-MM-DD: {date}")
            }
            SeedError::Database(err) => write!(f, "{err}"),
            SeedError::Io(err) => write!(f, "file error: {err}"),
        }
    }
}

impl std::error::Error for SeedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SeedError::Database(err) => Some(err),
            SeedError::Io(err) => Some(err),
            SeedError::UnknownDataDir
            | SeedError::UnsafePath(_)
            | SeedError::RealDataDirectory(_)
            | SeedError::ExistingData
            | SeedError::InvalidToday(_) => None,
        }
    }
}

impl From<Error> for SeedError {
    fn from(err: Error) -> Self {
        SeedError::Database(err)
    }
}

impl From<std::io::Error> for SeedError {
    fn from(err: std::io::Error) -> Self {
        SeedError::Io(err)
    }
}

/// The development data directory: the OS data directory of [`DEV_IDENTIFIER`], which is
/// where the development build keeps its database and settings (on macOS
/// `~/Library/Application Support/com.contaman.app.dev`).
pub fn dev_data_dir() -> Result<PathBuf, SeedError> {
    Ok(data_dir()?.join(DEV_IDENTIFIER))
}

/// Fills `dir` with the sample data, creating the directory and the database when missing.
///
/// `today` (`YYYY-MM-DD`, the local date, like the app's daily backup) places the movements:
/// they spread over the four months that end in its month. A relative `dir` counts from the
/// current directory. A database that already has data is left alone unless `force` is given,
/// which replaces it. A path in the installed app's data directory, and a path with a `..`
/// component, are refused whatever `force` says, before anything is created or deleted.
pub fn seed(dir: &Path, today: &str, force: bool) -> Result<Seeded, SeedError> {
    let dir = &check_dir(dir, &std::env::current_dir()?)?;
    let today = Ymd::parse(today)?;
    std::fs::create_dir_all(dir)?;
    let path = dir.join(DB_FILE);
    if force {
        remove_database(dir)?;
    }
    let mut db = Database::open(&path)?;
    if !is_empty(&db)? {
        return Err(SeedError::ExistingData);
    }
    fill(&mut db, today)?;
    Ok(Seeded {
        database: path,
        accounts: db.list_accounts(Listing::All)?.len(),
        categories: db.list_categories(Listing::All, None)?.len(),
        movements: db.list_movements()?.len(),
    })
}

/// The OS data directory, without the identifier: the value the app's `app_data_dir()` is
/// built from, so `~/Library/Application Support` on macOS, `$XDG_DATA_HOME` or
/// `~/.local/share` on Linux, and `%APPDATA%` on Windows.
fn data_dir() -> Result<PathBuf, SeedError> {
    #[cfg(target_os = "macos")]
    let dir = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library").join("Application Support"));
    #[cfg(windows)]
    let dir = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(any(target_os = "macos", windows)))]
    let dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("share"))
        });
    dir.ok_or(SeedError::UnknownDataDir)
}

/// The directory a seed writes to: `dir` made absolute and refused when it is not safe (see
/// [`absolute`]) or belongs to the installed app (see [`refuse_real_data`]).
fn check_dir(dir: &Path, cwd: &Path) -> Result<PathBuf, SeedError> {
    let dir = absolute(dir, cwd)?;
    refuse_real_data(&dir)?;
    Ok(dir)
}

/// `path` made absolute against `cwd`: unchanged when it already is, joined to `cwd` when it is
/// relative.
///
/// A relative path cannot be judged on its own, because what it means depends on the current
/// directory: `seed --dir sub` run from inside the real data directory would write into it.
///
/// A `..` component is refused whatever the path, because the checks in this module compare the
/// components of the path itself: `link/x/../y` reads as a child of `link`, while the file system
/// lands in `link`'s target, which may be the real data directory.
fn absolute(path: &Path, cwd: &Path) -> Result<PathBuf, SeedError> {
    if path
        .components()
        .any(|component| component == Component::ParentDir)
    {
        return Err(SeedError::UnsafePath(path.to_path_buf()));
    }
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    Ok(cwd.join(path))
}

/// Rejects a path in the installed app's data directory, the one with the real data.
///
/// Any component equal to [`REAL_IDENTIFIER`] counts, so a subfolder is caught too. The
/// comparison ignores case because the macOS file systems do: `COM.CONTAMAN.APP` is the same
/// folder as `com.contaman.app`. The resolved path is checked as well, so a symbolic link cannot
/// lead into it unnoticed, and so is a database file that links into it. The path is absolute and
/// holds no `..` (see [`absolute`]), so these checks see where it really leads.
fn refuse_real_data(dir: &Path) -> Result<(), SeedError> {
    for path in [dir.to_path_buf(), resolved(dir)] {
        if is_real_data(&path) {
            return Err(SeedError::RealDataDirectory(path));
        }
    }
    refuse_linked_database(dir)
}

/// Rejects a `contaman.db` that is a symbolic link whose target is in the installed app's data
/// directory: the seed would write through the link into the real database even when its own
/// folder is a development one.
fn refuse_linked_database(dir: &Path) -> Result<(), SeedError> {
    let path = dir.join(DB_FILE);
    // `symlink_metadata` does not follow the link, so a missing file is not an error and a
    // plain file cannot leave its folder.
    let Ok(metadata) = std::fs::symlink_metadata(&path) else {
        return Ok(());
    };
    if !metadata.file_type().is_symlink() {
        return Ok(());
    }
    let target = std::fs::read_link(&path)?;
    // A relative target is relative to the folder that holds the link.
    let target = if target.is_absolute() {
        target
    } else {
        dir.join(target)
    };
    let found = resolved(&target);
    if is_real_data(&target) || is_real_data(&found) {
        return Err(SeedError::RealDataDirectory(found));
    }
    Ok(())
}

/// The path with every part that exists resolved and the parts that do not exist yet appended
/// unchanged.
///
/// A plain `canonicalize` fails on a path that is missing, which would let a symbolic link to
/// the real data directory accept a new child folder: the link is in the existing ancestor.
///
/// The input is absolute and has no `..` (see [`absolute`]), so [`Path::ancestors`] ends at the
/// root and every part of the path is visited. A `..` that still slips in (a symbolic link
/// target, which is not normalised) stops the walk without resolving the parts below it, and
/// then the path itself is what the caller checks.
fn resolved(path: &Path) -> PathBuf {
    let mut missing: Vec<&OsStr> = Vec::new();
    for existing in path.ancestors() {
        if let Ok(found) = existing.canonicalize() {
            return missing
                .iter()
                .rev()
                .fold(found, |path, name| path.join(name));
        }
        if let Some(name) = existing.file_name() {
            missing.push(name);
        }
    }
    path.to_path_buf()
}

fn is_real_data(path: &Path) -> bool {
    path.components().any(|component| {
        component
            .as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(REAL_IDENTIFIER)
    })
}

/// Whether the database holds no accounts, categories or movements.
fn is_empty(db: &Database) -> Result<bool, SeedError> {
    Ok(db.list_accounts(Listing::All)?.is_empty()
        && db.list_categories(Listing::All, None)?.is_empty()
        && db.list_movements()?.is_empty())
}

/// Removes the database of `dir`, so `--force` starts from an empty one instead of failing on
/// the names it already has. The write-ahead log and its index go with it: a stale one would
/// belong to a file that is gone.
fn remove_database(dir: &Path) -> Result<(), SeedError> {
    for name in [
        DB_FILE.to_string(),
        format!("{DB_FILE}-wal"),
        format!("{DB_FILE}-shm"),
    ] {
        match std::fs::remove_file(dir.join(name)) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
    }
    Ok(())
}

/// A calendar date, only as precise as the sample data needs.
#[derive(Debug, Clone, Copy)]
struct Ymd {
    year: u32,
    month: u32,
    day: u32,
}

impl Ymd {
    /// Reads a `YYYY-MM-DD` date, with the core's own rules for what a real date is.
    fn parse(text: &str) -> Result<Self, SeedError> {
        crate::movements::validate_date(text)
            .map_err(|_| SeedError::InvalidToday(text.to_string()))?;
        // The layout is checked, so these slices are ASCII digits and the parses cannot fail.
        let part = |range: std::ops::Range<usize>| text[range].parse::<u32>().unwrap_or_default();
        Ok(Self {
            year: part(0..4),
            month: part(5..7),
            day: part(8..10),
        })
    }

    /// The same day of the month, `months` months earlier (or later, when negative). The
    /// sample data only uses days up to 28, so no month has to clamp it.
    fn months_before(self, months: i64) -> Self {
        let index = self.year as i64 * 12 + (self.month as i64 - 1) - months;
        Self {
            year: index.div_euclid(12) as u32,
            month: index.rem_euclid(12) as u32 + 1,
            day: self.day,
        }
    }

    fn on(self, day: u32) -> Self {
        Self { day, ..self }
    }

    fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Writes the sample data: four accounts (one archived), seven categories (one archived) and
/// movements of every type over the four months that end in `today`'s month, so the summary,
/// the filters and the CSV export have something to show. No randomness: the same day seeds
/// the same data.
fn fill(db: &mut Database, today: Ymd) -> Result<(), SeedError> {
    let main = db.create_account("Cuenta principal", 125_000)?.id;
    let savings = db.create_account("Ahorro", 400_000)?.id;
    let cash = db.create_account("Efectivo", 5_000)?.id;
    let old_card = db.create_account("Tarjeta antigua", 0)?.id;

    let food = db
        .create_category("Alimentación", CategoryKind::Expense)?
        .id;
    let transport = db.create_category("Transporte", CategoryKind::Expense)?.id;
    let leisure = db.create_category("Ocio", CategoryKind::Expense)?.id;
    let housing = db.create_category("Vivienda", CategoryKind::Expense)?.id;
    let subscriptions = db
        .create_category("Suscripciones", CategoryKind::Expense)?
        .id;
    let salary = db.create_category("Nómina", CategoryKind::Income)?.id;
    let freelance = db.create_category("Freelance", CategoryKind::Income)?.id;

    // The movements of the oldest month are the smallest, so the summary's bars grow towards
    // the current month instead of repeating the same figures four times.
    for months_ago in (0..4).rev() {
        let month = today.months_before(months_ago);
        let step = 3 - months_ago;
        let date = |day: u32| month.on(day).iso();

        add(
            db,
            date(1),
            MovementKind::Ingreso {
                account_id: main,
                category_id: salary,
            },
            210_000 + step * 1_500,
            Some("Nómina del mes"),
        )?;
        add(
            db,
            date(2),
            MovementKind::Transferencia {
                origin_account_id: main,
                destination_account_id: savings,
            },
            30_000,
            Some("Ahorro del mes"),
        )?;
        add(
            db,
            date(3),
            MovementKind::Gasto {
                account_id: main,
                category_id: housing,
            },
            75_000,
            Some("Alquiler"),
        )?;
        add(
            db,
            date(5),
            MovementKind::Gasto {
                account_id: cash,
                category_id: transport,
            },
            2_100,
            None,
        )?;
        add(
            db,
            date(12),
            MovementKind::Gasto {
                account_id: main,
                category_id: food,
            },
            4_200 + step * 300,
            Some("Compra del súper"),
        )?;
        add(
            db,
            date(20),
            MovementKind::Gasto {
                account_id: main,
                category_id: leisure,
            },
            1_800,
            if months_ago % 2 == 0 {
                Some("Cine")
            } else {
                None
            },
        )?;
        if months_ago == 3 {
            add(
                db,
                date(20),
                MovementKind::Gasto {
                    account_id: main,
                    category_id: subscriptions,
                },
                999,
                Some("Suscripción anual"),
            )?;
            // On the account that is archived below, so its history is not empty.
            add(
                db,
                date(21),
                MovementKind::Gasto {
                    account_id: old_card,
                    category_id: leisure,
                },
                3_500,
                Some("Entradas"),
            )?;
        }
        if months_ago == 1 {
            add(
                db,
                date(15),
                MovementKind::Ingreso {
                    account_id: main,
                    category_id: freelance,
                },
                45_000,
                Some("Proyecto web"),
            )?;
        }
    }

    // Archived only now: an archived account or category cannot be used by a new movement
    // (R4, R6), but the history above keeps them (R11).
    db.archive_account(old_card)?;
    db.archive_category(subscriptions)?;

    // One adjustment, so the summary shows the separate line that the net leaves out (R15).
    let real = db.account_balance(cash)?.saturating_add(1_250);
    db.adjust_balance(
        cash,
        real,
        &today.on(1).iso(),
        Some("Cuadre del cajón".to_string()),
    )?;
    Ok(())
}

/// Creates one sample movement.
fn add(
    db: &mut Database,
    date: String,
    kind: MovementKind,
    amount: i64,
    note: Option<&str>,
) -> Result<(), SeedError> {
    db.create_movement(&MovementData {
        date,
        amount,
        note: note.map(str::to_string),
        kind,
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use tempfile::TempDir;

    use super::*;

    /// A day in March, so the four seeded months cross no leap day.
    const TODAY: &str = "2026-03-15";

    fn dev_dir(root: &TempDir) -> PathBuf {
        root.path().join(DEV_IDENTIFIER)
    }

    fn open(dir: &Path) -> Database {
        Database::open(dir.join(DB_FILE)).unwrap()
    }

    #[test]
    fn seeds_an_empty_development_database() {
        let root = TempDir::new().unwrap();
        let dir = dev_dir(&root);

        let seeded = seed(&dir, TODAY, false).unwrap();

        assert_eq!(seeded.database, dir.join(DB_FILE));
        assert_eq!(
            (seeded.accounts, seeded.categories, seeded.movements),
            (4, 7, 28)
        );

        let db = open(&dir);
        let accounts = db.list_accounts(Listing::All).unwrap();
        assert_eq!(accounts.len(), 4);
        assert_eq!(accounts.iter().filter(|a| a.archived).count(), 1);

        let categories = db.list_categories(Listing::All, None).unwrap();
        assert_eq!(categories.len(), 7);
        assert_eq!(categories.iter().filter(|c| c.archived).count(), 1);
        assert_eq!(
            categories
                .iter()
                .filter(|c| c.kind == CategoryKind::Expense)
                .count(),
            5
        );

        let movements = db.list_movements().unwrap();
        assert_eq!(movements.len(), 28);
        for found in [
            movements
                .iter()
                .any(|m| matches!(m.data.kind, MovementKind::Gasto { .. })),
            movements
                .iter()
                .any(|m| matches!(m.data.kind, MovementKind::Ingreso { .. })),
            movements
                .iter()
                .any(|m| matches!(m.data.kind, MovementKind::Transferencia { .. })),
            movements
                .iter()
                .any(|m| matches!(m.data.kind, MovementKind::Ajuste { .. })),
        ] {
            assert!(found, "every movement type is seeded");
        }

        // Four months, ending in the month of `today`.
        let mut months: Vec<String> = movements
            .iter()
            .map(|m| m.data.date[..7].to_string())
            .collect();
        months.sort();
        months.dedup();
        assert_eq!(months, ["2025-12", "2026-01", "2026-02", "2026-03"]);

        // Archived references stay in the history (R4, R6).
        let archived = accounts.iter().find(|a| a.archived).unwrap().id;
        assert!(movements.iter().any(|m| matches!(
            m.data.kind,
            MovementKind::Gasto { account_id, .. } if account_id == archived
        )));

        // The current month has something to show, and the adjustment is its own line (R15).
        let summary = db.monthly_summary(2026, 3).unwrap();
        assert!(summary.income > 0);
        assert!(summary.expenses > 0);
        assert_eq!(summary.net, summary.income - summary.expenses);
        assert!(!summary.categories.is_empty());
    }

    #[test]
    fn refuses_a_database_that_already_has_data() {
        let root = TempDir::new().unwrap();
        let dir = dev_dir(&root);
        seed(&dir, TODAY, false).unwrap();

        let error = seed(&dir, TODAY, false).unwrap_err();

        assert!(matches!(error, SeedError::ExistingData), "{error}");
        let db = open(&dir);
        assert_eq!(db.list_accounts(Listing::All).unwrap().len(), 4);
        assert_eq!(db.list_categories(Listing::All, None).unwrap().len(), 7);
        assert_eq!(db.list_movements().unwrap().len(), 28);
    }

    #[test]
    fn force_replaces_the_existing_data() {
        let root = TempDir::new().unwrap();
        let dir = dev_dir(&root);
        seed(&dir, TODAY, false).unwrap();

        let seeded = seed(&dir, TODAY, true).unwrap();

        assert_eq!(
            (seeded.accounts, seeded.categories, seeded.movements),
            (4, 7, 28)
        );
        let db = open(&dir);
        assert_eq!(db.list_accounts(Listing::All).unwrap().len(), 4);
        assert_eq!(db.list_categories(Listing::All, None).unwrap().len(), 7);
        assert_eq!(db.list_movements().unwrap().len(), 28);
    }

    #[test]
    fn refuses_the_real_data_directory() {
        let root = TempDir::new().unwrap();
        let real = root.path().join(REAL_IDENTIFIER);
        std::fs::create_dir_all(&real).unwrap();

        let error = seed(&real, TODAY, false).unwrap_err();

        assert!(
            matches!(&error, SeedError::RealDataDirectory(path) if *path == real),
            "{error}"
        );
        assert!(!real.join(DB_FILE).exists());
    }

    #[test]
    fn refuses_any_path_inside_the_real_data_directory_even_with_force() {
        let root = TempDir::new().unwrap();
        for path in [
            // A path inside it, and the same folder spelled in another case: macOS file
            // systems ignore case, so it would be the real data.
            root.path().join(REAL_IDENTIFIER).join("copias"),
            root.path().join("Com.Contaman.App"),
        ] {
            let error = seed(&path, TODAY, true).unwrap_err();

            assert!(matches!(error, SeedError::RealDataDirectory(_)), "{error}");
            assert!(!path.exists(), "nothing is created for a refused path");
        }
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_new_child_of_a_symlink_to_the_real_data_directory() {
        use std::os::unix::fs::symlink;

        let root = TempDir::new().unwrap();
        let real = root.path().join(REAL_IDENTIFIER);
        std::fs::create_dir_all(&real).unwrap();
        let link = root.path().join("link");
        symlink(&real, &link).unwrap();

        let error = seed(&link.join("newsub"), TODAY, true).unwrap_err();

        assert!(
            matches!(&error, SeedError::RealDataDirectory(path)
                if path.ends_with(Path::new(REAL_IDENTIFIER).join("newsub"))),
            "{error}"
        );
        assert!(
            !real.join("newsub").exists(),
            "nothing is created in the real folder"
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_database_file_that_links_into_the_real_data_directory() {
        use std::os::unix::fs::symlink;

        let root = TempDir::new().unwrap();
        let real = root.path().join(REAL_IDENTIFIER);
        std::fs::create_dir_all(&real).unwrap();
        let real_db = real.join(DB_FILE);
        Database::open(&real_db).unwrap();
        let dir = dev_dir(&root);
        std::fs::create_dir_all(&dir).unwrap();
        symlink(&real_db, dir.join(DB_FILE)).unwrap();

        let error = seed(&dir, TODAY, true).unwrap_err();

        assert!(matches!(error, SeedError::RealDataDirectory(_)), "{error}");
        assert!(
            dir.join(DB_FILE).is_symlink(),
            "the link is left alone: the guard refuses before any delete"
        );
        let db = Database::open(&real_db).unwrap();
        assert!(
            db.list_accounts(Listing::All).unwrap().is_empty(),
            "the real database is untouched"
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_dot_dot_after_a_missing_part_under_a_symlink_to_the_real_directory() {
        use std::os::unix::fs::symlink;

        let root = TempDir::new().unwrap();
        let real = root.path().join(REAL_IDENTIFIER);
        std::fs::create_dir_all(&real).unwrap();
        let link = root.path().join("link");
        symlink(&real, &link).unwrap();

        let error = seed(&link.join("x").join("..").join("y"), TODAY, true).unwrap_err();

        assert!(matches!(error, SeedError::UnsafePath(_)), "{error}");
        assert!(
            !real.join("x").exists(),
            "nothing is created in the real folder"
        );
        assert!(
            !real.join("y").exists(),
            "nothing is created in the real folder"
        );
    }

    #[test]
    fn refuses_a_dot_dot_component_even_in_a_development_path() {
        let root = TempDir::new().unwrap();
        let dir = dev_dir(&root);

        let error = seed(&dir.join("sub").join("..").join("other"), TODAY, true).unwrap_err();

        assert!(matches!(error, SeedError::UnsafePath(_)), "{error}");
        assert!(!dir.exists(), "nothing is created for a refused path");
    }

    #[test]
    fn makes_a_relative_path_absolute_against_the_given_directory() {
        let root = TempDir::new().unwrap();
        let cwd = root.path().join("cwd");

        assert_eq!(absolute(Path::new("sub"), &cwd).unwrap(), cwd.join("sub"));
        let already = root.path().join(DEV_IDENTIFIER);
        assert_eq!(absolute(&already, &cwd).unwrap(), already);
        assert!(matches!(
            absolute(&Path::new("sub").join("..").join("other"), &cwd),
            Err(SeedError::UnsafePath(_))
        ));
    }

    #[test]
    fn refuses_a_relative_path_whose_current_directory_is_the_real_data_directory() {
        let root = TempDir::new().unwrap();
        let real = root.path().join(REAL_IDENTIFIER);
        std::fs::create_dir_all(&real).unwrap();

        let error = check_dir(Path::new("sub"), &real).unwrap_err();

        assert!(
            matches!(&error, SeedError::RealDataDirectory(path) if *path == real.join("sub")),
            "{error}"
        );
        assert!(
            !real.join("sub").exists(),
            "nothing is created in the real folder"
        );
    }

    #[test]
    fn a_sibling_whose_name_extends_the_real_identifier_is_allowed() {
        let root = TempDir::new().unwrap();
        let dir = root.path().join(format!("{REAL_IDENTIFIER}ation"));

        let seeded = seed(&dir, TODAY, false).unwrap();

        assert_eq!(seeded.database, dir.join(DB_FILE));
        assert_eq!(seeded.accounts, 4);
    }

    #[test]
    fn refuses_a_today_that_is_not_a_real_date() {
        let root = TempDir::new().unwrap();
        let dir = dev_dir(&root);

        let error = seed(&dir, "2026-02-30", false).unwrap_err();

        assert!(
            matches!(&error, SeedError::InvalidToday(date) if date == "2026-02-30"),
            "{error}"
        );
        assert!(!dir.join(DB_FILE).exists());
    }

    #[test]
    fn the_development_directory_is_the_development_identifier_folder() {
        let dir = dev_data_dir().unwrap();

        assert_eq!(dir.file_name(), Some(OsStr::new(DEV_IDENTIFIER)));
        assert_ne!(dir.file_name(), Some(OsStr::new(REAL_IDENTIFIER)));
    }
}
