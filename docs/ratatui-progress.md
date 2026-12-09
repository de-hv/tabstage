# Progreso: TUI ratatui (branch `feat/ratatui`)

Plan completo: [ratatui-plan.md](ratatui-plan.md). Especificación visual y de teclas: [DESIGN.md](DESIGN.md), [PRODUCT.md](PRODUCT.md) y `crates/tui/src/keymap.rs` (la UI React se retiró en la fase 5; sigue en el historial de git, p. ej. en `0a0b328`).

Reglas de trabajo:
- Un commit por fase, mensaje `feat(tui): Phase N · …`, sin co-autor de Claude.
- Código escrito por subagentes Sonnet (`implementer`); revisión del líder.
- Checks antes de cada commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; en fases que tocan `ui/`: `npm run typecheck`, `npm test`.
- No dejar servidores corriendo. No push salvo que el usuario lo pida.

## Estado por fase

| Fase | Estado | Commit | Notas |
|---|---|---|---|
| 0 · Esqueleto | hecha | 634a9f8 | binario arranca, chrome estático, 3 temas, snapshots |
| 1 · Navegación y lectura | hecha | e8b4eee | lanes, pinned, detalle, filtro, ayuda, responsive, ratón |
| 2 · Edición | hecha | 6b3a645 | popups, prompts, undo, ratón, cambio externo |
| 3 · Notas, paleta y settings | hecha | 60b1357 | editor de notas, vista markdown, paleta, settings, lockfile |
| 4 · Ventana Tauri con terminal | hecha | 0a0b328 | PTY + xterm.js, sidecar, `TABSTAGE_WEB_UI=1` |
| 5 · Paridad y retirar React | hecha | (este commit) | paridad, señales, rendimiento, React fuera, CI/release, docs |

## Importar y probar datos reales (sin fase propia)

- **Lectura en memoria** (`store::read_upgraded(path) -> Upgraded { version, document }`, `upgrade_text`): lee formatos 5..=8 con la cadena de migraciones de `from_json` y no escribe nada; el archivo origen no se toca. Pre-tickets -> `StoreError::Legacy` (se usa el importador legacy de siempre); más nuevo -> `UnsupportedVersion` ("... is newer than this app supports: update Tabstage to open it"). Nuevo `StoreError::Damaged` (cabecera Tabstage con contenido ilegible) y un JSON que no es Tabstage da `NotTabstage`, así que ya no sale texto crudo de serde en el import.
- **Merge** (`core::Workspace::merge(&Workspace) -> MergeReport`, en `workspace/merge.rs`; `Command::Merge { source }` en `app`, validado, un solo paso de undo): statuses/tags/perfiles por nombre sin distinguir mayúsculas (los existentes se reutilizan; los que faltan se añaden con su color y, si el id está libre, su id); tickets y notas conservan id y todo su contenido con status/tags remapeados; un id existente ES el elemento: se salta (queda la versión actual, cuenta en `skipped`) y de un ticket saltado se añaden bajo él los hijos cuyo id no existe aún (si el tipo no cabe, el tipo hijo por defecto del padre; si el padre no admite hijos, va al perfil del padre) -> idempotente y mezclar una copia antigua no cambia nada; pinned se añaden si el elemento existe y no estaba fijado. `MergeReport` implementa `Display`: "Imported 40 tickets, 5 notes, 2 statuses, 3 tags into 3 profiles (skipped 0 already present)".
- **`app::inspect_import(path) -> ImportKind { Legacy | Tickets(DataFileSummary) }`**; `DataFileSummary::describe()` da la línea "Format 7 · 3 profiles · 40 tickets · ...".
- **TUI:** Settings -> 6 Import y paleta "Import data file…" (`importData`, sin tecla; abre solo el prompt sobre la pantalla principal como los diálogos de perfiles). Ruta con `~`; si es el archivo en uso se rechaza. Legacy: confirmación de siempre. Con tickets: popup `1 Merge into my data · 2 Open this file instead · 3 Cancel` con la línea de resumen como título. Merge = `commit(Command::Merge)` (conflicto externo y undo como cualquier cambio; el informe sale de una ejecución de prueba sobre una copia, porque el resultado de decidir no depende de los ids nuevos). Abrir = confirmación ("Tabstage will use this file from now on and upgrade it to format 8 when it saves; a copy of the original is kept as <stem>.v7-backup.json.") y `relocate(UseExisting)`; `relocate` ya aceptaba rutas de archivo cualquiera (`config.data_path` guarda el archivo), así que no hizo falta tocar `choose_data_file`.
- **`--data <ruta>`:** carpeta (como antes) o archivo (existente o con extensión `.json`). Con archivo, ese archivo manda sobre el `data_path` del config de su carpeta, y `config.json`, `tui.json` y el lock quedan en la carpeta del archivo. README documenta cómo probar datos reales con una copia.
- **Desviaciones:** (1) el navegador de un perfil nuevo no viaja: vive en el `config.json` de la otra máquina, no en el archivo de datos, así que los perfiles nuevos usan el navegador del sistema; (2) el aviso `currentFile` ya no se usa en la TUI (el import enruta por tipo); (3) mezclar `samples/workspace-v7.json` en `samples/workspace.json` no añade nada (mismos ids, todo se salta).

