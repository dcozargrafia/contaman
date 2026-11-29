import { beforeEach, expect, it, vi } from "vitest";
import contract from "./contract.json";
import {
  accountStatement,
  adjustBalance,
  ApiError,
  accountBalances,
  archiveAccount,
  archiveCategory,
  backupStatus,
  checkUpdate,
  chooseBackupFolder,
  createAccount,
  createCategory,
  createMovement,
  deleteMovement,
  editAccount,
  editCategory,
  editMovement,
  installUpdate,
  listAccounts,
  listBackups,
  listCategories,
  listMovements,
  monthlySummary,
  restoreBackup,
  unarchiveAccount,
  unarchiveCategory,
} from "./index";
import type {
  Account,
  AccountBalance,
  AccountStatement,
  AutomaticBackup,
  BackupInfo,
  BackupStatus,
  Category,
  Movement,
  MonthlySummary,
  UpdateInfo,
} from "./types";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

beforeEach(() => {
  invoke.mockReset();
  invoke.mockResolvedValue(null);
});

// The typed literals below are checked by tsc against the TypeScript types and compared
// with contract.json, which a Rust test checks against what the commands really send.
it("types match the JSON the Rust commands produce", () => {
  const account: Account = {
    id: 1,
    name: "Checking",
    openingBalance: 150000,
    archived: false,
  };
  const category: Category = {
    id: 2,
    name: "Groceries",
    kind: "expense",
    archived: true,
  };
  const gasto: Movement = {
    id: 10,
    date: "2026-03-14",
    amount: 2350,
    note: "weekly shop",
    kind: { type: "gasto", accountId: 1, categoryId: 2 },
  };
  const ingreso: Movement = {
    id: 11,
    date: "2026-03-01",
    amount: 200000,
    note: null,
    kind: { type: "ingreso", accountId: 1, categoryId: 3 },
  };
  const transferencia: Movement = {
    id: 12,
    date: "2026-03-02",
    amount: 5000,
    note: null,
    kind: {
      type: "transferencia",
      originAccountId: 1,
      destinationAccountId: 4,
    },
  };
  const ajuste: Movement = {
    id: 13,
    date: "2026-03-31",
    amount: -125,
    note: "found a coin",
    kind: { type: "ajuste", accountId: 1 },
  };
  const balance: AccountBalance = { accountId: 1, balance: 147650 };
  const summary: MonthlySummary = {
    income: 200000,
    expenses: 2350,
    net: 197650,
    adjustments: -125,
    categories: [
      { categoryId: 2, name: "Groceries", kind: "expense", total: 2350 },
      { categoryId: 3, name: "Salary", kind: "income", total: 200000 },
    ],
  };

  const statement: AccountStatement = {
    accountId: 1,
    openingBalance: 150000,
    lines: [
      {
        movement: transferencia,
        otherAccountId: 4,
        effect: -5000,
        balance: 145000,
      },
    ],
  };

  expect(statement).toEqual(contract.accountStatement);
  expect(account).toEqual(contract.account);
  expect(category).toEqual(contract.category);
  expect(gasto).toEqual(contract.movements.gasto);
  expect(ingreso).toEqual(contract.movements.ingreso);
  expect(transferencia).toEqual(contract.movements.transferencia);
  expect(ajuste).toEqual(contract.movements.ajuste);
  expect(balance).toEqual(contract.accountBalance);
  expect(summary).toEqual(contract.summary);
});

it("backup types match the JSON the Rust commands produce", () => {
  const info: BackupInfo = {
    fileName: "contaman-2026-03-14.db",
    date: "2026-03-14",
  };
  const status: BackupStatus = {
    folder: "/Users/me/Backups",
    backups: [info, { fileName: "contaman-2026-03-13.db", date: "2026-03-13" }],
    listError: null,
    lastAutomatic: { type: "created", backup: info },
  };
  const alreadyMade: AutomaticBackup = { type: "alreadyMade" };
  const failed: AutomaticBackup = {
    type: "failed",
    error: {
      code: "backup_io",
      message: "the backup folder could not be read or written",
    },
  };

  expect(info).toEqual(contract.backupInfo);
  expect(status).toEqual(contract.backupStatus);
  expect(alreadyMade).toEqual(contract.automaticBackup.alreadyMade);
  expect(failed).toEqual(contract.automaticBackup.failed);
});

