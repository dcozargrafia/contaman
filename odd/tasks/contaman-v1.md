# contaman v1 — implementation

Implements docs/spec-v1.md (rules R1–R20). Core domain = Rust crate `core` with rusqlite; UI = React + TypeScript via typed Tauri commands.
Branch: feat/v1. One commit per task.

## Specs

- **S1** Scaffold: Tauri 2 + React + TypeScript (Vite) app and a Cargo workspace with a `core` crate independent of the UI. Formatting, linting, type checking and tests runnable on both sides (cargo fmt, clippy, cargo test; eslint, prettier, tsc, vitest). README.md and AGENTS.md list the real commands (AGENTS.md rule: "Update AGENTS.md and README.md in the same change whenever the stack, commands, structure, or rules change.").
- **S2** Database in `core`: initial schema, migrations, WAL mode, transactions. Spec rules R1, R2; architecture constraints in docs/spec-v1.md §6.
- **S3** Accounts and categories in `core`: create, edit, archive, unarchive, list. Spec rules R3, R4, R5, R6, R20, R21.
- **S4** Movements in `core` (gasto, ingreso, transferencia): create, edit, delete with validations. Spec rules R7, R9, R10, R17, R18.
- **S5** Balances and adjustments in `core`. Spec rules R8, R11, R12, R19.
- **S6** Monthly summary in `core`. Spec rules R13, R14, R15.
- **S7** Typed Tauri commands exposing `core` to React. Also set a strict Content Security Policy in src-tauri/tauri.conf.json (currently "csp": null), tested with the real IPC connection.
- **S8** UI: accounts view with balances and categories management. Spec R16 and docs/spec-v1.md §5. Visual spec: design/v1-views/01-sidebar-ledger.html (chosen direction); T8 also builds the app shell (sidebar navigation between the four views; Movimientos and Resumen may be placeholders until T9/T10).
- **S9** UI: movements list and forms. docs/spec-v1.md §5.
- **S10** UI: monthly summary view. docs/spec-v1.md §5, R13–R15.

## Tasks

- [x] T1 — S1 — writer — commit: d9bb4fa
- [x] T2 — S2 — writer (Risk: item 1, database format) — commit: f3fde7f
- [x] T3 — S3 — writer — commit: 0a9356f
- [x] T4 — S4 — writer — commit: 23a5e02
- [x] T5 — S5 — writer — commit: 80515b0
- [x] T6 — S6 — writer — commit: d2a5f4e
- [x] T7 — S7 — writer (Risk: items 2, 5) — commit: 5072621 (runtime CSP/IPC proven by the GUI run in L18)
- [x] T8 — S8 — writer — commit: bbf79ae
- [x] T9 — S9 — writer — commit: d36c879
- [x] T10 — S10 — writer — commit: 9cc4ece

## Log

