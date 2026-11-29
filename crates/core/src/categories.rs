//! Categories: create, edit, archive, unarchive and list (R5, R6, R20, R21).

use rusqlite::{Row, Transaction};

use crate::common::{map_write_error, name_key, normalize_name, set_archived};
use crate::{Database, Error, Listing};

/// Whether a category classifies expenses or income (R5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryKind {
    Expense,
    Income,
}

impl CategoryKind {
    pub(crate) fn as_sql(self) -> &'static str {
        match self {
            CategoryKind::Expense => "expense",
            CategoryKind::Income => "income",
        }
    }
}

/// A stored category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub archived: bool,
}

const COLUMNS: &str = "id, name, kind, archived";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Category> {
    let kind: String = row.get(2)?;
    let kind = match kind.as_str() {
        "expense" => CategoryKind::Expense,
        "income" => CategoryKind::Income,
        _ => {
            return Err(rusqlite::Error::InvalidColumnType(
                2,
                "kind".to_string(),
                rusqlite::types::Type::Text,
            ));
        }
    };
    Ok(Category {
        id: row.get(0)?,
        name: row.get(1)?,
        kind,
        archived: row.get(3)?,
    })
}

fn find(tx: &Transaction<'_>, id: i64) -> Result<Category, Error> {
    Ok(tx.query_row(
        &format!("SELECT {COLUMNS} FROM categories WHERE id = ?1"),
        [id],
        from_row,
    )?)
}

impl Database {
    /// Creates an active category. The name is trimmed and must be non-empty and unique
    /// across both kinds, ignoring case and accents (R21).
    pub fn create_category(&mut self, name: &str, kind: CategoryKind) -> Result<Category, Error> {
        let name = normalize_name(name)?;
        self.transaction(|tx| {
            tx.execute(
                "INSERT INTO categories (name, name_key, kind) VALUES (?1, ?2, ?3)",
                rusqlite::params![name, name_key(name), kind.as_sql()],
            )
            .map_err(map_write_error)?;
            find(tx, tx.last_insert_rowid())
        })
    }

    /// Renames a category, archived or not. The kind cannot be edited: movements are
    /// validated against it (R18), so changing it would silently break existing ones.
    /// To reclassify, archive the category and create another.
    pub fn edit_category(&mut self, id: i64, name: &str) -> Result<Category, Error> {
        let name = normalize_name(name)?;
        self.transaction(|tx| {
            let matched = tx
                .execute(
                    "UPDATE categories SET name = ?1, name_key = ?2 WHERE id = ?3",
                    rusqlite::params![name, name_key(name), id],
                )
                .map_err(map_write_error)?;
            if matched == 0 {
                return Err(Error::NotFound);
            }
            find(tx, id)
        })
    }

    /// Hides the category from new movements, keeping its history (R6). Idempotent.
    pub fn archive_category(&mut self, id: i64) -> Result<(), Error> {
        self.transaction(|tx| set_archived(tx, "categories", id, true))
    }

    /// Restores an archived category (R20). Idempotent.
    pub fn unarchive_category(&mut self, id: i64) -> Result<(), Error> {
        self.transaction(|tx| set_archived(tx, "categories", id, false))
    }

    /// Lists categories ordered by name (ignoring letter case), optionally of one kind.
    pub fn list_categories(
        &self,
        listing: Listing,
        kind: Option<CategoryKind>,
    ) -> Result<Vec<Category>, Error> {
        let mut stmt = self.connection().prepare(&format!(
            "SELECT {COLUMNS} FROM categories
             WHERE (?1 OR archived = 0) AND (?2 IS NULL OR kind = ?2)
             ORDER BY name COLLATE NOCASE, id"
        ))?;
        let include_archived = listing == Listing::All;
        let categories = stmt
            .query_map(
                rusqlite::params![include_archived, kind.map(CategoryKind::as_sql)],
                from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(categories)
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

    fn names(db: &Database, listing: Listing, kind: Option<CategoryKind>) -> Vec<String> {
        db.list_categories(listing, kind)
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect()
    }

    #[test]
    fn a_created_category_is_listed_with_a_trimmed_name_and_its_kind() {
        let (_dir, mut db) = open_temp();

        let created = db
            .create_category("  Food ", CategoryKind::Expense)
            .unwrap();

        assert_eq!(
            db.list_categories(Listing::ActiveOnly, None).unwrap(),
            vec![Category {
                id: created.id,
                name: "Food".to_string(),
                kind: CategoryKind::Expense,
                archived: false,
            }]
        );
    }

    #[test]
    fn listing_can_be_filtered_by_kind() {
        let (_dir, mut db) = open_temp();
        db.create_category("Salary", CategoryKind::Income).unwrap();
        db.create_category("Food", CategoryKind::Expense).unwrap();
        db.create_category("Rent", CategoryKind::Expense).unwrap();

        assert_eq!(
            names(&db, Listing::All, Some(CategoryKind::Expense)),
            vec!["Food", "Rent"]
        );
        assert_eq!(
            names(&db, Listing::All, Some(CategoryKind::Income)),
            vec!["Salary"]
        );
        assert_eq!(
            names(&db, Listing::All, None),
            vec!["Food", "Rent", "Salary"]
        );
    }

    #[test]
    fn editing_changes_the_name_and_keeps_the_kind() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;

        let edited = db.edit_category(id, " Groceries ").unwrap();

        assert_eq!(edited.name, "Groceries");
        assert_eq!(edited.kind, CategoryKind::Expense);
        assert_eq!(
            db.list_categories(Listing::All, None).unwrap(),
            vec![edited]
        );
    }

    #[test]
    fn a_category_can_be_renamed_changing_only_its_letter_case() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("food", CategoryKind::Expense)
            .unwrap()
            .id;

        db.edit_category(id, "FOOD").unwrap();

        assert_eq!(names(&db, Listing::All, None), vec!["FOOD"]);
    }

