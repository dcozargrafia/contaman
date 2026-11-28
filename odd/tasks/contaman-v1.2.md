# contaman v1.2 — Daily use

Roadmap v1.2 from docs/spec-v1.md §8: filters and search in Movimientos, quick entry and keyboard shortcuts, account statement, unsigned macOS packaging.
Branch feat/v1.2, based on main 30c5a7f. Read until `## Log`; the Log holds the user's exact words.

## Specs

- **S1** Spec rules and §5 views in docs/spec-v1.md for the four v1.2 items, from L2. Roadmap text: "Filters and search in Movimientos: by month, account, category and text."; "Quick entry and keyboard shortcuts."; "Account statement: one account's movements with a running balance."; "Packaging: installable macOS app (.dmg, icon), unsigned (macOS warns on first open; no paid Apple Developer account)."
- **S2** Core: account statement — one account's movements (including transfers in and out and ajustes) in date order with the running balance after each line, starting from the opening balance; archived accounts included. User choice: "Desde Cuentas, todos los movimientos (Recomendado)".
- **S3** UI filters in Movimientos. User choice: "Combinables y se olvidan al salir (Recomendado)" — month, account, category, type and text at once; reset when leaving the view.
- **S4** UI quick entry. User choice: "Atajo dentro de la app (Recomendado)" — a key (e.g. N) opens the gasto form with today's date and the last account used; Enter saves.
- **S5** App + UI: account statement view, opened from Cuentas, through a typed command.
- **S6** App icon. User choice: "Lo genero yo y lo elegís (Recomendado)" — the parent proposes two or three generated options and the user picks one.
- **S7** Packaging: `pnpm tauri build` produces an unsigned .dmg with the chosen icon; README explains installing it and the first-open warning.

## Tasks

- [x] T1 — S1 — writer (docs) — commit: 0a75ef5
- [x] T2 — S2 — writer — commit: 711317c
- [x] T3 — S3 — writer — commit: 6d7d674
- [x] T4 — S4 — writer — commit: c304890
- [x] T5 — S5 — writer — commit: b93cdba
- [x] T6 — S6 — parent (image generation) + user choice — commit: b953f7e
- [x] T7 — S7 — writer (Risk: item 5, build and bundle configuration) — commit: b953f7e, 566df83

## Log