- **L1** (user, approving the proposed 10-unit plan T1–T10 with core in Rust): "ok"
- **L2** (user, earlier): "haz el commit, crea un Readme y un Agents.md basicos que debemos ir actualizando confirme avancemos"
- **L3** Decision: core layer in Rust (rusqlite), recorded in docs/spec-v1.md §6–§7, committed with this document as the first commit on feat/v1.
- **L4** T1 verified: writer checks plus parent re-run of `pnpm install --frozen-lockfile`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `pnpm tauri build --debug --no-bundle` all exit 0; independent verifier found no defect (CSP advisory). Native review could not run: lens_context_budget_exceeded (Cargo.lock 4579 + pnpm-lock.yaml 2437 lines).
- **L5** (user, on how to close T1): "Desactivar la revisión automática en este clon" — receipt-driven review disabled for this clone (`gentle-ai review mode disable --scope clone`).
- **L6** (user, on the CSP): "En T7, junto con los commands (Recomendado)" — S7 extended with the CSP requirement.
- **L7** T2 verified: parent re-ran `cargo test -p contaman-core` (12 passed); independent verifier PASS (schema probes all rejected, no unwrap in library code). Gaps noted: no test that foreign keys stay on after `transaction()`; no test that a failing migration rolls back; `date` GLOB checks shape only, so T4 must validate real calendar dates; names had no uniqueness. Writer had no observed pre-implementation RED (disk filled); one mutation check observed.
- **L8** (user, on duplicate names): "No, el nombre es único (Recomendado)" — added R21; T3 adds a migration with unique indexes.
- **L9** T3 verified: parent re-ran `cargo test -p contaman-core` (35 passed); independent verifier PASS. Regression tests added for self-rename, upgraded-file duplicates, archived rename and unarchive-after-rejected-create. Advisory: NOCASE folds ASCII only ("Á" ≠ "á").
- **L10** T4 done: parent re-ran `cargo test -p contaman-core` (57 passed). Decisions: dates hand-validated (no dependency); edit may change type among gasto/ingreso/transferencia; an unchanged archived reference stays valid on edit, switching to an archived one is rejected; list order `date DESC, id DESC`; T4 hides ajuste rows from `list_movements`, rejects editing them (R19) and returns NotFound on deleting them, so T5 must take over ajuste listing and deletion. `list_movements` is unfiltered and unpaginated (filters left to T6/T9).
- **L11** Commit slice boundary: feat/v1 is past ~400 authored lines (T1–T4 ≈ 2500); split into chained PRs at publish time.
- **L12** T5 done: parent re-ran `cargo test -p contaman-core` (75 passed) and read the balance SQL. Decisions: the adjustment compares against the current balance (all movements, any date) inside one IMMEDIATE transaction; a zero difference creates nothing (`Ok(None)`); archived accounts cannot be adjusted; all-account balances include archived accounts; ajuste rows are listed with their signed amount and can be deleted but not edited (R19).
- **L13** T6 done: parent re-ran `cargo test -p contaman-core` (88 passed). Decisions: `monthly_summary(year, month)`; month range `date >= 'YYYY-MM-01' AND date < 'YYYY-MM-32'` (index-friendly, no rollover arithmetic); one snapshot query; breakdown ordered kind (expenses first), total desc, name, id; net excludes ajustes. The whole Rust domain (T2–T6) is done.
- **L14** T7: parent re-ran `pnpm test` (7 passed) and `cargo test -p contaman` (15 passed). Independent verifier: partial — static checks pass; empty capability permissions confirmed by Tauri source (app commands not ACL-gated without an app manifest, local origin); CSP matches Tauri docs. Unproven until a GUI run: IPC under the strict production CSP in WKWebView. UI rule for T8–T10: no inline `style` attributes (production `style-src 'self'` blocks them); use CSS files/classes. Contract gap: TS `ApiErrorCode` is not machine-checked against the Rust code list.
- **L15** (user, on UI design): "Primero direcciones de diseño en HTML (Recomendado)" — design directions before T8.
- **L16** Design directions written to `design/v1-views/`: `01-sidebar-ledger.html`, `02-notebook-tabs.html`, `03-dashboard-cards.html` (alternatives; none chosen yet).
- **L17** (user, choosing the design direction): "01 libro mayor" — design/v1-views/01-sidebar-ledger.html is the visual spec for T8–T10; handoff started for T8.
- **L18** (user, after running `pnpm tauri build --debug --no-bundle` and `./target/debug/contaman`: create account BBVA 1.234,56, create an expense category, adjust the balance, restart and check persistence): "todo perfecto" — IPC under the strict production CSP and the T8 views proven at runtime; T7 and T8 closed.
- **L19** T9: parent re-ran `pnpm test` (94 passed) and `pnpm typecheck` (clean); writer reported lint and format:check clean, RED as missing-module failure. Decisions where §5 is silent: delete asks for confirmation; client rejects unparsable/zero/negative amounts without calling the API; date uses `<input type="date">`; missing account/category shows "Elige las cuentas y la categoría del movimiento"; type change on edit resets the category to the new kind. Shared `.field` styling now also covers `select`. Commit d36c879. Runtime check pending.
- **L20** T10: parent re-ran `pnpm test` (102 passed) and `pnpm lint` (clean); writer reported typecheck and format:check clean, RED on assertions with a stub. Decisions where the spec is silent: previous/next month buttons with a "Noviembre 2026" label (no limits), bars as discrete `w5`…`w100` classes relative to the section maximum (strict CSP), empty month (no categories and ajustes 0) shows "No hay movimientos en este mes.", net and ajustes signed explicitly. Commit 9cc4ece. Runtime check of T9 and T10 pending.
- **L21** (user, after the GUI run of Movimientos and Resumen with the debug build): "todo bei" — T9 and T10 proven at runtime; all ten tasks closed.
