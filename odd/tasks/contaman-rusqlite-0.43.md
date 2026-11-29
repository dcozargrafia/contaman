# contaman — rusqlite 0.43 upgrade

Dependabot PR #15 bumps `rusqlite` from 0.37 to 0.43 and the rust job fails: the API changed. Since this is the database layer, the upgrade is a task of its own rather than a Dependabot merge. Read until `## Log`.
Branch dep/rusqlite-0.43, worktree ../contaman-wt/rusqlite (already rebased on main).

## Specs

- **S1** The workspace builds and all tests pass with `rusqlite` 0.43, with no business rule, schema, migration or on-disk format change: R1–R57 keep their behaviour, and the existing tests are not weakened or deleted to make the bump pass.
- **S2** Every behaviour the upgrade touches keeps its previous semantics: the database opens in WAL with foreign keys on, transactions and the `user_version` migrations behave the same, the pre-migration copy and the backups (R22–R27, R54–R57) produce the same files, and the API error codes stay identical (`src-tauri/src/error.rs` has no wildcard arm).
- **S3** If 0.43 makes a documented, deliberate behaviour change that the app must adopt (for example a default, a pragma or a connection flag), the spec (docs/spec.md) and AGENTS.md say so, and a test pins the new behaviour.

## Tasks

- [x] T1 — S1–S3 — writer (Risk: items 1 and 3, database layer) — commit: this commit

## Log

- **L1** (user, 2026-11-29): "me parece bien 1 y 2" — upgrade rusqlite as its own task instead of merging Dependabot's PR #15; keep #15 open and add the fixes on its branch ("me inclino por el 1": commit onto the Dependabot branch, then merge it once green).
- **L2** The branch was rebased onto main (c45b9ac) before this task started.
- **L3** Independent verifier died on provider quota twice-adjacent runs; the parent did the decisive compatibility check instead, on a COPY of Dani's real database in a temp dir: `Database::open_upgrading` opened it with rusqlite 0.43 / SQLite 3.54.1, read 3 accounts, 15 categories, 0 movements, 3 balances (sum 260367 cents), the first account's statement (0 lines, opening 40001) and the empty 2026-11 summary; no pre-migration copy was made (user_version already 3, correct). The originals were only read, never opened in place, and the copy was deleted.
