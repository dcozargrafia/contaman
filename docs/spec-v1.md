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
- MCP server (planned for v1.1, see Roadmap).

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
- **R21.** Account names are unique, and category names are unique. Archived accounts and categories count, so unarchiving never creates a duplicate.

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

No further UI details are specified in v1.

## 6. Architecture constraints (v1)

- Domain rules and data access live in a core layer independent of the React UI, so the v1.1 MCP process can reuse it.
- Two processes are expected to use the same SQLite file later: use WAL mode and transactions.
- The core layer is a Rust crate (working name `core`) using `rusqlite`; the Tauri app exposes it to the React UI through typed Tauri commands, and the v1.1 MCP server will be a separate Rust binary reusing the same crate.

## 7. Key decisions

- **Tauri over GPUI:** GPUI is pre-1.0, has sparse documentation, and is all-Rust; Tauri allows a React/TypeScript UI.
- **Transfers as their own type:** modeling a transfer as an income plus an expense would inflate the summary.
- **Integer cents:** avoids floating-point errors (e.g. 0.1 + 0.2).
- **MCP deferred to v1.1:** domain rules will still change during v1.
- **Core layer in Rust:** one implementation of the rules and one SQLite driver for both processes; real transactions (`tauri-plugin-sql` uses a connection pool and does not reliably support BEGIN/COMMIT, see tauri-apps/plugins-workspace#886); domain rules testable with `cargo test` without the UI; Tauri already requires Rust. The v1.1 MCP server will use the official Rust MCP SDK (`rmcp`). Trade-off accepted: Dani learns Rust for the core.
- **No login in v1:** in a local app, a login without database encryption protects nothing (the file is readable with `sqlite3`); real protection would require SQLCipher, and preparing for multi-user now would be YAGNI.

## 8. Roadmap

- **v1.1 (right after v1):** MCP server so an AI agent can operate contaman, built on the same domain layer. Likely read + create only, no edit/delete; to be decided then.
- **Later:** budgets per category; bank CSV import (deceptively hard: per-bank formats, deduplication, categorization).
- **Out of scope:** multiple currencies; login (deferred, see Key decisions).

## 9. Open decisions

1. **v1.1 MCP permissions:** read + create only, or more (edit/delete). To be decided when v1.1 starts.
