# contaman

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app). v1 covers accounts, editable categories, movements, and a monthly/category summary, for a single user and with no login.

## Status

Scaffolded: Tauri 2 + React + TypeScript app and a Rust `contaman-core` crate. The core has the database layer, accounts/categories, movements (gasto, ingreso, transferencia), account balances, balance adjustments and the monthly summary; the Tauri app exposes them as typed commands; the UI opens on the Inicio start view (quick actions for a new gasto, ingreso, transferencia and the movements of the current month, plus the update notice and the backup status, and no balances at all), and has the app shell with the Cuentas (balances, create, edit, archive, adjust) and Categorías views and the Movimientos view (list, create, edit, delete); the Resumen mensual view (month selector, income, expenses, net, ajustes and category totals). Automatic daily backups (core, 7 kept) are made at startup to a folder chosen with a native picker, and the Copias view lets you choose the folder, see the backups and restore one after confirming; a fixed warning shows in the app until a folder is chosen. Movimientos can be filtered by month, account, category, type and text, the `N` key opens a quick gasto form from any view, each account has an Extracto (its movements with a running balance), Movimientos can export what it shows to a CSV file for Spanish spreadsheets, choosing a category in Resumen opens Movimientos filtered by that month and category, and saving with `N` keeps the Movimientos filters.

## Stack

Tauri 2 + React + TypeScript + SQLite. Domain rules and data access live in a Rust core crate (`rusqlite`); the UI is React + TypeScript and calls the core through Tauri commands.

## Documentation

