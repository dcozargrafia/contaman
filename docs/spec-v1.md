# contaman — v1 Specification

## 1. Overview

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app).

- **Stack:** Tauri 2 + React + TypeScript + SQLite.
- **User:** a single user (Dani). No login in v1.
- **v1 scope:** accounts, editable categories, movements, and a monthly/category summary.

## 2. Goals and non-goals

### Goals

- Serve both as a learning project and as a tool for real daily use.
- Track balances per account and spending/income per category per month.

### Non-goals (v1)

- Login or any multi-user support.
- Multiple currencies (EUR only).
- Budgets per category.
- Bank CSV import.
- MCP server (planned for v1.3, see Roadmap).

## 3. Domain model

### Account

- Name.
- Opening balance (integer cents, EUR).
- Archived flag.
- Current balance is derived (see R12), not stored.

### Category

- Name (editable by Dani).
- Type: `expense` or `income`.
- Archived flag.

### Movement

Common fields: date, amount (integer cents, EUR), optional note. The amount is always positive for `gasto`, `ingreso` and `transferencia`; only `ajuste` has a signed amount (see R17).

| Type (shown to the user) | English gloss | Fields |
| --- | --- | --- |
| `gasto` | expense | date, amount, account, category, optional note |
| `ingreso` | income | date, amount, account, category, optional note |
| `transferencia` | transfer | date, amount, origin account, destination account, optional note. No category. |
| `ajuste` | adjustment | date, account, signed amount (derived, see R8), optional note. No category. |

## 4. Business rules

**Money**

- **R1.** The only currency is EUR.
- **R2.** Amounts are stored as integer cents, never as floating-point numbers.

**Accounts**

- **R3.** Multiple accounts are allowed; each has an opening balance.
- **R4.** Accounts are never hard-deleted; they are archived. Archived accounts are hidden when creating new movements; their history is kept. Archived accounts can be unarchived (see R20).
- **R20.** Archived accounts and categories can be unarchived (restored).
- **R21.** Account names are unique, and category names are unique (across both kinds), ignoring letter case and accents (tildes and diaeresis; "ñ" is a different letter from "n", so "Año" and "Ano" can coexist): "Alimentación", "alimentacion" and "ALIMENTACIÓN" are the same name. The name is stored as typed. Archived accounts and categories count, so unarchiving never creates a duplicate.

**Backups**

- **R22.** Backups are automatic. When the app starts, it makes a backup if a backup folder is chosen and no backup was made yet on the current calendar day (local date). There is at most one automatic backup per day, and no manual step is needed.
- **R23.** The user chooses the backup folder (for example iCloud Drive or an external disk). The chosen folder is stored outside the database, so restoring a backup never changes it.
- **R24.** contaman keeps the 7 most recent backups it made in the backup folder and deletes older ones. It never deletes any other file in that folder.
- **R25.** While no backup folder is chosen, the app shows a fixed warning until one is chosen, and no backup is made.
- **R26.** Restore is a user action: the user chooses a backup and confirms. Before replacing the current database, the app saves a backup of it.
- **R27.** A backup is a consistent copy of the database made while the app is open (SQLite online backup), never a raw copy of the database file.

**Categories**

- **R5.** Categories are editable by Dani and each is typed as expense or income.
- **R6.** Categories are never hard-deleted; they are archived. Archived categories are hidden when creating new movements; their history is kept. Archived categories can be unarchived (see R20).
- **R18.** A `gasto` only accepts categories of type expense; an `ingreso` only accepts categories of type income.

**Movements**

- **R7.** Movement types are `gasto`, `ingreso`, `transferencia`, `ajuste`. Transfers and adjustments have no category.
- **R8.** Adjustment: Dani enters the real current balance of an account; the app creates an `ajuste` movement whose signed amount is the real balance minus the computed balance.
- **R9.** Transfer: origin and destination must be different accounts, and the amount must be positive.
- **R10.** Movements can be edited and deleted, except `ajuste`, which cannot be edited (see R19). Deleting a movement is a permanent delete (movements are not archived).
- **R17.** Amounts of `gasto` and `ingreso` are stored as positive integer cents; the movement type gives the sign (`gasto` subtracts, `ingreso` adds), as with `transferencia`. Only `ajuste` has a signed amount.
- **R19.** An `ajuste` cannot be edited. To correct it, Dani deletes it and creates a new one by entering the real balance again.

**Balances**

- **R11.** A transfer changes both account balances: it decreases the origin and increases the destination.
- **R12.** Account balance = opening balance + effect of all its movements: income +, expense −, transfer − on origin and + on destination, adjustment signed.

**Monthly summary**

