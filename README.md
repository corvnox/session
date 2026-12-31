# corvnox-session

UI-agnostic session host for Corvnox Terminal. Direct mode wires one PTY pane to
`corvnox-kernel` (screen/parsing/modes/replies) and `corvnox-input` (key, mouse,
focus, paste, IME encoding). Fase 2 adds layouts, XDG persistence, transports,
a versioned capability-checked IPC daemon, a CLI client and install helpers.

## Layout (RFMT)

- `src/pane/`, `src/direct/`, `src/host.rs` — direct-mode `Pane`, bounded pump,
  input encoding, resize/wait/kill and `SessionHost`.
- `src/transport/` — `Transport` trait, `LocalPty`, bounded `SshStdio` base
  (`ssh`/command stdio with worker threads) and `MemoryTransport` fake.
- `src/layout/` — tabs -> horizontal/vertical weighted split tree, validation
  bounds, mutations and line codec (`serialize`/`deserialize` roundtrip).
- `src/persist/` — `SessionPaths` under `$XDG_STATE_HOME/corvnox` (fallback
  `$HOME/.local/state/corvnox`), atomic `0600` writes, bounded read, corrupt/
  oversize rejection.
- `src/ipc/` — `PROTOCOL_VERSION = 1`, bounded framing, handshake/token auth,
  per-client `ReadOnly`/`OwnPane`/`Control` capabilities, audit log, typed
  payloads and `IpcClient`.
- `src/daemon/` — background Unix-socket daemon owning panes/layout/output
  ring buffers, detach/reattach, follow streaming, graceful shutdown, systemd
  user unit template/installer and state restore.
- `src/shell/` — sanitized OSC 7/133/9;4/2 helpers, embedded `shell/` and
  `terminfo/` installers (idempotent, bounded, no root) and SSH bootstrap
  script generation.
- `src/cli/` + `src/bin/corvnox-session/` — CLI: `daemon`, `list`, `new`,
  `attach`, `send`, `resize`, `close`, `shutdown`, `install-shell [dir]`,
  `install-terminfo [dir]`, `version`.
- `src/percent/` — bounded percent encode/decode used by OSC/layout/IPC.
- `tests/` — existing direct/config/backpressure/PTY tests plus transport,
  layout, persistence, IPC protocol/auth/fuzz, daemon in-process/subprocess,
  CLI, shell and systemd tests.
- `shell/`, `terminfo/` — release assets (also embedded for install helpers).

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Single crate, edition 2024, MSRV 1.100, `#![forbid(unsafe_code)]`. No new crate
dependencies: protocol, layout and state codecs are custom bounded formats.
Local staging patches map `corvnox/libs` to `../libs/{types,text,vt}`.

## CLI quick start

```sh
corvnox-session --state-dir /tmp/state daemon &
corvnox-session --state-dir /tmp/state new --program /bin/sh
corvnox-session --state-dir /tmp/state send 1 "printf 'hi\n'"
corvnox-session --state-dir /tmp/state list
corvnox-session --state-dir /tmp/state attach 1
corvnox-session --state-dir /tmp/state close 1
corvnox-session --state-dir /tmp/state shutdown
```

Socket and auth token file live in the state directory (`session.sock`,
`auth.tokens`; socket mode `0600`, token file `0600`, state `session.state`
mode `0600`). The daemon listens locally only and checks capabilities per
operation; control tokens are required for remote mutations and shutdown.

## Shell integration and terminfo

Install scripts or compile terminfo without root:

```sh
corvnox-session install-shell [dir]     # default $XDG_CONFIG_HOME/corvnox/shell
corvnox-session install-terminfo [dir]  # default $TERMINFO or ~/.terminfo
. shell/bash.sh                         # ~/.bashrc (bash 4.4+)
terminfo/install.sh --remote USER@HOST  # compile here, copy to remote ~/.terminfo
shell/ssh-helper.sh --with-scripts --no-launch USER@HOST
```

Systemd user unit template and installer live in library
`daemon::SYSTEMD_UNIT_TEMPLATE` / `daemon::install_systemd_unit`.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
