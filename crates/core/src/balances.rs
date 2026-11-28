//! Account balances and balance adjustments (R8, R11, R12, R19).
//!
//! Money is integer cents (R2) and every sum is computed by SQLite with integer
//! arithmetic. An `i64` holds about 9.2e16 euros, far beyond any personal balance. If a
//! sum ever exceeded it, SQLite either raises "integer overflow" (`SUM`) or turns the
//! addition into a REAL, which fails when read back as an integer: in both cases the
//! caller gets an error, never a silently wrong balance.

use rusqlite::Connection;

use crate::movements::{clean_note, validate_date};
use crate::{Database, Error, Movement, MovementData, MovementKind};

/// The current balance of one account (R12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountBalance {
    pub account_id: i64,
    /// Integer cents; may be negative.
    pub balance: i64,
}

/// One signed row per account touched by each movement (R12): ingreso and ajuste add,
/// gasto subtracts, and a transfer subtracts from its origin and adds to its destination
/// (R11). The origin and destination of a transfer differ (R9), so each row is one account.
const DELTAS: &str = "
    SELECT account_id AS account,
           CASE type WHEN 'ingreso' THEN amount WHEN 'ajuste' THEN amount ELSE -amount END
               AS delta
    FROM movements
    UNION ALL
    SELECT destination_account_id, amount FROM movements WHERE type = 'transferencia'";

