# contaman — Separate development data from the real database

`pnpm tauri dev` uses the same app identifier as the installed app (com.contaman.app), so development reads and writes the real database and settings in ~/Library/Application Support/com.contaman.app/. Read until `## Log`.
Branch chore/dev-data, worktree ../contaman-wt/dev-data.

## Specs

- **S1** A development configuration with its own identifier (e.g. com.contaman.app.dev) merged over tauri.conf.json, exposed as `pnpm dev:app`, so development uses its own data directory, database and settings; the installed app and release builds are unchanged. The window title shows it is the development build if that is cheap.
- **S2** `pnpm dev:seed`: fills the development database with invented sample data (a few accounts, categories, and movements of every type over several months) so Inicio, Movimientos, Resumen, filters and CSV export can be tried; it must refuse to touch the real data directory.
- **S3** Docs: README.md, CONTRIBUTING.md and AGENTS.md explain `pnpm dev:app`, `pnpm dev:seed`, that `pnpm dev` is Vite only, and how to try a copy of the real database in the development folder.

## Tasks

- [x] T1 — S1, S2, S3 — writer — commit: this commit

## Log

- **L1** (user, 2026-11-29, backlog and parallel work): "todas del 1 al 5"; "dale" to batch 1 with subagents in worktrees.
- **L2** (user, earlier): "apúntalo para hacerlo después" — when the parent found that tauri dev used the real database.
- **L3** (user, seed): "Sí, con datos de ejemplo (Recomendado)".
- **L4** Independent verifier: guard gap — a not-yet-existing child of a symlink to the real folder passed the guard and could create files there (not delete). Fixed: resolve the deepest existing ancestor; refuse a contaman.db symlink into the real folder.
- **L5** Verifier recheck of 2ffd1db: `..` in the missing part and relative paths from a cwd inside the real folder bypassed resolved(). User: "Regla simple y un último intento (Recomendado)": reject any `..` in --dir; make relative paths absolute with the current directory; then the existing component + symlink checks.
- **L6** Final verifier recheck of d22bbc0: S2 met; every bypass probe refused and the temp "real" folder never changed. Advisory left as is: -wal/-shm symlinks into the real folder are not checked, but no write reached it (only the links were removed).
