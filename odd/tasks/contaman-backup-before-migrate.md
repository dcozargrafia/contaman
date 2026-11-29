# contaman — Backup before migrating

Now that updates install with one click (R47–R48), a new version whose database migration fails or is wrong could damage the real data. Before applying pending migrations, the app makes a backup. Read until `## Log`; the Log holds the user's exact words.
Branch feat/backup-before-migrate, stacked on feat/inicio (PR #9) because both add spec rules; rules continue after R53.

## Specs

- **S1** Spec rules (after R53) and implementation: when the app starts and the database has pending migrations, it first makes a backup of the database as it is, then migrates. A fresh database (first launch, nothing to back up) makes no backup. If the backup cannot be made, the app does not migrate and does not open the data; it reports a clear error and the database stays unchanged. Where the backup goes and how it is named and kept are decided in T1 from the existing backup rules (R23–R27, R39) and reported to Dani.

## Tasks

- [ ] T1 — S1 — writer (Risk: item 1, data safety on startup and migrations) — commit: pending

## Log

- **L1** (user, 2026-11-29, backlog choice): "todas del 1 al 5" — item 2 was "Copia de seguridad antes de migrar".
- **L2** (user, start): "dale" — after the proposal to start with the backup before migrating.
