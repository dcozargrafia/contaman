# AGENTS.md

Guidance for AI coding agents working in this repository.

contaman is a simple local personal-finance desktop app (Tauri 2 + React + TypeScript + SQLite).
It tracks account balances and monthly spending/income per category for a single user.

## Source of truth

[docs/spec.md](docs/spec.md) is the source of truth. Business rules are referenced by ID (R1…R20).
Do not invent requirements; if the spec is silent or wrong, ask and update the spec.

## Invariants — never break

- Amounts are integer cents, never floats (R2).
- Accounts and categories are archived, never hard-deleted (R4, R6).
- Transfers are excluded from the monthly summary (R14).
- Domain rules and data access live in a core layer independent of the React UI (spec §6, Architecture constraints).

## Current state

Core has the database layer only (`Database`: open, WAL, foreign keys, `user_version` migrations, transactions; schema in `crates/core/src/database.rs`). Accounts and categories operations exist as `Database` methods (`accounts.rs`, `categories.rs`; create, edit, archive, unarchive, list; unique names ignoring case and accents, except ñ, which is a distinct letter (R21), via a stored normalized key `name_key` under a UNIQUE index (migration 3, which renames existing duplicates with a " (2)" suffix); category names are unique across both kinds; category kind is not editable). Movements exist as `Database` methods (`movements.rs`; create, edit, delete, list; dates validated by hand as real `YYYY-MM-DD`; edit may change the type among gasto/ingreso/transferencia; an unchanged archived reference stays valid on edit; `list_movements` includes `ajuste`, which can be deleted but never created or edited there). Balances and adjustments exist as `Database` methods (`balances.rs`; `account_balance`, `account_balances` including archived accounts, and `adjust_balance`, which returns `Ok(None)` when the real balance already matches). The monthly summary exists as `Database::monthly_summary(year, month)` (`summary.rs`; income, expenses, net, a separate signed ajustes line that net excludes, and a per-category breakdown including archived categories; transfers excluded; invalid month is `Error::InvalidMonth`). The account statement exists as `Database::account_statement(account_id)` (`statement.rs`; the account's opening balance and every movement touching it, including transfers in and out and ajustes, oldest first (date, then id) with the signed effect on the account, the other account of a transfer and the running balance after each line, computed in a single SELECT; the last balance equals `account_balance`; archived accounts included; unknown account is `Error::NotFound`). Backups exist in core (`backups.rs`; R22–R27: `create_backup`, `daily_backup` (one per date, keeps the 7 newest), `restore_backup` (saves the current database first, migrates an older backup), free `list_backups`; online backup API, contaman's files recognised by the name `contaman-YYYY-MM-DD[-N].db`; commands in the app layer, see "App layer (T3)"; R39: a failed deletion of an old backup is logged to stderr and does not fail `daily_backup`; R40: `restore_backup` runs `PRAGMA foreign_key_check` on the backup and rejects it with `InvalidBackup` before touching the current database). The copy made before migrating exists in core too (`premigration.rs`; R54–R57): `Database::open_upgrading(path, today)` copies an existing file with pending migrations next to it, named `contaman-premigration-v<from>-to-v<to>-YYYY-MM-DD[-N].db`, keeps the copy just made plus the newest others up to 3 and never touches other files, and fails with `Error::PreMigrationBackup` before migrating when any step fails (listing the copies already there, the copy itself, renaming it to its final name), so no migration runs and the data is unchanged (a WAL sidecar can still be checkpointed into the main file when the connection closes, so the bytes may differ); a file with no table at all counts as new, while a file that holds tables but records no version is copied; `Database::open` (tests, reads) skips the copy, and the app's startup uses `open_upgrading` with the local date. A name whose normalized key is empty (only combining marks) is rejected with `EmptyName` for accounts and categories (R38). The Tauri app exposes every operation the UI needs as a thin typed command (`src-tauri/src/commands.rs`; no business rules); the UI has the app shell (T8: sidebar, Cuentas and Categorías views), the Inicio start view (T2 of contaman-inicio, the view the app opens on), the Movimientos view (T9) the Resumen mensual view (T10) and the Copias view with the fixed backup warning (T4 of v1.1).
Decided: the core layer is a Rust crate using `rusqlite` (spec §6, §7); the React UI calls it through typed Tauri commands. rusqlite is used with `bundled`, `backup` and `fallible_uint`: since 0.43 the `ToSql`/`FromSql` impls for `usize` and `u64` only exist behind `fallible_uint`, and the migration runner reads and writes `user_version` as `usize`, so the feature is required. It keeps the behaviour before 0.43, where a value that does not fit in `i64` is a conversion error and never a silent wrap; the bundled SQLite is 3.54.1 and the schema and on-disk format are unchanged.

