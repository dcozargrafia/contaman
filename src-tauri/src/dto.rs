//! The JSON shapes of the commands. They mirror the core types field by field so the core
//! stays free of serde and of the UI's naming; src/api/types.ts is the TypeScript side and
//! src/api/contract.json pins both to the same JSON.

use contaman_core as core;
use serde::{Deserialize, Serialize};

use crate::error::ApiError;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Listing {
    ActiveOnly,
    All,
}

impl From<Listing> for core::Listing {
    fn from(listing: Listing) -> Self {
        match listing {
            Listing::ActiveOnly => core::Listing::ActiveOnly,
            Listing::All => core::Listing::All,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    Expense,
    Income,
}

impl From<CategoryKind> for core::CategoryKind {
    fn from(kind: CategoryKind) -> Self {
        match kind {
            CategoryKind::Expense => core::CategoryKind::Expense,
            CategoryKind::Income => core::CategoryKind::Income,
        }
    }
}

impl From<core::CategoryKind> for CategoryKind {
    fn from(kind: core::CategoryKind) -> Self {
        match kind {
            core::CategoryKind::Expense => CategoryKind::Expense,
            core::CategoryKind::Income => CategoryKind::Income,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub opening_balance: i64,
    pub archived: bool,
}

impl From<core::Account> for Account {
    fn from(account: core::Account) -> Self {
        Self {
            id: account.id,
            name: account.name,
            opening_balance: account.opening_balance,
            archived: account.archived,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub archived: bool,
}

impl From<core::Category> for Category {
    fn from(category: core::Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
            kind: category.kind.into(),
            archived: category.archived,
        }
    }
}

/// Tagged by `type`, with the Spanish names the UI shows (R7). An `ajuste` is accepted when
/// deserializing so the core, not this layer, rejects it with its own error (R19).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum MovementKind {
    Gasto {
        account_id: i64,
        category_id: i64,
    },
    Ingreso {
        account_id: i64,
        category_id: i64,
    },
    Transferencia {
        origin_account_id: i64,
        destination_account_id: i64,
    },
    Ajuste {
        account_id: i64,
    },
}

impl From<MovementKind> for core::MovementKind {
    fn from(kind: MovementKind) -> Self {
        match kind {
            MovementKind::Gasto {
                account_id,
                category_id,
            } => core::MovementKind::Gasto {
                account_id,
                category_id,
            },
            MovementKind::Ingreso {
                account_id,
                category_id,
            } => core::MovementKind::Ingreso {
                account_id,
                category_id,
            },
            MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            } => core::MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            },
            MovementKind::Ajuste { account_id } => core::MovementKind::Ajuste { account_id },
        }
    }
}

impl From<core::MovementKind> for MovementKind {
    fn from(kind: core::MovementKind) -> Self {
        match kind {
            core::MovementKind::Gasto {
                account_id,
                category_id,
            } => MovementKind::Gasto {
                account_id,
                category_id,
            },
            core::MovementKind::Ingreso {
                account_id,
                category_id,
            } => MovementKind::Ingreso {
                account_id,
                category_id,
            },
            core::MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            } => MovementKind::Transferencia {
                origin_account_id,
                destination_account_id,
            },
            core::MovementKind::Ajuste { account_id } => MovementKind::Ajuste { account_id },
        }
    }
}

/// The fields of a movement without its id: what the UI sends to create or edit one.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementData {
    pub date: String,
    pub amount: i64,
    pub note: Option<String>,
    pub kind: MovementKind,
}

impl From<MovementData> for core::MovementData {
    fn from(data: MovementData) -> Self {
        Self {
            date: data.date,
            amount: data.amount,
            note: data.note,
            kind: data.kind.into(),
        }
    }
}

impl From<core::MovementData> for MovementData {
    fn from(data: core::MovementData) -> Self {
        Self {
            date: data.date,
            amount: data.amount,
            note: data.note,
            kind: data.kind.into(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Movement {
    pub id: i64,
    #[serde(flatten)]
    pub data: MovementData,
}

impl From<core::Movement> for Movement {
    fn from(movement: core::Movement) -> Self {
        Self {
            id: movement.id,
            data: movement.data.into(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountBalance {
    pub account_id: i64,
    pub balance: i64,
}

impl From<core::AccountBalance> for AccountBalance {
    fn from(balance: core::AccountBalance) -> Self {
        Self {
            account_id: balance.account_id,
            balance: balance.balance,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementLine {
    pub movement: Movement,
    pub other_account_id: Option<i64>,
    pub effect: i64,
    pub balance: i64,
}

impl From<core::StatementLine> for StatementLine {
    fn from(line: core::StatementLine) -> Self {
        Self {
            movement: line.movement.into(),
            other_account_id: line.other_account_id,
            effect: line.effect,
            balance: line.balance,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatement {
    pub account_id: i64,
    pub opening_balance: i64,
    pub lines: Vec<StatementLine>,
}

impl From<core::AccountStatement> for AccountStatement {
    fn from(statement: core::AccountStatement) -> Self {
        Self {
            account_id: statement.account_id,
            opening_balance: statement.opening_balance,
            lines: statement.lines.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotal {
    pub category_id: i64,
    pub name: String,
    pub kind: CategoryKind,
    pub total: i64,
}

impl From<core::CategoryTotal> for CategoryTotal {
    fn from(total: core::CategoryTotal) -> Self {
        Self {
            category_id: total.category_id,
            name: total.name,
            kind: total.kind.into(),
            total: total.total,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MonthlySummary {
    pub income: i64,
    pub expenses: i64,
    pub net: i64,
    pub adjustments: i64,
    pub categories: Vec<CategoryTotal>,
}

impl From<core::MonthlySummary> for MonthlySummary {
    fn from(summary: core::MonthlySummary) -> Self {
        Self {
            income: summary.income,
            expenses: summary.expenses,
            net: summary.net,
            adjustments: summary.adjustments,
            categories: summary.categories.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub file_name: String,
    pub date: String,
}

impl From<core::BackupInfo> for BackupInfo {
    fn from(backup: core::BackupInfo) -> Self {
        Self {
            file_name: backup.file_name,
            date: backup.date,
        }
    }
}

/// What the backup made at startup (or right after choosing a folder) came to.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AutomaticBackup {
    Created {
        backup: BackupInfo,
    },
    /// Today's backup already existed, so none was made (R22).
    AlreadyMade,
    Failed {
        error: ApiError,
    },
}

/// Everything the Copias view needs in one call. `list_error` is set when the folder is
/// chosen but cannot be read (for example an unplugged disk), so the view can still show it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    pub folder: Option<String>,
    pub backups: Vec<BackupInfo>,
    pub list_error: Option<ApiError>,
    pub last_automatic: Option<AutomaticBackup>,
}

/// A newer version found by the update check (R47): what the notice shows.
#[derive(Debug, Serialize)]
pub struct UpdateInfo {
    pub version: String,
    /// The release notes, `null` when the release has none.
    pub notes: Option<String>,
}
