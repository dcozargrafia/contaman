//! Accounts: create, edit, archive, unarchive and list (R3, R4, R20, R21). Balances are
//! derived elsewhere (R12).

use rusqlite::{Row, Transaction};

use crate::common::{map_write_error, name_key, normalize_name, set_archived};
use crate::{Database, Error, Listing};

/// A stored account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: i64,
    pub name: String,
    /// Opening balance in integer cents (R2); may be negative.
    pub opening_balance: i64,
    pub archived: bool,
}

const COLUMNS: &str = "id, name, opening_balance, archived";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Account> {
    Ok(Account {
        id: row.get(0)?,
        name: row.get(1)?,
        opening_balance: row.get(2)?,
        archived: row.get(3)?,
    })
}

fn find(tx: &Transaction<'_>, id: i64) -> Result<Account, Error> {
    Ok(tx.query_row(
        &format!("SELECT {COLUMNS} FROM accounts WHERE id = ?1"),
        [id],
        from_row,
    )?)
}

impl Database {
    /// Creates an active account. The name is trimmed and must be non-empty and unique
    /// ignoring case and accents (R21).
    pub fn create_account(&mut self, name: &str, opening_balance: i64) -> Result<Account, Error> {
        let name = normalize_name(name)?;
        self.transaction(|tx| {
            tx.execute(
                "INSERT INTO accounts (name, name_key, opening_balance) VALUES (?1, ?2, ?3)",
                rusqlite::params![name, name_key(name), opening_balance],
            )
            .map_err(map_write_error)?;
            find(tx, tx.last_insert_rowid())
        })
    }

    /// Changes the name and opening balance of an account, archived or not.
    pub fn edit_account(
        &mut self,
        id: i64,
        name: &str,
        opening_balance: i64,
    ) -> Result<Account, Error> {
        let name = normalize_name(name)?;
        self.transaction(|tx| {
            let matched = tx
                .execute(
                    "UPDATE accounts SET name = ?1, name_key = ?2, opening_balance = ?3 WHERE id = ?4",
                    rusqlite::params![name, name_key(name), opening_balance, id],
                )
                .map_err(map_write_error)?;
            if matched == 0 {
                return Err(Error::NotFound);
            }
            find(tx, id)
        })
    }

    /// Hides the account from new movements, keeping its history (R4). Idempotent.
    pub fn archive_account(&mut self, id: i64) -> Result<(), Error> {
        self.transaction(|tx| set_archived(tx, "accounts", id, true))
    }

    /// Restores an archived account (R20). Idempotent.
    pub fn unarchive_account(&mut self, id: i64) -> Result<(), Error> {
        self.transaction(|tx| set_archived(tx, "accounts", id, false))
    }

    /// Lists accounts ordered by name, ignoring letter case.
    pub fn list_accounts(&self, listing: Listing) -> Result<Vec<Account>, Error> {
        let filter = match listing {
            Listing::ActiveOnly => "WHERE archived = 0",
            Listing::All => "",
        };
        let mut stmt = self.connection().prepare(&format!(
            "SELECT {COLUMNS} FROM accounts {filter} ORDER BY name COLLATE NOCASE, id"
        ))?;
        let accounts = stmt
            .query_map([], from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(accounts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Database, Error, Listing};
    use tempfile::TempDir;

    fn open_temp() -> (TempDir, Database) {
        let dir = TempDir::new().unwrap();
        let db = Database::open(dir.path().join("contaman.db")).unwrap();
        (dir, db)
    }

    fn names(db: &Database, listing: Listing) -> Vec<String> {
        db.list_accounts(listing)
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect()
    }

    #[test]
    fn a_created_account_is_listed_with_a_trimmed_name_and_its_opening_balance() {
        let (_dir, mut db) = open_temp();

        let created = db.create_account("  Bank  ", 12_345).unwrap();

        assert_eq!(
            db.list_accounts(Listing::ActiveOnly).unwrap(),
            vec![Account {
                id: created.id,
                name: "Bank".to_string(),
                opening_balance: 12_345,
                archived: false,
            }]
        );
        assert_eq!(created.name, "Bank");
    }

    #[test]
    fn listing_is_ordered_by_name_ignoring_case() {
        let (_dir, mut db) = open_temp();
        db.create_account("savings", 0).unwrap();
        db.create_account("Cash", 0).unwrap();
        db.create_account("Bank", 0).unwrap();

        assert_eq!(names(&db, Listing::All), vec!["Bank", "Cash", "savings"]);
    }

    #[test]
    fn editing_changes_the_name_and_the_opening_balance() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Bank", 100).unwrap().id;

        let edited = db.edit_account(id, " Main bank ", -50).unwrap();

        assert_eq!(edited.name, "Main bank");
        assert_eq!(edited.opening_balance, -50);
        assert_eq!(db.list_accounts(Listing::All).unwrap(), vec![edited]);
    }

    #[test]
    fn an_account_can_be_renamed_changing_only_its_letter_case() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("bank", 0).unwrap().id;

        db.edit_account(id, "BANK", 0).unwrap();

        assert_eq!(names(&db, Listing::All), vec!["BANK"]);
    }

