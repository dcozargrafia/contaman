# contaman — Specification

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
- MCP server (planned for v1.4, see Roadmap).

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

**Account statement**

- **R28.** The account statement of an account lists every movement that touches it: its `gasto` and `ingreso`, the `transferencia` where it is the origin or the destination, and its `ajuste`. Lines are in date order, oldest first; movements of the same date follow the order in which they were created.
- **R29.** Each line shows the balance of the account after that line. The first line starts from the opening balance and applies the effect of each movement as in R12. The balance after the last line equals the current balance of the account (R12). An account with no movements has no lines.
- **R30.** A transfer line shows the other account (the destination on the origin's statement, the origin on the destination's) and its effect on the balance is negative on the origin and positive on the destination (R11).
- **R31.** The statement works for archived accounts too (R4).

**Movement filters**

- **R32.** The movements list can be filtered by month, account, category, type and text, all at once. A movement is shown only if it matches every filter that is set (AND); a filter that is not set matches everything.
- **R33.** Filter semantics: _month_ matches the movements whose date is in that calendar month; _account_ matches a movement that touches that account, so a `transferencia` matches by either its origin or its destination; _category_ matches the movements with that category, so `transferencia` and `ajuste` never match while a category is set; _type_ matches one of `gasto`, `ingreso`, `transferencia`, `ajuste`; _text_ matches the movements whose note contains the text, ignoring letter case and accents as in R21 (a movement without a note never matches a text).
- **R34.** Filters are only a way of viewing the list: they never change or delete data. They are forgotten when the user leaves the movements view; the next time it opens, no filter is set. (Since v1.3, saving a movement with the `N` quick entry does not count as leaving the view, see R44; R43 opens the view with a month and a category already set.)

**Quick entry**

- **R35.** Pressing the `N` key anywhere in the app opens the form to create a `gasto`, with today's date (local date) and the last account used already filled in. Pressing `Enter` in the form saves it, with the same validation as any other `gasto`.
- **R36.** The `N` key does nothing while a dialog is open or a text field has the focus, so typing the letter never opens the form.
- **R37.** The last account used is the account of the most recently created `gasto` or `ingreso`, or the origin account of the most recently created `transferencia`, whichever was created last (`ajuste` does not count). If there is none, or that account is archived (R4), no account is preselected.

**Name validation (v1.3)**

- **R38.** A name whose normalized key (R21) is empty is rejected, for accounts and for categories. This happens when the name has only combining marks (accents without a base letter), so it would look empty and every such name would collide.

**Backups, advisories (v1.3)**

- **R39.** Backup retention (R24) reports success when the new backup was made, even if deleting an old backup fails. The failed deletion does not turn the backup into an error.
- **R40.** Before restoring a backup (R26), the app checks it with SQLite `foreign_key_check`. A backup that fails the check is rejected and the current database is not replaced.

**Export to CSV (v1.3)**

