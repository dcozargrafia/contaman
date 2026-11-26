# AGENTS.md

Guidance for AI coding agents working in this repository.

contaman is a simple local personal-finance desktop app (Tauri 2 + React + TypeScript + SQLite).
It tracks account balances and monthly spending/income per category for a single user.

## Source of truth

[docs/spec-v1.md](docs/spec-v1.md) is the source of truth. Business rules are referenced by ID (R1…R20).
Do not invent requirements; if the spec is silent or wrong, ask and update the spec.

## Invariants — never break

- Amounts are integer cents, never floats (R2).
- Accounts and categories are archived, never hard-deleted (R4, R6).
- Transfers are excluded from the monthly summary (R14).
- Domain rules and data access live in a core layer independent of the React UI (spec §6, Architecture constraints).

## Current state

Only the spec exists. There is no code, and no project structure yet.
Decided: the core layer is a Rust crate (working name `core`) using `rusqlite`; the React UI calls it through typed Tauri commands (spec §6, §7). No code yet.

## Commands

None yet. To be filled in when the project is scaffolded.

## Keeping this file current

Update AGENTS.md and README.md in the same change whenever the stack, commands, structure, or rules change.