/// Balances of the account `only`, or of every account when it is `None`, ordered by id.
/// Archived accounts are included: their history is kept (R4) and they still hold money.
fn balances(conn: &Connection, only: Option<i64>) -> Result<Vec<AccountBalance>, Error> {
    let mut stmt = conn.prepare(&format!(
        "SELECT a.id, a.opening_balance + COALESCE(SUM(d.delta), 0)
         FROM accounts a LEFT JOIN ({DELTAS}) d ON d.account = a.id
         WHERE ?1 IS NULL OR a.id = ?1
         GROUP BY a.id
         ORDER BY a.id"
    ))?;
    let rows = stmt
        .query_map([only], |row| {
            Ok(AccountBalance {
                account_id: row.get(0)?,
                balance: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn balance_of(conn: &Connection, id: i64) -> Result<i64, Error> {
    balances(conn, Some(id))?
        .first()
        .map(|b| b.balance)
        .ok_or(Error::NotFound)
}

impl Database {
    /// The current balance of an account, archived or not (R12).
    pub fn account_balance(&self, id: i64) -> Result<i64, Error> {
        balance_of(self.connection(), id)
    }

    /// The current balance of every account, archived ones included, ordered by id (R16).
    pub fn account_balances(&self) -> Result<Vec<AccountBalance>, Error> {
        balances(self.connection(), None)
    }

    /// Records that the real balance of an account is `real_balance` (R8): creates an
    /// `ajuste` whose signed amount is the real balance minus the computed one.
    ///
    /// The computed balance counts every movement of the account whatever its date, because
    /// the real balance Dani types is the balance right now; `date` only places the
    /// adjustment in the monthly summary. It is read inside the same write transaction that
    /// inserts the adjustment, so a concurrent writer cannot change it in between.
    ///
    /// Returns `Ok(None)` when the balance already matches: there is nothing to correct,
    /// which is a normal outcome and not a failure, and a zero-amount movement would only
    /// clutter the list. An archived account is rejected even then (R4).
    pub fn adjust_balance(
        &mut self,
        account_id: i64,
        real_balance: i64,
        date: &str,
        note: Option<String>,
    ) -> Result<Option<Movement>, Error> {
        validate_date(date)?;
        let note = clean_note(note.as_deref());
        self.transaction(|tx| {
            let archived: bool = tx
                .query_row(
                    "SELECT archived FROM accounts WHERE id = ?1",
                    [account_id],
                    |r| r.get(0),
                )
                .map_err(|err| match err {
                    rusqlite::Error::QueryReturnedNoRows => Error::NotFound,
                    other => Error::Sqlite(other),
                })?;
            if archived {
                return Err(Error::Archived);
            }
            let difference = real_balance
                .checked_sub(balance_of(tx, account_id)?)
                .ok_or(Error::AmountOutOfRange)?;
            if difference == 0 {
                return Ok(None);
            }
            tx.execute(
                "INSERT INTO movements (type, date, amount, account_id, note)
                 VALUES ('ajuste', ?1, ?2, ?3, ?4)",
                rusqlite::params![date, difference, account_id, note],
            )?;
            let id = tx.last_insert_rowid();
            Ok(Some(Movement {
                id,
                data: MovementData {
                    date: date.to_string(),
                    amount: difference,
                    note: note.map(str::to_string),
                    kind: MovementKind::Ajuste { account_id },
                },
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{CategoryKind, Database, Error, MovementData, MovementKind};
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
        let bank = db.create_account("Bank", 10_000).unwrap().id;
        let cash = db.create_account("Cash", 500).unwrap().id;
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

    fn movement(kind: MovementKind, amount: i64) -> MovementData {
        MovementData {
            date: "2026-03-01".to_string(),
            amount,
            note: None,
            kind,
        }
    }

    fn gasto(account: i64, f: &mut Fixture, amount: i64) {
        let data = movement(
            MovementKind::Gasto {
                account_id: account,
                category_id: f.food,
            },
            amount,
        );
        f.db.create_movement(&data).unwrap();
    }

    fn ingreso(account: i64, f: &mut Fixture, amount: i64) {
        let data = movement(
            MovementKind::Ingreso {
                account_id: account,
                category_id: f.salary,
            },
            amount,
        );
        f.db.create_movement(&data).unwrap();
    }

    fn transfer(from: i64, to: i64, f: &mut Fixture, amount: i64) {
        let data = movement(
            MovementKind::Transferencia {
                origin_account_id: from,
                destination_account_id: to,
            },
            amount,
        );
        f.db.create_movement(&data).unwrap();
    }

    fn balance(f: &Fixture, account: i64) -> i64 {
        f.db.account_balance(account).unwrap()
    }

    fn movement_count(f: &Fixture) -> usize {
        f.db.list_movements().unwrap().len()
    }

    #[test]
    fn an_account_without_movements_has_its_opening_balance() {
        let f = fixture();

        assert_eq!(balance(&f, f.bank), 10_000);
        assert_eq!(balance(&f, f.cash), 500);
    }

    #[test]
    fn ingreso_adds_and_gasto_subtracts() {
        let mut f = fixture();

        ingreso(f.bank, &mut f, 2_000);
        gasto(f.bank, &mut f, 750);

        assert_eq!(balance(&f, f.bank), 10_000 + 2_000 - 750);
        assert_eq!(balance(&f, f.cash), 500);
    }

    #[test]
    fn a_transfer_moves_money_from_the_origin_to_the_destination() {
        let mut f = fixture();

        transfer(f.bank, f.cash, &mut f, 1_500);

        assert_eq!(balance(&f, f.bank), 10_000 - 1_500);
        assert_eq!(balance(&f, f.cash), 500 + 1_500);
    }

    #[test]
    fn balances_may_go_negative() {
        let mut f = fixture();

        gasto(f.cash, &mut f, 800);

        assert_eq!(balance(&f, f.cash), -300);
    }

    #[test]
    fn the_balance_of_an_unknown_account_is_not_found() {
        let f = fixture();

        assert!(matches!(f.db.account_balance(999), Err(Error::NotFound)));
    }

    #[test]
    fn all_balances_list_every_account_including_archived_ones() {
        let mut f = fixture();
        ingreso(f.bank, &mut f, 100);
        transfer(f.bank, f.cash, &mut f, 40);
        f.db.archive_account(f.cash).unwrap();

        let balances = f.db.account_balances().unwrap();

        let pairs: Vec<(i64, i64)> = balances.iter().map(|b| (b.account_id, b.balance)).collect();
        assert_eq!(pairs, vec![(f.bank, 10_060), (f.cash, 540)]);
    }

    #[test]
    fn a_positive_adjustment_brings_the_balance_to_the_real_value() {
        let mut f = fixture();
        gasto(f.bank, &mut f, 1_000);

        let adjustment =
            f.db.adjust_balance(f.bank, 12_345, "2026-03-10", Some("  counted ".into()))
                .unwrap()
                .expect("a difference creates an adjustment");

        assert_eq!(adjustment.data.amount, 12_345 - 9_000);
        assert_eq!(adjustment.data.date, "2026-03-10");
        assert_eq!(adjustment.data.note.as_deref(), Some("counted"));
        assert_eq!(
            adjustment.data.kind,
            MovementKind::Ajuste { account_id: f.bank }
        );
        assert_eq!(balance(&f, f.bank), 12_345);
    }

    #[test]
    fn a_negative_adjustment_brings_the_balance_to_the_real_value() {
        let mut f = fixture();

        let adjustment =
            f.db.adjust_balance(f.bank, 9_000, "2026-03-10", None)
                .unwrap()
                .unwrap();

        assert_eq!(adjustment.data.amount, -1_000);
        assert_eq!(balance(&f, f.bank), 9_000);
    }

    #[test]
    fn an_adjustment_counts_every_movement_whatever_its_date() {
        let mut f = fixture();
        let mut future = movement(
            MovementKind::Gasto {
                account_id: f.bank,
                category_id: f.food,
            },
            1_000,
        );
        future.date = "2099-01-01".to_string();
        f.db.create_movement(&future).unwrap();

        // Adjusting on an earlier date still compares against the current balance.
        f.db.adjust_balance(f.bank, 9_500, "2026-03-10", None)
            .unwrap();

        assert_eq!(balance(&f, f.bank), 9_500);
    }

    #[test]
    fn an_adjustment_with_no_difference_creates_nothing() {
        let mut f = fixture();

        let outcome = f.db.adjust_balance(f.bank, 10_000, "2026-03-10", None);

        assert!(matches!(outcome, Ok(None)));
        assert_eq!(movement_count(&f), 0);
    }

    #[test]
    fn an_adjustment_on_an_archived_account_is_rejected_and_stores_nothing() {
        let mut f = fixture();
        f.db.archive_account(f.bank).unwrap();

        // Rejected even when the real balance equals the computed one.
        for real in [1, 10_000] {
            let outcome = f.db.adjust_balance(f.bank, real, "2026-03-10", None);
            assert!(matches!(outcome, Err(Error::Archived)));
        }

        assert_eq!(movement_count(&f), 0);
        assert_eq!(balance(&f, f.bank), 10_000);
    }

    #[test]
    fn an_adjustment_on_an_unknown_account_is_not_found() {
        let mut f = fixture();

        let outcome = f.db.adjust_balance(999, 1, "2026-03-10", None);

        assert!(matches!(outcome, Err(Error::NotFound)));
        assert_eq!(movement_count(&f), 0);
    }

    #[test]
    fn an_adjustment_with_an_invalid_date_is_rejected_even_without_difference() {
        let mut f = fixture();

        for real in [1, 10_000] {
            let outcome = f.db.adjust_balance(f.bank, real, "2026-02-30", None);
            assert!(matches!(outcome, Err(Error::InvalidDate)));
        }

        assert_eq!(movement_count(&f), 0);
    }

    #[test]
    fn an_adjustment_whose_difference_does_not_fit_in_cents_is_rejected() {
        let mut f = fixture();
        // The computed balance is -10_000, so MAX - (-10_000) overflows.
        gasto(f.bank, &mut f, 20_000);

        let outcome = f.db.adjust_balance(f.bank, i64::MAX, "2026-03-10", None);

        assert!(matches!(outcome, Err(Error::AmountOutOfRange)));
        assert_eq!(movement_count(&f), 1);
    }

    #[test]
    fn a_balance_that_overflows_is_an_error_not_a_wrong_number() {
        let mut f = fixture();
        f.db.edit_account(f.bank, "Bank", i64::MAX).unwrap();
        ingreso(f.bank, &mut f, 1);

        assert!(f.db.account_balance(f.bank).is_err());
        assert!(f.db.account_balances().is_err());
    }

    #[test]
    fn an_adjustment_is_listed_with_its_signed_amount_and_can_be_deleted() {
        let mut f = fixture();
        gasto(f.bank, &mut f, 1_000);
        let adjustment =
            f.db.adjust_balance(f.bank, 8_000, "2026-03-10", None)
                .unwrap()
                .unwrap();
        assert_eq!(adjustment.data.amount, -1_000);

        let listed = f.db.list_movements().unwrap();
        assert_eq!(listed.first(), Some(&adjustment));
        assert_eq!(balance(&f, f.bank), 8_000);

        f.db.delete_movement(adjustment.id).unwrap();

        assert_eq!(movement_count(&f), 1);
        assert_eq!(balance(&f, f.bank), 9_000);
        assert!(matches!(
            f.db.delete_movement(adjustment.id),
            Err(Error::NotFound)
        ));
    }

    #[test]
    fn an_adjustment_cannot_be_edited() {
        let mut f = fixture();
        let adjustment =
            f.db.adjust_balance(f.bank, 8_000, "2026-03-10", None)
                .unwrap()
                .unwrap();
        let replacement = movement(
            MovementKind::Gasto {
                account_id: f.bank,
                category_id: f.food,
            },
            100,
        );

        let outcome = f.db.edit_movement(adjustment.id, &replacement);

        assert!(matches!(outcome, Err(Error::AdjustmentNotEditable)));
        assert_eq!(f.db.list_movements().unwrap(), vec![adjustment]);
        assert_eq!(balance(&f, f.bank), 8_000);
    }

    #[test]
    fn create_and_edit_cannot_produce_an_adjustment() {
        let mut f = fixture();
        let sneaky = movement(MovementKind::Ajuste { account_id: f.bank }, 500);
        let gasto_id = {
            let data = movement(
                MovementKind::Gasto {
                    account_id: f.bank,
                    category_id: f.food,
                },
                100,
            );
            f.db.create_movement(&data).unwrap().id
        };
        let before = f.db.list_movements().unwrap();

        assert!(matches!(
            f.db.create_movement(&sneaky),
            Err(Error::AdjustmentNotAllowed)
        ));
        assert!(matches!(
            f.db.edit_movement(gasto_id, &sneaky),
            Err(Error::AdjustmentNotAllowed)
        ));

        assert_eq!(f.db.list_movements().unwrap(), before);
    }
}
