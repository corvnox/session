# Build and test

## Toolchain and edition

- Toolchain `1.100.0` pinned in `rust-toolchain.toml` (channel only).
- Edition 2024; MSRV `rust-version = "1.100"`; package `corvnox-session` v0.1.0.
- Lints: `[lints.rust] unsafe_code = "forbid"` and `[lints.clippy] all = "warn"`
  in `Cargo.toml`; `src/lib.rs` also has `#![forbid(unsafe_code)]` and
  `#![warn(missing_docs)]`.
- Dependencies resolve to local staging paths: `corvnox-kernel` (`../kernel`),
  `corvnox-input` (`../input`), `corvnox-platform` (`../platform`).
- `[patch."https://github.com/corvnox/libs"]` maps `corvnox-types`,
  `corvnox-text` and `corvnox-vt` to `../libs/{types,text,vt}` for offline builds.
- `Cargo.lock` is committed at the repository root.
- `deny.toml` allows `GPL-3.0-or-later`, `MIT` and `Apache-2.0` (transitive
  `libc` via platform), ignores private crates, denies multiple versions and
  yanked advisories.

## Layout

- `src/` follows RFMT: `lib.rs` wiring/re-exports, `error.rs`, `host.rs`,
  `pane.rs`, `direct.rs` (the two `impl Pane` files split state/encoding from
  pump/flush/resize/wait).
- `tests/` has five integration files: `direct.rs`, `config.rs`,
  `backpressure.rs`, `pty_apps.rs`, `pty_apps_matrix.rs`.
- `docs/` holds bilingual EN/ES docs plus `docs/README.md`.

## Commands

From the repository root:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## CI

`.github/workflows/ci.yml` runs `cargo fmt --all -- --check`, `cargo clippy
--workspace --all-targets -- -D warnings` and `cargo test --workspace` on
`ubuntu-latest` with toolchain `1.100.0`. Real PTY tests use `/bin/sh` and the
runner's `/dev/ptmx`. `deny.toml` is configured but not wired to a CI job.

## Tests

Eighteen integration tests:

- `direct.rs` (5): replay pump/kernel/mode sync and key encoding, kernel
  protocol reply routing, bracketed paste/focus/IME, mouse mode gating, resize
  updating PTY and kernel grid.
- `config.rs` (4): scrollback cap and PTY dimension precedence, `Pane` config
  normalization, resize preserving scrollback/policy, `decrqcra` default off and
  behavior when enabled.
- `backpressure.rs` (1): blocked backend fills the 4 MiB pending queue and
  returns `InputBackpressure` without dropping input.
- `pty_apps.rs` (2): real `/bin/sh` input roundtrip and post-resize `stty size`.
- `pty_apps_matrix.rs` (6): optional `less`, `vim`, `tmux`, `htop`, `fzf` and
  `dialog` smoke tests; each returns early when the app is not on `PATH`.
- Real PTY tests need `UnixBackend` from `corvnox-platform`, `/bin/sh`,
  `/dev/ptmx` + `/dev/pts`, and `stty`; the matrix also creates a temporary vim
  file and uses `tmux` sockets. Timeouts are 3-10 seconds with short sleeps.

## License headers

Every source and test file starts with
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` is the full GNU GPL v3
text; `NOTICE` states the GPL-3.0-or-later grant and notes the `libc` license.
Documentation is CC-BY-SA-4.0 unless stated otherwise.
