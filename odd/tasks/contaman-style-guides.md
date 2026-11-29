# contaman — Style guides in the repository

The conventions the agents follow live outside the repository (`~/.gentle-shell/agent/guidelines`), where a contributor cannot see them and an agent sometimes cannot read them at all. This task moves them in, derived from the code that already exists. Read until `## Log`.
Branch docs/style-guides.

## Specs

- **S1** `docs/code-style.md`: the conventions the repository actually follows, each with a one-line example or a pointer to a file that shows it — TypeScript (strict, no `any`, typed API errors, shared types in `src/api/types.ts`), React (function components, `useLoad`, feature folders, presentational components separated from data), CSS (classes in `.css` files only, never inline styles, the existing custom properties, light/dark parity), Rust (business rules in `crates/core`, thin Tauri commands with stable snake_case error codes and Spanish messages in `src/shared/errors.ts`, no wildcard in the `From` impl), tests (through the public interface, RED before GREEN, what each test must assert), language (English code and docs, Spanish UI copy), and the spec-first rule (rules R1…R57, a behaviour change names the rule it touches).
- **S2** `design/system.md`: the visual system as it exists today, derived from `src/shared/ui.css` and `src/App.css` plus the chosen artboard `design/v1-views/01-sidebar-ledger.html`: the colour tokens for light and dark with their hex values, typography (font stack, sizes, table numbers), spacing and radii, the surfaces (sidebar, cards, banners, dialogs), the states (hover, focus ring, disabled, warning, positive/negative amounts), and the hard rules (no inline styles because of the strict CSP, both colour schemes, keyboard focus always visible, no external fonts or images).
- **S3** `AGENTS.md` and `CONTRIBUTING.md` point to both files where they already describe the code or the design, so a reader or agent lands on them.

## Tasks

- [x] T1 — S1–S3 — writer (docs) — commit: this commit

## Log

- **L1** (user): "vale creo deberíamos añadir guías de estilo al repo" and "agrega al backlog"; the trigger was a worker that could not read the external guideline files.
- **L2** (user, 2026-11-29, continuing the backlog): "continuamos".
