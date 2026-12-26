# corvnox-session — overview

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

UI-agnostic runtime host for Corvnox Terminal. It owns PTY panes and connects
terminal bytes to the kernel, and host input to the input encoder; it never
depends on a window system or GPU.

## Current milestone

Direct-mode one-pane vertical slice, not the full session/IPC layout.

- `SessionHost::direct`/`spawn` creates a `Pane` from any `PtyBackend` and
  `SpawnSpec`; `pane()`, `pane_mut()`, `into_pane()` expose ownership.
- `SessionHost::direct_with_config`/`spawn_with_config` and
  `Pane::new_with_config` accept a kernel `TerminalConfig`; `scrollback_lines`,
  `parser_limits` and `policy` are applied to the pane. Config `cols`/`rows`
  are overridden by the PTY `PtySize` (each clamped to at least 1) so the PTY
  grid and kernel screen agree; `resize` keeps the scrollback cap and policy.
- `Pane::pump` performs one bounded pass: read available PTY output (cap
  256 KiB/pass), feed `corvnox-kernel`, sync input modes from kernel modes,
  queue/decode kernel replies as PTY input, flush pending input, poll child.
- `Pane::send_key/mouse/focus/paste/ime_commit` encode via `corvnox-input`,
  queue at most `MAX_PENDING_INPUT_BYTES` (4 MiB), and write immediately until
  `WouldBlock`.
- `Pane::flush_input` retries queued writes; `resize(cols, rows)` updates PTY
  plus kernel grid; `wait()` caches child exit.
- Not yet: multiple panes/tabs/layouts, detach/reattach, persistence, IPC,
  daemon, Kitty keyboard page state in kernel, non-blocking wait timeout.

## Contracts and boundaries

- Pending input is bounded; overflow returns `SessionError::InputBackpressure`.
- Kernel protocol replies are written back through the same bounded queue.
- `Pane` has no UI/GPU dependency and no `unsafe`.
- PTY EOF and child exit are reported separately (`PumpReport::eof`,
  `exit`); real PTY integration tests use `UnixBackend` from `corvnox-platform`.
- The package patches `corvnox/libs` git dependencies to `../libs/{types,text,vt}`
  so session builds against local checkouts without network access.
- Single-crate repo: `Cargo.toml`, `src/` and `tests/` at the repository root;
  dependencies resolve to `../kernel`, `../input` and `../platform` in local
  staging.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests: replay output/replies/modes/mouse/paste/focus/resize; terminal
config scrollback cap, dimension normalization, policy retention and resize;
blocked backend backpressure; real `/bin/sh` input roundtrip and handshake
resize; PTY app matrix for `less`, `vim`, `tmux`, `htop`, `fzf` and `dialog`
when installed.

## License

- Code: `GPL-3.0-or-later` (`../LICENSE`, `../NOTICE`).
- Documentation: `CC-BY-SA-4.0`; snippets inherit `GPL-3.0-or-later`.
