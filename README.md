# corvnox-session

UI-agnostic session host for Corvnox Terminal. The first slice is direct mode:
one PTY pane wired to `corvnox-kernel` for screen/parsing/modes/replies and to
`corvnox-input` for key, mouse, focus, paste and IME encoding.

## Layout (RFMT)

- `src/pane.rs` — `Pane`, bounded pending input, input methods, kernel mode
  synchronization.
- `src/direct.rs` — bounded `pump`, `flush_input`, `resize`, `wait`.
- `src/host.rs` — `SessionHost` direct-mode constructor and pane ownership.
- `src/error.rs` — typed `SessionError`.
- `tests/` — replay direct contracts, blocked-PTY backpressure, shell PTY
  integration (input roundtrip + resize), and optional `less`/`vim`/`tmux`/`htop`/`fzf`/`dialog` PTY matrix tests.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Single-crate repo: `Cargo.toml`, `src/` and `tests/` at the repository root;
package name `corvnox-session`. Dependencies: `corvnox-kernel`, `corvnox-input`
and `corvnox-platform` via local staging paths. The package patches
`corvnox/libs` git dependencies to `../libs/{types,text,vt}` for offline builds.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
