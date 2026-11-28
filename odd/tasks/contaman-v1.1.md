# contaman v1.1 — Data safety

Roadmap v1.1 from docs/spec-v1.md §8 (commit a03e14e, PR #2): automatic backups, missing database tests, accent-insensitive unique names, CI.
Branch feat/v1.1, based on docs/roadmap-v1x. Read until `## Log`; the Log holds the user's exact words.

## Specs

- **S1** Spec rules for backups in docs/spec-v1.md (new rules after R21), from the user's answers in L2: "Al abrir, como mucho una por día"; "Las últimas 7"; "Aviso fijo en la app hasta elegirla"; "Elegís copia, confirmás y se guarda la actual". Roadmap text: "the app makes them by itself (no manual step) to a folder the user chooses (e.g. iCloud Drive or an external disk), so they survive a disk failure. Restore is a user action."
- **S2** Core: create a consistent backup of the open database into a given folder (SQLite online backup, safe while the app runs), at most one per calendar day, keep the 7 most recent backups made by contaman and delete older ones, list backups, restore a chosen backup into the open database after first saving a backup of the current one.
- **S3** App: the chosen backup folder is stored outside the database (restoring an old backup must not change it); on startup, if a folder is set, make the daily backup; typed Tauri commands to get/set the folder (native folder picker), list backups, restore; errors as stable codes.
- **S4** UI: a Copias (backups) place in the app to choose the folder, see the backups and restore one with confirmation; a fixed warning visible in the app while no folder is chosen ("Aviso fijo en la app hasta elegirla").
- **S5** Missing database tests (roadmap): "foreign keys stay on after `transaction()`; a failing migration rolls back."
- **S6** Unique names ignoring accents (roadmap): "today `NOCASE` folds ASCII only, so "Alimentación" and "Alimentacion" count as different (R21). Needs an index migration."
- **S7** CI on GitHub Actions (roadmap): "runs the repository checks (`pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm test`; `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`)."

## Tasks

- [x] T1 — S1 — writer (docs) — commit: 6152ad8
- [x] T2 — S2 — writer (Risk: item 1, restore replaces stored data) — commit: 6332139, 123e5f7
- [x] T3 — S3 — writer (Risk: items 2, 5, dialog plugin dependency and capability) — commit: cc00e5b
- [x] T4 — S4 — writer — commit: 47c6be5
- [x] T5 — S5 — writer — commit: 176b8e9
- [x] T6 — S6 — writer (Risk: item 1, index migration on existing data) — commit: c47ceac, 0350872
- [x] T7 — S7 — writer (Risk: item 5, CI) — commit: 2caa775, 3e81ff5

## Log

- **L1** (user, accepting to open PR #2 and then start v1.1 with automatic backups): "dale"
- **L2** (user, backup behaviour): "Al abrir, como mucho una por día (Recomendado)"; "Las últimas 7"; "Aviso fijo en la app hasta elegirla (Recomendado)"; "Elegís copia, confirmás y se guarda la actual (Recomendado)"
- **L3** Decision (parent): the backup folder setting lives outside the database so restoring a backup cannot change where backups go; consistency via the SQLite online backup API, not a file copy.
- **L4** T1 done: rules R22–R27 and the Copias view added to docs/spec-v1.md; format:check clean. Commit 6152ad8.
- **L5** T7: workflow .github/workflows/ci.yml (jobs frontend, rust; empty dist for generate_context; pnpm 12, Node 24). Prettier parsed the YAML; cargo check -p contaman passes with empty dist. Not run on GitHub yet. Commit 2caa775.
- **L6** T7 independent verifier: PASS on apt packages, pnpm 12 + lockfile 9.0, empty dist (clippy on macOS), S7 commands/triggers/permissions. Advisory applied: pin runs-on ubuntu-24.04 (ubuntu-latest moves to 26.04). Still unverified until the first GitHub run.
- **L7** T2: parent re-ran `cargo test -p contaman-core backups` (14 passed); writer reported fmt, clippy, cargo test (102 core + 15 app), pnpm typecheck/test clean. Decisions: names `contaman-YYYY-MM-DD[-N].db`; the pre-restore backup counts as that day's backup; restore never prunes (8 copies until the next daily_backup); list_backups is a free function. Known gaps: migration failing after the restore copy leaves old-schema data; only quick_check. Commit 6332139.
- **L8** T2 independent verifier: R22, R24, R27 and restore inputs PASS (strict names, no traversal, symlinks/dirs untouched). Defect (medium): restore copies into the live DB before migrate, so a failing migration leaves old-schema data that Database::open cannot reopen (startup_failed lockout). Fix: migrate a temp copy first, then pre-restore backup, then copy. Advisories not fixed: retention remove_file error returns Err after a made backup; stale non-SQLite .tmp fails one attempt; quick_check has no foreign_key_check.
- **L9** T2 fix: restore migrates a `<name>.restore.tmp` scratch copy first; only then the pre-restore backup and the copy into the live DB. Regression test observed RED then GREEN; parent re-ran `cargo test -p contaman-core backups` (15 passed). Commit 123e5f7. T2 closed.
- **L10** T5: two tests added (foreign keys after committed and rolled-back transactions; a failing migration 2 leaves the v1 file at user_version 1 with data unchanged). Both pass on existing code (no defect). Parent re-ran `cargo test -p contaman-core database::`. Commit 176b8e9.
- **L11** (user, on accent duplicates found by the T6 migration): "jpero todavía no hay base de datos. no se ha usado la app en serio todavía, pero bueno, qué me recomiendas?" — Parent recommendation applied: rename the later duplicate with a " (2)" style suffix so the migration never blocks startup.
- **L12** T3: settings.json (backupFolder) in app_config_dir, atomic write; startup daily_backup never blocks (lastAutomatic failed); commands backup_status, choose_backup_folder (Rust-side tauri-plugin-dialog, no capability permission; makes today's backup at once, stores the folder only if it works), list_backups, restore_backup(fileName); new codes no_backup_folder, settings_io; chrono (clock only). Parent re-ran `pnpm test` (105 passed); writer reported fmt, clippy, cargo test (32 app + 105 core), typecheck, lint, format:check, tauri build clean. RED exception: settings.rs tests written with the code. Untested: native picker, local_today. Commit cc00e5b.
- **L13** T6: name_key = NFD, strip combining marks, lowercase (crate unicode-normalization); migration 3 adds name_key, backfills, renames later duplicates " (2)", " (3)"…, replaces the NOCASE indexes with UNIQUE name_key indexes; SCHEMA_VERSION 3; categories unique across both kinds (unchanged scope). RED by stubbing accent stripping (9 failed), GREEN 115. Open: NFD folds ñ to n (año = ano). AGENTS.md sentence pending (T4 holds AGENTS.md). Commit c47ceac.
- **L14** T3 independent verifier: PASS on security (dialog called from Rust only; plugin commands rejected by the ACL without a capability, source-read), dependencies (tauri 2.12.7, plugin-dialog 2.8.4, chrono clock only; plugin-fs pulled in, not registered), R22–R26 correctness and locking; clippy and tests clean in a clone. Low risks accepted: choosing a folder fails while startup_failed; concurrent choose_backup_folder interleaving. T3 closed.
- **L15** (user, on ñ in name_key): "La ñ es distinta (Recomendado)" — ignore tildes and diaeresis, keep ñ distinct; T6 writer continued.
- **L16** T4: Copias view (folder, choose/change, last automatic result, list newest first, restore with confirmation), banner on every view while no folder ("No hay carpeta para las copias de seguridad: contaman no hace copias hasta que elijas una."), status loaded once in App. Parent re-ran `pnpm test` (126 passed). Not run in the GUI yet. formatDate duplicated in src/backups/format.ts and MovementsView (follow-up). Commit 47c6be5.
- **L17** T6 ñ fix: name_key keeps U+0303 after n/N; tests Año/Ano coexist, año/AÑO collide, Pingüino/Pinguino collide; R21 updated. Parent re-ran `cargo test -p contaman-core` (119 passed). Commit 0350872.
- **L18** T6 independent verifier: PASS on name_key (ñ precomposed and decomposed), migration 3 (37-row collision probe: unique keys, ids and movements kept, FK check empty; mid-migration failure rolls back to v2), write paths, backups; 119 tests and clippy clean. Advisories: marks-only names get an empty key (second one gives a misleading DuplicateName); migration does not trim hand-edited names. Follow-up (after the GUI run, to avoid editing core during the build): add the verifier's three regression tests. T6 closed.
- **L19** (user, after the GUI run of the Copias view: warning, choose folder, backup created, restore with confirmation and pre-restore copy, reopen without a second backup, accent and ñ names): "he hecho las pruebas y todo bien" — T4 proven at runtime and closed.
- **L20** T6 regression tests from the verifier (accent variants renamed to the first free number, migration 3 failing at the second table, decomposed ñ lower and upper case): 4 tests pass on existing code. Parent re-ran `cargo test -p contaman-core` (123 passed). Commit dcf77d6.
- **L21** T7: CI passed on GitHub on draft PR #3: run 46144768686 (first PR head) and run 46144971890 (head 9380788), jobs frontend and rust both success. T7 closed; all v1.1 tasks closed.
