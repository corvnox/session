# corvnox-session specification

## Responsibilities

Own PTY-backed terminal panes and pump bytes between a `PtyBackend` handle, the
`corvnox-kernel` terminal state and the `corvnox-input` encoder. The crate is
UI-agnostic: no windowing, rendering, GPU, async runtime, daemon or IPC. It
forbids `unsafe`.

## Module layout (RFMT)

`src/lib.rs` is entry wiring and explicit re-exports only.

| Path | Responsibility |
|---|---|
| `src/error.rs` | `SessionError` (`Pty`, `Input`, `InputBackpressure`) |
| `src/host.rs` | `SessionHost` direct-mode constructors and pane ownership |
| `src/pane.rs` | `Pane` state, bounds, mode sync, input/protocol encoders |
| `src/direct.rs` | `Pane::pump`, `flush_input`, `resize`, `wait`, `PumpReport` |

## Public API

- `SessionHost::{spawn, spawn_with_colors, spawn_with_config, spawn_with_config_and_colors, direct, direct_with_config}` spawn a
  child through `&dyn PtyBackend` and return `Result<SessionHost, SessionError>`;
  `pane()`, `pane_mut()`, `into_pane()` expose the owned `Pane`.
- `Pane::{new, new_with_config}(Box<dyn PtyHandle>, PtySize[, TerminalConfig])`;
  getters `screen()`, `terminal()`, `size()`, `is_eof()`, `exit_info()`,
  `pending_input_len()`, and `take_events() -> Vec<CoreEvent>`.
- `Pane::{send_key(&KeyEvent), send_paste(&str), send_ime_commit(&str),
  send_protocol_reply(&[u8])} -> Result<(), SessionError>`;
  `send_mouse(&MouseEvent)` and `send_focus(bool) -> Result<bool, SessionError>`
  return `false` when unreported by encoder modes.
- `Pane::{pump() -> Result<PumpReport, SessionError>, flush_input() ->
  Result<usize, SessionError>, resize(cols: u16, rows: u16) ->
  Result<(), SessionError>, wait() -> Result<ExitInfo, SessionError>}`.
- `PumpReport { output_bytes, replies_queued, input_bytes_written, eof,
  output_budget_exhausted, exit: Option<ExitInfo> }`.
- `SessionError::{Pty(PtyError), Input(InputError), InputBackpressure { limit }}`;
  `Display`, `Error::source`, `From<PtyError>`, `From<InputError>`.
- `MAX_PENDING_INPUT_BYTES = 4 * 1024 * 1024`.

## Behavior and contracts

- Optional `TerminalColors` (re-exported from `corvnox_kernel`) seed the kernel palette before the PTY starts; omitted colours keep kernel defaults and configured values survive kernel resets.
- New panes derive kernel dimensions from `PtySize` (`cols.max(1)`,
  `rows.max(1)`), overriding `TerminalConfig::cols`/`rows`; all other config
  fields (`scrollback_lines`, `parser_limits`, `policy`) are kept, including
  across `resize`.
- Panes start with `InputModes::new()` and sync from kernel modes at
  construction and after every `pump`: application cursor keys/keypad,
  bracketed paste, focus events, mouse SGR/urxvt/utf8/pixel flags and mouse mode.
- `pump` reads in 8 KiB chunks up to 256 KiB per pass; `ReadOutcome::Data(0)` or
  `Eof` sets `eof`, `WouldBlock` ends the read loop, and exactly 256 KiB sets
  `output_budget_exhausted`. It feeds the kernel, syncs modes, drains
  `terminal.take_replies()` into the bounded pending queue (counting non-empty
  replies), flushes input and polls `try_wait` when exit is not cached.
- Kernel protocol replies use the same pending-input queue and capacity check as
  user input; overflow returns `SessionError::InputBackpressure { limit }` before
  appending.
- `flush_input` writes queued slices until empty or `WouldBlock`; `Written(0)`
  maps to `SessionError::Pty(PtyError::Closed)`, and a backend reporting more
  bytes than provided maps to an `InvalidData` PTY error.
- `resize` clamps both dimensions to at least 1, resizes the PTY then the kernel
  grid, and updates the remembered `PtySize`.
- `wait` returns the cached exit if present, otherwise waits and caches it.
- `Pane` has no UI/GPU dependency and no `unsafe`.

## Non-goals and planned

No multiple panes, tabs, layouts, split resize, detach/reattach, persistence,
IPC, daemon, session serialization or non-blocking wait timeout. Kitty keyboard
page state is not synchronized to the kernel yet. `pane.rs` (216 lines) is near
the RFMT split threshold; splitting it into subresponsibility files is a planned
structure-only change. No login-shell policy or environment setup beyond
`SpawnSpec`.
