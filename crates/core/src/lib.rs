//! Domain rules and data access for contaman, independent of Tauri and React.

mod accounts;
mod backups;
mod balances;
mod categories;
mod common;
mod database;
mod movements;
mod premigration;
mod seed;
mod statement;
mod summary;

pub use accounts::Account;
pub use backups::{BackupInfo, list_backups};
pub use balances::AccountBalance;
pub use categories::{Category, CategoryKind};
pub use common::Listing;
pub use database::{Database, Error};
pub use movements::{Movement, MovementData, MovementKind};
pub use seed::{SeedError, Seeded, dev_data_dir, seed};
pub use statement::{AccountStatement, StatementLine};
pub use summary::{CategoryTotal, MonthlySummary};

/// Name of the application, shared by every process that embeds the core.
pub fn app_name() -> &'static str {
    "contaman"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_name_is_contaman() {
        assert_eq!(app_name(), "contaman");
    }
}
