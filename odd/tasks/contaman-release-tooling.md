# contaman — Release tooling

Make releases harder to get wrong: one command prepares a version, CI checks the three version numbers agree, the CHANGELOG keeps an Unreleased section, and pull requests that touch the release pipeline get a full release build without publishing. Read until `## Log`.
Branch chore/release-tooling, worktree ../contaman-wt/release-tooling.

## Specs

- **S1** `pnpm release:prepare X.Y.Z`: validates X.Y.Z (semver, greater than the current version), sets it in package.json, src-tauri/Cargo.toml and crates/core/Cargo.toml (and refreshes Cargo.lock), renames `## [Unreleased]` in CHANGELOG.md to `## [X.Y.Z] - YYYY-MM-DD` (local date) and opens a new empty `## [Unreleased]` above it; refuses when the Unreleased section is empty; prints the next steps (PR, merge, tag). No network, no git commands.
- **S2** CHANGELOG.md gets a `## [Unreleased]` section at the top (currently 1.3.0 is the latest entry; Inicio, backup before migrating, development data and the GitHub templates are already merged and user- or contributor-visible: list them under Unreleased).
- **S3** CI: a check that fails when package.json, src-tauri/Cargo.toml and crates/core/Cargo.toml versions differ.
- **S4** Release dry run in CI: when a pull request touches .github/workflows/release.yml (or the version files / tauri config), run the release build end to end on macOS without publishing, including updater artifacts, latest.json and the artifact upload/download between jobs, so Dependabot bumps of those actions are really exercised. Pull requests from Dependabot or forks have no access to the signing secrets, so the dry run signs with a throwaway key generated in the job. The real release on a tag keeps using the real secrets and still publishes.
- **S5** Docs: AGENTS.md, README.md and CONTRIBUTING.md describe the release procedure with `release:prepare`, the Unreleased flow, the version check and the dry run.

## Tasks

- [x] T1 — S1–S5 — writer (Risk: item 5, release workflow and CI) — commit: this commit

## Log

- **L1** (user, 2026-11-29): "me parece bien" to the release script, the CI version check and the CHANGELOG Unreleased flow; "me parece bien 1 y 2" to adding a release dry run in CI after Dependabot bumped upload-artifact (4→7, #12) and download-artifact (4→8, #14), which CI never exercised.
- **L2** (user): "pr 18 mergeado" — batch 2 starts after the development-data PR.
