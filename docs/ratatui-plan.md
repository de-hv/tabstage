# Plan: Tabstage como TUI real (ratatui) dentro de una ventana Tauri

Branch: `feat/ratatui`, creado desde `feat/tui-redesign`.

## Objetivo

Un solo binario TUI, `tabstage-tui`, escrito con ratatui. Se usa de dos maneras:

1. **En el terminal:** ejecutando `tabstage-tui`.
2. **Como app de escritorio:** Tauri abre una ventana propia, con icono, Dock y el atajo ⌥⇧K. Dentro de esa ventana, un terminal embebido (xterm.js + PTY) ejecuta el mismo binario.

La interfaz React de `feat/tui-redesign` sirve de especificación. Su layout, keymap, popups, footer y temas se reproducen en ratatui. Cuando la TUI alcance paridad, sustituye a React.

## Arquitectura

```
crates/core      dominio (sin cambios)
crates/store     JSON v8, migraciones, backups (sin cambios)
crates/browsers  detección y apertura de navegadores (sin cambios)
crates/app       AppService + Command (sin cambios; la TUI lo usa directamente)
crates/tui       NUEVO: binario tabstage-tui (ratatui + crossterm)
src-tauri        se reduce a: ventana, PTY, xterm.js, atajo global, single-instance
ui/              se reduce a: una página con xterm.js (~100 líneas)
```

- **Datos:** la TUI llama a `AppService` en el mismo proceso, sin IPC. Solo ella toca `workspace.json`.
- **Shell de Tauri:** no conoce los datos. Lanza `tabstage-tui` como sidecar en un PTY (`portable-pty`), conecta su entrada y salida con xterm.js por eventos, y gestiona el redimensionado (`resize` → `SIGWINCH`).
- **Instancia única:** en el terminal, un lockfile junto a `workspace.json` evita dos TUIs escribiendo a la vez. Ya existe la detección de cambios externos (`has_external_change`) como segunda red.

## Estructura de `crates/tui`

```
src/main.rs        args (--data <dir>), arranque de AppService, bucle de eventos
src/app.rs         estado de la UI: perfil, foco, selección, plegado, popups, filtro, undo
src/keymap.rs      tabla única de teclas (equivalente a ui/src/lib/keymap.ts)
src/tree.rs        filas visibles: lanes por status, tickets, sub-tickets, notas
src/ui/            render: header, panes (pinned, tickets, detalle), footer, popups
src/editor.rs      editor de notas (tui-textarea) y prompts de una línea
src/theme.rs       Phosphor night, Tokyo ink, Paper terminal (colores RGB)
src/prefs.rs       tema, plegado y panel de pinned (en la config actual de crates/app)
```

**Dependencias:**
- `ratatui`
- `crossterm` (eventos de teclado, ratón y bracketed paste)
- `tui-textarea`
- `pulldown-cmark` (vista de las notas)
- `arboard` (copiar el link con `y`)
- `rfd` (elegir carpeta en "Move to another folder…"; en el terminal también se puede escribir la ruta)

## Fases

### Fase 0 · Esqueleto (1–2 días)

- Crate `tui` con un bucle de eventos.
- Arranca `AppService` con el mismo `workspace.json` que la app.
- Pinta el header, los 3 panes vacíos y el footer.
- Sale con `q` / `Ctrl+C` restaurando el terminal, también si hay panic.
- CI: fmt, clippy y tests del crate nuevo.

### Fase 1 · Navegación y lectura (3–4 días)

- Árbol agrupado por status (lanes), plegado con persistencia, pinned y detalle.
- Teclas: `j/k`, `h/l`, `g/G`, `1 2 3`, `[ ]`, `/` filtro, `?` ayuda.
- El footer se genera desde el keymap.
- Layout responsive según las columnas: ≥100 → 3 panes, 80–99 → sin pinned, <80 → un pane.
- Ratón: clic selecciona, scroll, doble clic abre el link.
- Tests: snapshots con `TestBackend` + `insta` para cada pane y cada ancho.

### Fase 2 · Edición (4–5 días)

- Popups:
  - status (incluye "+ new status…");
  - tags;
  - tipo (solo los que caben);
  - icono;
  - mover;
  - confirmar `[y/N]`.
- Prompts: renombrar, key, link, nuevo ticket (`PAY-214 Título`).
- `a` / `A` heredan el status y el tipo por defecto, `d` borra, `p` fija, `u` deshace (pila de `Command::Restore`).
- Abrir en el navegador del perfil (`o`) y copiar el link (`y`).
- Tests: un test de teclado por acción contra un `AppService` en un directorio temporal.

