# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml`.
- Edition 2024; MSRV `rust-version = "1.100"`; package `corvnox-session` 0.1.0.
- Lints: `[lints.rust] unsafe_code = "forbid"`, `[lints.clippy] all = "warn"`;
  `src/lib.rs` has `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]`.
- Dependencies: local paths `../kernel`, `../input`, `../platform`; `[patch]`
  maps `corvnox-types/text/vt` to `../libs/*` for offline builds. No serde,
  toml, async or other external crates added.
- `Cargo.lock` committed; `deny.toml` allows GPL/MIT/Apache and denies
  multiple versions/yanked advisories.

## Layout

- `src/` follows RFMT: every hand-written `.rs` <=100 lines; `mod.rs` files are
  wiring/imports/explicit exports only; folders are named by responsibility.
- `src/bin/corvnox-session/main.rs` is the thin CLI entry; command logic lives
  in `src/cli/`.
- `tests/` has direct-mode tests (`direct`, `config`, `backpressure`,
  `pty_apps`, `pty_apps_matrix`) plus Fase 2 suites: `transport_fake`,
  `transport_ssh`, `layout_roundtrip`, `layout_bounds`, `persist_paths`,
  `persist_state/`, `ipc_protocol/`, `ipc_auth`, `ipc_payload`, `ipc_fuzz`,
  `output_buffer`, `daemon_session/`, `daemon_cli/`, `cli_parse`,
  `cli_install`, `shell_osc`, `systemd_unit`.
- `docs/` bilingual EN/ES (<=100 lines each) plus `docs/README.md`.

## Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## CI

`.github/workflows/ci.yml` (unchanged) runs fmt, clippy and test gates on
`ubuntu-latest` with toolchain `1.100.0`. Tests are sandbox-friendly: unique
temp dirs, bounded timeouts, no fixed `/tmp` sockets, optional `tic`/app
matrix cases skip when binaries are absent.

## Test coverage highlights

- Transport: in-memory bounded write/backpressure, `LocalPty` with replay
  backend, `SshStdio` with `/bin/sh` stdio roundtrip and bounded writes.
- Layout/persistence: split-tree roundtrip, bounds/depth/weights rejection,
  XDG resolver fallbacks, atomic `0600` state save/load, corrupt/oversize
  handling.
- IPC: framing roundtrip, malformed/oversized/non-ASCII/truncated inputs,
  token store `0600` + capability clamp, authorization matrix, audit bounds,
  payload roundtrips and adversarial decoder fuzz cases.
- Daemon: in-process PTY shell detach/reattach, follow stream, capability
  denials, handshake denials, state restore, graceful shutdown; subprocess CLI
  control flow (`new/list/send/attach/resize/close/shutdown`).
- Helpers: adversarial cwd/title percent/sanitize tests, OSC validation,
  idempotent `install-shell`/`install-terminfo` into temp dirs, systemd unit
  installation, CLI parsing.

## License headers

Every source/test starts with `// SPDX-License-Identifier: GPL-3.0-or-later`.
`LICENSE` is GNU GPL v3; `NOTICE` records the license and `libc` note; docs are
CC-BY-SA-4.0 unless stated otherwise.
