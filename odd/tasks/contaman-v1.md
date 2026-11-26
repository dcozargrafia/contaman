# contaman v1 — implementation

Implements docs/spec-v1.md (rules R1–R20). Core domain = Rust crate `core` with rusqlite; UI = React + TypeScript via typed Tauri commands.
Branch: feat/v1. One commit per task.

## Specs

- **S1** Scaffold: Tauri 2 + React + TypeScript (Vite) app and a Cargo workspace with a `core` crate independent of the UI. Formatting, linting, type checking and tests runnable on both sides (cargo fmt, clippy, cargo test; eslint, prettier, tsc, vitest). README.md and AGENTS.md list the real commands (AGENTS.md rule: "Update AGENTS.md and README.md in the same change whenever the stack, commands, structure, or rules change.").
- **S2** Database in `core`: initial schema, migrations, WAL mode, transactions. Spec rules R1, R2; architecture constraints in docs/spec-v1.md §6.
- **S3** Accounts and categories in `core`: create, edit, archive, unarchive, list. Spec rules R3, R4, R5, R6, R20.
- **S4** Movements in `core` (gasto, ingreso, transferencia): create, edit, delete with validations. Spec rules R7, R9, R10, R17, R18.
- **S5** Balances and adjustments in `core`. Spec rules R8, R11, R12, R19.
- **S6** Monthly summary in `core`. Spec rules R13, R14, R15.
- **S7** Typed Tauri commands exposing `core` to React.
- **S8** UI: accounts view with balances and categories management. Spec R16 and docs/spec-v1.md §5.
- **S9** UI: movements list and forms. docs/spec-v1.md §5.
- **S10** UI: monthly summary view. docs/spec-v1.md §5, R13–R15.

## Tasks

- [ ] T1 — S1 — writer — commit: pending
- [ ] T2 — S2 — writer (Risk: item 1, database format) — commit: pending
- [ ] T3 — S3 — writer — commit: pending
- [ ] T4 — S4 — writer — commit: pending
- [ ] T5 — S5 — writer — commit: pending
- [ ] T6 — S6 — writer — commit: pending
- [ ] T7 — S7 — writer — commit: pending
- [ ] T8 — S8 — writer — commit: pending
- [ ] T9 — S9 — writer — commit: pending
- [ ] T10 — S10 — writer — commit: pending

## Log

- **L1** (user, approving the proposed 10-unit plan T1–T10 with core in Rust): "ok"
- **L2** (user, earlier): "haz el commit, crea un Readme y un Agents.md basicos que debemos ir actualizando confirme avancemos"
- **L3** Decision: core layer in Rust (rusqlite), recorded in docs/spec-v1.md §6–§7, committed with this document as the first commit on feat/v1.
