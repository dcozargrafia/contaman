# AGENTS.md

Guidance for AI coding agents working in this repository.

contaman is a simple local personal-finance desktop app (Tauri 2 + React + TypeScript + SQLite).
It tracks account balances and monthly spending/income per category for a single user.

## Source of truth

[docs/spec-v1.md](docs/spec-v1.md) is the source of truth. Business rules are referenced by ID (R1…R20).
Do not invent requirements; if the spec is silent or wrong, ask and update the spec.

## Invariants — never break

- Amounts are integer cents, never floats (R2).
- Accounts and categories are archived, never hard-deleted (R4, R6).
- Transfers are excluded from the monthly summary (R14).
- Domain rules and data access live in a core layer independent of the React UI (spec §6, Architecture constraints).

## Current state

Core has the database layer only (`Database`: open, WAL, foreign keys, `user_version` migrations, transactions; schema in `crates/core/src/database.rs`). Accounts and categories operations exist as `Database` methods (`accounts.rs`, `categories.rs`; create, edit, archive, unarchive, list; unique names, R21, via migration 2; category kind is not editable). Movements exist as `Database` methods (`movements.rs`; create, edit, delete, list; dates validated by hand as real `YYYY-MM-DD`; edit may change the type among gasto/ingreso/transferencia; an unchanged archived reference stays valid on edit; `list_movements` includes `ajuste`, which can be deleted but never created or edited there). Balances and adjustments exist as `Database` methods (`balances.rs`; `account_balance`, `account_balances` including archived accounts, and `adjust_balance`, which returns `Ok(None)` when the real balance already matches). The monthly summary exists as `Database::monthly_summary(year, month)` (`summary.rs`; income, expenses, net, a separate signed ajustes line that net excludes, and a per-category breakdown including archived categories; transfers excluded; invalid month is `Error::InvalidMonth`). The UI is still placeholder.
Decided: the core layer is a Rust crate using `rusqlite` (spec §6, §7); the React UI calls it through typed Tauri commands.

Structure:

- `Cargo.toml` — workspace with members `crates/core` and `src-tauri`.
- `crates/core` — package `contaman-core`, no Tauri dependency; SQLite database layer in `database.rs`.
- `src-tauri` — Tauri 2 app crate (`contaman`), depends on `contaman-core`.
- `src` — React + TypeScript frontend (Vite, tests with vitest + Testing Library).

## Commands

Use pnpm.

- `pnpm install`, `pnpm tauri dev` (run the app), `pnpm tauri build --debug --no-bundle` (compile check)
- `pnpm typecheck`, `pnpm lint`, `pnpm format:check` (`pnpm format` to fix), `pnpm test`
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`

Rust needs `. "$HOME/.cargo/env"` if cargo is not on PATH. typescript is pinned to 6.x because typescript-eslint does not support 7 yet.

## Keeping this file current

Update AGENTS.md and README.md in the same change whenever the stack, commands, structure, or rules change.
