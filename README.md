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
- `shell/` — opt-in Bash, zsh, fish, Nushell and PowerShell integration
  scripts (sanitized OSC 7/133/9;4 and title helper) plus `ssh-helper.sh`.
- `terminfo/` — `corvnox.ti` and `xterm-corvnox.ti` sources (xterm-256color
  baseline plus truecolor/undercurl) and `install.sh` for local/remote install.
- `.github/workflows/ci.yml` — fmt, clippy and test gates on `ubuntu-latest`.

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

## Shell integration and terminfo

Source the script for your shell (see
[05-shell-integration](docs/en/05-shell-integration.md) and
[05-shell-integration ES](docs/es/05-shell-integration.md) for hooks and
helpers):

```sh
. shell/bash.sh          # ~/.bashrc   (bash 4.4+)
. shell/zsh.zsh          # ~/.zshrc
source shell/fish.fish   # config.fish
source shell/nushell.nu  # config.nu
. shell/pwsh.ps1         # $PROFILE
```

Compile/install terminfo locally with `terminfo/install.sh` (writes
`~/.terminfo` or `--dest DIR`; `tic -x` + `infocmp` verified). For SSH hosts:

```sh
terminfo/install.sh --remote USER@HOST   # compile here, copy compiled files
shell/ssh-helper.sh --no-launch USER@HOST
TERM=xterm-corvnox ssh -t USER@HOST
```

`ssh-helper.sh --with-scripts` also copies the shell scripts to
`REMOTE:~/.config/corvnox/shell/` (never edits rc files; no sudo; host argument
validated). The remote needs the compiled terminfo entry because ssh sends the
client `TERM` in the pty request.

## Documentation

Bilingual overview: [`docs/README.md`](docs/README.md),
[English](docs/en/00-index.md), [Español](docs/es/00-index.md).

## License

Code: `GPL-3.0-or-later` (`LICENSE`, `NOTICE`). Docs: `CC-BY-SA-4.0` unless a
file states otherwise.
