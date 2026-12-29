# corvnox-session — requirements

## Functional

- `SessionHost` spawns one child through any `PtyBackend` using `SpawnSpec` and
  owns the resulting `Pane`; direct-mode constructors with and without explicit
  `TerminalConfig` expose `pane`, `pane_mut` and `into_pane`.
- `Pane::new_with_config` normalizes kernel dimensions from `PtySize` (minimum 1
  per axis) and preserves `scrollback_lines`, `parser_limits` and `policy`.
- `Pane::pump` performs one bounded pass of at most 256 KiB output in 8 KiB
  reads: feeds the kernel, syncs encoder modes from kernel modes, queues
  `terminal.take_replies()` as bounded PTY input, flushes pending input and polls
  child exit.
- Input methods encode key, mouse, focus, bracketed paste and IME commit through
  `corvnox-input`; mouse/focus return `false` when unreported by current modes;
  `send_protocol_reply` queues raw bytes under the same cap.
- `MAX_PENDING_INPUT_BYTES` is 4 MiB; adding bytes beyond it returns
  `SessionError::InputBackpressure { limit }` without discarding queued data.
- `flush_input` retries queued writes until empty/`WouldBlock` and detects
  zero-length or over-reported writes; `resize(cols, rows)` resizes PTY and
  kernel grid; `wait` caches child exit; `take_events` drains `CoreEvent`s.
- `SessionError` wraps `PtyError` and `InputError` with `Display`, `Error::source`
  and `From` conversions.

## Non-functional

- Single crate `corvnox-session`; no UI, window, renderer, GPU, async runtime,
  persistence, IPC or daemon dependency; `unsafe` forbidden at crate level.
- RFMT layout under `src/`; `lib.rs` wiring only; `Pane` split across
  `pane.rs` (state/encoding) and `direct.rs` (pump/flush/resize/wait).
- Bilingual EN/ES docs at most 100 lines each with valid relative links.
- GPL-3.0-or-later with SPDX headers in source/test files; docs CC-BY-SA-4.0.

## Security

- Bounded pending input bounds memory growth from blocked PTY writes; kernel
  replies share the same cap and cannot bypass it.
- No `unsafe`; no file, network or environment access in the library; the crate
  only drives a `PtyHandle` and kernel/input code.
- Backend write anomalies are rejected (`Written(0)` as `Closed`, over-reported
  counts as `InvalidData`); empty inputs are no-ops.
- PTY EOF and child exit are tracked independently so a closed stream does not
  hide exit status or vice versa; `kill`/reaping belongs to the platform handle.
- Local `[patch]` paths only affect the local staging build; published consumers
  resolve `corvnox/libs` from git.

## Compatibility

- Edition 2024, toolchain 1.100.0 pinned, MSRV 1.100.
- Depends on local sibling paths `../kernel`, `../input`, `../platform` and
  patches `../libs/{types,text,vt}` in this workspace; consumers must provide
  compatible crate versions/paths.
- Pre-1.0 (`0.1.0`) public API; breaking changes may occur before 1.0.
- Real PTY integration tests require a writable `/dev/ptmx` + `/dev/pts`,
  `/bin/sh`, `stty` and Unix backend; optional app matrix tests skip absent apps.

## Intentionally not implemented yet

- No multiple panes, tabs, layouts, split resizing, focus switching or
  multi-session management.
- No detach/reattach, persistence, session serialization, IPC socket, daemon or
  remote control API.
- No non-blocking wait timeout (only `try_wait` polling via `pump` and blocking
  `wait`), no login-shell/environment policy beyond `SpawnSpec`.
- No Kitty keyboard page state synchronization to the kernel; no window/GPU
  integration (hosts call `screen()`/`terminal()` themselves).
- Shell/terminfo assets in `shell/` and `terminfo/` are documented in
  [05-shell-integration](05-shell-integration.md) and are not compiled by Cargo.

## Testing and next steps

- Eighteen integration tests cover replay contracts (pump, replies, modes,
  input, resize), terminal config precedence and policy retention, backpressure,
  real `/bin/sh` roundtrip/resize and optional app matrix; tests skip app cases
  when binaries are missing and use bounded timeouts.
- `.github/workflows/ci.yml` runs fmt, clippy and test gates on `ubuntu-latest`;
  `deny.toml` remains unwired. Next: split `pane.rs` per RFMT when it grows
  further and add multi-pane/session tests when implemented.