- **R41.** The user can export to a CSV file the movements that the Movimientos view shows at that moment, with the filters of R32–R33 applied (no filter set: all movements), in the same order as the list. The export is read-only: it never changes data. The file is saved through the native "Guardar como" dialog, which proposes `contaman-movimientos-YYYY-MM-DD.csv` (today's local date); if the user cancels, nothing is written.
- **R42.** The CSV is made for Spanish spreadsheets (Excel, Numbers): the separator is `;`, amounts have a decimal comma and no thousands separator (for example `12,50`), and the file is UTF-8 with a byte order mark (BOM) so accents and "ñ" open correctly. The first row is the header `Fecha;Tipo;Cuenta;Cuenta destino;Categoría;Concepto;Importe`, followed by one row per movement shown, with CRLF line ends. _Fecha_ is `dd/mm/yyyy`; _Tipo_ is the Spanish name shown in the UI (`gasto`, `ingreso`, `transferencia`, `ajuste`); _Cuenta_ is the account (the origin for a `transferencia`); _Cuenta destino_ is filled only for a `transferencia`; _Categoría_ only for `gasto` and `ingreso`; _Concepto_ is the note (empty if none); _Importe_ is signed, with no currency symbol: `gasto` negative, `ingreso` positive, `transferencia` positive (the amount moved), `ajuste` with its own sign. A field containing `;`, `"` or a line break is wrapped in double quotes, with inner quotes doubled.

**Summary to movements (v1.3)**

- **R43.** Choosing a category in the monthly summary opens Movimientos with the month filter set to the month shown and the category filter set to that category (R32–R33). The user can then change or clear the filters as usual.
- **R44.** Saving a movement with the `N` quick entry (R35) keeps the filters currently set in Movimientos. Leaving the view still forgets them (R34).

**Versions and releases (v1.3)**

- **R45.** The app has a version number, 1.3.0 for this release, shown in the UI.
- **R46.** Each version has an entry in a changelog and a GitHub release with the `.dmg` attached, built by CI.

**Automatic updates (v1.3)**

- **R47.** When the app starts, it checks GitHub Releases for a version newer than the running one. If there is one, it shows a notice with the choices "Actualizar ahora" and "Más tarde". If there is none, or the check fails, the app works as usual and shows no error that blocks it.
- **R48.** The app never installs an update by itself: it installs only after the user chooses "Actualizar ahora". Updates are signed with the project's own key pair; the app installs only an update whose signature verifies. The private key is never in the repository.

**Start view (Inicio)**

- **R49.** Inicio is the first item of the sidebar and the view the app opens on. It shows the app name, today's local date written out in Spanish and the quick actions: _Nuevo gasto_ (with the `N` hint of R35), _Nuevo ingreso_, _Nueva transferencia_ and _Ver movimientos del mes_. The first three open the movement form of their type: _Nuevo gasto_ with the defaults of R35 and R37 (today's local date and the last account used), the other two with the form's own defaults. _Ver movimientos del mes_ opens Movimientos (R32–R33) with only the month filter set to the current local month.
- **R50.** Inicio never shows balances, amounts, account figures or movement details. It makes no request for accounts, balances, movements or the monthly summary, and loads the accounts and categories the movement form needs only after the user chooses an action.
- **R51.** After saving from a quick action of Inicio the app stays on Inicio and shows a short confirmation that does not include the amount.
- **R52.** Inicio has a "Estado" panel with the update notice of R47–R48, which is shown only there and not as a banner in the other views, and the backup status: the state of the last automatic backup (R22), or the warning of R25 with a way to choose the folder (R23). Every other view keeps showing the fixed warning of R25 while no folder is chosen. The version of R45 stays in the sidebar foot.
- **R53.** The `N` shortcut (R35–R36) keeps working from every view, Inicio included.

**Backup before migrating**

- **R54.** When the app starts and the database it opens still needs a migration (the file's schema version is older than the app's), the app first makes a copy of the database exactly as it is, and only then migrates. A brand-new database (no file yet, or a file with no table at all) is not copied, and neither is a file written by a newer contaman. A file that records no version but already holds tables is not brand-new: it is copied like any other older file.
- **R55.** The copy is a consistent copy made with SQLite's online backup (R27). It is named `contaman-premigration-v<from>-to-v<to>-YYYY-MM-DD.db` (`-N`, N ≥ 2, when that name is already taken) with today's local date, and it is written next to the database in the app data directory, never in the backup folder (R23): that folder may not be chosen yet, or may be unplugged, exactly when the data must not be touched. It is not a backup of R22–R24: the Copias view does not list it and the daily retention never deletes it.
- **R56.** contaman keeps the 3 newest pre-migration copies and deletes older ones. The copy just made is always one of the three it keeps, even when its date is older than the others (the clock was set back): date order alone could delete the very copy that protects the data. It never deletes any other file, and a copy it cannot delete is left in place without failing startup (as R39).
- **R57.** If the pre-migration copy cannot be made, for any reason (the directory of the database cannot be read, the copy itself fails, it cannot be renamed to its final name), the app does not migrate and does not open the data: it reports an error that says so, and the data is unchanged because no migration ran. The main file's bytes can still differ from before: a database in WAL mode moves the content of its `-wal` sidecar into the main file when the last connection closes, which changes no data. So R57 promises the same data, not a byte-identical file. A migration that fails after the copy keeps rolling back as before; its error says that a copy was saved before migrating, and the copy stays next to the database.

## 5. Screens / views (functional level)