- **L1** (user, starting v1.2 after merging PR #3): "vamos"
- **L2** (user, v1.2 scope): "Combinables y se olvidan al salir (Recomendado)"; "Atajo dentro de la app (Recomendado)"; "Desde Cuentas, todos los movimientos (Recomendado)"; "Lo genero yo y lo elegís (Recomendado)"
- **L3** Decision (parent): filters run in the UI over the already loaded movements (single user, small data; filtering is presentation, not a business rule); the running balance is a domain calculation, so it lives in core (T2).
- **L4** T1 done: R28–R31 statement, R32–R34 filters (category never matches transferencia/ajuste; text ignores case and accents as R21; no note never matches), R35–R37 quick entry (archived last account → none preselected), §5 statement view, §6 packaging. Commit 0a75ef5.
- **L5** (user, on the first three generated icons: green ledger, gold coins, piggy bank): "Ninguno, generá otros"
- **L6** T2: Database::account_statement (statement.rs; one SELECT with window SUM; lines date then id ascending; effect, other_account_id, running balance; last balance = account_balance; archived ok; unknown → NotFound). RED not observed (tests and code in one pass; first compiled run 6/7, the failure was a test expectation). Parent re-ran `cargo test -p contaman-core statement` (7 passed). Commit 711317c. AGENTS.md sentence pending.
- **L7** (user, choosing from the second batch: wallet, scale, bars, receipt): "la cartera" — icon source `.pi/generated-images/contaman-icon-wallet.png` (terracotta wallet on a charcoal squircle, white background outside the squircle, so it needs transparent corners).
- **L8** T3: filters.ts + MovementFilters.tsx; normalizeText in src/shared/text.ts (ñ distinct, decomposed ñ handled); month picker lists months with movements; category filter hides transfers/ajustes. RED 12 failing, GREEN 141. Parent re-ran `pnpm test`. Commit 6d7d674. AGENTS.md sentence pending.
- **L9** T5: account_statement command + DTOs + contract fixture + accountStatement wrapper; AccountStatementView inside Cuentas (statementOf state, 'Extracto' on every row, archived included), styles in src/accounts/statement.css. RED observed (Rust compile, vitest 1/9 and 7/7), GREEN; writer: fmt, clippy, cargo test (34 app + 130 core), typecheck, lint, format clean; full pnpm test had 19 failures only in T4's in-progress QuickEntry.test.tsx. Parent re-ran `pnpm vitest run src/accounts src/api`. formatDate now copied a third time (follow-up). Commit b93cdba.
- **L10** T4: App-level keydown listener, QuickEntryDialog over any view, lastAccountUsed (highest id gasto/ingreso/transfer origin; ajustes ignored; archived → none), Enter in select submits, hint 'N: nuevo gasto' in sidebar foot; after save App remounts the current view (Movimientos filters reset). RED 19 failing, GREEN 24/24. Parent re-ran `pnpm test`. Commit c304890.
- **L11** T6/T7: source.png made transparent outside an 824px rounded rect (Swift/CoreGraphics, scratch deleted); `pnpm tauri icon` regenerated the set; android/ and ios/ removed by the parent (macOS-only). tauri.conf.json unchanged (targets all, identifier com.contaman.app). README Install section. Writer's dmg build failed first because T4/T5 test files were mid-edit (`pnpm build` passes now, parent re-ran) and the Finder styling AppleEvent timed out; with CI=true it produced target/release/bundle/dmg/contaman_0.1.0_aarch64.dmg (4.3 MiB). Commit b953f7e.
- **L12** formatDate unified in src/shared/dates.ts (three identical copies removed, src/backups/format.ts deleted) with a unit test. Parent re-ran `pnpm test` (175 passed). Commit 19927d1.
- **L13** T7 independent verifier: dmg contents, identifier com.contaman.app (same data dir as debug), transparent source.png, reproducible build PASS. Risk: bundle has only the linker ad-hoc signature, `codesign --verify --deep --strict` fails ("code has no resources but signature indicates they must be present"); fix: bundle.macOS.signingIdentity "-". README first-open text wrong for macOS 15+: Apple confirms Control-click no longer overrides Gatekeeper (support.apple.com/en-us/102445, support.apple.com/guide/mac-help/mh40617); use Privacy & Security → Open Anyway.
- **L14** T7 fix: bundle.macOS.signingIdentity "-" (ad-hoc, Signature=adhoc, sealed resources); rebuilt dmg 4.26 MiB; parent re-ran `codesign --verify --deep --strict` on the mounted app: exit 0. spctl: rejected (unnotarized, expected). README step 4 rewritten for macOS 15+ with the Apple Support link. Commit 566df83.
- **L15** (user, after installing the v1.2 dmg): "funciona todo bastante bien, pero me acabo de dar cuentra que en los formularios de introducir gastos o ingresos no hay campo para el concepto" — reproduced: the field exists but is labelled "Nota (opcional)" at the bottom of the form, while the list column says "Concepto", the filter "Buscar en el concepto" and the statement "Nota". Fix: one name, "Concepto", everywhere, and the field placed right after the amount.
- **L16** (user): "y otra cosa, estaría bien que la aplicación se abriese directamente con un poco más de ancho, porque siempre me toca agrandar el ancho" — window is 800×600 in tauri.conf.json.
- **L17** L15/L16 fix: 'Concepto (opcional)' after the amount in the movement form (quick entry too), statement column 'Concepto'; window 1100×720, min 900×600, centred. RED 9 failing, GREEN 179. Parent re-ran `pnpm test`. Commit 25124f4.
- **L18** (user, after reinstalling the dmg with the Concepto fix and the wider window): "todo está bien" — v1.2 proven at runtime from the installed dmg (quick entry, filters, statement, icon, first open, Concepto field, window size); all tasks closed.
- **L19** (user): "todo está bien, ahora me gustaría que borrásemos la base de datos para empezar a usarla"; choice "Base y carpeta de copias (Recomendado)" — parent deleted contaman.db, -shm, -wal and settings.json from ~/Library/Application Support/com.contaman.app (app not running); test backup files in the chosen test folder left untouched.
