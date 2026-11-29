# contaman — Inicio (entry view without amounts)

A start view that opens when the app launches and shows no balances or amounts. Read until `## Log`; the Log holds the user's exact words.

## Specs

- **S1** Design: 2–3 artboard variants of the Inicio view on the gentle-design canvas, in the style of design/v1-views/01-sidebar-ledger.html (the chosen v1 look), so Dani can pick one. Choices in L1, L2.
- **S2** Spec rules (after R48) and implementation of the chosen artboard: Inicio is the first item of the sidebar and the view the app opens on; it shows the app name, today's date, quick actions (Nuevo gasto, Nuevo ingreso, Nueva transferencia, Ver movimientos del mes), the update notice (moved here from the banner), the backup status, and the version; it never shows balances, amounts or account figures; after saving from a quick action the user stays in Inicio with a short confirmation without the amount.

## Tasks

- [x] T1 — S1 — writer (design artboards) — commit: see git log (docs(design): Inicio artboards)
- [x] T2 — S2 — writer — commit: see git log (feat(home): Inicio start view)

## Log

- **L1** (user, request): "quiero que haya una pequeña pantalla de entrada a la app, conun par de botones de acceso a acciones rápidas, el número de versión, el aviso de actualización, ... no quiero que recien abras la app se vean los saldos"
- **L3** (user, design handoff): chose design/inicio/02-dos-columnas.html "Acciones y estado en dos columnas" via the canvas "Implement". Text fixes agreed in the proposal: the update notice says the app restarts by itself after installing; the greeting is not fixed (the artboard heading is "Inicio", no greeting). The backup-state toggle in the artboard is only a design device: the real view shows the actual backup state.
- **L2** (user, choices): "Vista Inicio en la barra lateral (Recomendado)"; actions "Nuevo gasto, Nuevo ingreso, Nueva transferencia, Ver movimientos del mes"; notices "Actualización disponible, Estado de copias de seguridad"; "Dibujar variantes primero (Recomendado)"
- **L4** T2 implemented: rules R49–R53; the update notice lives only in Inicio's Estado panel; the R25 no-folder warning stays a banner on every other view and appears inside Estado on Inicio. Backup status on Inicio shows the date of the last backup (BackupInfo has no time, so the artboard's "hoy, 09:12" is not reproduced). Not seen in a real window: `pnpm tauri dev` would use the real database (see backlog: separate dev data).
- **L5** (user, runtime check with `pnpm tauri dev` on the real database, installed app closed): "vale, he hecho la 2 y funciona bien"
