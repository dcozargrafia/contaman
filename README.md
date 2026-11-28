# contaman

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app). v1 covers accounts, editable categories, movements, and a monthly/category summary, for a single user and with no login.

## Status

Scaffolded: Tauri 2 + React + TypeScript app and a Rust `contaman-core` crate. The core has the database layer, accounts/categories, movements (gasto, ingreso, transferencia), account balances, balance adjustments and the monthly summary; the Tauri app exposes them as typed commands; the UI has the app shell with the Cuentas (balances, create, edit, archive, adjust) and Categorías views and the Movimientos view (list, create, edit, delete); the Resumen mensual view (month selector, income, expenses, net, ajustes and category totals). Automatic daily backups (core, 7 kept) are made at startup to a folder chosen with a native picker, and the Copias view lets you choose the folder, see the backups and restore one after confirming; a fixed warning shows in the app until a folder is chosen.

## Stack

Tauri 2 + React + TypeScript + SQLite. Domain rules and data access live in a Rust core crate (`rusqlite`); the UI is React + TypeScript and calls the core through Tauri commands.

## Documentation

- [v1 specification](docs/spec-v1.md) — source of truth for scope, domain model, and business rules.
- [Roadmap](docs/spec-v1.md#8-roadmap)

## Install and run

Requirements: Rust (via rustup), Node 24, pnpm, and the [Tauri system prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install          # install frontend dependencies
pnpm tauri dev        # run the desktop app in development
pnpm tauri build      # build the app (add --debug --no-bundle to only compile)
```

Checks:

```sh
pnpm typecheck        # tsc --noEmit
pnpm lint             # eslint
pnpm format:check     # prettier (use `pnpm format` to fix)
pnpm test             # vitest

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

GitHub Actions (`.github/workflows/ci.yml`) runs all of these checks on every pull request and every push to `main`.

## Data

The SQLite database is `contaman.db` in the app data directory of the OS (on macOS `~/Library/Application Support/com.contaman.app/`). It is created on first launch.

## Structure

- `crates/core` — `contaman-core`: domain rules and data access (SQLite via `rusqlite`), no dependency on Tauri or React.
- `src-tauri` — Tauri app crate; depends on `contaman-core`. Holds the typed commands, the backup folder setting (`settings.json` in the app config directory), the error codes and the strict Content Security Policy (`tauri.conf.json`).
- `src` — React + TypeScript frontend (Vite). `src/api` wraps every Tauri command with TypeScript types; the UI only talks to the core through it.
