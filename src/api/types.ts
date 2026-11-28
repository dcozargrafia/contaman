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
  | "startup_failed"
  | "internal"
  // Not sent by Rust: the failure did not come from a contaman command.
  | "unknown";
