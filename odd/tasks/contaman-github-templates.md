# contaman — Issue forms, PR template and SECURITY.md

Now that the repository is public, give contributors structured issue forms, a pull request template, and a private channel for security reports. Read until `## Log`.
Branch docs/github-templates, worktree ../contaman-wt/github-templates.

## Specs

- **S1** `.github/ISSUE_TEMPLATE/bug.yml` (version shown in the sidebar, macOS version, steps, expected vs actual, a warning not to paste personal data or real amounts), `feature.yml` (problem, idea, spec rule if known), `config.yml` (blank issues off, link to CONTRIBUTING.md and to the security policy).
- **S2** `.github/pull_request_template.md`: what and why, spec rules touched (R…), how it was tested, checklist (tests added, the 7 checks green, docs updated, a line in CHANGELOG.md → Unreleased when user-visible).
- **S3** `SECURITY.md`: report vulnerabilities privately through GitHub private vulnerability reporting, not in public issues; supported version = latest release. Link it from README.md and CONTRIBUTING.md.

## Tasks

- [x] T1 — S1, S2, S3 — writer (docs) — commit: this commit

## Log

- **L1** (user, 2026-11-29, backlog and parallel work): "todas del 1 al 5"; "dale" to batch 1 with subagents in worktrees.
- **L2** (user, CHANGELOG flow): "me parece bien" — each PR with user-visible changes adds a line under CHANGELOG.md → Unreleased; the PR template carries a checkbox for it.