- [Specification](docs/spec.md) — source of truth for scope, domain model, and business rules.
- [Roadmap](docs/spec.md#8-roadmap)
- [Contributing](CONTRIBUTING.md) — how to report a bug, propose a change or open a pull request.
- [Security policy](SECURITY.md) — how to report a vulnerability privately.

## Install

The app is not signed or notarized (no paid Apple Developer account), so macOS warns the first time you open it.

1. Build the installer: `pnpm tauri build --bundles dmg --config '{"bundle":{"createUpdaterArtifacts":false}}'`. It needs the requirements listed below. (Without the `--config` part the build also creates the signed update package and fails unless `TAURI_SIGNING_PRIVATE_KEY` is set; only the release workflow has that key.)
2. The `.dmg` is created at `target/release/bundle/dmg/contaman_<version>_<arch>.dmg` (for example `contaman_0.1.0_aarch64.dmg`).
3. Open the `.dmg` and drag contaman to the Applications folder.
4. Open contaman from Applications once. macOS blocks it: click Done. Then open System Settings → Privacy & Security, scroll to Security, click **Open Anyway** next to the contaman message and confirm with your password. You only need to do this once. On macOS 14 and earlier, right-click → Open also works; since macOS 15 (Sequoia) Control-click no longer overrides Gatekeeper ([Apple Support: Safely open apps on your Mac](https://support.apple.com/en-us/102445)).

If the build stops with a Finder/AppleScript timeout while making the `.dmg`, run it with `CI=true` to skip the Finder window styling.

## Run and develop

Requirements: Rust (via rustup), Node 24, pnpm, and the [Tauri system prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install          # install frontend dependencies
pnpm dev:app          # run the desktop app in development, on its own data
pnpm dev:seed         # fill that development data with sample data
pnpm dev              # Vite only: the frontend in a browser, without the app
pnpm tauri build      # build the app (add --debug --no-bundle to only compile)
```

`pnpm dev:app` merges `src-tauri/tauri.dev.conf.json` over `tauri.conf.json`, which only changes the bundle identifier to `com.contaman.app.dev`. The app data and config directories come from the identifier, so development reads and writes `~/Library/Application Support/com.contaman.app.dev/` and never the real `~/Library/Application Support/com.contaman.app/` of the installed app. The window title says `contaman (desarrollo)` in a development build. Plain `pnpm tauri dev` still works, but it uses the real data; it logs a warning about that, and `pnpm dev:app` is the safe way.

`pnpm dev:seed` fills the development database with sample data: four accounts (one archived), seven categories (one archived) and gastos, ingresos, transferencias and one ajuste over the four months that end in the current one, so Inicio, Movimientos, the filters, the summary and the CSV export have something to show. It writes through the same core operations as the app, so the sample respects every rule, and it refuses the real data directory. `pnpm dev:seed --force` replaces the development data; without it, a database that already has data is left alone.

To try a copy of the real database, close the installed app and copy it into the development folder, then run `pnpm dev:app`:

```sh
cp ~/Library/Application\ Support/com.contaman.app/contaman.db \
   ~/Library/Application\ Support/com.contaman.app.dev/
```

Copy `contaman.db-wal` too if it is there. The development build opens and migrates its own copy, so experimenting there cannot damage the installed app's data. It also has its own `settings.json`, so it starts without a backup folder.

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

To report a bug or propose a change, see [CONTRIBUTING.md](CONTRIBUTING.md). To report a security vulnerability, do not open an issue: follow [SECURITY.md](SECURITY.md).

## Versions and releases

The version is in `package.json` (also read by `src-tauri/tauri.conf.json`), repeated in `src-tauri/Cargo.toml` and `crates/core/Cargo.toml`, and shown in the sidebar. `pnpm release:check` fails when those three disagree, and CI runs it on every pull request. [CHANGELOG.md](CHANGELOG.md) lists the changes of each version; what is not released yet goes under `Unreleased` at the top. To release:

```sh
pnpm release:prepare 1.4.0   # versions in the three manifests and Cargo.lock, and the CHANGELOG section
# read the diff, open the pull request, merge it to main

git tag v1.4.0 && git push origin v1.4.0
```

`release:prepare` refuses a version that is not plain `X.Y.Z` or not greater than the current one, and refuses an empty `Unreleased` section; it runs no git command and no network access, and prints the steps that are left.

`.github/workflows/release.yml` checks that the tag matches `package.json`, builds the `.dmg` and the signed update package on macOS, and a second job publishes them in a GitHub release (with `latest.json`, the manifest the app reads, and the changelog section as notes). The same workflow runs on a pull request that touches it or the version files, and then it runs the build and the artifact download-and-check jobs without publishing and signs with a throwaway key, so a pull request needs no secrets and cannot ship a release.

## Updates

On start the app looks for a newer version in the GitHub releases of this repository (the repository must be public for the app to read them). If there is one, the status panel of Inicio offers **Actualizar ahora** or **Más tarde**; the app never installs by itself. The update is a package signed with the project's own key, and the app installs only one whose signature verifies. If the check fails (no network, no release yet), nothing is shown. The first install is still manual, through the `.dmg` and Gatekeeper as described in Install; after that, updates replace the app in place.

The release workflow needs two repository secrets: `TAURI_SIGNING_PRIVATE_KEY` (the content of the private key file) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The matching public key is in `src-tauri/tauri.conf.json`. The private key is never committed.

## Data

The SQLite database is `contaman.db` in the app data directory of the OS (on macOS `~/Library/Application Support/com.contaman.app/`). It is created on first launch. Development builds use their own folder, `com.contaman.app.dev`, see [Run and develop](#run-and-develop).

Before a new version migrates an older database, the app copies it, as it is, next to it in the same directory: `contaman-premigration-v<from>-to-v<to>-YYYY-MM-DD.db` (`-N` for a second copy of the same day). The 3 newest copies are kept and older ones are deleted; no other file is touched. If the copy cannot be made, the app does not migrate and shows an error, and the database is left exactly as it was. These copies are not listed in Copias and the daily backup retention never deletes them, so keep that directory if you want to keep them.

## Structure

- `crates/core` — `contaman-core`: domain rules and data access (SQLite via `rusqlite`), no dependency on Tauri or React.
- `src-tauri` — Tauri app crate; depends on `contaman-core`. Holds the typed commands, the backup folder setting (`settings.json` in the app config directory), the error codes and the strict Content Security Policy (`tauri.conf.json`).
- `src` — React + TypeScript frontend (Vite). `src/api` wraps every Tauri command with TypeScript types; the UI only talks to the core through it.

## License

MIT, see [LICENSE](LICENSE).
