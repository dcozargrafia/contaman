## What and why

<!-- What changes, and which problem it solves. Link the issue if there is one. -->

## Spec rules touched

<!-- The rule IDs this changes or adds (R1, R2, …), or "none: no behavior change". docs/spec.md is the source of truth. -->

## How it was tested

<!-- The commands you ran and what you saw. Manual steps too, if the change has a visible effect. -->

## Checklist

- [ ] Tests added or updated for the change (or: docs-only, no behavior to test).
- [ ] The seven checks pass: `pnpm typecheck`, `pnpm lint`, `pnpm format:check`, `pnpm test`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] Docs updated: `docs/spec.md` when behavior or a rule changes, README/AGENTS when the stack, commands or structure change.
- [ ] User-visible change: one line added under `Unreleased` in `CHANGELOG.md`.