### Fase 3 · Notas, paleta y settings (3–4 días)

- Editor de notas integrado (tui-textarea); `Esc` guarda. La vista renderiza markdown básico y enlaza las keys de tickets.
- Paleta `:` con búsqueda difusa de comandos, tickets y notas (`nucleo` o `fuzzy-matcher`).
- Settings como panel de teclado igual que en React: tema, statuses, tags, perfiles (color y navegador), archivo de datos e import legacy.

### Fase 4 · Ventana Tauri con terminal embebido (2–3 días)

- `src-tauri`:
  - `portable-pty` lanza el sidecar `tabstage-tui` (`bundle.externalBin`);
  - comandos `pty_write`, `pty_resize`;
  - evento `pty_output`;
  - al cerrarse la TUI se cierra la ventana.
- `ui/`:
  - xterm.js con los addons `fit`, `webgl` y `web-links`;
  - JetBrains Mono empaquetada;
  - tema xterm igual al tema activo de la TUI (la TUI dibuja el fondo con RGB, así que el tema xterm solo afecta al margen).
- **Teclas:** la ventana deja pasar todo al PTY salvo ⌘Q y ⌘W. ⌘K se traduce a la paleta. Opción como Meta para los atajos con ⌥.
- Se mantienen el atajo global ⌥⇧K (mostrar u ocultar la ventana), single-instance y el menú de la app.
- Ventana mínima de 520×420, igual que ahora.

### Fase 5 · Paridad y cambio (2–3 días)

- Recorrer la lista de verificación de abajo en el terminal y en la ventana.
- Medir el arranque (objetivo < 150 ms en el terminal) y la latencia de tecla.
- Eliminar la interfaz React y sus dependencias (React, Vitest, componentes) y actualizar el README, `ui/DESIGN.md` y la release (sidecar por arquitectura: `aarch64` y `x86_64`, macOS y Linux).

**Total estimado:** unas 3–4 semanas de trabajo efectivo.

## Riesgos y decisiones

| Riesgo | Mitigación |
|---|---|
| ⌘ y ⌥ no llegan al terminal o los captura la webview | Mapear en xterm.js (`macOptionIsMeta`, handler propio para ⌘K/⌘Enter); en el terminal se usan `:` y `Ctrl+S` |
| Editor de notas más pobre que el de la webview | tui-textarea con undo, selección y pegado; si se queda corto, `e` puede abrir `$EDITOR` en el terminal |
| Dos procesos escribiendo los datos | Lockfile + la detección actual de cambios externos |
| Diálogos nativos (elegir carpeta) | `rfd` en la ventana; en el terminal, prompt con ruta y autocompletado |
| Fuentes y glifos (▸ ▾ ◆ ▰) | Fuente empaquetada en la ventana; en el terminal se avisa en el README de usar una fuente con esos glifos |
| Accesibilidad (lectores de pantalla) | Una TUI es peor que la webview; se acepta, porque el uso es personal |
| Sidecar firmado y notarizado en macOS | Incluirlo en `externalBin` para que Tauri lo firme junto a la app |

## Verificación (lista de paridad)

- [ ] Abre el `workspace.json` real (v7 → v8 con backup) sin pérdida.
- [ ] Cada acción del keymap funciona por teclado y aparece en `?` y en la paleta.
- [ ] Ratón: seleccionar, plegar, scroll, doble clic para abrir el link, clic en las hints del footer.
- [ ] Status, tags, tipo, icono, key, link, nota, mover, pin, borrar, undo.
- [ ] Crear ticket, sub-ticket, nota y status; la jerarquía se respeta.
- [ ] Settings completo sin Tab.
- [ ] Tres temas, tres anchos y redimensionado en vivo.
- [ ] Abrir en el navegador del perfil y enfocar la pestaña.
- [ ] ⌥⇧K muestra la ventana desde cualquier app; single-instance.
- [ ] `tabstage-tui` funciona en Terminal.app, iTerm2, Ghostty y WezTerm.
- [ ] `cargo fmt`, `clippy -D warnings` y `cargo test --workspace` limpios.

## Cómo se trabaja

- Cada fase es un commit (o varios) en `feat/ratatui`.
- La app React de `feat/tui-redesign` sigue siendo usable mientras tanto.
- No se toca el formato de datos: ambas interfaces leen y escriben el mismo v8.
