# Especificación de corvnox-session

## Responsabilidades

Poseer paneles de terminal respaldados por PTY y bombear bytes entre un handle
`PtyBackend`, el estado de terminal de `corvnox-kernel` y el encoder de
`corvnox-input`. El crate es agnóstico de UI: sin ventanas, renderizado, GPU,
runtime asíncrono, daemon ni IPC. Prohíbe `unsafe`.

## Diseño de módulos (RFMT)

`src/lib.rs` es solo cableado y reexportaciones explícitas.

| Ruta | Responsabilidad |
|---|---|
| `src/error.rs` | `SessionError` (`Pty`, `Input`, `InputBackpressure`) |
| `src/host.rs` | Constructores directos de `SessionHost` y propiedad del panel |
| `src/pane.rs` | Estado de `Pane`, límites, sincronía de modos, encoders |
| `src/direct.rs` | `Pane::pump`, `flush_input`, `resize`, `wait`, `PumpReport` |

## API pública

- `SessionHost::{spawn, spawn_with_colors, spawn_with_config, spawn_with_config_and_colors, direct, direct_with_config}` arrancan
  un hijo mediante `&dyn PtyBackend` y devuelven `Result<SessionHost,
  SessionError>`; `pane()`, `pane_mut()`, `into_pane()` exponen el `Pane`.
- `Pane::{new, new_with_colors, new_with_config, new_with_config_and_colors}(Box<dyn PtyHandle>, PtySize[, TerminalConfig][, TerminalColors])`;
  getters `screen()`, `terminal()`, `size()`, `is_eof()`, `exit_info()`,
  `pending_input_len()` y `take_events() -> Vec<CoreEvent>`.
- `Pane::{send_key(&KeyEvent), send_paste(&str), send_ime_commit(&str),
  send_protocol_reply(&[u8])} -> Result<(), SessionError>`;
  `send_mouse(&MouseEvent)` y `send_focus(bool) -> Result<bool, SessionError>`
  devuelven `false` cuando los modos del encoder no lo informan.
- `Pane::{pump() -> Result<PumpReport, SessionError>, flush_input() ->
  Result<usize, SessionError>, resize(cols: u16, rows: u16) ->
  Result<(), SessionError>, wait() -> Result<ExitInfo, SessionError>}`.
- `PumpReport { output_bytes, replies_queued, input_bytes_written, eof,
  output_budget_exhausted, exit: Option<ExitInfo> }`.
- `SessionError::{Pty(PtyError), Input(InputError), InputBackpressure { limit }}`;
  `Display`, `Error::source`, `From<PtyError>`, `From<InputError>`.
- `MAX_PENDING_INPUT_BYTES = 4 * 1024 * 1024`.

## Comportamiento y contratos

- `TerminalColors` opcional (reexportado de `corvnox_kernel`) fija la paleta inicial del kernel antes de lanzar el PTY; los colores omitidos conservan los defaults y los configurados sobreviven a los resets del kernel.
- Los paneles nuevos derivan las dimensiones del kernel desde `PtySize`
  (`cols.max(1)`, `rows.max(1)`), sobrescribiendo `TerminalConfig::cols`/`rows`;
  el resto de campos (`scrollback_lines`, `parser_limits`, `policy`) se conserva,
  incluido en `resize`.
- Los paneles arrancan con `InputModes::new()` y sincronizan desde los modos del
  kernel al construir y tras cada `pump`: cursor/aplicación de teclado, pegado
  con corchetes, eventos de foco, flags de ratón SGR/urxvt/utf8/pixel y modo.
- `pump` lee en chunks de 8 KiB hasta 256 KiB por pasada; `ReadOutcome::Data(0)`
  o `Eof` fija `eof`, `WouldBlock` termina la lectura y 256 KiB exactos fijan
  `output_budget_exhausted`. Alimenta el kernel, sincroniza modos, drena
  `terminal.take_replies()` en la cola pendiente acotada (contando respuestas no
  vacías), vacía la entrada y consulta `try_wait` si no hay exit cacheado.
- Las respuestas de protocolo del kernel usan la misma cola y comprobación de
  capacidad que la entrada de usuario; el desborde devuelve
  `SessionError::InputBackpressure { limit }` antes de añadir.
- `flush_input` escribe slices pendientes hasta vaciar o `WouldBlock`;
  `Written(0)` se mapea a `SessionError::Pty(PtyError::Closed)`, y un backend que
  informa más bytes de los dados se mapea a error PTY `InvalidData`.
- `resize` fija ambas dimensiones mínimas a 1, redimensiona primero la PTY y
  luego la rejilla del kernel, y actualiza el `PtySize` guardado.
- `wait` devuelve el exit cacheado si existe; si no, espera y lo cachea.
- `Pane` no depende de UI/GPU y no usa `unsafe`.

## No-objetivos y planificado

Sin múltiples paneles, pestañas, layouts, redimensionado dividido, separar/
reconectar, persistencia, IPC, daemon, serialización de sesión ni timeout de
espera no bloqueante. El estado de página del teclado Kitty aún no se sincroniza
con el kernel. `pane.rs` (216 líneas) está cerca del umbral RFMT; dividirlo en
subresponsabilidades es un cambio planificado solo de estructura. Sin política
de shell de login ni configuración de entorno más allá de `SpawnSpec`.
