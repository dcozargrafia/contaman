# contaman — Dependabot and repository housekeeping

Keep the SHA-pinned GitHub Actions and the npm/Cargo dependencies up to date through Dependabot pull requests, and tidy the repository. Read until `## Log`.
Branch chore/deps-housekeeping, worktree ../contaman-wt/deps-housekeeping.

## Specs

- **S1** `.github/dependabot.yml` for github-actions, npm (pnpm) and cargo; weekly; grouped minor/patch updates per ecosystem so it does not flood PRs; PRs are validated by the existing CI and the main ruleset.
- **S2** `.gitignore`: add `.pi/` (local agent tooling) and `design/*/handoffs.json` (local design-canvas state); delete the tracked `design/inicio/handoffs.json` from the repository (Dani: "borrarlo del repo").

## Tasks

- [x] T1 — S1, S2 — writer — commit: this commit

## Log

- **L1** (user, 2026-11-29, backlog and parallel work): "todas del 1 al 5"; "dale" to batch 1 with subagents in worktrees.
- **L2** (user, handoffs.json): "borrarlo del repo". The merged remote branches feat/v1.3 and release/v1.3.0 were already gone from GitHub when the parent tried to delete them ("Sí, borrarlas").
