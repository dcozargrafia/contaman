//! Monthly summary (R13, R14, R15).

use crate::{CategoryKind, Database, Error};

/// What one category added up to in the summarized month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryTotal {
    pub category_id: i64,
    pub name: String,
    pub kind: CategoryKind,
    /// Positive integer cents: the sum of the month's `gasto` or `ingreso` of the category.
    pub total: i64,
}

/// The summary of one month (R13). All amounts are integer cents.
///
/// `net` is `income - expenses` only: `adjustments` is reported on its own line and is
/// never part of `income`, `expenses`, `net` or `categories` (R15). Transfers appear
/// nowhere (R14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlySummary {
    pub income: i64,
    /// Positive: the sum of the `gasto` amounts.
    pub expenses: i64,
    pub net: i64,
    /// Signed sum of the month's `ajuste` movements.
    pub adjustments: i64,
    pub categories: Vec<CategoryTotal>,
}

impl Database {
    /// Summarizes `month` (1-12) of `year` (0-9999); anything else is `InvalidMonth`. A
    /// month without movements is a normal result: all zeros and no categories.
    ///
    /// The month is the range `date >= 'YYYY-MM-01' AND date < 'YYYY-MM-32'` over the stored
    /// ISO text. A range can use the `movements_date` index, which `LIKE 'YYYY-MM-%'` cannot
    /// (the column has the default BINARY collation). No month has a day 32, so the upper
    /// bound needs no "next month" arithmetic and has no December rollover to get wrong.
    ///
    /// Everything comes from one `SELECT`, so the figures are a single consistent snapshot
    /// even if another process writes meanwhile; the totals are added up from its rows.
    ///
    /// The categories are ordered expenses first, then income (the order of the summary:
    /// where the money went before where it came from); within a kind by total descending,
    /// so the biggest items lead; ties by name ignoring case, then id, so the order is
    /// always the same for the same data.
    pub fn monthly_summary(&self, year: u16, month: u8) -> Result<MonthlySummary, Error> {
        if year > 9999 || !(1..=12).contains(&month) {
            return Err(Error::InvalidMonth);
        }
        let first = format!("{year:04}-{month:02}-01");
        let end = format!("{year:04}-{month:02}-32");
        let mut stmt = self.connection().prepare(
            "SELECT m.type, c.id, c.name, c.kind, SUM(m.amount)
             FROM movements m LEFT JOIN categories c ON c.id = m.category_id
             WHERE m.date >= ?1 AND m.date < ?2 AND m.type IN ('gasto', 'ingreso', 'ajuste')
             GROUP BY m.type, c.id
             ORDER BY c.kind, SUM(m.amount) DESC, c.name COLLATE NOCASE, c.id",
        )?;
        let mut rows = stmt.query([first, end])?;

        let (mut income, mut expenses, mut adjustments) = (0_i64, 0_i64, 0_i64);
        let mut categories = Vec::new();
        while let Some(row) = rows.next()? {
            let movement_type: String = row.get(0)?;
            let amount: i64 = row.get(4)?;
            if movement_type == "ajuste" {
                // An adjustment has no category, so it is a single row.
                adjustments = amount;
                continue;
            }
            let (kind, sum) = if movement_type == "gasto" {
                (CategoryKind::Expense, &mut expenses)
            } else {
                (CategoryKind::Income, &mut income)
            };
            *sum = sum.checked_add(amount).ok_or(Error::AmountOutOfRange)?;
            categories.push(CategoryTotal {
                category_id: row.get(1)?,
                name: row.get(2)?,
                kind,
                total: amount,
            });
        }
        Ok(MonthlySummary {
            income,
            expenses,
            net: income
                .checked_sub(expenses)
                .ok_or(Error::AmountOutOfRange)?,
            adjustments,
            categories,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{CategoryKind, CategoryTotal, Database, Error, MovementData, MovementKind};
    use tempfile::TempDir;

    struct Fixture {
        _dir: TempDir,
        db: Database,
        bank: i64,
        cash: i64,
        food: i64,
        rent: i64,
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
        let rent = db
            .create_category("Rent", CategoryKind::Expense)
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
            rent,
            salary,
        }
    }

    fn add(f: &mut Fixture, date: &str, amount: i64, kind: MovementKind) {
        let data = MovementData {
            date: date.to_string(),
            amount,
            note: None,
            kind,
        };
        f.db.create_movement(&data).unwrap();
    }

    fn gasto(f: &mut Fixture, date: &str, category: i64, amount: i64) {
        let account_id = f.bank;
        add(
            f,
            date,
            amount,
            MovementKind::Gasto {
                account_id,
                category_id: category,
            },
        );
    }

    fn ingreso(f: &mut Fixture, date: &str, amount: i64) {
        let (account_id, category_id) = (f.bank, f.salary);
        add(
            f,
            date,
            amount,
            MovementKind::Ingreso {
                account_id,
                category_id,
            },
        );
    }

    fn total(id: i64, name: &str, kind: CategoryKind, total: i64) -> CategoryTotal {
        CategoryTotal {
            category_id: id,
            name: name.to_string(),
            kind,
            total,
        }
    }

    #[test]
    fn income_expenses_net_and_the_category_breakdown_add_up() {
        let mut f = fixture();
        let (food, rent) = (f.food, f.rent);
        ingreso(&mut f, "2026-03-01", 200_000);
        gasto(&mut f, "2026-03-05", food, 3_000);
        gasto(&mut f, "2026-03-20", food, 2_000);
        gasto(&mut f, "2026-03-02", rent, 80_000);

        let s = f.db.monthly_summary(2026, 3).unwrap();

        assert_eq!(s.income, 200_000);
        assert_eq!(s.expenses, 85_000);
        assert_eq!(s.net, 115_000);
        assert_eq!(s.adjustments, 0);
        assert_eq!(
            s.categories,
            vec![
                total(f.rent, "Rent", CategoryKind::Expense, 80_000),
                total(f.food, "Food", CategoryKind::Expense, 5_000),
                total(f.salary, "Salary", CategoryKind::Income, 200_000),
            ]
        );
    }

    #[test]
    fn net_is_negative_when_expenses_exceed_income() {
        let mut f = fixture();
        let (food,) = (f.food,);
        ingreso(&mut f, "2026-03-01", 1_000);
        gasto(&mut f, "2026-03-05", food, 4_000);

        assert_eq!(f.db.monthly_summary(2026, 3).unwrap().net, -3_000);
    }

    #[test]
    fn equal_totals_are_ordered_by_name_ignoring_case() {
        let mut f = fixture();
        let (food,) = (f.food,);
        let apples =
            f.db.create_category("apples", CategoryKind::Expense)
                .unwrap()
                .id;
        gasto(&mut f, "2026-03-05", food, 100);
        gasto(&mut f, "2026-03-05", apples, 100);

        let names: Vec<_> =
            f.db.monthly_summary(2026, 3)
                .unwrap()
                .categories
                .into_iter()
                .map(|c| c.name)
                .collect();

        assert_eq!(names, ["apples", "Food"]);
    }

    #[test]
    fn transfers_change_no_figure() {
        let mut f = fixture();
        let (food,) = (f.food,);
        ingreso(&mut f, "2026-03-01", 10_000);
        gasto(&mut f, "2026-03-05", food, 2_000);
        let before = f.db.monthly_summary(2026, 3).unwrap();
        let (origin_account_id, destination_account_id) = (f.bank, f.cash);

        add(
            &mut f,
            "2026-03-10",
            5_000,
            MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            },
        );

        assert_eq!(f.db.monthly_summary(2026, 3).unwrap(), before);
    }

    #[test]
    fn adjustments_only_show_in_their_own_signed_line() {
        let mut f = fixture();
        let (food,) = (f.food,);
        ingreso(&mut f, "2026-03-01", 10_000);
        gasto(&mut f, "2026-03-05", food, 2_000);
        let before = f.db.monthly_summary(2026, 3).unwrap();

        // Balance is 8_000: entering 8_500 adds +500, then 8_200 adds -300.
        f.db.adjust_balance(f.bank, 8_500, "2026-03-10", None)
            .unwrap();
        f.db.adjust_balance(f.bank, 8_200, "2026-03-11", None)
            .unwrap();
        let after = f.db.monthly_summary(2026, 3).unwrap();

        assert_eq!(after.adjustments, 200);
        assert_eq!(after.income, before.income);
        assert_eq!(after.expenses, before.expenses);
        assert_eq!(after.net, before.net);
        assert_eq!(after.categories, before.categories);
    }

    #[test]
    fn a_negative_adjustment_is_reported_as_negative() {
        let mut f = fixture();
        ingreso(&mut f, "2026-03-01", 10_000);

        f.db.adjust_balance(f.bank, 9_000, "2026-03-02", None)
            .unwrap();

        assert_eq!(f.db.monthly_summary(2026, 3).unwrap().adjustments, -1_000);
    }

    #[test]
    fn only_movements_dated_inside_the_month_count() {
        let mut f = fixture();
        let (food,) = (f.food,);
        gasto(&mut f, "2026-02-28", food, 1);
        gasto(&mut f, "2026-03-01", food, 10);
        gasto(&mut f, "2026-03-31", food, 100);
        gasto(&mut f, "2026-04-01", food, 1_000);

        assert_eq!(f.db.monthly_summary(2026, 3).unwrap().expenses, 110);
        assert_eq!(f.db.monthly_summary(2026, 2).unwrap().expenses, 1);
        assert_eq!(f.db.monthly_summary(2026, 4).unwrap().expenses, 1_000);
    }

    #[test]
    fn december_and_january_do_not_leak_into_each_other() {
        let mut f = fixture();
        let (food,) = (f.food,);
        gasto(&mut f, "2025-12-31", food, 10);
        gasto(&mut f, "2026-01-01", food, 100);
        gasto(&mut f, "2026-12-31", food, 1_000);
        gasto(&mut f, "2027-01-01", food, 10_000);

        assert_eq!(f.db.monthly_summary(2025, 12).unwrap().expenses, 10);
        assert_eq!(f.db.monthly_summary(2026, 1).unwrap().expenses, 100);
        assert_eq!(f.db.monthly_summary(2026, 12).unwrap().expenses, 1_000);
        assert_eq!(f.db.monthly_summary(2027, 1).unwrap().expenses, 10_000);
    }

    #[test]
    fn the_last_month_of_the_last_year_includes_its_last_day() {
        let mut f = fixture();
        let (food,) = (f.food,);
        gasto(&mut f, "9999-12-31", food, 7);

        assert_eq!(f.db.monthly_summary(9999, 12).unwrap().expenses, 7);
    }

    #[test]
    fn a_month_without_movements_is_all_zeros() {
        let f = fixture();

        let s = f.db.monthly_summary(2026, 3).unwrap();

        assert_eq!((s.income, s.expenses, s.net, s.adjustments), (0, 0, 0, 0));
        assert!(s.categories.is_empty());
    }

    #[test]
    fn a_category_without_movements_that_month_is_not_listed() {
        let mut f = fixture();
        let (food,) = (f.food,);
        gasto(&mut f, "2026-04-05", food, 100);

        assert!(f.db.monthly_summary(2026, 3).unwrap().categories.is_empty());
    }

    #[test]
    fn an_archived_category_keeps_appearing_for_the_months_it_has_movements() {
        let mut f = fixture();
        let (food,) = (f.food,);
        gasto(&mut f, "2026-03-05", food, 100);
        f.db.archive_category(f.food).unwrap();

        let s = f.db.monthly_summary(2026, 3).unwrap();

        assert_eq!(s.expenses, 100);
        assert_eq!(
            s.categories,
            vec![total(f.food, "Food", CategoryKind::Expense, 100)]
        );
    }

    #[test]
    fn an_invalid_month_or_year_is_rejected() {
        let f = fixture();

        for (year, month) in [(2026, 0), (2026, 13), (10_000, 1)] {
            assert!(matches!(
                f.db.monthly_summary(year, month),
                Err(Error::InvalidMonth)
            ));
        }
    }
}
