# Design system

The visual system contaman has today, written down so a new view, a new artboard or a change to
an existing screen starts from the same parts. It is derived from the implementation, which is
the authority:

- `src/shared/ui.css` — the tokens and the shared controls.
- `src/App.css` — the shell and the blocks of each view.
- `design/v1-views/01-sidebar-ledger.html` — the chosen artboard ("Libro mayor"), used where a
  value needs a rationale. Where the artboard and the shipped CSS differ, the CSS wins and the
  difference is noted under [Ambiguities and gaps](#9-ambiguities-and-gaps).

`design/inicio/02-dos-columnas.html` is the chosen artboard for Inicio.

## Contents

1. [Colour tokens](#1-colour-tokens)
2. [Typography](#2-typography)
3. [Spacing, radii and borders](#3-spacing-radii-and-borders)
4. [Surfaces, depth and layout](#4-surfaces-depth-and-layout)
5. [Components](#5-components)
6. [Amounts and states](#6-amounts-and-states)
7. [Hard rules](#7-hard-rules)
8. [Where each style lives](#8-where-each-style-lives)
9. [Ambiguities and gaps](#9-ambiguities-and-gaps)

## 1. Colour tokens

Every colour is a custom property on `:root` (`src/shared/ui.css:8`). The dark scheme overrides
the same names under `prefers-color-scheme: dark` (`src/shared/ui.css:26`). There is no theme
switch: the app follows the operating system.

| Token | Light | Dark | Used for |
| --- | --- | --- | --- |
| `--bg` | `#f4f5f7` | `#10151b` | Page background; also the fill of inputs, table headers and kbd |
| `--surface` | `#fff` | `#18202a` | Cards, dialogs, secondary buttons, the content of every panel |
| `--ink` | `#1c2430` | `#e6ebf1` | Body text |
| `--mute` | `#566273` | `#9aa7b6` | Secondary text: hints, table headers, labels, dates |
| `--line` | `#dde1e7` | `#2a3441` | Every 1px border and separator, and the idle underline of `.linkbtn` |
| `--accent` | `#0b6e6e` | `#4fc0bd` | Primary buttons, the active sidebar item, focus of hover, category bars, transfers |
| `--accent-ink` | `#fff` | `#06201f` | Text on `--accent` |
| `--pos` | `#14703a` | `#5fcf8c` | Positive amounts, income type, income bars |
| `--neg` | `#a32a2a` | `#ff8d8d` | Negative amounts, expense type, dangerous buttons, field errors |
| `--side` | `#17212b` | `#0b0f14` | The sidebar background in both schemes |
| `--side-ink` | `#d6dde6` | `#d6dde6` | Sidebar text (not overridden in dark) |
| `--soft` | `#e7f1f1` | `#1b2d2f` | Quiet fills: totals row, the confirmation line, `okline` |
| `--warn` | `#6b5200` | `#f3d57a` | Warning text and the warning border; ajuste type |
| `--warnbg` | `#fff4cf` | `#3a3010` | Warning fill and the archived tag |
| `--focus` | `#f5b83d` | `#f5b83d` | The focus ring (defined in the CSS only; the artboard writes the literal) |

Three colours are deliberately outside the token set: the brand wordmark is always `#fff`
(`src/App.css:20`), the dialog backdrop is `rgba(0, 0, 0, 0.45)` (`src/shared/ui.css:310`), and
the sidebar hover is `rgba(255, 255, 255, 0.08)` (`src/App.css:36`). They sit over `--side` or
over the whole window, so they do not change with the scheme.

## 2. Typography

One system stack, no web fonts, no icon font (`src/shared/ui.css:44`):

```css
font-family:
  -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
```

Body: `14px` with `line-height: 1.45`. Everything else scales from it in `rem`.

| Size | Where |
| --- | --- |
| `1.7rem` | The Inicio `h1` only (`src/App.css:298`), with `letter-spacing: -0.01em` |
| `1.5rem` | The number of a summary KPI (`.kpi strong`) |
| `1.4rem` | Every other view `h1` (`src/shared/ui.css:61`) |
| `1.15rem` | A dialog title (`.dialog h2`, `src/shared/ui.css:322`) |
| `1.1rem` | The sidebar wordmark |
| `1rem` | Inicio's date line (`.date`) |
| `0.95rem` | Section `h2`, including `h2.sec` |
| `0.85rem` | `.switch`, `.field` labels, `.btn.sm` |
| `0.82rem` | A tile description (`.t-desc`) |
| `0.8rem` | `.hint`, `.eyebrow`, `.block h3` |
| `0.78rem` | `kbd` |
| `0.75rem` | Table `th`, `.tag`, the sidebar foot |

Rules: `h1` and `h2` carry no top margin; a block that needs space gets a margin class
(`.mb`). Uppercase with positive letter-spacing is reserved for labels that are not prose:
table headers (`0.05em`), `.eyebrow` (`0.14em`), `.block h3` (`0.07em`).

Amounts are always set with `.num` (`src/shared/ui.css:80`): `font-variant-numeric:
tabular-nums` and `white-space: nowrap`, so columns of figures line up and never wrap. The
class is applied to every cell, total and KPI that holds a number.

Dates are `dd/mm/yyyy` in tables and status lines, and a full Spanish sentence in Inicio
(`sábado, 28 de noviembre`); both are formatted in `src/shared/dates.ts`, never through
`Intl`.

## 3. Spacing, radii and borders

There is no spacing variable. The scale below is what the files use; pick the nearest value
rather than inventing one.

| Use | Value |
| --- | --- |
| Cell padding in a card | `10px 14px` (table `th`/`td`) |
| Card section padding | `14px` (`.notice`, `.folder`, `.empty`) |
| Card-ish block padding | `14px 16px` (`.kpi`, `.tile`) |
| Panel padding | `16px 18px` (`.panel`) |
| Dialog padding | `22px` |
| Content padding | `24px 30px 40px` (`main`), `16px` under 760px |
| Sidebar padding | `18px 12px` |
| Row gap | `6px` in `.row-actions`, `8px` in `.btnrow` and `.block`, `10px` in `.actions`, `12px` in `.grid2`/`.filters`, `14px` in `.tools`/`.kpis`/`.dialog form`, `18px` in `.cols`, `20px` in `.cols2` |
| Block separation | `margin-bottom: 16px` under `.head` and `.warning`, `18px` for `.mb` |

Radii: `4px` for `kbd` and the bar; `6px` for buttons, inputs, selects, sidebar items and the
segmented control's outer corners; `8px` for cards, KPIs, tiles, banners and the summary's
adjustment line; `10px` for dialogs and `.panel`; `99px` for a tag (a pill).

Borders are `1px solid var(--line)` with very few exceptions: the accent border on
`.btn:hover`, `.tile:hover` and `.kpi.main`; the `--warn` border of both warning boxes and the
`--neg` border of `.form-error`; `1px dashed var(--line)` for `.adjline`. A control has a
border, a fill and a radius; only the sidebar items (reset with `all: unset`) and `.linkbtn`
have no border of their own.

## 4. Surfaces, depth and layout

- The shell is a two-column grid, `210px` of sidebar and the rest, `min-height: 100vh`
  (`src/App.css:2`). Content is capped at `max-width: 900px` (`src/App.css:57`).
- The sidebar is the only always-dark surface (`--side`, `--side-ink`) and is never a card.
- Depth comes from borders and fills, not from shadows. The one exception is the highlighted
  summary KPI, which marks itself with an inset accent stripe:
  `box-shadow: inset 4px 0 0 var(--accent)` (`src/App.css:110`).
- Cards (`.card`) clip their content (`overflow: hidden`) so a table header or a `.notice` can
  share their rounded corners.
- Dialogs float over `rgba(0, 0, 0, 0.45)` with no shadow and no blur.
- Breakpoints: `760px` stacks the shell (sidebar becomes a wrapping row, its foot hidden) and
  collapses `.cols` (`src/App.css:62`, `src/shared/ui.css:413`); `860px` collapses Inicio's
  `.cols2` (`src/App.css:463`).

## 5. Components

### Sidebar

`nav.side` with `aria-label="Secciones"` (`src/App.css:8`). Items are plain buttons reset with
`all: unset`, `padding: 9px 10px`, `border-radius: 6px`; the current one is marked with
`aria-current="page"` and gets `--accent` with `--accent-ink` and weight 600
(`src/App.css:39`). Hover is `rgba(255, 255, 255, 0.08)`, focus is the standard ring. The foot
holds the data note, the `N` hint and the version at `0.75rem`, `opacity: 0.8`, pushed down with
`margin-top: auto`.

### Buttons

`.btn` is the default: `--surface` fill, `--line` border, `min-height: 36px`, `6px 14px`,
radius `6px`; hover only recolours the border to `--accent`
(`src/shared/ui.css:118`). Modifiers:

- `.btn.primary` — `--accent` fill and border, `--accent-ink` text, weight 600.
- `.btn.danger` — `--neg` fill and border, `--surface` text (used in delete confirmations).
- `.btn.sm` — `min-height: 30px`, `3px 10px`, `0.85rem`: the row-action size.
- `.linkbtn` — a category name in Resumen that behaves as a button: no fill, no border, inherits
  the font and colour, underlined with `--line`, the underline turning to the text colour on
  hover (`src/App.css:276`).
- `.tile` — the Inicio quick action: a card-shaped button, `14px 16px`, radius `8px`, hover
  border `--accent`; `.tile.primary` is filled with `--accent`.

Disabled: `opacity: 0.5`, `cursor: not-allowed`, no hover.

### Inputs and selects

`.field` is a `grid` with `gap: 5px` and a `0.85rem` label; the control inside is
`min-height: 38px`, `padding: 9px 10px`, `--bg` fill, `--line` border, radius `6px`
(`src/shared/ui.css:342`). There is no floating label and no placeholder as a label.

The focus ring is shared by every control: `outline: 3px solid var(--focus)` with
`outline-offset: 2px` on `:focus-visible` for `.btn`, `input`, `select`, `.dialog`, `.tile`, and
for the segmented control's span (`src/shared/ui.css:156`). It is never removed; keyboard focus
must be visible everywhere.

A checkbox such as "Mostrar archivadas" uses `.switch`: an inline flex with the native box,
`gap: 7px`, `--mute`, `0.85rem`.

### Segmented control

`.seg` is a row of radio buttons whose inputs are visually hidden and whose `span` carries the
look: `--bg` fill, `--line` border, centered, `8px 10px`, with the outer corners rounded. The
checked one is `--accent` on `--accent-ink` at weight 600, and the focus ring is drawn on the
`span` (`src/shared/ui.css:408`). It is the movement type picker.

### Dialog

`.dialog-backdrop` is a fixed grid that centres `.dialog`: `min(440px, 92vw)`, `22px` padding,
`--surface`, `--line` border, radius `10px` (`src/shared/ui.css:305`). The title is an `h2` at
`1.15rem`; the form below it is a grid with `gap: 14px`. Actions live in `.actions`, a
right-aligned flex with `gap: 10px`: "Cancelar" as `.btn`, the confirming action as
`.btn.primary` (`.btn.danger` for a deletion). Behaviour (focus trap, Escape, focus return) is
in `src/shared/Dialog.tsx`; the styles know nothing about it.

### Cards, tables and lists

`.card` is the default container: `--surface`, `--line` border, radius `8px`
(`src/shared/ui.css:172`). Tables inside it use `th` at `0.75rem` uppercase in `--mute` over a
`--bg` fill, `td` on the card, a `--line` bottom border on every row but the last, and `.r` to
right-align a column. `.total` closes a table with a `--soft` fill at weight 600; `.list` is the
borderless version used for categories.

Empty state: `.empty`, `--mute`, `14px` padding, one sentence ("No hay movimientos todavía.").

### Banners, notices and status lines

- `.warning` — the fixed R25 backup banner at the top of `main` (`src/App.css:219`):
  `--warnbg` fill, `--warn` text, `1px solid var(--warn)`, radius `8px`, `10px 14px`, message
  left and action right.
- `.warnbox` — the same warning inline inside a panel (Inicio's status), message and action
  side by side (`src/App.css:446`).
- `.okline` — a quiet confirmation: `--soft` fill, `--line` border, `--accent` weight 600 text.
- `.saved` — the "Gasto guardado." line: `--soft` fill, `--accent` border and text
  (`src/App.css:317`).
- `.notice` — a row inside a card: `14px`, message and action on one line.
- `.form-error` — `--neg` border and text, radius `6px`, `8px 12px` (`src/shared/ui.css:296`).
- `.adjline` — the summary's adjustment line: dashed, `--mute`, `10px 14px`, radius `8px`.
- `.hint` — `0.8rem` `--mute`: explanations, loading text, column notes.

### Tags

`.tag` is a pill at `0.75rem`, `1px 8px`, `99px` radius, `--line` border, `--mute` text.
`.tag.arch` ("Archivada") drops the border for `--warnbg` and `--warn` (`src/shared/ui.css:257`).

### Summary KPIs and category bars

`.kpis` is a three-column grid of `.kpi` cards (`src/App.css:87`): a `small` `--mute` label and a
`1.5rem` figure. The main one (Neto) adds the accent border and the inset stripe.

A category row has three cells: the name, `td.barcell` (34% of the width) and the amount. The
bar is `span.bar` — `display: block`, `height: 8px`, radius `4px`, `--accent`, `min-width: 3px`
so a tiny total is still a visible dash (`src/App.css:140`); `.bar.inc` uses `--pos` for
incomes. The width is one of the discrete classes `w5`…`w100` in steps of 5
(`src/App.css:156`), chosen relative to the largest total of that section. There is no `w0`, and
nothing below `w5` is possible.

### Small parts

- `kbd` — the `N` hint: `0.78rem`, `1px 6px`, radius `4px`, `--bg` fill, `--line` border,
  `--mute`; inside a primary tile it inherits the text colour on a transparent fill
  (`src/App.css:379`).
- `.eyebrow` — the small uppercase "contaman" above Inicio's `h1`.
- `.sr` — visually hidden text for screen readers (`src/shared/ui.css:71`), used for the
  "Acciones" column headings and to give row buttons a full label.
- `.num`, `.r` — see typography and tables.

## 6. Amounts and states

The sign comes from the movement type, not from the stored number (only an `ajuste` is signed):
a gasto renders its amount as negative, an ingreso and a positive ajuste get an explicit `+`
(`src/movements/MovementsView.tsx:27`). Money text is es-ES euros with a comma, dot grouping, a
U+2212 minus and a non-breaking space before `€` (`src/shared/money.ts:4`). A summary figure is
signed the same way, without `+` for zero (`src/summary/SummaryView.tsx:37`).

| State | Class | Colour |
| --- | --- | --- |
| Positive amount | `.pos` | `--pos` |
| Negative amount | `.neg` | `--neg` |
| Gasto type label | `.t-gasto` | `--neg` |
| Ingreso type label | `.t-ingreso` | `--pos` |
| Transferencia type label | `.t-transferencia` | `--accent` |
| Ajuste type label | `.t-ajuste` | `--warn` |
| Archived | `.tag.arch` | `--warn` on `--warnbg` |
| Hover | border → `--accent` | — |
| Focus | 3px `--focus` ring | `--focus` |
| Disabled | `opacity: 0.5` | — |
| Failure | `.form-error`, `role="alert"` | `--neg` |
| Success | `.saved`, `.okline`, `role="status"` | `--accent` |

Colour never carries meaning alone: a type label says "gasto" and a failure is announced with
`role="alert"` as well as coloured.

## 7. Hard rules

1. **Plain CSS classes only.** The production CSP is `style-src 'self'` with no
   `unsafe-inline` (`src-tauri/tauri.conf.json`), so a `style` attribute, an inline `<style>` or
   a CSS-in-JS library is refused at runtime. A value that varies per item becomes a discrete
   class (the `w5`…`w100` bars) instead of an inline width.
2. **Both colour schemes.** Every colour comes from a token, and a new token gets a light and a
   dark value under `prefers-color-scheme: dark`. No raw hex outside the token blocks, except
   the three noted in [Colour tokens](#1-colour-tokens).
3. **Focus always visible.** The 3px `--focus` ring is never removed or replaced by a colour
   change. A new interactive element copies the pattern, including its offset.
4. **No external resources.** No `@font-face`, no images, no icon set, no script from a CDN:
   system fonts, text symbols (`→`, `−`) and CSS shapes only.
5. **Motion is optional.** The only transition is `.btn`'s background and border at `0.12s`,
   inside `@media (prefers-reduced-motion: no-preference)` (`src/shared/ui.css:164`).
6. **Spanish copy, es-ES figures.** Labels, empty states, confirmations, warnings and errors are
   Spanish sentences with a final period where they are sentences; amounts use the es-ES format
   above. A class name, a comment or an identifier stays English.
7. **Borders over shadows.** Elevation is not part of the language: use a card, a border and a
   fill. Do not add a shadow except where the system already has one.

## 8. Where each style lives

| File | Owns |
| --- | --- |
| `src/shared/ui.css` | Tokens and both schemes, reset, typography, `.sr`, `.num`, `.hint`, `.empty`, `.head`, `.tools`, `.switch`, every `.btn` variant, `.card`, tables, `.tag`, `.total`, `.cols`, `.list`, `.form-error`, the dialog and backdrop, `.field`, `.grid2`, `.actions`, `.seg` |
| `src/App.css` | Shell (`.app`, `.side`, `.brand`, `main`, breakpoints), summary (`.kpis`, `.kpi`, `.adjline`, `.bar`, `.w5`…`.w100`, `.month`), the R25 banner and Copias (`.warning`, `.folder`), filters, `.export-result`, `.linkbtn`, Inicio (`.home-head`, `.eyebrow`, `.date`, `.saved`, `.cols2`, `.tiles`, `.tile`, `kbd`, `.panel`, `.block`, `.btnrow`, `.okline`, `.warnbox`) |
| `src/accounts/statement.css` | The account statement only (`.statement-opening`, `.statement-back`) |
| `src-tauri/tauri.conf.json` | The CSP that makes rule 1 enforceable |

There is no CSS module, no styled-components and no per-component stylesheet beyond
`statement.css`. A new view adds its rules to `src/App.css` under a comment naming the view, or
to its own file next to the component if the block is large.

## 9. Ambiguities and gaps

- `--focus` and `--side-ink` have no dark value: they keep the light one in both schemes
  (`src/shared/ui.css:26`). `--focus` is a mid-tone amber that reads on both backgrounds by
  design; `--side-ink` never sits on the page background, only on `--side`, which stays dark.
- The artboard defines `--focus` nowhere — it writes `#f5b83d` inline in each focus rule — and
  its dark block omits `--side-ink`. The token in `src/shared/ui.css:23` is the source of truth.
- The artboard has a `w0` class and mentions a `.link` class in its focus rule; the
  implementation has neither: bars clamp to `w5`, and links are `.linkbtn`
  (`src/App.css:276`). Anything drawn from the artboard follows the implementation here.
- The artboard's `.btn.danger` hardcodes `#a32a2a` and `#fff`; the implementation uses `--neg`
  and `--surface` so it follows the scheme.
- `.dialog` (implementation) and `.dlg` (artboard) are the same thing under different names.
- The dialog in the implementation is a `div` with `role="dialog"` and a focus trap, not a
  native `<dialog>` as in the artboard; the styles are the same.
- No artboard covers the backup warning, Inicio's status panel or the account statement; those
  blocks reuse the card, banner and `kbd` parts described above.