- **Inicio (start view), first in the sidebar and the view the app opens on:** the app name, today's local date written out in Spanish, the quick actions of R49 and a "Estado" panel with the update notice and the backup status (R49–R53). It never shows balances, amounts or movement details (R50).
- **Accounts view:** list of accounts with their current balances; create, edit, archive, and unarchive accounts. Account editing is confirmed.
- **Categories management:** create, edit, archive, and unarchive categories.
- **Movements list:** list of movements with create, edit, and delete. Since v1.2 it also has the filters of R32–R34 (month, account, category, type and text, combinable, reset when leaving the view) and the `N` quick entry of R35–R37. Since v1.3 it also has a button to export what it shows to CSV (R41–R42), it can open already filtered by month and category from the summary (R43), and saving with `N` keeps its filters (R44).
- **Monthly summary:** summary for a selected month as described in R13–R15. Since v1.3, choosing a category opens Movimientos filtered by that month and category (R43).
- **Account statement (v1.2):** opened from the accounts view for one account, active or archived. It shows the account's name and the lines of R28–R31: date, type, the other account for a transfer, the concepto (the movement note), the amount with its sign and the balance after the line, starting from the opening balance. The user can go back to the accounts view.
- **Copias (backups) view:** choose the backup folder, see the available backups, and restore one after confirming (R23, R26). While no folder is chosen, the fixed warning of R25 is visible in the app: inside Inicio's status panel and as a banner at the top of every other view (R52).
- **Backup before migrating (startup):** when the database needs a migration, the app copies it before opening it (R54–R57). If the copy fails, no view can load the data and the app shows the message of R57, because no migration ran and the data is unchanged.
- **Version and updates (v1.3):** the app version is visible in the UI (R45). On start, when a newer version exists, a notice in Inicio's status panel offers "Actualizar ahora" or "Más tarde" (R47–R48, R52).

No further UI details are specified in v1.

## 6. Architecture constraints (v1)

- Domain rules and data access live in a core layer independent of the React UI, so the v1.4 MCP process can reuse it.
- Two processes are expected to use the same SQLite file later: use WAL mode and transactions.
- The core layer is a Rust crate (working name `core`) using `rusqlite`; the Tauri app exposes it to the React UI through typed Tauri commands, and the v1.4 MCP server will be a separate Rust binary reusing the same crate.
- **Database driver (rusqlite 0.43):** the crate uses `rusqlite` with `bundled` (SQLite compiled into the binary, 3.54.1), `backup` and `fallible_uint`. Since 0.43, `ToSql`/`FromSql` for `usize` and `u64` exist only behind `fallible_uint`, and the migration runner reads and writes `user_version` as `usize`, so the feature is required. It restores the behaviour before 0.43: a value that does not fit in `i64` is a conversion error, never a silent wrap. Nothing else changes: WAL, foreign keys, the busy timeout, the migrations, the online backup and the pre-migration copy behave as before, and the schema and the on-disk format are unchanged.

- **Packaging (v1.2):** the app is built as an unsigned macOS `.dmg` with the app icon (`pnpm tauri build`). It is not signed or notarized, so macOS warns the first time it is opened and the user has to allow it explicitly. There is no paid Apple Developer account. This is a distribution matter with no business rule.

## 7. Key decisions

