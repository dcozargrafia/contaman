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
- **L3** (verifier, on bdcdd2a): S1, S2, S3 and S5 met; S4 not met. The dry run never ran `download-artifact` or the `latest.json` check: the `publish` job carried `if: github.event_name != 'pull_request' && !inputs.dry_run`, so the whole job — download and checks included — was skipped, and a called workflow whose job asks for `contents: write` while the caller grants `contents: read` can fail the run outright. Fixed by dropping `workflow_call` and `release-dry-run.yml`: `release.yml` itself now also runs on `pull_request` with path filters, with `build` (contents: read), `check` (contents: read; downloads the artifact and checks the assets and `latest.json`, always) and `publish` (contents: write; only `push` on `refs/tags/v*`). Advisories also fixed: the signing key and password are back in the build step's `env` only (expressions pick the repository value only when `DRY_RUN` is false, the throwaway key otherwise; no `GITHUB_ENV`), and the throwaway key is passed as content through a step output instead of a file path.
- **L4** First PR run (46304945923) failed in `Generate a throwaway signing key`: "Invalid value. Matching delimiter not found 'KEY_EOF'" — the key file has no trailing newline, so `cat` ran into the delimiter. Fixed by dropping the step outputs: the throwaway key and the `--config` override stay in `$RUNNER_TEMP` and the build step takes their paths (the CLI's own output states TAURI_SIGNING_PRIVATE_KEY accepts the key content or a path for `build`).
- **L5** Second PR run (46305102221): the build, the `.dmg` and the signed `.app.tar.gz` succeeded; it failed at the end with "failed to decode pubkey: Missing encoded key in public key". Cause: `tauri signer generate` already writes `<key>.pub` as the base64 text that `plugins.updater.pubkey` takes (verified: the content of ~/.tauri/contaman.key.pub equals the repo pubkey, and decoding it yields "untrusted comment: minisign public key: ..."), so encoding it again double-encoded it. Fixed: the step uses the file content as-is.
- **L6** Third PR run (46305832564): `build:success, check:success, publish:skipped` — the release pipeline (build, signed updater package, latest.json, upload/download artifact, assertions) ran end to end on a pull request with a throwaway key and published nothing. That is the proof the local checks could not give; the independent verifier had died on provider quota before this.
