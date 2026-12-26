# corvnox-session — resumen

[English](../en/00-index.md) | Español · [Docs root](../README.md)

## Propósito

Host de ejecución agnóstico de UI para Corvnox Terminal. Posee paneles PTY y
conecta los bytes de la terminal con el kernel y la entrada del host con el
encoder; nunca depende de sistema de ventanas ni GPU.

## Hito actual

Corte vertical en modo directo con un panel, no la estructura completa de
sesión/IPC.

- `SessionHost::direct`/`spawn` crea un `Pane` a partir de cualquier
  `PtyBackend` y `SpawnSpec`; `pane()`, `pane_mut()`, `into_pane()` exponen la
  propiedad.
- `SessionHost::direct_with_config`/`spawn_with_config` y
  `Pane::new_with_config` aceptan un `TerminalConfig` del kernel;
  `scrollback_lines`, `parser_limits` y `policy` se aplican al panel. Los
  `cols`/`rows` de la config se sustituyen por el `PtySize` (cada dimensión
  mínima 1) para que PTY y pantalla del kernel coincidan; `resize` conserva el
  tope de scrollback y la política.
- `Pane::pump` realiza una pasada acotada: lee salida disponible de la PTY
  (tope 256 KiB por pasada), alimenta `corvnox-kernel`, sincroniza modos de
  entrada desde el kernel, encola/decodifica respuestas del kernel como entrada
  PTY, vacía la entrada pendiente y consulta el hijo.
- `Pane::send_key/mouse/focus/paste/ime_commit` codifican con `corvnox-input`,
  encolan como máximo `MAX_PENDING_INPUT_BYTES` (4 MiB) y escriben de inmediato
  hasta `WouldBlock`.
- `Pane::flush_input` reintenta escrituras pendientes; `resize(cols, rows)`
  actualiza PTY y rejilla del kernel; `wait()` cachea el exit del hijo.
- Pendiente: múltiples paneles/pestañas/layouts, separar/reconectar,
  persistencia, IPC, daemon, estado de página Kitty en kernel y timeout de
  espera no bloqueante.

## Contratos y límites

- La entrada pendiente está acotada; el desborde devuelve
  `SessionError::InputBackpressure`.
- Las respuestas de protocolo del kernel vuelven por la misma cola acotada.
- `Pane` no depende de UI/GPU y no usa `unsafe`.
- EOF de PTY y exit del hijo se informan por separado (`PumpReport::eof`,
  `exit`); las pruebas PTY reales usan `UnixBackend` de `corvnox-platform`.
- El paquete parchea las dependencias git de `corvnox/libs` a
  `../libs/{types,text,vt}` para compilar contra copias locales sin red.
- Repo de un solo crate: `Cargo.toml`, `src/` y `tests/` en la raíz; las
  dependencias apuntan a `../kernel`, `../input` y `../platform` en staging local.

## Compilación y pruebas

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Pruebas: salida/respuestas/modos/ratón/pegado/foco/redimensionado con replay;
tope de scrollback, normalización de dimensiones, retención de política y
redimensionado con config; backpressure con backend bloqueado; ida y vuelta
con `/bin/sh` real y redimensionado con sincronización; matriz PTY para
`less`, `vim`, `tmux`, `htop`, `fzf` y `dialog` si están instalados.

## Licencia

- Código: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentación: `CC-BY-SA-4.0`; los fragmentos heredan `GPL-3.0-or-later`.
