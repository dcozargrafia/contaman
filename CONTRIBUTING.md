# Contributing to contaman

contaman is a small personal project. Issues and pull requests are welcome; expect replies at a personal pace.

## Report a bug or ask for a feature

Open a GitHub issue and include:

- The app version (shown at the bottom of the sidebar) and your OS.
- The steps to reproduce the problem, or the use case for the feature.
- What you expected and what happened instead.

## Propose a change

1. Fork the repository and branch from `main` with a descriptive name (`fix/csv-quoting`, `feat/account-notes`).
2. Make the change. Use `pnpm`, not npm.
3. Commit with [Conventional Commits](https://www.conventionalcommits.org/), like the existing history (`feat(ui): …`, `fix(core): …`, `docs: …`).
4. Open a pull request against `main`.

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

- [docs/spec.md](docs/spec.md) is the source of truth. Business rules are referenced by ID (R1…R48). If your change alters behavior, say which rule it touches and update the spec in the same pull request. If the spec is silent or wrong, open an issue first.
- Accounts and categories are archived, never deleted (R4, R6).
- Amounts are integer cents, never floats (R2).
- Transfers are excluded from the monthly summary (R14).
- Domain rules and data access live in the Rust core crate, independent of the React UI.

## Building a local `.dmg`

`pnpm tauri build` also signs an update package and fails without the maintainer's signing key. To build locally, turn that off:

```sh
pnpm tauri build --bundles dmg --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

## License

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE).