## Para retomar

1. `git switch feat/ratatui && git log --oneline -8`
2. Leer esta tabla y la sección "Notas de la última fase".
3. Continuar con la primera fase no terminada, siguiendo ratatui-plan.md.

## Notas de la última fase

Fase 5:
- **Paridad (recorrido de `keymap.ts`, Workbench, Settings, Palette):** todas las entradas del keymap existen en `crates/tui/src/keymap.rs` (test `every_action_of_the_original_keymap_is_in_the_table`; nuevo test de que una tecla significa una sola acción por panel). Huecos encontrados y corregidos: (1) fondo atenuado detrás de ayuda, Settings, paleta y confirmaciones (`ui/mod.rs::dim_screen`, 82 % de `bg` como el backdrop de React); (2) columna de status al ancho del nombre más largo mostrado en cada lista (pinned, tickets, sub-tickets del detalle), máx. 14; (3) aviso al arrancar si hay agrupaciones del modelo anterior apartadas (`legacy_backup`) y el prompt de Import ya viene con esa ruta; (4) bloqueo huérfano al matar la app: SIGHUP/SIGTERM/SIGINT restauran el terminal, borran el lock y salen con 128+señal (`signal-hook`, hilo en `terminal.rs`; `unsafe` sigue prohibido); (5) los avisos del footer caducan a los 4 s (React los descartaba con temporizador).
- **No portado (aceptado):** asistente de roles por elemento del import (se usan los roles sugeridos), ratón en Settings, clic en "not chosen · choose" del detalle, selección de texto en el editor de notas, buscador de iconos, selector de carpeta nativo (se escribe la ruta), `open_ticket_all` (React lo tenía en el cliente pero ninguna tecla lo usaba), pantalla de primer arranque para elegir carpeta (la TUI usa la ubicación por defecto; se cambia en Settings → Data file).
- **Rendimiento** (release, `lto=fat`, pty 120x30, `samples/workspace.json`, 7 arranques): primer frame completo 19–22 ms (40 ms en frío); tecla → primer byte de redibujado 0,6–3 ms. El bucle solo dibuja tras teclas, pegado, ratón (sin movimientos), resize; no dibuja con eventos de foco ni releases. Duerme sin temporizador salvo mientras hay un aviso (cuenta atrás de 4 s).
- **React fuera:** borrados `ui/src/{App.tsx,web.tsx,main.tsx,api,components,lib,state,styles,test}` y todos los `*.test.tsx`/`keymap.test.ts`; `ui/` queda en `index.html`, `src/main.ts`, `src/terminal/{session,keys,keys.test}.ts`, `package.json`, `tsconfig.json`, `vite.config.ts`. `terminal/main.ts` pasó a `terminal/session.ts` (la entrada es `src/main.ts`). Deps quitadas: React, Radix, lucide, react-markdown, remark, emojibase, testing-library, happy-dom, plugin-react, `@tauri-apps/plugin-dialog`. `npm test` ejecuta los 5 tests de `keys.test.ts`.
- **Tauri:** sin `AppService`, sin `ui_mode`, sin `commands.rs`, sin plugin de diálogos ni permiso `dialog:allow-open`; `Cargo.toml` pierde `anyhow`, `serde`, `tabstage-*` y `tauri-plugin-dialog`. `crates/app` conserva `AppService`; se borró su test `ui_fixture_matches_the_rust_snapshot` (el fixture era del React).
- **Release/CI:** `scripts/build-tui-sidecar.mjs` acepta `--target <triple>` y, para `universal-apple-darwin`, compila aarch64 y x86_64 y las une con `lipo` (también deja las dos por arquitectura). `release.yml` ejecuta el script antes de `tauri-action` con `sidecar-target` por matriz (universal macOS, x86_64 y aarch64 Linux). Los workflows no se ejecutaron.
- **Docs:** README reescrito para la TUI; `ui/DESIGN.md` → `docs/DESIGN.md` (reescrito), `ui/PRODUCT.md` → `docs/PRODUCT.md`.

