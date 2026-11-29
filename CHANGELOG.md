# Changelog

All notable changes to contaman are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.3.0] - Unreleased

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
