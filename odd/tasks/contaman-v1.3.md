# contaman v1.3 — Polish

Roadmap v1.3 from docs/spec-v1.md §8 (main 9eb28d8): CSV export, Resumen → filtered Movimientos, quick entry keeps filters, v1.1 verifier advisories, spec rename, versions and GitHub releases, automatic updates (repository made public).
Branch feat/v1.3. Read until `## Log`; the Log holds the user's exact words.

## Specs

- **S1** Spec rules for the v1.3 items (new IDs after R37) and rename `docs/spec-v1.md` to `docs/spec.md` with every live reference updated (AGENTS.md, README.md, docs; historical odd/ logs stay as written). Choices in L2.
- **S2** Core advisories from v1.1 (odd/tasks/contaman-v1.1.md L8, L18): reject a name whose normalized key is empty (only combining marks); backup retention reports success when the new backup was made even if deleting an old one fails; run `foreign_key_check` on a backup before restoring it.
- **S3** CSV export. User choice: "Lo filtrado, formato Excel español (Recomendado)" — exports what Movimientos currently shows; `;` separator, decimal comma (12,50), so Excel/Numbers in Spanish open it correctly.
- **S4** From the monthly summary to its movements (choosing a category in Resumen opens Movimientos filtered by that month and category) and quick entry keeps the Movimientos filters (saving with `N` no longer resets them).
- **S5** Versions and releases. User choice: "1.3.0 (Recomendado)" — version 1.3.0 in the app, visible in the UI, a CHANGELOG, and a GitHub release with the `.dmg` built by CI.
- **S6** Automatic updates. User choice: "Al abrir, y te pregunta (Recomendado)" — on start the app checks GitHub Releases; if a newer version exists it shows a notice with "Actualizar ahora" or "Más tarde"; it never installs by itself. `tauri-plugin-updater` with its own key pair; the private key only in the CI settings.
- **S7** Make the GitHub repository public (Dani's decision for v1.3, prerequisite of S6): audit the git history for credentials and review what becomes public; the visibility change itself only with Dani's explicit go at that step.

## Tasks

- [x] T1 — S1 — writer (docs) — commit: e6797eb
- [x] T2 — S2 — writer (Risk: item 1, restore validation) — commit: 6fdd80a
- [x] T3 — S3 — writer — commit: 3fb90b9
- [x] T4 — S4 — writer — commit: 002182a
- [x] T5 — S5 — writer (Risk: item 5, versioning and release workflow) — commit: 43f4031
- [x] T6 — S6 — writer (Risk: items 2, 5, updater signing and permissions) — commit: 6d42249
- [ ] T7 — S7 — parent audit + Dani's go (Risk: item 2, publishing) — commit: none

## Log

- **L1** (user, starting v1.3): "arrancamos"
- **L2** (user, v1.3 scope): "Nada nuevo, seguimos el plan"; "Lo filtrado, formato Excel español (Recomendado)"; "1.3.0 (Recomendado)"; "Al abrir, y te pregunta (Recomendado)"
- **L3** Earlier decision (user, 2026-11-29, PR #6): "anótalo para la v1.3 haremos el repo público"
- **L4** (user, CSV details): "Esas columnas, Importe con signo (Recomendado)" for columns Fecha, Tipo, Cuenta, Cuenta destino, Categoría, Concepto, Importe; "dd/mm/aaaa (Recomendado)"; "Diálogo Guardar como (Recomendado)"; "Sí (Recomendado)" to a UTF-8 BOM.
- **L5** Slice boundary: feat/v1.3 passed ~400 authored lines at 3fb90b9 (T1–T3); T4 onwards starts the next review slice.
- **L6** (user, signing key): "vale ya la he generado" — Dani generated the updater key pair with `pnpm tauri signer generate -w ~/.tauri/contaman.key`; the public key goes in tauri.conf.json, the private key and its password only in the GitHub secrets TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD.
- **L7** Native review of T5 (approved) advisories folded into T6: R1-001 pin third-party actions to full commit SHAs; R1-002 checkout with persist-credentials: false and build steps without write permission (separate publish job or job-level permissions); R2-001/R3-001 the sidebar version test must derive the expected version from package.json instead of hardcoding 1.3.0.
- **L8** (user): "1. sí" to adding a LICENSE; "2. no, eso no es necesario" to changing the commit email; "Pretendemos hacer este proyecto colaborativo, pero no sé muy bien cómo funciona eso".
- **L9** (user, license choice): "MIT"
- **L10** T6 verification: independent verifier (second attempt, after the first died on provider quota) found R47, R48 and the L7 advisories met. Native review of T6 did not complete: first on provider quota, then the reliability reviewer exhausted its output budget without a verdict. User: "Dejarlo así y seguir con T7". LICENSE and CONTRIBUTING.md committed in 19ffbba.