## Ajustes tras revisión 1

Layout "opción C, estilo lazygit" tras revisar la TUI:
- **Perfiles sustituye a fijados.** Fuera: panel, tecla `p` (`pin`), `Ctrl+\` (`togglePins`), `Prefs.pins_toggled`, orden "fijados primero" de la paleta y `tree::pinned_items`. El formato de datos no cambia: `workspace.pinned` sigue en el archivo y ningún comando de la TUI lo toca. Nuevo panel `[1] profiles` (22 columnas con bordes): `●` en el color del perfil, nombre y total de tickets (con sub-tickets) a la derecha; el activo es la fila seleccionada. `j`/`k`/`g`/`G` cambian de perfil en vivo; Enter, `l` y `→` enfocan el árbol; clic selecciona. Acciones `a r d J K c b` reutilizan los diálogos de Settings: `Settings.overlay` dibuja solo el diálogo sobre la pantalla principal (`App::open_profile_dialog`); ids nuevos en el keymap `profileNew/Rename/Delete/Color/Browser/Up/Down` (también en la paleta: "New profile"…). `App::refresh` conserva el perfil activo por id (deshacer una reordenación ya no cambia de perfil).
- **Cabecera** sin pestañas: `tabstage` a la izquierda, archivo y estado a la derecha. Títulos: `[1] profiles`, `[2] <perfil> · N`, `[3] <clave o detail>`.
- **Responsive** (`layout.rs`): ≥100 perfiles + árbol + detalle (35 %); 80–99 sin columna de perfiles y `1` abre un popup con la lista (`Choice::Profile`); <80 un solo panel y `1/2/3` cambian de panel (`1` muestra los perfiles a pantalla completa).
- **Tags en las filas** (`ui/list.rs::title_with_tags`): `#nombre` en el color de la tag tras el título; si no cabe, se quitan tags desde el final dejando `+N` dim y después se corta el título con `…` (mínimo 8 caracteres antes de quitar también el `+N`). Igual en sub-tickets.
- **`J`/`K` en el árbol** (`app/profiles.rs::reorder_item`): ticket de primer nivel entre los de su misma lane (índice en `profile.tickets` = posición del vecino de la lane, porque `MoveTicket` inserta tras quitar el ticket), sub-ticket entre hermanos, nota entre notas; en el borde avisa "Already first/last in <status|notes>"; en una lane avisa y no hace nada. Un paso de undo cada vez, la selección sigue al ticket.
- **`m`**: la lista ya mostraba el primer nivel de cada perfil y los tickets que pueden contener el elemento (sin él ni sus descendientes), agrupados por perfil. Ahora, con más de 9 destinos, se filtra al teclear (`List::filterable`; dígitos desactivados, `↑/↓` mueven, Esc borra el filtro y luego cierra; las filas de ticket llevan ` · perfil`). Hint `m move to` en el footer del árbol y texto de ayuda "Move to another parent or profile".
- **Desviación:** `K` ya no es "editar key" (choca con `K` reordenar en el árbol): ahora es `#`.
- Tests nuevos en `tests/layout.rs` (perfiles a/r/d/J/K/c/b, J/K, tags y `+N`, lista de mover) y en `tests.rs` (cabecera sin pestañas, 100/99/70 columnas, `1` con la columna oculta). Snapshots regenerados (`frame_90x30_hides_the_profiles_column` sustituye a `..._hides_pinned`).

