# contaman

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app). v1 covers accounts, editable categories, movements, and a monthly/category summary, for a single user and with no login.

## Status

Scaffolded: Tauri 2 + React + TypeScript app and a Rust `contaman-core` crate. The core has the database layer, accounts/categories, movements (gasto, ingreso, transferencia), account balances and balance adjustments; the monthly summary is not there yet, and the UI is still a placeholder.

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

## Structure

- `crates/core` — `contaman-core`: domain rules and data access (SQLite via `rusqlite`), no dependency on Tauri or React.
- `src-tauri` — Tauri app crate; depends on `contaman-core`.
- `src` — React + TypeScript frontend (Vite).