App layer (T7):

- The database is `contaman.db` in the Tauri app data directory (`app.path().app_data_dir()`), created at startup and kept in managed state behind a `Mutex` (`src-tauri/src/state.rs`). Startup opens it with `Database::open_upgrading(…, local_today)` (R54), so an older schema is copied next to it before migrating. A startup failure is stored as an `ApiError`, not panicked: every command then fails with `startup_failed`, with `premigration_backup` when the pre-migration copy could not be made, or with `migration_failed` when a migration failed after the copy (R57; each has its own Spanish message and says whether the data changed). A development build (`pnpm dev:app`) has a different identifier, so it opens a different directory; see Commands.
- Commands return `{ code, message }` errors: one stable snake_case code per `contaman_core::Error` variant (`src-tauri/src/error.rs`; the `From` impl has no wildcard arm, so a new variant must get a code). The Sqlite detail goes to stderr, never to the UI.
- `account_statement(account_id)` returns `{ accountId, openingBalance, lines: [{ movement, otherAccountId, effect, balance }] }` (R28–R31); an unknown id fails with `not_found`; DTOs in `dto.rs`, TS types in `types.ts`, fixture `accountStatement` in `contract.json`.
- JSON shapes live in `src-tauri/src/dto.rs` (core has no serde). The TypeScript side is hand-written in `src/api/types.ts`; `src/api/contract.json` is the shared fixture: a Rust test checks the serialized DTOs against it and a vitest test checks the TS types against it. Change a shape in all three.
- The UI MUST call the core only through `src/api/index.ts` (one wrapper per command; camelCase argument keys, Tauri converts them to snake_case). Amounts are `number` cents (safe below 2^53).
- Security: `src-tauri/tauri.conf.json` sets a strict CSP (`connect-src ipc: http://ipc.localhost`; no inline scripts or styles in production) and a looser `devCsp` for the Vite dev server. The capability `default` grants no plugin permissions: app commands registered with `invoke_handler` are not gated while the app defines no ACL manifest. IPC under the strict production CSP was verified at runtime with the debug build (create account, create category, adjust balance, data persisted across restart).

App layer, backups (T3):

