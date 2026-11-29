# contaman — Backup before migrating

Now that updates install with one click (R47–R48), a new version whose database migration fails or is wrong could damage the real data. Before applying pending migrations, the app makes a backup. Read until `## Log`; the Log holds the user's exact words.
Branch feat/backup-before-migrate, stacked on feat/inicio (PR #9) because both add spec rules; rules continue after R53.

## Specs

- **S1** Spec rules (after R53) and implementation: when the app starts and the database has pending migrations, it first makes a backup of the database as it is, then migrates. A fresh database (first launch, nothing to back up) makes no backup. If the backup cannot be made, the app does not migrate and does not open the data; it reports a clear error and the database stays unchanged. Where the backup goes and how it is named and kept are decided in T1 from the existing backup rules (R23–R27, R39) and reported to Dani.

## Tasks

- [x] T1 — S1 — writer (Risk: item 1, data safety on startup and migrations) — commit: 5502ef7

## Log

- **L1** (user, 2026-11-29, backlog choice): "todas del 1 al 5" — item 2 was "Copia de seguridad antes de migrar".
- **L2** (user, start): "dale" — after the proposal to start with the backup before migrating.
- **L3** T1 verified (independent verifier, commit 5502ef7): R54–R57 met. Copies go next to contaman.db as contaman-premigration-v<from>-to-v<to>-YYYY-MM-DD[-N].db, 3 newest kept. Advisories for later: retention orders by the date in the name (a clock set back could prune the copy just made); a regression test for a database whose last rows are only in the -wal sidecar.
- **L4** Native review of T1 (approved) advisories; user: "Corregir antes del PR (Recomendado)". Fixing: (a) retention never deletes the copy just made; (b) errors while listing/naming copies report premigration_backup; (c) a database with tables but user_version 0 is not treated as new; (d) R57 wording vs WAL checkpoint on close.
- **L5** Verifier recheck of 7b86063: fixes (a)–(d) met; the listing-failure test really ran (uid 501, not skipped).
