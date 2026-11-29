# contaman

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app). v1 covers accounts, editable categories, movements, and a monthly/category summary, for a single user and with no login.

## Status

Scaffolded: Tauri 2 + React + TypeScript app and a Rust `contaman-core` crate. The core has the database layer, accounts/categories, movements (gasto, ingreso, transferencia), account balances, balance adjustments and the monthly summary; the Tauri app exposes them as typed commands; the UI has the app shell with the Cuentas (balances, create, edit, archive, adjust) and Categorías views and the Movimientos view (list, create, edit, delete); the Resumen mensual view (month selector, income, expenses, net, ajustes and category totals). Automatic daily backups (core, 7 kept) are made at startup to a folder chosen with a native picker, and the Copias view lets you choose the folder, see the backups and restore one after confirming; a fixed warning shows in the app until a folder is chosen. Movimientos can be filtered by month, account, category, type and text, the `N` key opens a quick gasto form from any view, each account has an Extracto (its movements with a running balance), Movimientos can export what it shows to a CSV file for Spanish spreadsheets, choosing a category in Resumen opens Movimientos filtered by that month and category, and saving with `N` keeps the Movimientos filters.

## Stack

Tauri 2 + React + TypeScript + SQLite. Domain rules and data access live in a Rust core crate (`rusqlite`); the UI is React + TypeScript and calls the core through Tauri commands.

## Documentation

- [Specification](docs/spec.md) — source of truth for scope, domain model, and business rules.
- [Roadmap](docs/spec.md#8-roadmap)

## Install

The app is not signed or notarized (no paid Apple Developer account), so macOS warns the first time you open it.

1. Build the installer: `pnpm tauri build` (or `pnpm tauri build --bundles dmg` for the `.dmg` only). It needs the requirements listed below.
2. The `.dmg` is created at `target/release/bundle/dmg/contaman_<version>_<arch>.dmg` (for example `contaman_0.1.0_aarch64.dmg`).
3. Open the `.dmg` and drag contaman to the Applications folder.
4. Open contaman from Applications once. macOS blocks it: click Done. Then open System Settings → Privacy & Security, scroll to Security, click **Open Anyway** next to the contaman message and confirm with your password. You only need to do this once. On macOS 14 and earlier, right-click → Open also works; since macOS 15 (Sequoia) Control-click no longer overrides Gatekeeper ([Apple Support: Safely open apps on your Mac](https://support.apple.com/en-us/102445)).

If the build stops with a Finder/AppleScript timeout while making the `.dmg`, run it with `CI=true` to skip the Finder window styling.

## Run and develop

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

## Versions and releases

The version is in `package.json` (also read by `src-tauri/tauri.conf.json`), repeated in `src-tauri/Cargo.toml` and `crates/core/Cargo.toml`, and shown in the sidebar. [CHANGELOG.md](CHANGELOG.md) lists the changes of each version. To release: bump the version, update the changelog, merge to `main`, then push a tag:

```sh
git tag v1.3.0 && git push origin v1.3.0
```

`.github/workflows/release.yml` checks that the tag matches `package.json`, builds the `.dmg` on macOS and publishes it in a GitHub release with the changelog section as notes.

## Data

The SQLite database is `contaman.db` in the app data directory of the OS (on macOS `~/Library/Application Support/com.contaman.app/`). It is created on first launch.

## Structure

- `crates/core` — `contaman-core`: domain rules and data access (SQLite via `rusqlite`), no dependency on Tauri or React.
- `src-tauri` — Tauri app crate; depends on `contaman-core`. Holds the typed commands, the backup folder setting (`settings.json` in the app config directory), the error codes and the strict Content Security Policy (`tauri.conf.json`).
- `src` — React + TypeScript frontend (Vite). `src/api` wraps every Tauri command with TypeScript types; the UI only talks to the core through it.
