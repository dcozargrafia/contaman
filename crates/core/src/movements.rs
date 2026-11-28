//! Movements: create, edit, delete and list (R7, R9, R10, R17, R18). Only gasto, ingreso
//! and transferencia are created and edited here; an `ajuste` comes from the balance
//! operations (R8, R19) but is listed and deleted like any other movement.

use rusqlite::{OptionalExtension, Row, Transaction};

use crate::{CategoryKind, Database, Error};

/// What a movement is and which accounts and category it touches (R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementKind {
    /// Money out of `account_id`, classified by an expense category.
    Gasto { account_id: i64, category_id: i64 },
    /// Money into `account_id`, classified by an income category.
    Ingreso { account_id: i64, category_id: i64 },
    /// Money moved between two different accounts; it has no category.
    Transferencia {
        origin_account_id: i64,
        destination_account_id: i64,
    },
    /// A correction of `account_id`'s balance (R8). Stored and listed, but never accepted by
    /// `create_movement` or `edit_movement`.
    Ajuste { account_id: i64 },
}

/// The user-provided fields of a movement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementData {
    /// Calendar date as `YYYY-MM-DD`.
    pub date: String,
    /// Positive integer cents (R17); the kind gives the sign. Only an `Ajuste` is signed.
    pub amount: i64,
    pub note: Option<String>,
    pub kind: MovementKind,
}

/// A stored movement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movement {
    pub id: i64,
    pub data: MovementData,
}

const COLUMNS: &str =
    "id, type, date, amount, account_id, destination_account_id, category_id, note";

/// Row values of a movement in the order of the `INSERT`/`UPDATE` statements.
struct Columns {
    kind: &'static str,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
}

impl MovementKind {
    /// The row values, or `AdjustmentNotAllowed` for an `ajuste`, which has its own operation.
    fn columns(self) -> Result<Columns, Error> {
        Ok(match self {
            MovementKind::Gasto {
                account_id,
                category_id,
            } => Columns {
                kind: "gasto",
                account_id,
                destination_account_id: None,
                category_id: Some(category_id),
            },
            MovementKind::Ingreso {
                account_id,
                category_id,
            } => Columns {
                kind: "ingreso",
                account_id,
                destination_account_id: None,
                category_id: Some(category_id),
            },
            MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            } => Columns {
                kind: "transferencia",
                account_id: origin_account_id,
                destination_account_id: Some(destination_account_id),
                category_id: None,
            },
            MovementKind::Ajuste { .. } => return Err(Error::AdjustmentNotAllowed),
        })
    }
}

/// The references a stored movement holds, used to tell an unchanged reference (which may
/// stay archived) from a new one.
struct Stored {
    kind: String,
    account_id: i64,
    destination_account_id: Option<i64>,
    category_id: Option<i64>,
}

fn invalid_column(index: usize, name: &str) -> rusqlite::Error {
    rusqlite::Error::InvalidColumnType(index, name.to_string(), rusqlite::types::Type::Text)
}

pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Movement> {
    let kind: String = row.get(1)?;
    let account_id: i64 = row.get(4)?;
    let destination: Option<i64> = row.get(5)?;
    let category: Option<i64> = row.get(6)?;
    // The schema CHECKs guarantee these combinations; anything else is a corrupt file.
    let kind = match (kind.as_str(), destination, category) {
        ("gasto", None, Some(category_id)) => MovementKind::Gasto {
            account_id,
            category_id,
        },
        ("ingreso", None, Some(category_id)) => MovementKind::Ingreso {
            account_id,
            category_id,
        },
        ("transferencia", Some(destination_account_id), None) => MovementKind::Transferencia {
            origin_account_id: account_id,
            destination_account_id,
        },
        ("ajuste", None, None) => MovementKind::Ajuste { account_id },
        _ => return Err(invalid_column(1, "type")),
    };
    Ok(Movement {
        id: row.get(0)?,
        data: MovementData {
            date: row.get(2)?,
            amount: row.get(3)?,
            note: row.get(7)?,
            kind,
        },
    })
}

fn find(tx: &Transaction<'_>, id: i64) -> Result<Movement, Error> {
    Ok(tx.query_row(
        &format!("SELECT {COLUMNS} FROM movements WHERE id = ?1"),
        [id],
        from_row,
    )?)
}

