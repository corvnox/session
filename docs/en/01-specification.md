# corvnox-session specification

## Responsibilities

Own PTY-backed panes and pump bytes between transports, the `corvnox-kernel`
terminal state and `corvnox-input`. Fase 2 adds layout, persistence, versioned
IPC with auth/capabilities, a local daemon, CLI and shell/terminfo helpers. No
windowing/GPU/async runtime; `unsafe` is forbidden.

## Module layout (RFMT)

`src/lib.rs` is wiring/explicit re-exports; every `.rs` stays <=100 lines and
`mod.rs` files contain wiring only.

| Path | Responsibility |
|---|---|
| `error.rs`, `host.rs`, `pane/`, `direct/` | direct-mode host, pane state, bounded pump/input |
| `transport/` | `Transport`, `LocalPty`, `SshStdio`, `MemoryTransport` |
| `layout/` | tab/split model, bounds, validation, mutations, codec |
| `persist/` | XDG paths, secure atomic files, session state codec |
| `ipc/` | framing, handshake, tokens, capabilities, payloads, client |
| `daemon/` | socket server, state/pump threads, output buffer, systemd |
| `shell/` | OSC helpers, embedded asset installers, SSH bootstrap |
| `cli/`, `bin/corvnox-session/` | argument parsing, commands, thin entry |
| `percent/` | bounded percent encode/decode for OSC/layout/IPC fields |

## Public API (selected)

- Direct API unchanged: `SessionHost`, `Pane` (`screen`, `terminal`, `size`,
  `is_eof`, `exit_info`, `pending_input_len`, `take_events`, `send_key/mouse/
  focus/paste/ime_commit/protocol_reply`, `pump`, `flush_input`, `resize`,
  `wait`, plus `pump_with_output` and `kill`), `PumpReport`, `SessionError`,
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

## Behavior and security contracts

- Direct `pump` keeps 8 KiB reads / 256 KiB per pass; transport backpressure
  stays bounded (4 MiB pending input; stdio output 1 MiB, input queue 256 KiB).
- Layout/state bounds: <=32 tabs, <=64 panes, depth <=16, split children
  2..=16, weights 1..=1000, state <=256 KiB, layout <=64 KiB; malformed or
  non-UTF-8 input returns typed errors.
- Persistence writes temp+rename atomically with mode `0600`; directories are
  `0700`; reads reject oversize before allocation; corrupt state starts empty.
- IPC socket is local only, mode `0600`; handshake `HELLO`/`WELCOME`/`DENY`
  negotiates version and clamps requested capability to the token ceiling
  (never escalates). Tokens are `0600`, never logged; audit entries strip
  controls and carry no secrets.
- Capability matrix: read-only lists/reads/attaches any pane; own-pane may
  read/attach/input/resize/close only owned panes and spawn new owned panes;
  control has full access plus shutdown. Missing pane returns `not_found`;
  denied operations return `forbidden` and are audited.
- Framing bounds: line <=256 bytes, request <=256 KiB, response/event bounded
  (`MAX_RESPONSE_BYTES`/`MAX_EVENT_BYTES`), socket read/write timeouts 5 s,
  clients capped per daemon.
- Daemon buffers pane output in a bounded ring dropping oldest bytes and
  exposing `base/end` offsets plus `dropped`; pump stops/backpressures when
  input queue is full; client disconnect detaches without killing panes;
  reattach returns a bounded snapshot and optional follow stream; graceful
  shutdown joins threads, removes socket and saves state.
- Shell helpers percent-encode cwd (`[A-Za-z0-9._~/-]` kept), restrict hosts to
  `[A-Za-z0-9.-]`, strip C0/DEL/bidi controls from titles and validate
  OSC 9;4/133 payloads; installers refuse system roots, write atomically and
  skip unchanged files without root.

## Non-goals

No SSH profile manager, workspace UI, host-key/ssh-agent integration, plugin
runtime, Windows/macOS daemon, async runtime or third-party serialization
crates in this phase. Kitty keyboard page state remains a kernel follow-up.
