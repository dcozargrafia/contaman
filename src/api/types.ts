// TypeScript mirror of the JSON the Tauri commands send and receive (see
// src-tauri/src/dto.rs). Amounts are integer cents (R2), dates are `YYYY-MM-DD`.
// contract.json pins both sides to the same shapes: keep the three in sync.

/** Which accounts or categories a list contains: active ones only, or archived too. */
export type Listing = "activeOnly" | "all";

export type CategoryKind = "expense" | "income";

export interface Account {
  id: number;
  name: string;
  openingBalance: number;
  archived: boolean;
}

export interface Category {
  id: number;
  name: string;
  kind: CategoryKind;
  archived: boolean;
}

export type MovementKind =
  | { type: "gasto"; accountId: number; categoryId: number }
  | { type: "ingreso"; accountId: number; categoryId: number }
  | {
      type: "transferencia";
      originAccountId: number;
      destinationAccountId: number;
    }
  | { type: "ajuste"; accountId: number };

/** The fields Dani provides. An `ajuste` is never created or edited this way (R19). */
export interface MovementInput {
  date: string;
  /** Positive cents; the kind gives the sign (R17). */
  amount: number;
  note: string | null;
  kind: Exclude<MovementKind, { type: "ajuste" }>;
}

/** A stored movement; only an `ajuste` has a negative amount. */
export interface Movement {
  id: number;
  date: string;
  amount: number;
  note: string | null;
  kind: MovementKind;
}

export interface AccountBalance {
  accountId: number;
  balance: number;
}

/** One movement as seen from the statement's account (R28–R30). */
export interface StatementLine {
  movement: Movement;
  /** For a transferencia, the account on the other side; `null` otherwise. */
  otherAccountId: number | null;
  /** Signed cents the movement adds to this account. */
  effect: number;
  /** The account balance right after this line. */
  balance: number;
}

export interface AccountStatement {
  accountId: number;
  openingBalance: number;
  /** Oldest first. */
  lines: StatementLine[];
}

export interface CategoryTotal {
  categoryId: number;
  name: string;
  kind: CategoryKind;
  total: number;
}

export interface MonthlySummary {
  income: number;
  expenses: number;
  net: number;
  adjustments: number;
  categories: CategoryTotal[];
}

export interface BackupInfo {
  /** Name inside the backup folder; pass it to `restoreBackup`. */
  fileName: string;
  /** Local date (`YYYY-MM-DD`) the backup was made for. */
  date: string;
}

/** What the backup made at startup (or right after choosing a folder) came to. */
export type AutomaticBackup =
  | { type: "created"; backup: BackupInfo }
  /** Today's backup already existed, so none was made. */
  | { type: "alreadyMade" }
  | { type: "failed"; error: { code: ApiErrorCode; message: string } };

export interface BackupStatus {
  /** `null` until the user chooses a folder. */
  folder: string | null;
  /** Newest first; empty when the folder cannot be read (see `listError`). */
  backups: BackupInfo[];
  listError: { code: ApiErrorCode; message: string } | null;
  /** `null` when no automatic backup was attempted in this run. */
  lastAutomatic: AutomaticBackup | null;
}

/** A newer version found by the update check. */
export interface UpdateInfo {
  version: string;
  /** Release notes; `null` when the release has none. */
  notes: string | null;
}

/** Stable machine codes of a failed command; the UI maps them to messages. */
export type ApiErrorCode =
  | "database"
  | "unsupported_schema_version"
  | "empty_name"
  | "duplicate_name"
  | "not_found"
  | "invalid_amount"
  | "invalid_date"
  | "wrong_category_kind"
  | "same_account"
  | "archived"
  | "adjustment_not_editable"
  | "adjustment_not_allowed"
  | "invalid_month"
  | "amount_out_of_range"
  | "invalid_backup"
  | "backup_io"
  | "no_backup_folder"
  | "settings_io"
  | "export_io"
  | "update_check"
  | "update_install"
  | "premigration_backup"
  | "migration_failed"
  | "startup_failed"
  | "internal"
  // Not sent by Rust: the failure did not come from a contaman command.
  | "unknown";
