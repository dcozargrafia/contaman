//! Account statement: one account's movements with the running balance (R8, R11, R12).
//!
//! It lives apart from `balances.rs` because it is a per-movement listing, not a total;
//! the signed effect of a movement on an account is the same rule as in `balances.rs`.

use crate::movements::from_row;
use crate::{Database, Error, Movement, MovementKind};

/// One movement as seen from the statement's account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementLine {
    pub movement: Movement,
    /// For a transfer, the account on the other side; `None` for any other movement.
    pub other_account_id: Option<i64>,
    /// Signed integer cents this movement adds to the account: gasto and outgoing transfer
    /// negative, ingreso and incoming transfer positive, ajuste as stored.
    pub effect: i64,
    /// The account balance right after this line.
    pub balance: i64,
}

/// The statement of one account, archived or not. All amounts are integer cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatement {
    pub account_id: i64,
    pub opening_balance: i64,
    /// Oldest first: date ascending, then id ascending (the reverse of `list_movements`).
    /// The last line's balance is the account's current balance.
    pub lines: Vec<StatementLine>,
}

impl Database {
    /// The statement of an account: its opening balance and every movement that touches it
    /// (transfers in and out and ajustes included) in chronological order, each with the
    /// running balance after it. An unknown account is `NotFound`.
    ///
    /// One `SELECT` produces the rows and the running sums (a window function), so the
    /// result is a single consistent snapshot, and the arithmetic is SQLite's integer
    /// arithmetic like the balances. An account without movements still yields one row
    /// (from the `LEFT JOIN`) with no movement, which carries its opening balance.
    pub fn account_statement(&self, account_id: i64) -> Result<AccountStatement, Error> {
        let mut stmt = self.connection().prepare(
            "SELECT m.id, m.type, m.date, m.amount, m.account_id, m.destination_account_id,
                    m.category_id, m.note,
                    a.opening_balance,
                    CASE WHEN m.type IN ('ingreso', 'ajuste') THEN m.amount
                         WHEN m.type = 'transferencia' AND m.destination_account_id = a.id
                             THEN m.amount
                         ELSE -m.amount END AS effect,
                    a.opening_balance + SUM(
                        CASE WHEN m.type IN ('ingreso', 'ajuste') THEN m.amount
                             WHEN m.type = 'transferencia' AND m.destination_account_id = a.id
                                 THEN m.amount
                             ELSE -m.amount END
                    ) OVER (ORDER BY m.date, m.id ROWS UNBOUNDED PRECEDING) AS balance
             FROM accounts a
             LEFT JOIN movements m ON m.account_id = a.id OR m.destination_account_id = a.id
             WHERE a.id = ?1
             ORDER BY m.date, m.id",
        )?;
        let mut rows = stmt.query([account_id])?;
        let mut opening_balance = None;
        let mut lines = Vec::new();
        while let Some(row) = rows.next()? {
            opening_balance = Some(row.get::<_, i64>(8)?);
            if row.get::<_, Option<i64>>(0)?.is_none() {
                continue;
            }
            let movement = from_row(row)?;
            let other_account_id = match movement.data.kind {
                MovementKind::Transferencia {
                    origin_account_id,
                    destination_account_id,
                } => Some(if origin_account_id == account_id {
                    destination_account_id
                } else {
                    origin_account_id
                }),
                _ => None,
            };
            lines.push(StatementLine {
                movement,
                other_account_id,
                effect: row.get(9)?,
                balance: row.get(10)?,
            });
        }
        Ok(AccountStatement {
            account_id,
            opening_balance: opening_balance.ok_or(Error::NotFound)?,
            lines,
        })
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::{CategoryKind, MovementData};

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

    fn add(f: &mut Fixture, date: &str, amount: i64, kind: MovementKind) -> i64 {
        let data = MovementData {
            date: date.to_string(),
            amount,
            note: None,
            kind,
        };
        f.db.create_movement(&data).unwrap().id
    }

    fn gasto(account: i64, f: &mut Fixture, date: &str, amount: i64) -> i64 {
        let kind = MovementKind::Gasto {
            account_id: account,
            category_id: f.food,
        };
        add(f, date, amount, kind)
    }

    fn ingreso(account: i64, f: &mut Fixture, date: &str, amount: i64) -> i64 {
        let kind = MovementKind::Ingreso {
            account_id: account,
            category_id: f.salary,
        };
        add(f, date, amount, kind)
    }

    fn transfer(from: i64, to: i64, f: &mut Fixture, date: &str, amount: i64) -> i64 {
        let kind = MovementKind::Transferencia {
            origin_account_id: from,
            destination_account_id: to,
        };
        add(f, date, amount, kind)
    }

    fn effects_and_balances(statement: &AccountStatement) -> Vec<(i64, i64)> {
        statement
            .lines
            .iter()
            .map(|l| (l.effect, l.balance))
            .collect()
    }

    #[test]
    fn an_account_without_movements_has_only_its_opening_balance() {
        let f = fixture();

        let statement = f.db.account_statement(f.bank).unwrap();

        assert_eq!(statement.account_id, f.bank);
        assert_eq!(statement.opening_balance, 10_000);
        assert!(statement.lines.is_empty());
    }

    #[test]
    fn gastos_ingresos_and_ajustes_run_from_the_opening_balance_in_date_order() {
        let mut f = fixture();
        // Created out of date order on purpose.
        let late = ingreso(f.bank, &mut f, "2026-03-20", 2_000);
        let early = gasto(f.bank, &mut f, "2026-03-05", 1_500);
        let adjustment =
            f.db.adjust_balance(f.bank, 11_000, "2026-03-10", Some("count".into()))
                .unwrap()
                .unwrap();

        let statement = f.db.account_statement(f.bank).unwrap();

        let ids: Vec<i64> = statement.lines.iter().map(|l| l.movement.id).collect();
        assert_eq!(ids, vec![early, adjustment.id, late]);
        // 10_000 - 1_500 = 8_500; ajuste +500 -> 9_000; +2_000 -> 11_000.
        assert_eq!(
            effects_and_balances(&statement),
            vec![(-1_500, 8_500), (500, 9_000), (2_000, 11_000)]
        );
        assert_eq!(statement.lines[1].movement, adjustment);
        assert_eq!(
            statement.lines[1].movement.data.note.as_deref(),
            Some("count")
        );
        assert_eq!(statement.lines[0].other_account_id, None);
        assert_eq!(
            statement.lines[0].movement.data.kind,
            MovementKind::Gasto {
                account_id: f.bank,
                category_id: f.food
            }
        );
        assert_eq!(
            statement.lines.last().unwrap().balance,
            f.db.account_balance(f.bank).unwrap()
        );
    }

    #[test]
    fn a_transfer_appears_on_both_statements_with_opposite_effects_and_the_other_account() {
        let mut f = fixture();
        let id = transfer(f.bank, f.cash, &mut f, "2026-03-05", 700);

        let bank = f.db.account_statement(f.bank).unwrap();
        let cash = f.db.account_statement(f.cash).unwrap();

        assert_eq!(bank.lines.len(), 1);
        assert_eq!(cash.lines.len(), 1);
        assert_eq!(bank.lines[0].movement.id, id);
        assert_eq!(cash.lines[0].movement.id, id);
        assert_eq!(bank.lines[0].other_account_id, Some(f.cash));
        assert_eq!(cash.lines[0].other_account_id, Some(f.bank));
        assert_eq!(effects_and_balances(&bank), vec![(-700, 9_300)]);
        assert_eq!(effects_and_balances(&cash), vec![(700, 1_200)]);
    }

    #[test]
    fn movements_on_the_same_date_are_ordered_by_id() {
        let mut f = fixture();
        let first = gasto(f.bank, &mut f, "2026-03-05", 100);
        let second = ingreso(f.bank, &mut f, "2026-03-05", 300);
        let third = transfer(f.cash, f.bank, &mut f, "2026-03-05", 50);

        let statement = f.db.account_statement(f.bank).unwrap();

        let ids: Vec<i64> = statement.lines.iter().map(|l| l.movement.id).collect();
        assert_eq!(ids, vec![first, second, third]);
        assert_eq!(
            effects_and_balances(&statement),
            vec![(-100, 9_900), (300, 10_200), (50, 10_250)]
        );
    }

    #[test]
    fn an_archived_account_has_a_statement() {
        let mut f = fixture();
        gasto(f.cash, &mut f, "2026-03-05", 200);
        f.db.archive_account(f.cash).unwrap();

        let statement = f.db.account_statement(f.cash).unwrap();

        assert_eq!(statement.opening_balance, 500);
        assert_eq!(effects_and_balances(&statement), vec![(-200, 300)]);
    }

    #[test]
    fn the_last_balance_equals_the_account_balance_with_every_kind_of_movement() {
        let mut f = fixture();
        gasto(f.bank, &mut f, "2026-03-05", 1_234);
        ingreso(f.bank, &mut f, "2026-03-06", 99);
        transfer(f.bank, f.cash, &mut f, "2026-03-07", 400);
        transfer(f.cash, f.bank, &mut f, "2026-03-07", 25);
        f.db.adjust_balance(f.bank, 1, "2026-03-08", None).unwrap();

        for account in [f.bank, f.cash] {
            let statement = f.db.account_statement(account).unwrap();
            assert_eq!(
                statement.lines.last().unwrap().balance,
                f.db.account_balance(account).unwrap()
            );
        }
    }

    #[test]
    fn an_unknown_account_is_not_found() {
        let f = fixture();

        let result = f.db.account_statement(9_999);

        assert!(matches!(result, Err(Error::NotFound)));
    }
}
