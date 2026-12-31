# Especificación de corvnox-session

## Responsabilidades

Poseer paneles PTY y bombear bytes entre transportes, el estado de terminal de
`corvnox-kernel` y el encoder de `corvnox-input`. La Fase 2 agrega layout,
persistencia, IPC versionado con auth/capabilities, daemon local, CLI y helpers
de shell/terminfo. Sin ventanas/GPU/runtime async; `unsafe` prohibido.

## Diseño de módulos (RFMT)

`src/lib.rs` es solo cableado/reexportaciones explícitas; cada `.rs` <=100
líneas y los `mod.rs` contienen solo cableado.

| Ruta | Responsabilidad |
|---|---|
| `error.rs`, `host.rs`, `pane/`, `direct/` | host directo, estado de panel, pump/entrada acotados |
| `transport/` | `Transport`, `LocalPty`, `SshStdio`, `MemoryTransport` |
| `layout/` | modelo pestañas/splits, límites, validación, mutaciones, códec |
| `persist/` | rutas XDG, archivos atómicos seguros, códec de estado |
| `ipc/` | framing, handshake, tokens, capabilities, payloads, cliente |
| `daemon/` | servidor socket, hilos state/pump, buffer de salida, systemd |
| `shell/` | helpers OSC, instaladores embebidos, bootstrap SSH |
| `cli/`, `bin/corvnox-session/` | parseo de argumentos, comandos, entrada fina |
| `percent/` | percent encode/decode acotado para OSC/layout/IPC |

## API pública (selección)

- API directa sin cambios: `SessionHost`, `Pane` (`screen`, `terminal`, `size`,
  `is_eof`, `exit_info`, `pending_input_len`, `take_events`, `send_key/mouse/
  focus/paste/ime_commit/protocol_reply`, `pump`, `flush_input`, `resize`,
  `wait`, más `pump_with_output` y `kill`), `PumpReport`, `SessionError`,
  `MAX_PENDING_INPUT_BYTES = 4 MiB`.
- `transport::{Transport, TransportKind, LocalPty, SshStdio, MemoryTransport,
  MAX_SSH_BUFFER_BYTES, MAX_STDIO_WRITE_BYTES}`.
- `layout::{Layout(empty/add_pane/split_pane/remove_pane/validate), Tab,
  PaneNode, SplitNode, SplitChild, Direction, serialize, deserialize,
  LayoutError, bounds}`.
- `persist::{SessionPaths, PersistedSession, PaneRecord, load_state,
  PersistError, STATE_VERSION, MAX_STATE_BYTES}`.
- `ipc::{PROTOCOL_VERSION = 1, Operation, Capability, ClientIdentity,
  authorize, ErrorCode, IpcError, AuditLog, ProtocolStream, IpcClient,
  auth::{TokenStore, TokenRecord}, payload, protocol}`.
- `daemon::{Daemon, DaemonConfig, DaemonHandle, OutputBuffer, DaemonError,
  SYSTEMD_UNIT_TEMPLATE, install_systemd_unit, systemd_unit_path}`.
- `shell::{osc7, osc133, osc133_finished, osc94, osc_title, sanitize_host,
  sanitize_title, install_shell, install_terminfo, InstallReport, default_*,
  remote_bootstrap_script, remote_attach_argv, validate_ssh_host}`.
- `cli::{Cli, Command, parse_args, run, USAGE, CliError}`.

## Contratos de comportamiento y seguridad

- `pump` directo mantiene lecturas de 8 KiB / 256 KiB por pasada; backpressure
  acotado (4 MiB entrada pendiente; stdio salida 1 MiB, cola entrada 256 KiB).
- Límites layout/estado: <=32 pestañas, <=64 paneles, profundidad <=16, hijos
  de split 2..=16, pesos 1..=1000, estado <=256 KiB, layout <=64 KiB; entradas
  malformadas o no UTF-8 devuelven errores tipados.
- Persistencia escribe temp+rename atómico con modo `0600`; directorios `0700`;
  lecturas rechazan exceso antes de asignar; estado corrupto arranca vacío.
- Socket IPC solo local, modo `0600`; handshake `HELLO`/`WELCOME`/`DENY`
  negocia versión y recorta la capability pedida al techo del token (nunca
  escala). Tokens `0600`, nunca en logs; auditoría sin controles ni secretos.
- Matriz: read-only lista/lee/attach en cualquier panel; own-pane solo paneles
  propios y crear/operar los suyos; control todo más shutdown. Panel ausente
  `not_found`; operación denegada `forbidden` y auditada.
- Framing: línea <=256 bytes, request <=256 KiB, response/event acotados,
  timeouts de socket 5 s, clientes máximos por daemon.
- Daemon guarda salida en ring acotado descartando lo más viejo y expone
  `base/end` + `dropped`; backpressure de entrada; desconexión del cliente
  separa sin matar paneles; reattach entrega snapshot acotado y follow opcional;
  shutdown ordenado une hilos, borra socket y guarda estado.
- Shell: cwd percent-encoded (`[A-Za-z0-9._~/-]`), host `[A-Za-z0-9.-]`,
  títulos sin C0/DEL/bidi y OSC 9;4/133 validados; instaladores rechazan raíces
  de sistema, escriben atómico y omiten archivos sin cambios sin root.

## No-objetivos

Sin gestor de perfiles SSH, UI de workspace, host keys/ssh-agent, runtime de
plugins, daemon Windows/macOS, runtime async ni crates de serialización en esta
fase. El estado de página Kitty sigue pendiente en el kernel.
