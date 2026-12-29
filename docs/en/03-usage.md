# Using corvnox-session

English | [Español](../es/03-usage.md)

In local staging, depend on the sibling checkouts; `corvnox-session` patches
`corvnox/libs` to local `../libs/{types,text,vt}`:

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

`pane()` exposes the kernel screen/terminal for rendering; `pane_mut()` drives
`pump`, input and resize. `take_events()` drains queued `CoreEvent`s.

## Real PTY shell roundtrip

```rust
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;
let spec = SpawnSpec::new("/bin/sh")
    .arg("-c")
    .arg("IFS= read -r line; printf 'got:%s\\n' \"$line\"")
    .size(PtySize::new(24, 80));
let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
host.pane_mut().send_paste("hola\n").expect("paste");
let exit = host.pane_mut().wait().expect("wait");
assert!(exit.success());
let report = host.pane_mut().pump().expect("pump");
assert!(report.eof);
```

`pump` is bounded (256 KiB of output per call). In a UI loop, call it
repeatedly until `report.output_budget_exhausted` is false and `WouldBlock` is
reached; kernel protocol replies are queued and flushed automatically as PTY
input. `send_mouse` and `send_focus` return `Ok(false)` when kernel modes do
not request reporting.

## Terminal configuration and resize

```rust
use corvnox_kernel::TerminalConfig;
use corvnox_platform::{PtySize, ReplayBackend, SpawnSpec};
use corvnox_session::SessionHost;
let backend = ReplayBackend::new();
let spec = SpawnSpec::new("replay").size(PtySize::new(3, 20));
let mut config = TerminalConfig::new(1, 1);
config.scrollback_lines = 5;
config.policy.decrqcra = true;
let mut host = SessionHost::direct_with_config(&backend, spec, config).expect("host");
host.pane_mut().pump().expect("pump");
let screen = host.pane().screen().size();
assert_eq!((screen.cols, screen.rows), (20, 3)); // PTY size wins
assert_eq!(host.pane().screen().scrollback_len(), 5);
host.pane_mut().resize(30, 10).expect("resize");
assert_eq!(host.pane().size(), PtySize::new(10, 30));
```

`TerminalConfig::cols`/`rows` are ignored in favor of the PTY size; every other
config field is preserved, including across `resize`.

## Backpressure and errors

`SessionError` has `Pty(PtyError)`, `Input(InputError)` and
`InputBackpressure { limit }`. `MAX_PENDING_INPUT_BYTES` is `4 * 1024 * 1024`.
When a PTY cannot accept writes, user input and kernel replies queue up to that
bound; the next enqueue returns `SessionError::InputBackpressure` and leaves
queued bytes intact until `flush_input` or `pump` retries them. Empty input
produces no write.

## Behavioral notes

- `Pane` is UI-agnostic: no window, renderer or GPU dependency and no `unsafe`.
- PTY EOF and child exit are reported separately (`PumpReport::eof`, `exit`);
  `wait()` caches the exit. Kernel replies use the same bounded input queue.
