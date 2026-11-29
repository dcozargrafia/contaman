// The only place the UI talks to the Rust core: one typed wrapper per Tauri command.
// Tauri turns the camelCase keys of the arguments into the snake_case parameters of the
// Rust command.

import { invoke } from "@tauri-apps/api/core";
import type {
  Account,
  AccountBalance,
  AccountStatement,
  ApiErrorCode,
  BackupInfo,
  BackupStatus,
  Category,
  CategoryKind,
  Listing,
  Movement,
  MovementInput,
  MonthlySummary,
  UpdateInfo,
} from "./types";

export type * from "./types";

/** A failed command: `code` is stable and meant for the UI, `message` is for display. */
export class ApiError extends Error {
  readonly code: ApiErrorCode;

  constructor(code: ApiErrorCode, message: string, options?: ErrorOptions) {
    super(message, options);
    this.name = "ApiError";
    this.code = code;
  }
}

function isErrorPayload(
  value: unknown,
): value is { code: ApiErrorCode; message: string } {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    typeof value.code === "string" &&
    "message" in value &&
    typeof value.message === "string"
  );
}

async function call<T>(
  command: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    if (isErrorPayload(cause)) {
      throw new ApiError(cause.code, cause.message, { cause });
    }
    // Tauri itself rejects with a string, e.g. when the arguments do not deserialize.
    throw new ApiError("unknown", String(cause), { cause });
  }
}

export const listAccounts = (listing: Listing) =>
  call<Account[]>("list_accounts", { listing });

export const createAccount = (name: string, openingBalance: number) =>
  call<Account>("create_account", { name, openingBalance });

export const editAccount = (id: number, name: string, openingBalance: number) =>
  call<Account>("edit_account", { id, name, openingBalance });

export const archiveAccount = (id: number) =>
  call<void>("archive_account", { id });

export const unarchiveAccount = (id: number) =>
  call<void>("unarchive_account", { id });

export const listCategories = (listing: Listing, kind?: CategoryKind) =>
  call<Category[]>("list_categories", { listing, kind: kind ?? null });

export const createCategory = (name: string, kind: CategoryKind) =>
  call<Category>("create_category", { name, kind });

export const editCategory = (id: number, name: string) =>
  call<Category>("edit_category", { id, name });

export const archiveCategory = (id: number) =>
  call<void>("archive_category", { id });

export const unarchiveCategory = (id: number) =>
  call<void>("unarchive_category", { id });

export const listMovements = () => call<Movement[]>("list_movements");

export const createMovement = (data: MovementInput) =>
  call<Movement>("create_movement", { data });

export const editMovement = (id: number, data: MovementInput) =>
  call<Movement>("edit_movement", { id, data });

export const deleteMovement = (id: number) =>
  call<void>("delete_movement", { id });

export const accountBalances = () => call<AccountBalance[]>("account_balances");

/** Resolves to `null` when the real balance already matches: nothing to adjust. */
export const adjustBalance = (
  accountId: number,
  realBalance: number,
  date: string,
  note?: string,
) =>
  call<Movement | null>("adjust_balance", {
    accountId,
    realBalance,
    date,
    note: note ?? null,
  });

export const monthlySummary = (year: number, month: number) =>
  call<MonthlySummary>("monthly_summary", { year, month });

export const accountStatement = (accountId: number) =>
  call<AccountStatement>("account_statement", { accountId });

export const backupStatus = () => call<BackupStatus>("backup_status");

/** Opens the native folder picker; resolves to `null` when the user cancels. */
export const chooseBackupFolder = () =>
  call<BackupStatus | null>("choose_backup_folder");

export const listBackups = () => call<BackupInfo[]>("list_backups");

/** Resolves to the copy of the current data that was saved before the restore. */
export const restoreBackup = (fileName: string) =>
  call<BackupInfo>("restore_backup", { fileName });

/** Opens the native save dialog and writes `text`; resolves to the saved path, or `null` when cancelled. */
export const exportCsv = (text: string) =>
  call<string | null>("export_csv", { text });

/** Asks GitHub Releases for a newer version; resolves to `null` when there is none. Installs nothing. */
export const checkUpdate = () => call<UpdateInfo | null>("check_update");

/** Downloads and installs the update the last check found, then restarts the app. */
export const installUpdate = () => call<void>("install_update");
