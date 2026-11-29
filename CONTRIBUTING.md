# Contributing to contaman

contaman is a small personal project. Issues and pull requests are welcome; expect replies at a personal pace.

## Report a bug or ask for a feature

Open a GitHub issue: the repository offers structured forms for a bug and for a feature (`.github/ISSUE_TEMPLATE/`), and blank issues are turned off so nothing important is missing. Either way, describe:

- The app version (shown at the bottom of the sidebar) and your macOS version.
- The steps to reproduce the problem, or the use case for the feature.
- What you expected and what happened instead.

Please do not paste personal data or real amounts; use made-up account names and figures.

## Propose a change

1. Fork the repository and branch from `main` with a descriptive name (`fix/csv-quoting`, `feat/account-notes`).
2. Make the change. Use `pnpm`, not npm. Follow [docs/code-style.md](docs/code-style.md) for the conventions the code already follows. Follow [design/system.md](design/system.md) when you touch a screen: tokens, typography, components and the rules they obey.
3. Commit with [Conventional Commits](https://www.conventionalcommits.org/), like the existing history (`feat(ui): …`, `fix(core): …`, `docs: …`).
4. Open a pull request against `main` and fill in `.github/pull_request_template.md`: what and why, the spec rules touched, how you tested it, and its checklist.
5. If the change is visible to the user, add one line under `Unreleased` in [CHANGELOG.md](CHANGELOG.md). The release procedure (`pnpm release:prepare`, see [Releasing (maintainers)](#releasing-maintainers)) moves those lines into the section of the new version.

## Development data

Do not run the app with `pnpm tauri dev` while you work on it: it uses the same bundle identifier as the installed app, so it reads and writes your real database. Use `pnpm dev:app` instead, which merges `src-tauri/tauri.dev.conf.json` (identifier `com.contaman.app.dev`) and so keeps its own data directory, database and settings. `pnpm dev` is only the Vite dev server, without the app.

`pnpm dev:seed` puts sample accounts, categories and movements of every type into the development database, and refuses the real data directory. `pnpm dev:seed --force` replaces what is already there. See the [README](README.md#run-and-develop) for the details and for copying your real database into the development folder.

## Checks

These must pass before a pull request (CI runs the same ones):

```sh
pnpm typecheck
pnpm lint
pnpm format:check
pnpm test

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

See the [README](README.md#run-and-develop) for the requirements.

## Rules to respect

- [docs/spec.md](docs/spec.md) is the source of truth. Business rules are referenced by ID (R1…R57). If your change alters behavior, say which rule it touches and update the spec in the same pull request. If the spec is silent or wrong, open an issue first.
- Accounts and categories are archived, never deleted (R4, R6).
- Amounts are integer cents, never floats (R2).
- Transfers are excluded from the monthly summary (R14).
- Domain rules and data access live in the Rust core crate, independent of the React UI.

## Report a security vulnerability

Do not open a public issue for a security problem. Report it privately through GitHub private vulnerability reporting: the **Security** tab of the repository, then **Report a vulnerability**. See [SECURITY.md](SECURITY.md) for what to include and what to expect.

## Releasing (maintainers)

1. `pnpm release:prepare X.Y.Z` sets the version in `package.json`, `src-tauri/Cargo.toml`, `crates/core/Cargo.toml` and `Cargo.lock`, and turns `Unreleased` in [CHANGELOG.md](CHANGELOG.md) into `## [X.Y.Z] - <today>`, opening a new empty `Unreleased` above it. It refuses a version that is not greater than the current one and an empty `Unreleased` section, and runs no git command; it prints the steps that are left.
2. Read the new changelog section, open the pull request and merge it to `main`.
3. Tag the merge commit and push the tag; the release workflow does the rest.

```sh
git tag v1.4.0 && git push origin v1.4.0
```

`pnpm release:check` fails when the three files that carry the version disagree, and CI runs it on every pull request. A pull request that touches the release workflow, the version files or one of the lockfiles also runs the release build on macOS without publishing: `.github/workflows/release.yml` runs its build and artifact-check jobs, signs with a key generated in the job instead of the repository one, and skips only the job that creates the release. A pipeline broken by a dependency or an action bump is therefore caught before the tag instead of by it.

## Building a local `.dmg`

`pnpm tauri build` also signs an update package and fails without the maintainer's signing key. To build locally, turn that off:

```sh
pnpm tauri build --bundles dmg --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

## License

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE).