    #[test]
    fn editing_a_category_to_its_own_exact_name_succeeds() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;

        let edited = db.edit_category(id, "Food").unwrap();

        assert_eq!(edited.name, "Food");
    }

    #[test]
    fn unarchiving_after_a_rejected_duplicate_create_leaves_a_single_category() {
        let (_dir, mut db) = open_temp();
        let id = db.create_category("Cash", CategoryKind::Income).unwrap().id;
        db.archive_category(id).unwrap();

        assert!(matches!(
            db.create_category("cash", CategoryKind::Income),
            Err(Error::DuplicateName)
        ));
        db.unarchive_category(id).unwrap();

        assert_eq!(names(&db, Listing::All, None), vec!["Cash"]);
    }

    #[test]
    fn an_archived_category_leaves_the_active_list_but_stays_in_the_full_list() {
        let (_dir, mut db) = open_temp();
        let id = db.create_category("Old", CategoryKind::Income).unwrap().id;
        db.create_category("New", CategoryKind::Income).unwrap();

        db.archive_category(id).unwrap();

        assert_eq!(names(&db, Listing::ActiveOnly, None), vec!["New"]);
        let all = db.list_categories(Listing::All, None).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().find(|c| c.id == id).unwrap().archived);
    }

    #[test]
    fn an_unarchived_category_returns_to_the_active_list() {
        let (_dir, mut db) = open_temp();
        let id = db.create_category("Old", CategoryKind::Expense).unwrap().id;
        db.archive_category(id).unwrap();

        db.unarchive_category(id).unwrap();

        assert_eq!(names(&db, Listing::ActiveOnly, None), vec!["Old"]);
    }

    #[test]
    fn archiving_and_unarchiving_are_idempotent() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;

        db.unarchive_category(id).unwrap();
        assert_eq!(names(&db, Listing::ActiveOnly, None), vec!["Food"]);

        db.archive_category(id).unwrap();
        db.archive_category(id).unwrap();
        assert!(names(&db, Listing::ActiveOnly, None).is_empty());
    }

    #[test]
    fn a_duplicate_name_is_rejected_whatever_the_kind_case_spaces_or_archived_state() {
        let (_dir, mut db) = open_temp();
        db.create_category("Food", CategoryKind::Expense).unwrap();
        let archived = db
            .create_category("Gifts", CategoryKind::Income)
            .unwrap()
            .id;
        db.archive_category(archived).unwrap();
        let before = db.list_categories(Listing::All, None).unwrap();

        for (name, kind) in [
            ("Food", CategoryKind::Expense),
            ("  FOOD ", CategoryKind::Expense),
            ("food", CategoryKind::Income),
            ("gifts", CategoryKind::Income),
        ] {
            let result = db.create_category(name, kind);
            assert!(
                matches!(result, Err(Error::DuplicateName)),
                "{name:?} should be a duplicate"
            );
        }

        assert_eq!(db.list_categories(Listing::All, None).unwrap(), before);
    }

    #[test]
    fn renaming_to_another_categorys_name_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        db.create_category("Food", CategoryKind::Expense).unwrap();
        let id = db
            .create_category("Rent", CategoryKind::Expense)
            .unwrap()
            .id;
        let before = db.list_categories(Listing::All, None).unwrap();

        let result = db.edit_category(id, "food");

        assert!(matches!(result, Err(Error::DuplicateName)));
        assert_eq!(db.list_categories(Listing::All, None).unwrap(), before);
    }

    #[test]
    fn an_empty_or_blank_name_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;
        let before = db.list_categories(Listing::All, None).unwrap();

        for name in ["", "   ", "\t\n"] {
            assert!(matches!(
                db.create_category(name, CategoryKind::Income),
                Err(Error::EmptyName)
            ));
            assert!(matches!(db.edit_category(id, name), Err(Error::EmptyName)));
        }

        assert_eq!(db.list_categories(Listing::All, None).unwrap(), before);
    }

    #[test]
    fn a_name_of_only_combining_marks_is_rejected_and_changes_nothing() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Food", CategoryKind::Expense)
            .unwrap()
            .id;
        let before = db.list_categories(Listing::All, None).unwrap();

        for name in ["\u{0301}", " \u{0301}\u{0308} ", "\u{0303}"] {
            assert!(matches!(
                db.create_category(name, CategoryKind::Income),
                Err(Error::EmptyName)
            ));
            assert!(matches!(db.edit_category(id, name), Err(Error::EmptyName)));
        }

        assert_eq!(db.list_categories(Listing::All, None).unwrap(), before);
    }

    #[test]
    fn an_unknown_category_id_is_not_found() {
        let (_dir, mut db) = open_temp();

        assert!(matches!(db.edit_category(42, "Food"), Err(Error::NotFound)));
        assert!(matches!(db.archive_category(42), Err(Error::NotFound)));
        assert!(matches!(db.unarchive_category(42), Err(Error::NotFound)));
        assert!(db.list_categories(Listing::All, None).unwrap().is_empty());
    }

    #[test]
    fn a_category_name_differing_only_in_accents_or_case_is_a_duplicate_across_kinds() {
        let (_dir, mut db) = open_temp();
        db.create_category("Alimentación", CategoryKind::Expense)
            .unwrap();

        for variant in ["Alimentacion", "alimentacion", "ALIMENTACIÓN"] {
            for kind in [CategoryKind::Expense, CategoryKind::Income] {
                assert!(
                    matches!(db.create_category(variant, kind), Err(Error::DuplicateName)),
                    "{variant}"
                );
            }
        }
        assert_eq!(names(&db, Listing::All, None), vec!["Alimentación"]);
    }

    #[test]
    fn an_archived_category_still_blocks_its_accent_variant() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Café", CategoryKind::Expense)
            .unwrap()
            .id;
        db.archive_category(id).unwrap();

        assert!(matches!(
            db.create_category("Cafe", CategoryKind::Expense),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn renaming_into_an_accent_variant_of_another_category_is_rejected() {
        let (_dir, mut db) = open_temp();
        db.create_category("Café", CategoryKind::Expense).unwrap();
        let id = db
            .create_category("Salary", CategoryKind::Income)
            .unwrap()
            .id;

        let result = db.edit_category(id, "CAFE");

        assert!(matches!(result, Err(Error::DuplicateName)));
        assert_eq!(
            names(&db, Listing::All, Some(CategoryKind::Income)),
            vec!["Salary"]
        );
    }

    #[test]
    fn a_category_can_be_renamed_changing_only_its_accents_and_keeps_the_typed_name() {
        let (_dir, mut db) = open_temp();
        let id = db
            .create_category("Cafe", CategoryKind::Expense)
            .unwrap()
            .id;

        let edited = db.edit_category(id, "Café").unwrap();

        assert_eq!(edited.name, "Café");
        assert!(matches!(
            db.create_category("cafe", CategoryKind::Expense),
            Err(Error::DuplicateName)
        ));
    }

    #[test]
    fn a_category_name_with_enie_is_distinct_from_the_one_with_n() {
        let (_dir, mut db) = open_temp();
        db.create_category("Año", CategoryKind::Expense).unwrap();

        db.create_category("Ano", CategoryKind::Expense).unwrap();

        for variant in ["año", "AÑO"] {
            assert!(matches!(
                db.create_category(variant, CategoryKind::Expense),
                Err(Error::DuplicateName)
            ));
        }
        assert_eq!(names(&db, Listing::All, None).len(), 2);
    }

    #[test]
    fn a_category_name_with_a_diaeresis_collides_with_the_plain_one() {
        let (_dir, mut db) = open_temp();
        db.create_category("Pingüino", CategoryKind::Expense)
            .unwrap();

        assert!(matches!(
            db.create_category("Pinguino", CategoryKind::Income),
            Err(Error::DuplicateName)
        ));
    }
}