## Pendiente / verificar a mano

No se lanzó la GUI ni los workflows. Para comprobar con el .app / en terminales reales:
- Que el PTY arranca dentro de la ventana y el render WebGL (y el fallback) se ve bien con JetBrains Mono.
- ⌘C (copiar selección) y ⌘V (pegar) llegan a xterm sin que los menús predefinidos de macOS los consuman; ⌘K, ⌘,, ⌘⏎, ⌘S; Option como Alt.
- Redimensionado en vivo de la ventana (`fit` → `pty_resize` → SIGWINCH) y ventana mínima 520×420.
- Cerrar la ventana en macOS la oculta; ⌥⇧K la muestra y abre la paleta; segunda instancia enfoca la ventana; al salir la TUI se cierra la app; al matar la app la TUI sale limpia y no deja lock.
- `npm run tauri build` completo (bundle `.app`/`.dmg`), que el sidecar quede dentro del `.app`, firmado junto a la app, y notarización.
- Build universal con `lipo` (`--target universal-apple-darwin`) y Linux x86_64/arm64 en CI: no se pudo probar aquí (falta el target `x86_64-apple-darwin`).
- `tabstage-tui` en Terminal.app, iTerm2, Ghostty y WezTerm (truecolor, ratón, pegado, glifos).
- Abrir en el navegador del perfil y enfocar la pestaña (AppleScript) con navegadores reales; copiar el link con `y` en Linux (X11/Wayland).
- Abrir el `workspace.json` real v7 → v8 con backup.
- El tema de la ventana xterm (margen) no sigue al tema de la TUI: siempre Phosphor.