    #[test]
    fn editing_an_account_to_its_own_exact_name_succeeds() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Bank", 100).unwrap().id;

        let edited = db.edit_account(id, "Bank", 200).unwrap();

        assert_eq!(edited.name, "Bank");
        assert_eq!(edited.opening_balance, 200);
    }

    #[test]
    fn renaming_an_archived_account_keeps_it_archived_with_its_opening_balance() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Old", 700).unwrap().id;
        db.archive_account(id).unwrap();

        let edited = db.edit_account(id, "Older", 700).unwrap();

        assert!(edited.archived);
        assert_eq!(edited.opening_balance, 700);
        assert!(names(&db, Listing::ActiveOnly).is_empty());
        assert_eq!(names(&db, Listing::All), vec!["Older"]);
    }

    #[test]
    fn unarchiving_after_a_rejected_duplicate_create_leaves_a_single_account() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Cash", 0).unwrap().id;
        db.archive_account(id).unwrap();

        assert!(matches!(
            db.create_account("cash", 0),
            Err(Error::DuplicateName)
        ));
        db.unarchive_account(id).unwrap();

        assert_eq!(names(&db, Listing::All), vec!["Cash"]);
    }

    #[test]
    fn an_archived_account_leaves_the_active_list_but_stays_in_the_full_list() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Old", 700).unwrap().id;
        db.create_account("New", 0).unwrap();

        db.archive_account(id).unwrap();

        assert_eq!(names(&db, Listing::ActiveOnly), vec!["New"]);
        let all = db.list_accounts(Listing::All).unwrap();
        assert_eq!(all.len(), 2);
        let old = all.iter().find(|a| a.id == id).unwrap();
        assert!(old.archived);
        assert_eq!(old.opening_balance, 700);
    }

    #[test]
    fn an_unarchived_account_returns_to_the_active_list() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Old", 0).unwrap().id;
        db.archive_account(id).unwrap();

        db.unarchive_account(id).unwrap();

        assert_eq!(names(&db, Listing::ActiveOnly), vec!["Old"]);
    }

    #[test]
    fn archiving_and_unarchiving_are_idempotent() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Bank", 0).unwrap().id;

        db.unarchive_account(id).unwrap();
        assert_eq!(names(&db, Listing::ActiveOnly), vec!["Bank"]);

        db.archive_account(id).unwrap();
        db.archive_account(id).unwrap();
        assert!(names(&db, Listing::ActiveOnly).is_empty());
    }

    #[test]
    fn a_duplicate_name_is_rejected_ignoring_case_and_spaces_even_against_an_archived_account() {
        let (_dir, mut db) = open_temp();
        db.create_account("Bank", 100).unwrap();
        let archived = db.create_account("Cash", 0).unwrap().id;
        db.archive_account(archived).unwrap();
        let before = db.list_accounts(Listing::All).unwrap();

        for name in ["Bank", "bank", "  BANK  ", "cash"] {
            let result = db.create_account(name, 999);
            assert!(
                matches!(result, Err(Error::DuplicateName)),
                "{name:?} should be a duplicate"
            );
        }

        assert_eq!(db.list_accounts(Listing::All).unwrap(), before);
    }

    #[test]
    fn renaming_to_another_accounts_name_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        db.create_account("Bank", 0).unwrap();
        let id = db.create_account("Cash", 5).unwrap().id;
        let before = db.list_accounts(Listing::All).unwrap();

        let result = db.edit_account(id, " bank", 999);

        assert!(matches!(result, Err(Error::DuplicateName)));
        assert_eq!(db.list_accounts(Listing::All).unwrap(), before);
    }

    #[test]
    fn an_empty_or_blank_name_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Bank", 5).unwrap().id;
        let before = db.list_accounts(Listing::All).unwrap();

        for name in ["", "   ", "\t\n"] {
            assert!(matches!(db.create_account(name, 1), Err(Error::EmptyName)));
            assert!(matches!(
                db.edit_account(id, name, 1),
                Err(Error::EmptyName)
            ));
        }

        assert_eq!(db.list_accounts(Listing::All).unwrap(), before);
    }

    #[test]
    fn a_name_of_only_combining_marks_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Bank", 5).unwrap().id;
        let before = db.list_accounts(Listing::All).unwrap();

        for name in ["\u{0301}", " \u{0301}\u{0308} ", "\u{0303}"] {
            assert!(matches!(db.create_account(name, 1), Err(Error::EmptyName)));
            assert!(matches!(
                db.edit_account(id, name, 1),
                Err(Error::EmptyName)
            ));
        }

        assert_eq!(db.list_accounts(Listing::All).unwrap(), before);
    }

    #[test]
    fn an_unknown_account_id_is_not_found() {
        let (_dir, mut db) = open_temp();

        assert!(matches!(
            db.edit_account(42, "Bank", 0),
            Err(Error::NotFound)
        ));
        assert!(matches!(db.archive_account(42), Err(Error::NotFound)));
        assert!(matches!(db.unarchive_account(42), Err(Error::NotFound)));
        assert!(db.list_accounts(Listing::All).unwrap().is_empty());
    }

    #[test]
    fn an_account_name_differing_only_in_accents_or_case_is_a_duplicate() {
        let (_dir, mut db) = open_temp();
        db.create_account("Alimentación", 0).unwrap();

        for variant in [
            "Alimentacion",
            "alimentacion",
            "ALIMENTACIÓN",
            " alimentación ",
        ] {
            assert!(
                matches!(db.create_account(variant, 0), Err(Error::DuplicateName)),
                "{variant}"
            );
        }
        assert_eq!(names(&db, Listing::All), vec!["Alimentación"]);
    }

    #[test]
    fn an_archived_account_still_blocks_its_accent_variant() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Café", 0).unwrap().id;
        db.archive_account(id).unwrap();

        assert!(matches!(
            db.create_account("Cafe", 0),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn renaming_into_an_accent_variant_of_another_account_is_rejected() {
        let (_dir, mut db) = open_temp();
        db.create_account("Café", 0).unwrap();
        let id = db.create_account("Cash", 5).unwrap().id;
        let before = db.list_accounts(Listing::All).unwrap();

        let result = db.edit_account(id, "CAFE", 999);

        assert!(matches!(result, Err(Error::DuplicateName)));
        assert_eq!(db.list_accounts(Listing::All).unwrap(), before);
    }

    #[test]
    fn an_account_can_be_renamed_changing_only_its_accents_and_keeps_the_typed_name() {
        let (_dir, mut db) = open_temp();
        let id = db.create_account("Cafe", 0).unwrap().id;

        let edited = db.edit_account(id, "Café", 0).unwrap();

        assert_eq!(edited.name, "Café");
        assert_eq!(names(&db, Listing::All), vec!["Café"]);
        assert!(matches!(
            db.create_account("cafe", 0),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn an_account_name_with_enie_is_distinct_from_the_one_with_n() {
        let (_dir, mut db) = open_temp();
        db.create_account("Año", 0).unwrap();

        db.create_account("Ano", 0).unwrap();

        for variant in ["año", "AÑO"] {
            assert!(matches!(
                db.create_account(variant, 0),
                Err(Error::DuplicateName)
            ));
        }
        assert_eq!(names(&db, Listing::All).len(), 2);
    }

    #[test]
    fn an_account_name_with_a_diaeresis_collides_with_the_plain_one() {
        let (_dir, mut db) = open_temp();
        db.create_account("Pingüino", 0).unwrap();

        assert!(matches!(
            db.create_account("Pinguino", 0),
            Err(Error::DuplicateName)
        ));
    }
}