- **R13.** For a selected month, the summary shows: total income, total expenses, net (income − expenses), a separate "ajustes" line, and a per-category breakdown of totals.
- **R14.** Transfers are excluded from the summary.
- **R15.** Adjustments appear only in the separate "ajustes" line and are never counted as income or expense.
- **R16.** Current account balances are shown in the accounts view, not in the monthly summary.

## 5. Screens / views (functional level)

- **Accounts view:** list of accounts with their current balances; create, edit, archive, and unarchive accounts. Account editing is confirmed.
- **Categories management:** create, edit, archive, and unarchive categories.
- **Movements list:** list of movements with create, edit, and delete.
- **Monthly summary:** summary for a selected month as described in R13–R15.
- **Copias (backups) view:** choose the backup folder, see the available backups, and restore one after confirming (R23, R26). While no folder is chosen, the fixed warning of R25 is visible in the app.

No further UI details are specified in v1.

## 6. Architecture constraints (v1)

- Domain rules and data access live in a core layer independent of the React UI, so the v1.3 MCP process can reuse it.
- Two processes are expected to use the same SQLite file later: use WAL mode and transactions.
- The core layer is a Rust crate (working name `core`) using `rusqlite`; the Tauri app exposes it to the React UI through typed Tauri commands, and the v1.3 MCP server will be a separate Rust binary reusing the same crate.

## 7. Key decisions

- **Tauri over GPUI:** GPUI is pre-1.0, has sparse documentation, and is all-Rust; Tauri allows a React/TypeScript UI.
- **Transfers as their own type:** modeling a transfer as an income plus an expense would inflate the summary.
- **Integer cents:** avoids floating-point errors (e.g. 0.1 + 0.2).
- **MCP deferred to v1.3:** domain rules will still change during v1, and the MCP server should come after data safety (v1.1) and the Movimientos filters (v1.2) that the agent will also use.
- **Core layer in Rust:** one implementation of the rules and one SQLite driver for both processes; real transactions (`tauri-plugin-sql` uses a connection pool and does not reliably support BEGIN/COMMIT, see tauri-apps/plugins-workspace#886); domain rules testable with `cargo test` without the UI; Tauri already requires Rust. The v1.3 MCP server will use the official Rust MCP SDK (`rmcp`). Trade-off accepted: Dani learns Rust for the core.
- **No login in v1:** in a local app, a login without database encryption protects nothing (the file is readable with `sqlite3`); real protection would require SQLCipher, and preparing for multi-user now would be YAGNI.

## 8. Roadmap

### v1.1 — Data safety

- **Automatic backups:** the app makes them by itself (no manual step) to a folder the user chooses (e.g. iCloud Drive or an external disk), so they survive a disk failure. Restore is a user action.
- **Missing database tests:** foreign keys stay on after `transaction()`; a failing migration rolls back.
- **Unique names ignoring accents:** `NOCASE` folded ASCII only, so "Alimentación" and "Alimentacion" counted as different (R21). Done with an index migration over a stored normalized key; existing duplicates are renamed with a " (2)" suffix.
- **CI on GitHub Actions:** runs the repository checks (`pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm test`; `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`).

### v1.2 — Daily use

- **Filters and search in Movimientos:** by month, account, category and text.
- **Quick entry and keyboard shortcuts.**
- **Account statement:** one account's movements with a running balance.
- **Packaging:** installable macOS app (.dmg, icon), unsigned (macOS warns on first open; no paid Apple Developer account).

### v1.3 — MCP server

Moved from v1.1: it should come after data safety and the filters the agent will also use.

- Built on the same core with the official Rust SDK `rmcp`.
- Permissions: the agent can read, create, edit and delete.
- Deleting movements and archiving accounts or categories always require human confirmation via MCP elicitation (spec 2025-06-18; `rmcp` feature `elicitation`).
- If the client does not declare the elicitation capability, those actions are rejected; the user performs them in the app.

### v1.4 — Planning

- **Recurring movements:** the app proposes them and the user creates them (never created automatically).
- **Budgets per category.**
- **Trends over time and a yearly summary.**

### v2 — Larger model changes

- **Tags:** independent of categories; a movement can have zero or more tags. Totals per tag are a separate view and do not add up to the month total.
- **Bank CSV import:** deceptively hard (per-bank formats, deduplication, categorization).
- **Database encryption and app lock:** SQLCipher; see the "No login in v1" key decision.
- **End-to-end tests of the app.**

### Out of scope

- Multiple currencies.
- Login (deferred, see Key decisions).

## 9. Open decisions

None at the moment.

Resolved: **MCP permissions** (read, create, edit and delete, with human confirmation for destructive actions) are decided in §8, v1.3.