Fase 4:
- **Modo:** `TABSTAGE_WEB_UI=1` al lanzar carga React y arranca `AppService` como antes; sin la variable, modo terminal y Tauri no abre el archivo de datos (la TUI lo posee con su lockfile). Los comandos de datos siguen registrados pero no se llaman. `ui/src/main.tsx` consulta `ui_mode` y hace `import()` dinámico de `web.tsx` (el antiguo main) o `terminal/main.ts`; un solo build de Vite.
- **Rust** (`src-tauri/src/pty.rs`): `pty_start/pty_write/pty_resize`, eventos `pty_output` (string UTF-8, lotes de 4 ms o 64 KB, `Utf8Chunker` conserva el carácter cortado entre lecturas) y `pty_exit`. Al salir el hijo se llama `app.exit(0)` (en macOS cerrar la ventana solo la oculta). Reiniciar con `pty_start` (recarga de página en dev) mata la sesión anterior; un contador de generación evita que ese hijo cierre la app. El hijo se mata en `RunEvent::Exit`. Entorno: `TERM=xterm-256color`, `COLORTERM=truecolor`, `LANG=en_US.UTF-8` si falta UTF-8; sin `--data`.
- **Sidecar:** `scripts/build-tui-sidecar.mjs` (perfil por `TAURI_ENV_DEBUG`, triple por `TAURI_ENV_TARGET_TRIPLE` o `rustc -vV`; `--release/--debug` a mano) copia a `src-tauri/binaries/tabstage-tui-<triple>` (ignorado en git). `tauri-build` exige que exista, así que CI lo ejecuta antes de clippy y en un clon nuevo hay que correrlo una vez. Ojo: tauri-build copia el sidecar a `target/<perfil>/tabstage-tui`, que es también la salida de cargo (mismo contenido). Ruta en ejecución: `TABSTAGE_TUI_BIN`, junto al exe, o `../debug/`; los archivos vacíos se ignoran.
- **Frontend:** `terminal/keys.ts` (`mapKey`, función pura con tests): ⌘K→Ctrl+K, ⌘,→`,`, ⌘Enter→Alt+Enter, ⌘S→Ctrl+S, ⌘C copia la selección, ⌘Q/⌘W nativos, ⌘V lo gestiona xterm. xterm 6 + fit + unicode11 + webgl (si falla, renderer por defecto; el addon `web-links` del plan no se añadió: la TUI abre los enlaces ella misma). JetBrains Mono 400/700 a 13 px, se espera a `document.fonts` antes de `fit`. Sin scrollback (la TUI usa pantalla alterna).
- **Menú/atajo global:** en modo terminal el menú de macOS añade "Settings…" (⌘,) que escribe `,` al PTY; ⌥⇧K muestra la ventana y escribe Ctrl+K. Fondo de ventana `#0e1110`.
- **No verificado (no se lanzó la GUI):** que el PTY arranque dentro de la ventana, el render WebGL, que los atajos ⌘ lleguen a xterm sin que los menús predefinidos de macOS (⌘C, ⌘V) los consuman, el ajuste de tamaño al redimensionar, y `tauri build` con bundle/dmg (solo `--debug --no-bundle`). El tema de la TUI no sigue al xterm (el margen siempre es Phosphor).