it("sends the backup operations to their commands with camelCase keys", async () => {
  await backupStatus();
  await chooseBackupFolder();
  await listBackups();
  await restoreBackup("contaman-2026-03-14.db");

  expect(invoke.mock.calls).toEqual([
    ["backup_status", {}],
    ["choose_backup_folder", {}],
    ["list_backups", {}],
    ["restore_backup", { fileName: "contaman-2026-03-14.db" }],
  ]);
});

it("resolves to null when the user cancels the folder picker", async () => {
  invoke.mockResolvedValue(null);

  await expect(chooseBackupFolder()).resolves.toBeNull();
});

it("sends each operation to its command with camelCase argument keys", async () => {
  const gasto = {
    date: "2026-03-14",
    amount: 2350,
    note: null,
    kind: { type: "gasto", accountId: 1, categoryId: 2 },
  } as const;

  await listAccounts("all");
  await createAccount("Checking", 150000);
  await editAccount(1, "Main", 0);
  await archiveAccount(1);
  await unarchiveAccount(1);
  await listCategories("activeOnly", "income");
  await listCategories("all");
  await createCategory("Salary", "income");
  await editCategory(2, "Food");
  await archiveCategory(2);
  await unarchiveCategory(2);
  await listMovements();
  await createMovement(gasto);
  await editMovement(10, gasto);
  await deleteMovement(10);
  await accountBalances();
  await adjustBalance(1, 9900, "2026-03-31", "recount");
  await adjustBalance(1, 9900, "2026-03-31");
  await monthlySummary(2026, 3);
  await accountStatement(1);

  expect(invoke.mock.calls).toEqual([
    ["list_accounts", { listing: "all" }],
    ["create_account", { name: "Checking", openingBalance: 150000 }],
    ["edit_account", { id: 1, name: "Main", openingBalance: 0 }],
    ["archive_account", { id: 1 }],
    ["unarchive_account", { id: 1 }],
    ["list_categories", { listing: "activeOnly", kind: "income" }],
    ["list_categories", { listing: "all", kind: null }],
    ["create_category", { name: "Salary", kind: "income" }],
    ["edit_category", { id: 2, name: "Food" }],
    ["archive_category", { id: 2 }],
    ["unarchive_category", { id: 2 }],
    ["list_movements", {}],
    ["create_movement", { data: gasto }],
    ["edit_movement", { id: 10, data: gasto }],
    ["delete_movement", { id: 10 }],
    ["account_balances", {}],
    [
      "adjust_balance",
      { accountId: 1, realBalance: 9900, date: "2026-03-31", note: "recount" },
    ],
    [
      "adjust_balance",
      { accountId: 1, realBalance: 9900, date: "2026-03-31", note: null },
    ],
    ["monthly_summary", { year: 2026, month: 3 }],
    ["account_statement", { accountId: 1 }],
  ]);
});

it("returns what the command returned", async () => {
  invoke.mockResolvedValue([contract.movements.gasto]);

  await expect(listMovements()).resolves.toEqual([contract.movements.gasto]);
});

it("returns null when an adjustment is not needed", async () => {
  invoke.mockResolvedValue(null);

  await expect(adjustBalance(1, 100, "2026-03-31")).resolves.toBeNull();
});

it("rejects with an ApiError carrying the stable code of the Rust error", async () => {
  invoke.mockRejectedValue(contract.error);

  const failure = createAccount("Checking", 0);

  await expect(failure).rejects.toBeInstanceOf(ApiError);
  await expect(failure).rejects.toMatchObject({
    code: "duplicate_name",
    message: "that name is already in use",
  });
});

it("rejects with code unknown when the failure is not a contaman error", async () => {
  invoke.mockRejectedValue("invalid args `year` for command `monthly_summary`");

  await expect(monthlySummary(2026, 3)).rejects.toMatchObject({
    code: "unknown",
    message: "invalid args `year` for command `monthly_summary`",
  });
});

it("update info matches the JSON the Rust command produces", async () => {
  const info: UpdateInfo = { version: "1.4.0", notes: "- Novedad de ejemplo" };
  expect(info).toEqual(contract.updateInfo);

  invoke.mockResolvedValue(contract.updateInfo);
  await expect(checkUpdate()).resolves.toEqual(info);
  expect(invoke).toHaveBeenCalledWith("check_update", {});
});

it("installs the update through its command", async () => {
  await installUpdate();

  expect(invoke).toHaveBeenCalledWith("install_update", {});
});
