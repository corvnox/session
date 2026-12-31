# corvnox-session — requirements

## Functional

- Direct mode: `SessionHost`/`Pane` API, bounded pump (8 KiB reads, 256 KiB/
  pass), bounded pending input (4 MiB), input encoders, resize/wait/kill and
  config precedence preserved; existing direct tests pass unchanged.
- Transports: `LocalPty` reuses platform PTY; `SshStdio` spawns system `ssh` or
  a command with bounded output/input buffers and worker threads; fake
  `MemoryTransport` supports tests; all implement `PtyHandle` + `Transport`.
- Layout: tabs -> weighted horizontal/vertical split tree; panes unique;
  bounds (<=32 tabs, <=64 panes, depth <=16, weights 1..=1000, children 2..=16);
  validate, mutate (add/split/remove collapse) and serialize/deserialize.
- Persistence: state paths from absolute `$XDG_STATE_HOME/corvnox` else
  `$HOME/.local/state/corvnox`; atomic temp+rename writes mode `0600`; bounded
  read (256 KiB); corrupt/oversize/bad-version rejected; layout + pane spawn
  records roundtrip.
- IPC: `PROTOCOL_VERSION = 1`; bounded line/payload framing and timeouts;
  token auth handshake with explicit `WELCOME`/`DENY`; per-client
  `ReadOnly`/`OwnPane`/`Control` capability checks for list/read/input/resize/
  new/close/attach/shutdown; malformed/oversized/fuzz inputs fail safely; audit
  log bounded and secret-free.
- Daemon: owns panes/layout/output ring in background over local Unix socket;
  multiple clients; detach on disconnect; reattach bounded snapshot + optional
  follow stream; survives client crash; per-pane bounded output and pending
  input backpressure; graceful shutdown persists state and removes socket;
  restores persisted panes on restart; socket/state/auth files `0600`; systemd
  user unit template + install path helper.
- CLI binary `corvnox-session`: `daemon`, `list`, `new`, `attach`, `send`,
  `resize`, `close`, `shutdown`, `install-shell [dir]`, `install-terminfo
  [dir]`, `version`, with tests for parsing, paths, outputs and installs.
- Shell helpers: sanitized/percent-encoded OSC 7/133/9;4/2 with adversarial cwd
  tests; idempotent bounded no-root installers to user config/terminfo dirs;
  `ssh-helper.sh` embedded and remote bootstrap generation validates hosts.

## Non-functional

- Single crate, edition 2024, MSRV 1.100, `#![forbid(unsafe_code)]`.
- RFMT: every hand-written `.rs` <=100 lines; `mod.rs` wiring/imports/exports
  only; responsibility folders; explicit re-exports; no glob exports.
- Zero new external crates: bounded custom text/percent codecs instead of
  serde/toml; threads + std Unix sockets only; non-Unix code cfg-gated/stubbed
  where Unix sockets/apps are required.
- GPL-3.0-or-later SPDX headers on new files; docs EN/ES <=100 lines parity.

## Security

- Local-only socket mode `0600`; auth token file `0600`; tokens never logged or
  included in audit/error messages; capability clamp prevents privilege
  escalation; missing capability yields `forbidden` and audit event.
- Request/response/event/line/state/layout sizes bounded before allocation;
  socket read/write timeouts and client count cap; bounded channels/rings drop
  oldest output or return backpressure.
- Shell helpers strip C0/DEL/bidi controls, restrict hosts to
  `[A-Za-z0-9.-]`, percent-encode cwd, reject option-injection hosts and
  system install roots; installers never require root and skip unchanged files.
- No `unsafe`; no network access outside user-invoked system `ssh` base.

## Compatibility

- Published pre-1.0; direct API preserved. Unix-only daemon/IPC/CLI paths are
  cfg-gated; portable layout/persist(sans modes)/transport/shell helpers build
  elsewhere where feasible.
- Real PTY/daemon tests require Linux `/dev/ptmx`, `/bin/sh`; optional app
  matrix tests skip missing binaries; installers skip `tic` compile if absent.

## Intentionally not implemented yet

- SSH profile manager/Stage B features, host-key UI, plugin runtime, workspace
  UI, Windows/macOS daemon, async runtime, non-blocking wait timeout beyond
  `try_wait`, Kitty keyboard page sync, terminal UI for layouts.