Fase 3:
- **Editor de notas** (`editor.rs::TextEditor`, `app/notes.rs`): `tui-textarea` 0.7 depende de ratatui 0.29, así que hay un editor propio (movimiento, palabras, Home/End, PageUp/Down, Enter, Backspace/Delete, pegado con saltos de línea, `Ctrl+Z` por palabras, máx. 20 000 caracteres). `e` o `Enter` en el detalle abren el editor; `Esc`, `Ctrl+S` o `Alt+Enter` guardan (un solo `Command::SetText`, nada si el texto no cambió); `Ctrl+G` descarta; `Ctrl+C` guarda y sale. Si el guardado falla el editor sigue abierto. Mientras se edita, el resto del keymap duerme y el ratón solo hace scroll.
- **Vista markdown** (`markdown.rs`, `pulldown-cmark`): títulos (negrita, color principal), énfasis, código en línea y en bloque (fondo `sel`), listas, tareas ☐/☑, citas, reglas, tablas simples, enlaces subrayados y claves de tickets conocidos (todos los perfiles) y URLs sueltas como enlaces. Ajuste a ancho. Cada línea lleva `hits` (celdas de enlace o casilla): clic en una clave salta al ticket, clic en una URL la abre en el navegador del perfil, clic en ☐/☑ marca la tarea (como React, solo con ratón).
- **Seguir enlaces con teclado:** `f` en el detalle lista los enlaces de la nota (popup con 1–9/Enter). Es tecla nueva, React solo tiene clic.
- **Paleta** (`palette.rs`, `app/palette.rs`, `ui/palette.rs`, `nucleo-matcher`): `:` y `Ctrl+K`. Comandos con flag `palette`, tickets de todos los perfiles (clave, título, estado, perfil) y notas. Sin texto: fijados, perfil actual, resto y luego comandos (orden de React); con texto, puntuación difusa y bonus a comandos cuyo label empieza igual. Enter ejecuta (`App::run`) o salta (`reveal`, cambia de perfil). Clic y rueda funcionan.
- **Settings** (`settings.rs` estado y keymap, `app/settings.rs` acciones, `ui/settings.rs`): panel de dos paneles con las 6 secciones y todo el teclado de `settings.test.tsx` (j/k/g/G, 1–6, l/h/Enter/Esc, Tab inerte, `?` propio con scroll, footer por ámbito, a/r/d/J/K/c/b, `#` para hex de 3 o 6 dígitos, borrar perfil con elección de quién hereda). Los popups reutilizan `Popup::{List,Prompt,Confirm}` (`List.subject` y `Confirm.target` pasaron a `Option`, `Choice::Index`, `Purpose::Settings`) y `Pending` dice qué hace cada respuesta. Todo cambio pasa por `App::commit`. El tema se aplica al momento y se guarda en `tui.json`.
- **Archivo de datos:** `o` abre el archivo en el gestor (`reveal.rs`: `open -R` en macOS, `xdg-open` en Linux, tras el trait `Reveal` para los tests). `m` pide una ruta (con `~`) en un prompt en vez del diálogo nativo; si la carpeta ya tiene datos, lista 1 usar / 2 reemplazar / 3 cancelar (`inspect_data_file` + `relocate`). Mover o importar vacía el undo.
- **Import (simplificado):** `Enter` pide la ruta, hace `preview_import` con los roles sugeridos, muestra un resumen ("Import 1 status, 1 ticket… [y/N]") y `y` ejecuta `import`. No hay el asistente de roles por elemento ni el aviso automático de `legacy_backup` al arrancar.
- **Lockfile** (`lock.rs`): `tabstage-tui.lock` junto a `workspace.json` con el pid, creado con `create_new` antes de abrir el servicio; si el pid vive (`ps -p`) se niega con un mensaje claro; si no, lo toma. Se borra al soltarse (salida normal, error o panic con unwind). No se mueve si Settings reubica el archivo de datos.
- **Help y footer:** `editNote`, `palette`, `settings` y `followLink` figuran como implementadas; el footer muestra las teclas del editor mientras se edita.
- Pendiente / desviaciones: ratón en Settings (solo teclado), clic en "not chosen · choose" del detalle, selección de texto en el editor, buscador de iconos. Tests de `reveal` y clipboard reales no existen (dobles).
- Tests: `tests/notes.rs` (editor, markdown, enlaces, paleta), `tests/settings.rs` (cada acción del panel), `lock.rs` y `editor.rs` (unitarios). Snapshots 120x30: editor, paleta, settings (tema, estados, perfiles, datos, colores, ayuda). Smoke en PTY sobre copia de `samples/workspace.json`: `e`, texto, `Ctrl+S`, `:` + ticket de otro perfil, `,` `1` `j` Enter Esc Esc, `q` → salida 0, lockfile borrado, segunda instancia rechazada.

Fase 2:
- `handle_key`, `handle_mouse` y `run` reciben `&mut AppService<S>`; toda mutación pasa por `App::commit` (`app/edit.rs`): comprueba `has_external_change`, llama a `service.apply`, refresca el snapshot y guarda el workspace previo en la pila de undo (máx. 50, `UNDO_LIMIT`). `u` aplica `Command::Restore` sin registrarlo.
- Cambio externo (o `StoreError::Conflict`): popup `Conflict` con `l` cargar (`reload`, vacía el undo) y `k` conservar lo mío (`force_save` y reintenta el comando). Esc cancela.
- Popups (`popup.rs` estado y constructores, `ui/popup.rs` dibujo y geometría compartida con el ratón): lista (status, tags, tipo, icono, mover), prompt (`editor.rs`, una línea) y confirmación `[y/N]`. Errores del backend se muestran en línea en el prompt; fuera de un prompt, en el footer.
- Crear (`a`, `A`, `n`) y mover seleccionan el elemento y despliegan su lane con `App::reveal`.
- `y` usa `arboard` (`clipboard.rs`, detrás del trait `Clipboard` para los tests); si no hay portapapeles avisa "Couldn't copy the link".
- Pegado (`Event::Paste`) va al prompt o al filtro.
- Ratón: filas de popup, clic fuera cierra, `[y/N]`, rueda en listas; clic en status/tags/link del detalle abre su popup/enlace (`DetailLine::action`).
- Desviaciones: el icono ofrece 9 emoji + `text…` + `default` (sin set de símbolos ni buscador); el backend no rechaza statuses duplicados, así que la TUI los rechaza (sin distinguir mayúsculas); `Enter` en el detalle y `e` siguen "not available yet" (fase 3).
- Pendiente: palette `:`, editor de notas y settings (fase 3). Los tests de clipboard real no existen (se usa un doble).

