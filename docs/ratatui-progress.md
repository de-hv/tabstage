# Progreso: TUI ratatui (branch `feat/ratatui`)

Plan completo: [ratatui-plan.md](ratatui-plan.md). Especificación visual y de teclas: la UI React de este mismo branch (`ui/src/lib/keymap.ts`, `ui/src/components/*`, `ui/DESIGN.md`).

Reglas de trabajo:
- Un commit por fase, mensaje `feat(tui): Phase N · …`, sin co-autor de Claude.
- Código escrito por subagentes Sonnet (`implementer`); revisión del líder.
- Checks antes de cada commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; en fases que tocan `ui/`: `npm run typecheck`, `npm test`.
- No dejar servidores corriendo. No push salvo que el usuario lo pida.

## Estado por fase

| Fase | Estado | Commit | Notas |
|---|---|---|---|
| 0 · Esqueleto | hecha | (este commit) | binario arranca, chrome estático, 3 temas, snapshots |
| 1 · Navegación y lectura | pendiente | | |
| 2 · Edición | pendiente | | |
| 3 · Notas, paleta y settings | pendiente | | |
| 4 · Ventana Tauri con terminal | pendiente | | |
| 5 · Paridad y retirar React | pendiente | | |

## Para retomar

1. `git switch feat/ratatui && git log --oneline -8`
2. Leer esta tabla y la sección "Notas de la última fase".
3. Continuar con la primera fase no terminada, siguiendo ratatui-plan.md.

## Notas de la última fase

Fase 0:
- `crates/tui` (binario `tabstage-tui`): `main.rs` (args `--data`, `--theme`, `-h`, `-V`), `terminal.rs` (raw mode, alt screen, ratón, paste, panic hook), `app.rs` (estado: snapshot cacheado, tema, foco, perfil), `theme.rs`, `ui/{mod,header,panes,footer}.rs`, `tests.rs` + snapshots insta (`draw(app,w,h)` con `TestBackend`; no cubre colores).
- Arranque igual que Tauri: `AppService::start(RealSystem, FileStore, config_path, Platform::current())`; rutas vía `dirs` + `io.github.de-hv.tabstage`. Helper compartido `crates/app/src/config.rs::resolve_data_path`.
- `App` no posee el servicio: la fase 1 debe pasar `&mut AppService` a los handlers y refrescar el snapshot tras cada `apply`.
- Tema: no persiste aún (React lo guarda en la webview). Añadir `theme` a `AppConfig` en la fase 1 o 3.
- Footer con hints hardcodeados → sustituir por `keymap.rs`. Layout siempre 3 panes → implementar breakpoints ≥100 / 80–99 / <80.
- Helpers de tema sin uso llevan `#[expect(dead_code)]`: quitarlos al usarlos.
- Pendiente: lockfile de instancia única y `has_external_change`.
- Ratatui 0.30 + crossterm 0.29. Smoke test real en PTY: arranca, cambia de perfil, `q` sale y restaura el terminal.
