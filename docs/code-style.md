# Code style

The conventions this repository actually follows. Everything here is derived from the code,
so it is a description and not a wish list: when a rule below and the code disagree, the code
wins and this file is corrected in the same change. Conventions the code does not follow are
listed under [Known gaps](#known-gaps) instead of being invented here.

Read it before adding a view, a command or a database operation. `docs/spec.md` says what the
app does; this file says how the code says it.

## Contents

1. [Language](#1-language)
2. [Spec first](#2-spec-first)
3. [TypeScript](#3-typescript)
4. [React](#4-react)
5. [CSS](#5-css)
6. [Rust](#6-rust)
7. [Tests](#7-tests)
8. [Known gaps](#8-known-gaps)

## 1. Language

Code, comments, documentation and commit messages are English. Everything the user reads is
Spanish, and it is written in TypeScript, next to the component that renders it.

- English module docs and comments: `crates/core/src/movements.rs:1`.
- Spanish UI copy: `src/shared/errors.ts:9`, `src/home/HomeView.tsx:14`.
- The four movement types stay Spanish because they are stored values, not copy:
  `CHECK (type IN ('gasto', 'ingreso', 'transferencia', 'ajuste'))`
  (`crates/core/src/database.rs:56`).
- The Rust error `message` is English debug text and is never displayed: the UI maps the
  `code` to its own Spanish sentence (`src-tauri/src/error.rs:9`,
  `src/shared/errors.ts:47`).
- Commits follow [Conventional Commits](https://www.conventionalcommits.org/)
  (`feat(ui): …`, `fix(core): …`, `docs: …`).

## 2. Spec first

`docs/spec.md` is the source of truth and its business rules carry an ID (R1…R57).

- A behaviour change names the rule it implements or touches, at the site that implements it:
  `// - Amounts are INTEGER cents (R2)` (`crates/core/src/database.rs:28`), and
  `// Typing in a field or using a select must never trigger a shortcut (R36).`
  (`src/App.tsx:77`).
- A behaviour the spec does not describe gets the next free ID in `docs/spec.md`, in the same
  change, before the code. Do not invent a requirement silently.
- If the spec is silent or wrong, ask and update it.

## 3. TypeScript

`strict`, `noUnusedLocals`, `noUnusedParameters` and `noFallthroughCasesInSwitch` are on
(`tsconfig.json:15`), the source contains no `any`, and no `@ts-ignore`.

- Finite states are discriminated unions with a literal tag, not piles of booleans: `Loaded<T>`
  (`src/shared/useLoad.ts:3`), `type DialogState = | { type: "create" } …`
  (`src/movements/MovementsView.tsx:17`).
- Every Tauri command has one typed wrapper in `src/api/index.ts`; UI code never calls
  `invoke` directly. Argument keys are camelCase (Tauri converts them to the Rust snake_case
  parameters).
- A JSON shape is declared once, in `src/api/types.ts`, and re-exported from `src/api`
  (`src/api/index.ts:22`). A component never restates a shape it was given.
- Errors carry the typed code: `ApiError` (`src/api/index.ts:25`) has `code: ApiErrorCode`
  (`src/api/types.ts:122`). The code→Spanish table is a single
  `Record<ApiErrorCode, string>` (`src/shared/errors.ts:8`), so a new code does not compile
  until it has a message. Render functions call `errorMessage(error)` or `codeMessage(code)`;
  they never build text from a code.
- Amounts are integer cents (`number`). Formatting and parsing are string work, never float
  arithmetic: `formatCents` (`src/shared/money.ts:7`) and `parseEuros`
  (`src/shared/money.ts:38`), which refuses anything beyond
  `Number.isSafeInteger` (`src/shared/money.ts:49`).
- Import types with `import type`.

## 4. React

Function components only. A view is the default export of its file; smaller pieces are named
exports.

- Loading goes through `useLoad` (`src/shared/useLoad.ts:13`): it returns `Loaded<T>` plus
  `reload` (keeps the current data on screen while it refetches) and `retry` (back to the
  loading state first). The load function must be stable (a `useCallback` or a module
  function), because the effect depends on it.
- Every view that loads data shows the same three states through the shared `LoadState`:
  loading, an error with "Reintentar", and the children once the data is ready
  (`src/shared/ViewParts.tsx:35`). Inicio loads nothing (R50) and renders the state of the
  status it receives as hints instead.
- Presentational parts take props only and live in `src/shared`: `DialogActions`, `FormError`,
  `Hint` (`src/shared/FormParts.tsx:3`), `Dialog` (`src/shared/Dialog.tsx:17`). Views own the
  state and the API calls.
- Feature folders, one per view: `src/accounts`, `src/categories`, `src/movements`,
  `src/summary`, `src/backups`, `src/updates`, `src/home`. Something two features need goes to
  `src/shared` (`money.ts`, `dates.ts`, `errors.ts`, `text.ts`, `useLoad.ts`).
- State lives with its lowest common owner. `App` owns the backup status and the update notice
  because the sidebar warning, Inicio's panel and Copias all show them
  (`src/App.tsx:95`); views receive them as props and call `onChanged` to refresh in place.
- Dialog behaviour is not re-implemented: `Dialog` labels itself, traps Tab, closes on Escape
  and returns focus to the opener.
- Async actions: `useSubmit` for a dialog's pending and failed state; handlers given to JSX are
  `() => void run()`, so no floating promise reaches React.
- Accessibility is part of the component, not a later pass: `role="status"` for confirmations,
  `role="alert"` for failures (`src/shared/FormParts.tsx:24`), `aria-label` on row action
  buttons, `aria-current="page"` on the active sidebar item, `sr`-only headings for the action
  columns.
- Spanish literals sit where they render; a sentence two places share becomes an exported
  const (`NO_FOLDER_WARNING`, `src/backups/BackupWarning.tsx:2`). Amounts never appear in a
  confirmation sentence.
- No inline `style`; see below.

## 5. CSS

Plain CSS files, imported once from `src/main.tsx:4` (`src/shared/ui.css`, then
`src/App.css`).

- `src/shared/ui.css` holds the tokens and the shared controls (buttons, card, table, dialog,
  form fields). `src/App.css` holds the shell and the per-view blocks. A view that needs new
  rules gets its own file next to it (`src/accounts/statement.css`).
- The production CSP allows `style-src 'self'` only, so a `style` attribute, a `<style>` block
  or a CSS-in-JS library is refused at runtime. Anything that varies per item is a class: the
  category bars use `w5`…`w100` (`src/App.css:156`) computed as a class name
  (`src/summary/SummaryView.tsx:45`).
- Colours come from the custom properties declared on `:root` (`src/shared/ui.css:8`); the
  dark scheme overrides the same names under `prefers-color-scheme: dark`
  (`src/shared/ui.css:26`). A new colour needs both values. No raw colour outside the token
  blocks: the only two are the white brand wordmark and the dialog backdrop.
- Focus stays visible: `outline: 3px solid var(--focus)` with `outline-offset: 2px`
  (`src/shared/ui.css:160`).
- The layout adapts at 760px for the shell and the two-column lists (`src/App.css:62`) and at
  860px for Inicio's two columns (`src/App.css:463`).
- Class names are lowercase kebab-case; a modifier is a second class (`.btn.primary`), and a
  state is an attribute (`[aria-current="page"]`) rather than a class that mirrors it.
- The full visual system — tokens, typography, components, hard rules — is
  [`design/system.md`](../design/system.md).

## 6. Rust

- Business rules and SQL live in the `crates/core` crate, which knows nothing of Tauri or
  React (`crates/core/src/lib.rs:1`). One module per area (`accounts`, `categories`,
  `movements`, `balances`, `summary`, `statement`, `backups`, `premigration`, `seed`,
  `database`), each adding its operations to `impl Database`; `premigration` and `seed` are
  free functions, used by the startup open and by the dev example instead of by a command.
- Tauri commands are thin (`src-tauri/src/commands.rs:1`): deserialize the arguments, call one
  core operation, map the result to a DTO. No SQL, no rules, no branching on domain state. The
  little logic they do hold belongs to the boundary — a year that does not fit the core's
  `u16` becomes `InvalidMonth`, not a Tauri argument error (`src-tauri/src/commands.rs:161`).
- One `ApiError` per core error, with a stable snake_case `code` that must not change once
  released (`src-tauri/src/error.rs:9`). Details that can name files, folders or SQL go to
  stderr only (`src-tauri/src/error.rs:90`).
- `impl From<CoreError> for ApiError` deliberately has no wildcard arm
  (`src-tauri/src/error.rs:84`): a new core error is a compile error until it has a code and a
  Spanish message.
- DTOs mirror the core types field by field so the core stays serde-free
  (`src-tauri/src/dto.rs:1`). The JSON is pinned by `src/api/contract.json`, checked from Rust
  (`src-tauri/src/api_tests.rs:1`) and from TypeScript (`src/api/api.test.ts:52`); change a
  shape in all three.
- Public items get a doc comment that says why, with the rule ID where one applies
  (`crates/core/src/premigration.rs:1`).
- `unwrap`/`expect` belong to tests, with two deliberate exceptions: an unbounded range that
  always yields a value (`crates/core/src/common.rs:91`) and the entry point, which cannot
  continue without an app (`src-tauri/src/lib.rs:43`).
- `cargo fmt` and `cargo clippy --workspace --all-targets -D warnings` decide formatting and
  lints; do not argue with them in review.

## 7. Tests

- Test through the public interface. The core is driven through `Database` methods on a real
  SQLite file in a `TempDir` (`crates/core/src/movements.rs:388`); the UI is driven through
  the rendered DOM with Testing Library, with `src/api` mocked
  (`src/movements/MovementsView.test.tsx:6`).
- Tests sit next to the code: `mod tests` at the end of the Rust file (`#[cfg(test)]`), and
  `*.test.ts` / `*.test.tsx` beside the module they cover.
- Names are English sentences about the rule and the observable outcome, for example
  `invalid_movements_are_rejected_and_leave_the_table_unchanged`
  (`crates/core/src/database.rs:543`).
- A test asserts every observable effect of the rule it covers: the returned value or error
  variant, the exact user-visible text, and that a rejected input left the stored data and
  counters as they were (read them before and after, as `:543` does).
- RED before GREEN for a behaviour change: write the test, watch it fail for the expected
  reason, then implement the minimum that makes it pass.
- New behaviour gets its own test; existing behaviour the change touches keeps one test proving
  it still behaves as before.
- Determinism: a fresh `TempDir` per Rust test, fake timers when "today" matters
  (`src/movements/MovementsView.test.tsx:35`), no test that reads git history or a fixed
  commit, and temporary state outside the worktree.

## 8. Known gaps

- Nothing lints the "no inline styles" rule. `eslint.config.js` loads `js`, `typescript-eslint`
  and `react-hooks` only; the strict CSP rejects a `style` attribute at runtime and review has
  to catch the rest.
- The `message` field of a command error is the core's English `Display` text
  (`src-tauri/src/error.rs:118`) and the UI never renders it — `errorMessage` uses only the
  `code`. Any future consumer that displays `error.message` would break the language rule, so
  render `codeMessage(code)` instead.
- The vitest suite proves the UI, not the business rules: it mocks `src/api` with an in-memory
  stand-in of the core (`src/movements/MovementsView.test.tsx:32`). Every domain rule is
  covered by the Rust tests; a vitest test that appears to prove one proves only how the view
  renders it.