Fase 1:
- `keymap.rs`: tabla única (id, teclas, label, grupo, contextos, footer, hint de lane, palette, `implemented`). Footer y `?` salen de ella; acciones de fases futuras avisan "not available yet". `fit_hints` + `HINT_PRIORITY` portados.
- `tree.rs`: filas (lanes en orden de workflow, "No status" al final, vacías ocultas, sub-tickets, `── notes`), filtro, `lane_id`, pinned, menciones, `done_count`, `status_width`.
- `layout.rs`: breakpoints y `Areas::compute`, compartido por render y ratón. `Ctrl+\` alterna pinned.
- Prefs en `tui.json` junto a `config.json` (`prefs.rs`): tema, plegados, pinned. No en `AppConfig` porque `AppService` reescribe ese archivo entero.
- Fase 2: `handle_key` debe recibir `&mut AppService` y llamar `App::refresh(snapshot)` tras cada `apply`. Ya existen `App::select`, `reveal` y helpers de plegado.
- Tests: `Fixture` (copia temporal de `crates/tui/src/fixtures/workspace.json` + `NoBrowsers`), `draw()` vía `TestBackend` sin colores; snapshots con `INSTA_UPDATE=always`.
- Desviaciones: iconos `Symbol` caen al glifo del tipo; nota en texto plano (markdown real en fase 3); `opens in` sin botón "choose".
- Mejora pendiente: la columna de status usa el ancho del nombre más largo (14); en pinned deja poco título. Ajustar al más largo visible.


Fase 0:
- `crates/tui` (binario `tabstage-tui`): `main.rs` (args `--data`, `--theme`, `-h`, `-V`), `terminal.rs` (raw mode, alt screen, ratón, paste, panic hook), `app.rs` (estado: snapshot cacheado, tema, foco, perfil), `theme.rs`, `ui/{mod,header,panes,footer}.rs`, `tests.rs` + snapshots insta (`draw(app,w,h)` con `TestBackend`; no cubre colores).
- Arranque igual que Tauri: `AppService::start(RealSystem, FileStore, config_path, Platform::current())`; rutas vía `dirs` + `io.github.de-hv.tabstage`. Helper compartido `crates/app/src/config.rs::resolve_data_path`.
- `App` no posee el servicio: la fase 1 debe pasar `&mut AppService` a los handlers y refrescar el snapshot tras cada `apply`.
- Tema: no persiste aún (React lo guarda en la webview). Añadir `theme` a `AppConfig` en la fase 1 o 3.
- Footer con hints hardcodeados → sustituir por `keymap.rs`. Layout siempre 3 panes → implementar breakpoints ≥100 / 80–99 / <80.
- Helpers de tema sin uso llevan `#[expect(dead_code)]`: quitarlos al usarlos.
- Pendiente: lockfile de instancia única y `has_external_change`.
- Ratatui 0.30 + crossterm 0.29. Smoke test real en PTY: arranca, cambia de perfil, `q` sale y restaura el terminal.