- **Tauri over GPUI:** GPUI is pre-1.0, has sparse documentation, and is all-Rust; Tauri allows a React/TypeScript UI.
- **Transfers as their own type:** modeling a transfer as an income plus an expense would inflate the summary.
- **Integer cents:** avoids floating-point errors (e.g. 0.1 + 0.2).
- **MCP deferred to v1.4:** domain rules will still change during v1, and the MCP server should come after data safety (v1.1) and the Movimientos filters (v1.2) that the agent will also use.
- **Core layer in Rust:** one implementation of the rules and one SQLite driver for both processes; real transactions (`tauri-plugin-sql` uses a connection pool and does not reliably support BEGIN/COMMIT, see tauri-apps/plugins-workspace#886); domain rules testable with `cargo test` without the UI; Tauri already requires Rust. The v1.4 MCP server will use the official Rust MCP SDK (`rmcp`). Trade-off accepted: Dani learns Rust for the core.
- **No login in v1:** in a local app, a login without database encryption protects nothing (the file is readable with `sqlite3`); real protection would require SQLCipher, and preparing for multi-user now would be YAGNI.

## 8. Roadmap

### v1.1 — Data safety

Shipped. Merged in PR #3.

- **Automatic backups:** the app makes them by itself (no manual step) to a folder the user chooses (e.g. iCloud Drive or an external disk), so they survive a disk failure. Restore is a user action.
- **Missing database tests:** foreign keys stay on after `transaction()`; a failing migration rolls back.
- **Unique names ignoring accents:** `NOCASE` folded ASCII only, so "Alimentación" and "Alimentacion" counted as different (R21). Done with an index migration over a stored normalized key; existing duplicates are renamed with a " (2)" suffix.
- **CI on GitHub Actions:** runs the repository checks (`pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm test`; `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`).

### v1.2 — Daily use

Shipped. Merged in PR #4.

- **Filters and search in Movimientos:** by month, account, category and text.
- **Quick entry and keyboard shortcuts.**
- **Account statement:** one account's movements with a running balance.
- **Packaging:** installable macOS app (.dmg, icon), unsigned (macOS warns on first open; no paid Apple Developer account).

### v1.3 — Polish

Shipped. Merged in PR #7. Rules R38–R48.

- **Export movements to CSV:** read-only, for spreadsheets or other apps; complements backups.
- **From the monthly summary to its movements:** choosing a category in Resumen opens Movimientos already filtered by that month and category.
- **Quick entry keeps the Movimientos filters:** saving with `N` no longer resets them.
- **Minor verifier advisories from v1.1:**
  - Reject names whose normalized key is empty (only combining marks).
  - Backup retention reports success when the new backup was made, even if deleting an old one fails.
  - Run `foreign_key_check` on a backup before restoring it.
- **Rename this specification** so it no longer reads as v1-only (title and file name, e.g. `docs/spec.md`). The rename happens in v1.3.
- **Versions and GitHub releases:** version numbers in the app, a changelog, and the `.dmg` attached to each release.
- **Automatic updates:** the app checks GitHub Releases for a newer version and installs it after the user confirms, using `tauri-plugin-updater` with its own signing key pair (the private key lives only in the CI secrets, never in the repository). Requires making the GitHub repository public, decided by Dani for v1.3; before that, review the git history for secrets and what becomes public.

### Inicio — start view (in progress)

In progress (branch feat/inicio). Rules R49–R53.

- **A start view that shows no amounts:** the app opens on Inicio, with quick actions (new gasto, new ingreso, new transferencia and the movements of the current month) and one status panel for the update notice and the backups, so opening the app never shows balances.

### Backup before migrating (in progress)

In progress (branch feat/backup-before-migrate, stacked on feat/inicio). Rules R54–R57.

- **A copy before any migration:** changing the schema is the riskiest moment for the data, and since v1.3 updates install with one click (R47–R48), a wrong migration would reach the real database of every user. Before migrating, the app copies the database next to itself (the 3 newest copies kept); if the copy fails it does not migrate and says so.

### v1.4 — MCP server

Moved from v1.1, and after the v1.3 polish: it should come after data safety and the filters the agent will also use.

- Built on the same core with the official Rust SDK `rmcp`.
- Permissions: the agent can read, create, edit and delete.
- Deleting movements and archiving accounts or categories always require human confirmation via MCP elicitation (spec 2025-06-18; `rmcp` feature `elicitation`).
- If the client does not declare the elicitation capability, those actions are rejected; the user performs them in the app.

### v1.5 — Planning

- **Recurring movements:** the app proposes them and the user creates them (never created automatically).
- **Budgets per category.**
- **Trends over time and a yearly summary.**
- **Dark mode** following the macOS appearance.

### v2 — Larger model changes

- **Tags:** independent of categories; a movement can have zero or more tags. Totals per tag are a separate view and do not add up to the month total.
- **Database encryption and app lock:** SQLCipher; see the "No login in v1" key decision.
- **End-to-end tests of the app.**
- **Bank CSV import**, later than the rest of v2: deceptively hard (per-bank formats, deduplication, categorization).

### Out of scope

- Multiple currencies.
- Login (deferred, see Key decisions).

## 9. Open decisions

None at the moment.

Resolved: **MCP permissions** (read, create, edit and delete, with human confirmation for destructive actions) are decided in §8, v1.4.