- The backup folder is NOT in the database (restoring must not change it): it is `backupFolder` in `settings.json` in the Tauri app config directory (`app.path().app_config_dir()`), e.g. `{ "backupFolder": "/Volumes/disk/contaman" }` (`src-tauri/src/settings.rs`). Missing file = not chosen; a corrupt file is logged to stderr and treated as not set; writes go through `settings.json.tmp` + rename.
- The pre-migration copies (R54–R57) are NOT in the backup folder either: they live next to `contaman.db` in the app data directory, so they exist even when no folder is chosen or the chosen one is unplugged. They are not backups for the Copias view (other names), so listing and retention (R24) ignore them. R56 keeps the 3 newest; a failed copy stops startup before anything is written to the database.
- Startup (`AppState::open(data_dir, config_dir, today)`): after the database opens, if a folder is set, `daily_backup(folder, today)` with today's LOCAL date (`commands::local_today`, `chrono` with only the `clock` feature; `time` was rejected because its local offset is refused in multi-threaded programs). A failure never blocks the app: it is logged and kept as `lastAutomatic: { type: "failed", error }` in `BackupStatus`.
- Commands: `backup_status` (folder or null, backups newest first, `listError` if the folder cannot be read, `lastAutomatic`; works without the database), `choose_backup_folder` (native picker via `tauri-plugin-dialog` called from Rust in `pick_folder`, so the UI needs no plugin permission and the capability stays empty; returns `null` if cancelled; makes today's backup at once, and only if that works stores the folder, otherwise the previous setting stays), `list_backups`, `restore_backup(fileName)` (returns the copy saved before the restore). New error codes: `no_backup_folder`, `settings_io` (plus `invalid_backup`, `backup_io` from the core). The picker is the only untested part (it needs a window).

UI layer (T8):

- Feature folders in `src`: `accounts`, `categories`; `shared` holds the money helpers (`money.ts`: es-ES EUR formatting, string-based parsing to cents), the Spanish error messages by `ApiErrorCode` (`errors.ts`, one `Record`, so a new code must get a message), the accessible `Dialog` and small hooks/parts. The visual spec is `design/v1-views/01-sidebar-ledger.html`; styles are plain CSS files (`src/shared/ui.css`, `src/App.css`), never inline `style` attributes.
- The Cuentas total counts active accounts only; archived accounts can be unarchived or edited, not adjusted. Editing an account is confirmed in a second dialog step (spec §5).
- Verified at runtime: the Cuentas and Categorías views were run in the Tauri window with the debug build.

UI layer (T9):

- `src/movements`: `MovementsView` lists every movement newest first (archived accounts and categories included, names resolved from `listAccounts("all")`/`listCategories("all")`), with `MovementFormDialog` (create/edit gasto, ingreso, transferencia; the type can change on edit) and `DeleteMovementDialog` (confirmation, permanent delete). An `ajuste` row offers delete only.
- New choices offer active accounts and categories of the type's kind; an edit also keeps the archived account/category the movement already uses. Amounts must parse to positive cents on the client, otherwise the form shows the amount message without calling the API; everything else is validated by the core and shown through `src/shared/errors.ts`. Dates use `<input type="date">` (`YYYY-MM-DD`), shown as `dd/mm/yyyy`.
- Verified at runtime: the Movimientos view was run in the Tauri window with the debug build.

UI layer (T10):

- `src/summary`: `SummaryView` shows one month (default: the current month; previous/next buttons, across year boundaries) from `monthlySummary(year, month)`: income, expenses, net (signed), the separate ajustes line (labelled as not counted as income or expense; net excludes it, R15) and the per-category totals for expenses and incomes in the order the core returns them (archived categories included). Each month is a separate load (`MonthSummary` keyed by month), so a new month starts in the loading state; an empty month (no categories and no ajustes) shows a message instead of the figures.
- Category bars use discrete width classes (`w5`…`w100`, steps of 5 in `src/App.css`, relative to the largest total of the section), never inline `style` (strict CSP).
- Verified at runtime: the Resumen view was run in the Tauri window with the debug build.

UI layer (T4 v1.1):

- `src/backups`: `BackupsView` (Copias: chosen folder or "No hay carpeta elegida.", "Elegir carpeta"/"Cambiar carpeta" through `useChooseFolder`, the last automatic backup in Spanish for created / alreadyMade / failed, `listError` shown with Reintentar without hiding the folder, the backups newest first as `dd/mm/yyyy` + file name, "Restaurar" per row), `RestoreBackupDialog` (R26: says the current data is replaced and a copy is saved first; a failure keeps the dialog open with its message; success reports the saved copy) and `BackupWarning` (exporting `NO_FOLDER_WARNING`, the R25 sentence both places use).
- `App` owns the `backupStatus` load (`useLoad`) because the shell warning, Inicio's status panel and the Copias view share it; the views get it as props and call `onChanged` (in-place reload) after choosing a folder or restoring. A cancelled picker (`null`) changes nothing. Picking the folder is one hook, `useChooseFolder` (`src/backups/useChooseFolder.ts`), used by Copias and by Inicio.
- The fixed warning (R25) is a banner at the top of `main` on every view except Inicio while the loaded status has `folder === null`, with "Ir a Copias"; Inicio shows the same sentence in its status panel, with "Elegir carpeta", so it is never duplicated (R52). It is not shown while the status loads. `backup_status` works after `startup_failed`, so the warning shows then too.
- After a restore no remount is needed: only the current view is mounted, so every other view fetches fresh data when opened.
- `codeMessage` in `src/shared/errors.ts` maps a bare code (used for `lastAutomatic.error` and `listError`, which are `{ code, message }` values, not thrown errors).
- Verified at runtime: the Copias view (folder picker, restore, warning) was run in the Tauri window with the debug build.

UI layer, filters (T3 of v1.2):

- `MovementsView` filters the already loaded movements in the UI (`src/movements/filters.ts`, filter bar `MovementFilters.tsx`) by month, account, category, type and note text, combined with AND; a transfer matches an account filter by origin or destination; text ignores case and accents but not ñ via `normalizeText` (`src/shared/text.ts`, same rule as R21); filters live in component state, so leaving the view resets them; an empty result shows a message with "Limpiar filtros".
- Verified at runtime: run from the installed release `.dmg`.

UI layer, quick entry (T4 of v1.2):

- `N` anywhere opens the gasto form (R35–R37): `App` owns a global keydown listener (ignored with Cmd/Ctrl/Alt, in input/textarea/select/contenteditable, or while any `[role=dialog]` or the loading quick entry exists) and renders `QuickEntryDialog` (`src/movements`), which loads data via `fetchMovementData` (`data.ts`) and opens `MovementFormDialog` with `quickEntry`; `lastAccountUsed` (`lastAccount.ts`) picks the account of the highest-id gasto, ingreso or transfer origin, ignoring ajustes, or none if absent or archived. After saving, `App` remounts the current view through a `key`, except Movimientos, which gets a `refresh` prop instead so its filters survive (R44, see "UI layer, T4 of v1.3"). Enter in a select submits. Hint "N: nuevo gasto" in the sidebar foot.
- Verified at runtime: run from the installed release `.dmg`.

UI layer, account statement (T5 of v1.2):

- `src/accounts/AccountStatementView.tsx` (Extracto) opens from the "Extracto" button of every Cuentas row (active or archived) via `statementOf` state in `AccountsView`, no sidebar entry; opening balance and lines oldest first (date dd/mm/yyyy, type, other account, category, note, signed amount, balance after), names from `listAccounts("all")`/`listCategories("all")`; loading, error-with-retry, empty message, "Volver a Cuentas" reloads the list; styles in `src/accounts/statement.css`.
- Verified at runtime: run from the installed release `.dmg`.

UI layer, CSV export (T3 of v1.3):

- R41–R42: "Exportar CSV" in the Movimientos header exports the filtered rows (`visible`, same order as the list); it is disabled while none is shown or the data is loading. `src/movements/csv.ts` (`buildCsv`, pure) makes the text: UTF-8 BOM, header `Fecha;Tipo;Cuenta;Cuenta destino;Categoría;Concepto;Importe`, `;` separator, CRLF, `dd/mm/yyyy`, signed decimal-comma amounts (gasto negative), quoting of `;`, `"` and line breaks.
- `exportCsv(text)` calls the `export_csv` command: the native "Guardar como" dialog is opened from Rust (`pick_save_file`, like `pick_folder`, so the capability stays empty) proposing `contaman-movimientos-<local today>.csv`; it writes the text with `write_export` (tested) and returns the path, or `null` when cancelled. A write failure is `export_io` (the detail goes to stderr). The view shows "CSV guardado en <path>" (`role="status"`) or the `errors.ts` message (`role="alert"`); a cancel shows nothing.
- Not verified at runtime in a window: the dialog needs one.

UI layer, summary to movements and filters kept (T4 of v1.3):

- R43: each category name in Resumen (expenses and incomes, archived included) is a `button` (`.linkbtn`) that calls `onOpenMovements` with `{ ...NO_FILTERS, month: "YYYY-MM" of the month shown, categoryId }`. `App` stores them as `movementFilters`, switches to Movimientos (the sidebar marks it current) and passes them as `initialFilters`, which only seed `MovementsView`'s own filter state.
- R34/R44: `MovementsView` owns the filters (component state) and renders `MovementsList` with `key={refresh}`. A quick-entry save increments `App`'s `refresh`: Movimientos reloads by remounting the list only (filters survive), every other view is remounted as before. `App.goTo` (sidebar and the backup warning) clears `movementFilters` when the view changes, so leaving Movimientos or opening it from the sidebar starts with no filter; clicking the current section does nothing.

UI layer and app layer, automatic updates (T6 of v1.3):

- R47–R48: the updater is driven from Rust only, so the capability `default` stays empty (`permissions: []`): no `updater:*` or `process:*` permission is granted and the webview cannot call the plugin's own commands. `tauri-plugin-updater` is registered in `lib.rs`; `tauri-plugin-process` is not used (`AppHandle::request_restart` relaunches). The CSP is unchanged: Rust does the HTTP, the webview never does.
- Commands (`commands.rs`): `check_update` → `{ version, notes } | null` (keeps the found `Update` in managed `PendingUpdate`, `state.rs`; downloads nothing) and `install_update` (installs the update the last check found; the plugin downloads it and verifies its signature against `plugins.updater.pubkey` before installing, then `request_restart`). Error codes `update_check` and `update_install` (detail to stderr only). DTO `UpdateInfo`, TS type `UpdateInfo`, fixture `updateInfo` in `contract.json`.
- `src/updates/UpdateNotice.tsx` has two halves. `useUpdateNotice` does the one check after the first render (`useLoad(checkUpdate)`, never blocks the shell) and holds the answer, the "Más tarde" flag and the install state; `App` calls it once, because the notice is shown in Inicio's status panel and Inicio is unmounted when the user leaves the view, while "Más tarde" and the single check belong to the session. The `UpdateNotice` component renders the "Actualización" block of that panel: nothing when the check failed or found nothing (R47, Rust logs the cause), otherwise the new version, "La app se reinicia sola al terminar de instalarla.", "Actualizar ahora" (disabled and "Actualizando…" while installing; a failure shows the `errors.ts` message and re-enables it) and "Más tarde" (hides it for the session). Nothing installs without the click (R48).
- `tauri.conf.json`: `plugins.updater.pubkey` (public key, safe to commit), `endpoints` = `https://github.com/dcozargrafia/contaman/releases/latest/download/latest.json`, `bundle.createUpdaterArtifacts: true`. That flag makes every `tauri build` with bundles sign the update package, so it needs `TAURI_SIGNING_PRIVATE_KEY` (and `_PASSWORD`); for a local `.dmg` pass `--config '{"bundle":{"createUpdaterArtifacts":false}}'`. `--no-bundle` builds are unaffected.
- Release secrets (GitHub repository secrets, only the `build` job's build step sees them): `TAURI_SIGNING_PRIVATE_KEY` (content of `~/.tauri/contaman.key`) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The private key is never in the repository and never printed.
- Key rotation, or a lost key: installed apps verify against the public key they were built with, so a new key pair cannot update them. Generate a new pair (`pnpm tauri signer generate -w ~/.tauri/contaman.key`), replace the `pubkey` and both secrets, and release; users must then install that version manually from the `.dmg` (it is the first to trust the new key). Until then a release signed with the new key is rejected by old installs (the check shows the notice, the install fails with the `update_install` message). A leaked private key needs the same rotation.
- Not verifiable without a published release in a public repository: the real check/download/signature/relaunch flow (while the repository is private the endpoint answers 404 and the app just shows nothing).

UI layer, Inicio (T2 of contaman-inicio):

- R49–R53: `src/home/HomeView.tsx` is the first sidebar item and the view `App` opens on (`current` starts as `"home"`). It shows the eyebrow "contaman", the `h1` "Inicio", today's local date written out in Spanish (`formatLongDate` in `src/shared/dates.ts`: weekday and month names in the file, not through `Intl`, so the webview locale cannot change them), the "Acciones rápidas" tiles and an "Estado" panel in two columns (`.cols2`, one column under 860px in `src/App.css`).
- The four tiles: "Nuevo gasto" (primary, with the `N` hint), "Nuevo ingreso", "Nueva transferencia" and "Ver movimientos del mes", with the descriptions of the artboard. The three forms are the existing `QuickEntryDialog`, which takes the type and passes it as `initialType` to `MovementFormDialog` (R37's last account used still only preselects a gasto; the ingreso and transferencia keep the form's own defaults). "Ver movimientos del mes" calls `onOpenMovements({ ...NO_FILTERS, month: monthKey(new Date()) })`, so it is the same path as R43.
- R50: Inicio loads nothing but the backup status and the update check (both owned by `App`), so it cannot show a balance or a movement. The accounts and categories are loaded only when a quick action opens the form.
- R51: after saving, `HomeView` stays mounted, shows "Gasto guardado." / "Ingreso guardado." / "Transferencia guardada." in a `role="status"` paragraph and never the amount; it does not bump `App`'s `refresh`, because Inicio shows no data to reload.
- R52: the "Estado" panel holds the `UpdateNotice` block (only when a newer version exists) and the backup status: "Última copia: dd/mm/yyyy." / "La copia de hoy ya está hecha." / the failure message, or the R25 warning with "Elegir carpeta" through `useChooseFolder`. `App` renders `BackupWarning` only when the current view is not Inicio, so the warning is never duplicated. The version stays in the sidebar foot.
- `src/shared/dates.ts` also has `monthKey(date)`, the `YYYY-MM` key of the movement month filter.
- Not verified at runtime in a window: `pnpm tauri dev` was not run while building this view (it would touch the real database).

Structure:

- `Cargo.toml` — workspace with members `crates/core` and `src-tauri`.
- `crates/core` — package `contaman-core`, no Tauri dependency; SQLite database layer in `database.rs`.
- `src-tauri` — Tauri 2 app crate (`contaman`), depends on `contaman-core`.
- `src` — React + TypeScript frontend (Vite, tests with vitest + Testing Library); `src/api` is the typed wrapper over the Tauri commands.

## Commands

Use pnpm.

- `pnpm install`, `pnpm dev:app` (run the app on its own data), `pnpm dev:seed` (fill that data with samples), `pnpm tauri build --debug --no-bundle` (compile check)
- `pnpm dev` is only the Vite dev server (the frontend in a browser, without the app). `pnpm dev:app` is `tauri dev` with `src-tauri/tauri.dev.conf.json` merged over `tauri.conf.json`; that file only changes the identifier to `com.contaman.app.dev`, and the data and config directories come from the identifier, so development uses `~/Library/Application Support/com.contaman.app.dev/` and never the installed app's own folder. Release builds are unchanged: the file is read only through `--config`. Plain `pnpm tauri dev` still works and still uses the real data; a development build titles its window `contaman (desarrollo)` and logs a warning when its identifier is the release one (`mark_development_build` in `lib.rs`, debug builds only).
- `pnpm dev:seed` (`cargo run -p contaman-core --example seed`) fills the development directory with sample data through the same core operations as the app: 4 accounts (one archived), 7 categories (one archived) and gastos, ingresos, transferencias and one ajuste over the four months that end in the current month; `--force` replaces what is there, and any path inside `com.contaman.app/` is refused whatever the flags, as is a path with a `..` component (a relative `--dir` counts from the current directory) (`crates/core/src/seed.rs`, tested).
- `pnpm tauri build` builds the unsigned macOS `.dmg` at `target/release/bundle/dmg/contaman_<version>_<arch>.dmg` (`--bundles dmg` for the `.dmg` only; set `CI=true` if the Finder styling step times out). The app icon source is `src-tauri/icons/source.png`; regenerate the set with `pnpm tauri icon src-tauri/icons/source.png`.
- `pnpm typecheck`, `pnpm lint`, `pnpm format:check` (`pnpm format` to fix), `pnpm test`
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`

CI (`.github/workflows/ci.yml`, GitHub Actions) runs all of these checks on every pull request and push to `main`: a `frontend` job (pnpm) and a `rust` job (Linux, Tauri system libraries, an empty `dist` folder because `frontendDist` must exist to compile `src-tauri`). Keep it in sync when the check commands change.

Dependabot (`.github/dependabot.yml`) opens the weekly pull requests that keep the actions, the pnpm packages and the Cargo workspace current: minor and patch updates of each ecosystem arrive grouped, actions keep their SHA pin and version comment, and CI plus the main ruleset validate every pull request before it is merged.

Versions and releases (R45–R46): the version lives in `package.json` (source of truth; `tauri.conf.json` reads it with `"version": "../package.json"` and Vite injects it as `__APP_VERSION__`, shown in the sidebar foot). `src-tauri/Cargo.toml` and `crates/core/Cargo.toml` carry the same number by hand: bump all three, and `Cargo.lock` follows on build. `CHANGELOG.md` has one section per version. `.github/workflows/release.yml` runs on a pushed tag `v*` (or manually) on `macos-latest`: it fails if the tag differs from `package.json`, builds the `.dmg` with `CI=true pnpm tauri build --bundles dmg`, and creates the GitHub release with the CHANGELOG section as notes. Since T6 it has two jobs: `build` (`contents: read`, checkout with `persist-credentials: false`; builds with `--bundles app,dmg`, the signing secrets on the build step only, and stages the `.dmg`, the `.app.tar.gz`, its `.sig` and a `latest.json` written by a script, with platform `darwin-aarch64` and the CHANGELOG section as notes, into an artifact) and `publish` (`contents: write`, runs no repository code, downloads the artifact and creates the release). `latest.json` is written by a script, not by `tauri-action`, so one fewer third-party action sees the signing key. Third-party actions are pinned to full commit SHAs with the version as a comment; when bumping one, look the SHA up with `git ls-remote` (use the `^{}` line for annotated tags). Release procedure: bump the version, update `CHANGELOG.md` (replace "Unreleased" with the date), merge to `main`, then `git tag v1.3.0 && git push origin v1.3.0`. The workflow cannot be run locally.

Rust needs `. "$HOME/.cargo/env"` if cargo is not on PATH. typescript is pinned to 6.x because typescript-eslint does not support 7 yet.

Issue forms and the pull request template live in `.github/ISSUE_TEMPLATE/` (`bug.yml`, `feature.yml`, `config.yml` with blank issues off and links to CONTRIBUTING and the security policy) and `.github/pull_request_template.md`; keep them in sync with `CONTRIBUTING.md`, and send security reports to `SECURITY.md`, never to a public issue.

## Keeping this file current

Update AGENTS.md and README.md in the same change whenever the stack, commands, structure, or rules change.

The project is MIT licensed (`LICENSE`); `CONTRIBUTING.md` explains how to report bugs and propose changes.
