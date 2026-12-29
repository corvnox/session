# corvnox-session — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

Host de sesión agnóstico de UI para Corvnox Terminal. Posee paneles PTY, conecta
bytes de terminal con `corvnox-kernel` y la entrada del host con `corvnox-input`;
nunca depende de sistema de ventanas, renderer ni GPU.

## Hito actual

Crate único v0.1.0 (edición 2024, MSRV 1.100, paquete `corvnox-session`), corte
vertical directo de un panel:

- `SessionHost::spawn`/`direct` y `spawn_with_config`/`direct_with_config` crean
  y poseen un `Pane`; `pane()`, `pane_mut()`, `into_pane()` lo exponen.
- `Pane::new_with_config` acepta un `TerminalConfig` del kernel;
  `scrollback_lines`, `parser_limits` y `policy` se conservan, mientras que
  `cols`/`rows` se sustituyen por el `PtySize` de la PTY (cada dimensión mínima 1).
- `Pane::pump` hace una pasada acotada: lee salida disponible de la PTY (chunk
  de 8 KiB, 256 KiB/pasada), alimenta el kernel, sincroniza modos de entrada,
  encola/decodifica respuestas del kernel como entrada PTY, vacía la entrada
  pendiente y consulta el hijo.
- `Pane::send_key/mouse/focus/paste/ime_commit` codifican con `corvnox-input`,
  encolan como máximo `MAX_PENDING_INPUT_BYTES` (4 MiB) y escriben de inmediato
  hasta `WouldBlock`. `send_protocol_reply` encola bytes crudos con el mismo tope.
- `Pane::flush_input` reintenta escrituras pendientes; `resize(cols, rows)`
  actualiza PTY y rejilla del kernel; `wait()` cachea el exit del hijo.
- 18 pruebas de integración en cinco archivos (seis pruebas opcionales de matriz
  PTY se saltan si la app no está).
- Los scripts de shell integration y las entradas terminfo viven en `shell/` y
  `terminfo/` como assets de release (no enlazados en este crate); ver 05.
- Pendiente: múltiples paneles/pestañas/layouts, separar/reconectar, persistencia,
  IPC, daemon, estado de página del teclado Kitty en el kernel y timeout de
  espera no bloqueante.

## Mapa de documentación

| # | English | Español |
|---|---|---|
| 00 | [Index](../en/00-index.md) | [Índice](00-index.md) |
| 01 | [Specification](../en/01-specification.md) | [Especificación](01-specification.md) |
| 02 | [Build](../en/02-build.md) | [Compilación](02-build.md) |
| 03 | [Usage](../en/03-usage.md) | [Uso](03-usage.md) |
| 04 | [Requirements](../en/04-requirements.md) | [Requisitos](04-requirements.md) |
| 05 | [Shell integration and terminfo](../en/05-shell-integration.md) | [Shell integration y terminfo](05-shell-integration.md) |

## Dependencias y dirección

| Crate | Fuente | Se usa para |
|---|---|---|
| `corvnox-kernel` | ruta `../kernel` | `Terminal`, `TerminalConfig`, `Screen`, `CoreEvent`, `Modes` |
| `corvnox-input` | ruta `../input` | `InputEncoder`, `InputModes`, codificación de teclado/ratón/pegado/IME |
| `corvnox-platform` | ruta `../platform` | `PtyBackend`, `PtyHandle`, `PtySize`, `SpawnSpec`, `ExitInfo` |

El paquete parchea las dependencias git de `corvnox/libs` a los locales
`../libs/{types,text,vt}` para compilar sin red. Dirección: `session` ->
`kernel` -> `vt` -> `text` -> `types`; `session` también depende de `input`,
`platform` y (transitivamente) `types`. Ninguna capa inferior depende de
`session`.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos
  de código heredan `GPL-3.0-or-later`.
