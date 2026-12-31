# Using corvnox-session

English | [Español](../es/03-usage.md)

In local staging, depend on sibling checkouts; `[patch]` maps `corvnox/libs` to
`../libs/{types,text,vt}`:

```toml
[dependencies]
corvnox-session = { path = "../session" }
corvnox-kernel = { path = "../kernel" }
corvnox-input = { path = "../input" }
corvnox-platform = { path = "../platform" }
```

## Direct-mode replay example

```rust
use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform::{PtySize, ReplayBackend, SpawnSpec};
use corvnox_session::SessionHost;
let backend = ReplayBackend::new();
backend.push_output(b"\x1b[?1hhello");
let spec = SpawnSpec::new("replay").size(PtySize::new(24, 80));
let mut host = SessionHost::direct(&backend, spec).expect("host");
let report = host.pane_mut().pump().expect("pump");
assert_eq!(report.output_bytes, 10);
assert!(host.pane().screen().row_text(0).starts_with("hello"));
assert!(host.pane().terminal().modes().application_cursor_keys());
host.pane_mut()
    .send_key(&KeyEvent::new(KeyCode::Up, Default::default()))
    .expect("key");
assert_eq!(backend.written(), b"\x1bOA");
```

`pane()` exposes the kernel screen/terminal; `pane_mut()` drives `pump`, input,
`resize`, `wait` and `kill`. `pump_with_output(&mut raw)` returns raw PTY bytes
for streaming while preserving bounded 256 KiB/pass behavior. Direct mode keeps
local PTY latency (no extra buffering).

## Transports

```rust
use corvnox_session::transport::{LocalPty, SshStdio};
use corvnox_session::Transport;
```

`LocalPty::spawn(&backend, &spec)` wraps the platform PTY; `SshStdio::ssh(
"user@host", Some("sh"))` or `SshStdio::command("prog", &args)` runs a child
over bounded stdio pipes (1 MiB output ring, 256 KiB input queue). Both are
`PtyHandle` + `Transport` and work with `Pane::new`.

## CLI and daemon

```sh
corvnox-session --state-dir /tmp/state daemon &
corvnox-session --state-dir /tmp/state new --cols 100 --rows 30 --program /bin/sh
corvnox-session --state-dir /tmp/state list
corvnox-session --state-dir /tmp/state send 1 "printf 'hi\n'"
corvnox-session --state-dir /tmp/state attach 1          # snapshot
corvnox-session --state-dir /tmp/state attach 1 --follow # stream events
corvnox-session --state-dir /tmp/state resize 1 120 40
corvnox-session --state-dir /tmp/state close 1
corvnox-session --state-dir /tmp/state shutdown
corvnox-session version                                  # version + protocol
```

`--socket` and `--token` override IPC paths for clients; default paths live
under `$XDG_STATE_HOME/corvnox` (`session.sock`, `auth.tokens`, `session.state`).
`send` appends a newline unless `--raw`; `attach --offset N --max N` selects a
bounded snapshot. Closing a client detaches; panes and bounded output remain in
the daemon for reattach/restore after restart.

## Rust IPC client

`IpcClient::connect(socket, token, requested_cap)` authenticates via
`TokenStore` and exposes `list/new_pane/send_input/resize/close/read_output/
attach/shutdown/read_event`. `NewSpec` carries `cols`, `rows`, `program` and
`args`; `read_output`/`attach` return `OutputChunk { offset, next, dropped,
bytes }`.

Capabilities: read-only can list/read/attach; own-pane can act only on panes it
owned and spawn new ones; control covers all panes and shutdown. Requested
capability is clamped to the token ceiling and reported in `granted_capability`.

## Shell helpers and install

```rust
use corvnox_session::shell::{osc7, osc94};
assert_eq!(osc7("host", "/tmp/a b"), "\u{1b}]7;file://host/tmp/a%20b\u{7}");
assert!(osc94(2, 50).is_ok());
```

`corvnox-session install-shell [dir]` writes embedded bash/zsh/fish/nushell/
PowerShell/ssh-helper scripts to `$XDG_CONFIG_HOME/corvnox/shell` (or `dir`),
idempotently and without root; `install-terminfo [dir]` writes `.ti` sources and
compiles with `tic` when available.
