# contaman

contaman is a very simple personal-finance desktop app. It is a local native application with its own graphical window (not a terminal UI, not a deployed web app). v1 covers accounts, editable categories, movements, and a monthly/category summary, for a single user and with no login.

## Status

Specification phase — no code yet.

## Planned stack

Tauri 2 + React + TypeScript + SQLite. Domain rules and data access live in a Rust core crate (`rusqlite`); the UI is React + TypeScript and calls the core through Tauri commands.

## Documentation

- [v1 specification](docs/spec-v1.md) — source of truth for scope, domain model, and business rules.
- [Roadmap](docs/spec-v1.md#8-roadmap)

## Install and run

Instructions will be added when the project is scaffolded.
