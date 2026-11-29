# Changelog

All notable changes to contaman are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.4.1] - 2026-11-29

### Changed

- Documentation: the repository now carries the conventions the code follows — `docs/code-style.md` (TypeScript, React, CSS, Rust, tests, language, spec first) and `design/system.md` (colour tokens, type, components, hard rules) — and `CONTRIBUTING.md` points to both.

## [1.4.0] - 2026-11-29

### Added

- Inicio is the first item of the sidebar and the view the app opens on: quick actions for a new gasto, ingreso or transferencia and for the movements of the current month, today's date, and a status panel with the update notice and the backup status. It shows no balances, and a quick action confirms the save without the amount (R49–R53).
- The database is copied next to itself before a new version migrates it, and the 3 newest copies are kept (R54–R57).
- `pnpm dev:app` runs a development build with its own data directory and window title, and `pnpm dev:seed` fills that data with sample accounts, categories and movements.
- Issue forms, a pull request template and a security policy for contributors.

### Changed

- `pnpm release:prepare X.Y.Z` sets the version in `package.json`, both `Cargo.toml` files and `Cargo.lock`, and moves the `Unreleased` entries of this file into the new version's section.
- CI checks that the three files that hold the app version agree, and runs a release build without publishing on the pull requests that touch the release workflow.
- Dependabot keeps the SHA-pinned GitHub Actions and the pnpm and Cargo dependencies current.

## [1.3.0] - 2026-11-29

### Added

- Movimientos exports the filtered rows to a CSV file for Spanish spreadsheets (`;` separator, decimal comma) (R41–R42).
- Choosing a category in Resumen opens Movimientos filtered by that month and category (R43).
- The app version is shown in the sidebar (R45).
- Automatic updates: on start the app checks GitHub Releases and, if a newer version exists, offers "Actualizar ahora" or "Más tarde"; it installs only after the choice, and only a package signed with the project's key (R47–R48).
- Versions and releases: each version has a changelog entry and a GitHub release with the `.dmg` built by CI (R46).

### Changed

- Saving with `N` keeps the Movimientos filters (R44).
- The specification moved from `docs/spec-v1.md` to `docs/spec.md`.

### Fixed

- Account and category names made only of combining marks are rejected (R38).
- A failed deletion of an old backup no longer fails the new backup (R39).
- Restoring a backup checks its foreign keys first and rejects an inconsistent one before touching the current data (R40).

## [1.2.0] - 2026-11-28

### Added

- Filters in Movimientos by month, account, category, type and text.
- Quick entry: the `N` key opens a new gasto form from any view.
- Account statement (Extracto): an account's movements with a running balance.
- Installable unsigned macOS `.dmg` with an app icon.

## [1.1.0] - 2026-11-28

### Added

- Automatic daily backups to a folder the user chooses, and restore from the Copias view.
- CI on GitHub Actions running the repository checks.

### Fixed

- Account and category names are unique ignoring accents (R21); existing duplicates are renamed with a " (2)" suffix.

## [1.0.0] - 2026-11-28

### Added

- First version: accounts, categories, movements (gasto, ingreso, transferencia), balances and adjustments, and the monthly summary, on a local SQLite database.