/// Whether `year-month-day` is a real Gregorian calendar date (the year is already four
/// digits). Hand-written to avoid a date-time dependency for this single check.
fn is_real_date(year: u32, month: u32, day: u32) -> bool {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

/// Accepts only `YYYY-MM-DD`: ASCII digits in exactly that layout, and a real date.
pub(crate) fn validate_date(date: &str) -> Result<(), Error> {
    let bytes = date.as_bytes();
    let layout_ok = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !layout_ok {
        return Err(Error::InvalidDate);
    }
    // The layout check guarantees ASCII digits, so these slices and parses cannot fail.
    let part =
        |range: std::ops::Range<usize>| date[range].parse::<u32>().map_err(|_| Error::InvalidDate);
    if is_real_date(part(0..4)?, part(5..7)?, part(8..10)?) {
        Ok(())
    } else {
        Err(Error::InvalidDate)
    }
}

/// Trims a note; a blank one is stored as no note.
pub(crate) fn clean_note(note: Option<&str>) -> Option<&str> {
    note.map(str::trim).filter(|note| !note.is_empty())
}

/// Checks the rules that need no database (R9, R17, dates) and returns the trimmed note.
fn validate_fields(data: &MovementData) -> Result<Option<&str>, Error> {
    if matches!(data.kind, MovementKind::Ajuste { .. }) {
        return Err(Error::AdjustmentNotAllowed);
    }
    if data.amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    validate_date(&data.date)?;
    if let MovementKind::Transferencia {
        origin_account_id,
        destination_account_id,
    } = data.kind
        && origin_account_id == destination_account_id
    {
        return Err(Error::SameAccount);
    }
    Ok(clean_note(data.note.as_deref()))
}

/// The account must exist and, unless it is the one the movement already uses in this role
/// (`unchanged`), must not be archived (R4).
fn check_account(tx: &Transaction<'_>, id: i64, unchanged: Option<i64>) -> Result<(), Error> {
    let archived: bool = tx
        .query_row("SELECT archived FROM accounts WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?
        .ok_or(Error::NotFound)?;
    if archived && unchanged != Some(id) {
        return Err(Error::Archived);
    }
    Ok(())
}

/// Like [`check_account`], plus the category kind must fit the movement type (R18, R6).
fn check_category(
    tx: &Transaction<'_>,
    id: i64,
    expected: CategoryKind,
    unchanged: Option<i64>,
) -> Result<(), Error> {
    let (kind, archived): (String, bool) = tx
        .query_row(
            "SELECT kind, archived FROM categories WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or(Error::NotFound)?;
    if kind != expected.as_sql() {
        return Err(Error::WrongCategoryKind);
    }
    if archived && unchanged != Some(id) {
        return Err(Error::Archived);
    }
    Ok(())
}

/// Validates the references of `data` against the database. `stored` is the movement being
/// edited, if any: references it already holds may stay archived so history can be corrected.
fn check_references(
    tx: &Transaction<'_>,
    data: &MovementData,
    stored: Option<&Stored>,
) -> Result<(), Error> {
    let old_account = stored.map(|s| s.account_id);
    let old_destination = stored.and_then(|s| s.destination_account_id);
    let old_category = stored.and_then(|s| s.category_id);
    match data.kind {
        MovementKind::Gasto {
            account_id,
            category_id,
        } => {
            check_account(tx, account_id, old_account)?;
            check_category(tx, category_id, CategoryKind::Expense, old_category)
        }
        MovementKind::Ingreso {
            account_id,
            category_id,
        } => {
            check_account(tx, account_id, old_account)?;
            check_category(tx, category_id, CategoryKind::Income, old_category)
        }
        MovementKind::Transferencia {
            origin_account_id,
            destination_account_id,
        } => {
            check_account(tx, origin_account_id, old_account)?;
            check_account(tx, destination_account_id, old_destination)
        }
        MovementKind::Ajuste { .. } => Err(Error::AdjustmentNotAllowed),
    }
}

impl Database {
    /// Creates a gasto, ingreso or transferencia (R7). The amount must be positive (R9,
    /// R17), the date a real `YYYY-MM-DD` date, the category of the matching kind (R18),
    /// a transfer's accounts different (R9), and no account or category archived (R4, R6).
    /// A blank note is stored as no note.
    pub fn create_movement(&mut self, data: &MovementData) -> Result<Movement, Error> {
        let note = validate_fields(data)?;
        self.transaction(|tx| {
            check_references(tx, data, None)?;
            let c = data.kind.columns()?;
            tx.execute(
                "INSERT INTO movements
                     (type, date, amount, account_id, destination_account_id, category_id, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    c.kind,
                    data.date,
                    data.amount,
                    c.account_id,
                    c.destination_account_id,
                    c.category_id,
                    note
                ],
            )?;
            find(tx, tx.last_insert_rowid())
        })
    }

    /// Replaces every field of a movement, keeping its id. The type may change among
    /// gasto, ingreso and transferencia (a mistaken type is fixed in place, without losing
    /// the movement's position). A reference the movement already holds may stay archived,
    /// so old history can be corrected; switching to an archived one is rejected. An
    /// `ajuste` cannot be edited (R19).
    pub fn edit_movement(&mut self, id: i64, data: &MovementData) -> Result<Movement, Error> {
        let note = validate_fields(data)?;
        self.transaction(|tx| {
            let stored = tx
                .query_row(
                    "SELECT type, account_id, destination_account_id, category_id
                     FROM movements WHERE id = ?1",
                    [id],
                    |r| {
                        Ok(Stored {
                            kind: r.get(0)?,
                            account_id: r.get(1)?,
                            destination_account_id: r.get(2)?,
                            category_id: r.get(3)?,
                        })
                    },
                )
                .optional()?
                .ok_or(Error::NotFound)?;
            if stored.kind == "ajuste" {
                return Err(Error::AdjustmentNotEditable);
            }
            check_references(tx, data, Some(&stored))?;
            let c = data.kind.columns()?;
            tx.execute(
                "UPDATE movements
                 SET type = ?1, date = ?2, amount = ?3, account_id = ?4,
                     destination_account_id = ?5, category_id = ?6, note = ?7
                 WHERE id = ?8",
                rusqlite::params![
                    c.kind,
                    data.date,
                    data.amount,
                    c.account_id,
                    c.destination_account_id,
                    c.category_id,
                    note,
                    id
                ],
            )?;
            find(tx, id)
        })
    }

    /// Permanently deletes a movement of any type (R10). Deleting an `ajuste` is how Dani
    /// corrects one (R19): the balance returns to what it was before the adjustment.
    pub fn delete_movement(&mut self, id: i64) -> Result<(), Error> {
        self.transaction(|tx| {
            let deleted = tx.execute("DELETE FROM movements WHERE id = ?1", [id])?;
            if deleted == 0 {
                return Err(Error::NotFound);
            }
            Ok(())
        })
    }

    /// Lists every movement, adjustments included, newest date first and, within a
    /// day, the most recently created first: a movements screen shows what just happened
    /// on top. Not filtered or paginated yet; the monthly summary (T6) and the UI will
    /// need that.
    pub fn list_movements(&self) -> Result<Vec<Movement>, Error> {
        let mut stmt = self.connection().prepare(&format!(
            "SELECT {COLUMNS} FROM movements
             ORDER BY date DESC, id DESC"
        ))?;
        let movements = stmt
            .query_map([], from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(movements)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CategoryKind, Database, Error};
    use tempfile::TempDir;

    struct Fixture {
        _dir: TempDir,
        db: Database,
        bank: i64,
        cash: i64,
        food: i64,
        salary: i64,
    }

    fn fixture() -> Fixture {
        let dir = TempDir::new().unwrap();
        let mut db = Database::open(dir.path().join("contaman.db")).unwrap();
        let bank = db.create_account("Bank", 0).unwrap().id;
        let cash = db.create_account("Cash", 0).unwrap().id;
        let food = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;
        let salary = db
            .create_category("Salary", CategoryKind::Income)
            .unwrap()
            .id;
        Fixture {
            _dir: dir,
            db,
            bank,
            cash,
            food,
            salary,
        }
    }

    fn gasto(f: &Fixture, date: &str, amount: i64) -> MovementData {
        MovementData {
            date: date.to_string(),
            amount,
            note: None,
            kind: MovementKind::Gasto {
                account_id: f.bank,
                category_id: f.food,
            },
        }
    }

    fn ingreso(f: &Fixture) -> MovementData {
        MovementData {
            date: "2026-03-01".to_string(),
            amount: 200_000,
            note: None,
            kind: MovementKind::Ingreso {
                account_id: f.bank,
                category_id: f.salary,
            },
        }
    }

    fn transfer(f: &Fixture) -> MovementData {
        MovementData {
            date: "2026-03-02".to_string(),
            amount: 5_000,
            note: None,
            kind: MovementKind::Transferencia {
                origin_account_id: f.bank,
                destination_account_id: f.cash,
            },
        }
    }

    fn insert_ajuste(f: &Fixture) -> i64 {
        f.db.connection()
            .execute(
                "INSERT INTO movements (type, date, amount, account_id)
                 VALUES ('ajuste', '2026-03-03', -300, ?1)",
                [f.bank],
            )
            .unwrap();
        f.db.connection().last_insert_rowid()
    }

    fn row_count(f: &Fixture) -> i64 {
        f.db.connection()
            .query_row("SELECT COUNT(*) FROM movements", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn each_movement_type_is_created_and_listed_with_its_fields() {
        let mut f = fixture();
        let mut with_note = gasto(&f, "2026-03-04", 1_250);
        with_note.note = Some("  lunch ".to_string());

        let g = f.db.create_movement(&with_note).unwrap();
        let i = f.db.create_movement(&ingreso(&f)).unwrap();
        let t = f.db.create_movement(&transfer(&f)).unwrap();

        assert_eq!(g.data.note.as_deref(), Some("lunch"));
        assert_eq!(g.data.kind, with_note.kind);
        assert_eq!(i.data, ingreso(&f));
        assert_eq!(t.data, transfer(&f));
        assert_eq!(f.db.list_movements().unwrap(), vec![g, t, i]);
    }

    #[test]
    fn a_blank_note_is_stored_as_no_note() {
        let mut f = fixture();
        let mut data = gasto(&f, "2026-03-04", 100);
        data.note = Some("   ".to_string());

        let created = f.db.create_movement(&data).unwrap();

        assert_eq!(created.data.note, None);
    }

    #[test]
    fn listing_puts_the_newest_date_first_and_the_latest_created_first_within_a_day() {
        let mut f = fixture();
        let old = f.db.create_movement(&gasto(&f, "2026-01-10", 1)).unwrap();
        let new_a = f.db.create_movement(&gasto(&f, "2026-03-10", 2)).unwrap();
        let new_b = f.db.create_movement(&gasto(&f, "2026-03-10", 3)).unwrap();

        assert_eq!(f.db.list_movements().unwrap(), vec![new_b, new_a, old]);
    }

    #[test]
    fn zero_and_negative_amounts_are_rejected_and_store_nothing() {
        let mut f = fixture();
        let existing = f.db.create_movement(&gasto(&f, "2026-03-04", 100)).unwrap();
        let before = f.db.list_movements().unwrap();

        for amount in [0, -1, i64::MIN] {
            for data in [gasto(&f, "2026-03-04", amount), {
                let mut t = transfer(&f);
                t.amount = amount;
                t
            }] {
                assert!(matches!(
                    f.db.create_movement(&data),
                    Err(Error::InvalidAmount)
                ));
                assert!(matches!(
                    f.db.edit_movement(existing.id, &data),
                    Err(Error::InvalidAmount)
                ));
            }
        }

        assert_eq!(f.db.list_movements().unwrap(), before);
    }

    #[test]
    fn only_real_calendar_dates_are_accepted() {
        let mut f = fixture();

        for date in [
            "2028-02-29",
            "2026-02-28",
            "2026-12-31",
            "2026-04-30",
            "2000-02-29",
        ] {
            assert!(
                f.db.create_movement(&gasto(&f, date, 100)).is_ok(),
                "{date} should be accepted"
            );
        }
        let before = f.db.list_movements().unwrap();

        for date in [
            "2026-02-29",
            "2026-02-30",
            "2026-13-01",
            "2026-00-10",
            "2026-01-00",
            "2026-04-31",
            "2100-02-29",
            "2026-1-01",
            "2026-01-1",
            "26-01-01",
            "2026/01/01",
            "20260101",
            " 2026-01-01",
            "2026-01-01 ",
            "2026-01-01T00:00",
            "",
            "２０２６-01-01",
            "+026-01-01",
        ] {
            assert!(
                matches!(
                    f.db.create_movement(&gasto(&f, date, 100)),
                    Err(Error::InvalidDate)
                ),
                "{date:?} should be rejected"
            );
        }
        assert_eq!(f.db.list_movements().unwrap(), before);
    }

    #[test]
    fn a_gasto_needs_an_expense_category_and_an_ingreso_an_income_one() {
        let mut f = fixture();
        let mut wrong_gasto = gasto(&f, "2026-03-04", 100);
        wrong_gasto.kind = MovementKind::Gasto {
            account_id: f.bank,
            category_id: f.salary,
        };
        let mut wrong_ingreso = ingreso(&f);
        wrong_ingreso.kind = MovementKind::Ingreso {
            account_id: f.bank,
            category_id: f.food,
        };
        let existing = f.db.create_movement(&gasto(&f, "2026-03-04", 100)).unwrap();
        let before = f.db.list_movements().unwrap();

        for data in [&wrong_gasto, &wrong_ingreso] {
            assert!(matches!(
                f.db.create_movement(data),
                Err(Error::WrongCategoryKind)
            ));
            assert!(matches!(
                f.db.edit_movement(existing.id, data),
                Err(Error::WrongCategoryKind)
            ));
        }

        assert_eq!(f.db.list_movements().unwrap(), before);
    }

    #[test]
    fn a_transfer_between_the_same_account_is_rejected() {
        let mut f = fixture();
        let existing = f.db.create_movement(&transfer(&f)).unwrap();
        let mut same = transfer(&f);
        same.kind = MovementKind::Transferencia {
            origin_account_id: f.bank,
            destination_account_id: f.bank,
        };
        let before = f.db.list_movements().unwrap();

        assert!(matches!(
            f.db.create_movement(&same),
            Err(Error::SameAccount)
        ));
        assert!(matches!(
            f.db.edit_movement(existing.id, &same),
            Err(Error::SameAccount)
        ));

        assert_eq!(f.db.list_movements().unwrap(), before);
    }

    #[test]
    fn a_new_movement_cannot_use_an_archived_account_or_category() {
        let mut f = fixture();
        let old_account = f.db.create_account("Old", 0).unwrap().id;
        let old_category =
            f.db.create_category("Old food", CategoryKind::Expense)
                .unwrap()
                .id;
        f.db.archive_account(old_account).unwrap();
        f.db.archive_category(old_category).unwrap();

        let attempts = [
            MovementKind::Gasto {
                account_id: old_account,
                category_id: f.food,
            },
            MovementKind::Gasto {
                account_id: f.bank,
                category_id: old_category,
            },
            MovementKind::Transferencia {
                origin_account_id: old_account,
                destination_account_id: f.cash,
            },
            MovementKind::Transferencia {
                origin_account_id: f.bank,
                destination_account_id: old_account,
            },
        ];
        for kind in attempts {
            let mut data = gasto(&f, "2026-03-04", 100);
            data.kind = kind;
            assert!(
                matches!(f.db.create_movement(&data), Err(Error::Archived)),
                "{kind:?}"
            );
        }

        assert_eq!(row_count(&f), 0);
    }

    #[test]
    fn an_edit_keeps_an_unchanged_archived_reference_but_cannot_switch_to_one() {
        let mut f = fixture();
        let created = f.db.create_movement(&gasto(&f, "2026-03-04", 100)).unwrap();
        let other_category =
            f.db.create_category("Other", CategoryKind::Expense)
                .unwrap()
                .id;
        f.db.archive_account(f.bank).unwrap();
        f.db.archive_category(f.food).unwrap();
        f.db.archive_category(other_category).unwrap();

        // Fixing the amount and date of history still works.
        let mut corrected = gasto(&f, "2026-03-05", 250);
        corrected.note = Some("fixed".to_string());
        let edited = f.db.edit_movement(created.id, &corrected).unwrap();
        assert_eq!(edited.data.amount, 250);

        // Switching to another archived category, or an archived account, does not.
        let mut to_category = corrected.clone();
        to_category.kind = MovementKind::Gasto {
            account_id: f.bank,
            category_id: other_category,
        };
        assert!(matches!(
            f.db.edit_movement(created.id, &to_category),
            Err(Error::Archived)
        ));
        let mut to_account = corrected.clone();
        to_account.kind = MovementKind::Gasto {
            account_id: f.cash,
            category_id: f.food,
        };
        f.db.archive_account(f.cash).unwrap();
        assert!(matches!(
            f.db.edit_movement(created.id, &to_account),
            Err(Error::Archived)
        ));

        assert_eq!(f.db.list_movements().unwrap(), vec![edited]);
    }

    #[test]
    fn an_edit_replaces_every_field_and_keeps_the_id() {
        let mut f = fixture();
        let created = f.db.create_movement(&gasto(&f, "2026-03-04", 100)).unwrap();
        let mut changed = gasto(&f, "2026-04-01", 999);
        changed.note = Some("new".to_string());
        changed.kind = MovementKind::Gasto {
            account_id: f.cash,
            category_id: f.food,
        };

        let edited = f.db.edit_movement(created.id, &changed).unwrap();

        assert_eq!(edited.id, created.id);
        assert_eq!(edited.data, changed);
        assert_eq!(f.db.list_movements().unwrap(), vec![edited]);
    }

    #[test]
    fn an_edit_can_change_the_type_among_gasto_ingreso_and_transferencia() {
        let mut f = fixture();
        let id =
            f.db.create_movement(&gasto(&f, "2026-03-04", 100))
                .unwrap()
                .id;

        for target in [transfer(&f), ingreso(&f), gasto(&f, "2026-03-04", 100)] {
            let edited = f.db.edit_movement(id, &target).unwrap();
            assert_eq!(edited.data, target);
        }

        assert_eq!(row_count(&f), 1);
    }

    #[test]
    fn a_rejected_edit_leaves_the_stored_movement_unchanged() {
        let mut f = fixture();
        let created = f.db.create_movement(&transfer(&f)).unwrap();

        let result =
            f.db.edit_movement(created.id, &gasto(&f, "2026-02-30", 100));

        assert!(matches!(result, Err(Error::InvalidDate)));
        assert_eq!(f.db.list_movements().unwrap(), vec![created]);
    }

    #[test]
    fn deleting_removes_the_movement_permanently() {
        let mut f = fixture();
        let keep = f.db.create_movement(&ingreso(&f)).unwrap();
        let gone = f.db.create_movement(&gasto(&f, "2026-03-04", 100)).unwrap();

        f.db.delete_movement(gone.id).unwrap();

        assert_eq!(f.db.list_movements().unwrap(), vec![keep]);
        assert_eq!(row_count(&f), 1);
        assert!(matches!(
            f.db.delete_movement(gone.id),
            Err(Error::NotFound)
        ));
    }

    #[test]
    fn unknown_ids_are_not_found() {
        let mut f = fixture();
        let data = gasto(&f, "2026-03-04", 100);
        let mut missing_account = data.clone();
        missing_account.kind = MovementKind::Gasto {
            account_id: 999,
            category_id: f.food,
        };
        let mut missing_category = data.clone();
        missing_category.kind = MovementKind::Gasto {
            account_id: f.bank,
            category_id: 999,
        };
        let mut missing_destination = transfer(&f);
        missing_destination.kind = MovementKind::Transferencia {
            origin_account_id: f.bank,
            destination_account_id: 999,
        };
        let existing = f.db.create_movement(&data).unwrap();

        assert!(matches!(
            f.db.edit_movement(999, &data),
            Err(Error::NotFound)
        ));
        assert!(matches!(f.db.delete_movement(999), Err(Error::NotFound)));
        for bad in [&missing_account, &missing_category, &missing_destination] {
            assert!(matches!(f.db.create_movement(bad), Err(Error::NotFound)));
            assert!(matches!(
                f.db.edit_movement(existing.id, bad),
                Err(Error::NotFound)
            ));
        }

        assert_eq!(f.db.list_movements().unwrap(), vec![existing]);
    }

    #[test]
    fn an_ajuste_cannot_be_edited_and_stays_stored() {
        // T4 also asserted that an ajuste was hidden from the list and that deleting it was
        // NotFound; T5 reverses both (listed and deletable, covered in balances.rs), so only
        // the edit rejection and the unchanged row remain here.
        let mut f = fixture();
        let id = insert_ajuste(&f);

        assert!(matches!(
            f.db.edit_movement(id, &gasto(&f, "2026-03-04", 100)),
            Err(Error::AdjustmentNotEditable)
        ));

        let ajuste_type: String =
            f.db.connection()
                .query_row("SELECT type FROM movements WHERE id = ?1", [id], |r| {
                    r.get(0)
                })
                .unwrap();
        assert_eq!(ajuste_type, "ajuste");
        assert_eq!(row_count(&f), 1);
    }
}
