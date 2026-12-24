# corvnox-session

UI-agnostic session host for Corvnox Terminal. The first slice is direct mode:
one PTY pane wired to `corvnox-kernel` for screen/parsing/modes/replies and to
`corvnox-input` for key, mouse, focus, paste and IME encoding.

## Layout (RFMT)

- `crates/session/src/pane.rs` — `Pane`, bounded pending input, input methods,
  kernel mode synchronization.
- `crates/session/src/direct.rs` — bounded `pump`, `flush_input`, `resize`,
  `wait`.
- `crates/session/src/host.rs` — `SessionHost` direct-mode constructor and
  pane ownership.
- `crates/session/src/error.rs` — typed `SessionError`.
- `crates/session/tests/` — replay direct contracts, blocked-PTY backpressure,
  and shell PTY integration (input roundtrip + resize).

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dependencies: `corvnox-kernel`, `corvnox-input`, `corvnox-pty`; dev-only
`corvnox-platform-unix`. The workspace patches `corvnox/libs` to local path
crates (`../libs/{types,text,vt}`) for offline builds.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
