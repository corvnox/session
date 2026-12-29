# corvnox-session — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

UI-agnostic session host for Corvnox Terminal. It owns PTY panes, connects
terminal bytes to `corvnox-kernel` and host input to `corvnox-input`; it never
depends on a window system, renderer, or GPU.

## Current milestone

Single crate v0.1.0 (edition 2024, MSRV 1.100, package `corvnox-session`),
direct-mode one-pane slice:

- `SessionHost::spawn`/`direct` and `spawn_with_config`/`direct_with_config`
  create and own one `Pane`; `pane()`, `pane_mut()`, `into_pane()` expose it.
- `Pane::new_with_config` accepts a kernel `TerminalConfig`; `scrollback_lines`,
  `parser_limits` and `policy` are preserved, while `cols`/`rows` are overridden
  by the PTY `PtySize` (each clamped to at least 1).
- `Pane::pump` performs one bounded pass: read available PTY output (8 KiB
  chunk, 256 KiB/pass), feed the kernel, sync input modes, queue/decode kernel
  replies as PTY input, flush pending input and poll the child.
- `Pane::send_key/mouse/focus/paste/ime_commit` encode via `corvnox-input`,
  queue at most `MAX_PENDING_INPUT_BYTES` (4 MiB) and write immediately until
  `WouldBlock`. `send_protocol_reply` queues raw reply bytes under the same cap.
- `Pane::flush_input` retries queued writes; `resize(cols, rows)` updates PTY and
  kernel grid; `wait()` caches child exit.
- 18 integration tests in five files (six optional PTY app matrix tests skip if
  the app is absent).
- Shell integration scripts and terminfo entries live in `shell/` and
  `terminfo/` as release assets (not linked into this crate); see 05.
- Not yet: multiple panes/tabs/layouts, detach/reattach, persistence, IPC,
  daemon, Kitty keyboard page state in kernel, non-blocking wait timeout.

## Documentation map

| # | English | Español |
|---|---|---|
| 00 | [Index](00-index.md) | [Índice](../es/00-index.md) |
| 01 | [Specification](01-specification.md) | [Especificación](../es/01-specification.md) |
| 02 | [Build](02-build.md) | [Compilación](../es/02-build.md) |
| 03 | [Usage](03-usage.md) | [Uso](../es/03-usage.md) |
| 04 | [Requirements](04-requirements.md) | [Requisitos](../es/04-requirements.md) |
| 05 | [Shell integration and terminfo](05-shell-integration.md) | [Shell integration y terminfo](../es/05-shell-integration.md) |

## Dependencies and direction

| Crate | Source | Used for |
|---|---|---|
| `corvnox-kernel` | path `../kernel` | `Terminal`, `TerminalConfig`, `Screen`, `CoreEvent`, `Modes` |
| `corvnox-input` | path `../input` | `InputEncoder`, `InputModes`, key/mouse/paste/IME encoding |
| `corvnox-platform` | path `../platform` | `PtyBackend`, `PtyHandle`, `PtySize`, `SpawnSpec`, `ExitInfo` |

The package patches `corvnox/libs` git dependencies to local
`../libs/{types,text,vt}` so it builds without network access. Direction:
`session` -> `kernel` -> `vt` -> `text` -> `types`; `session` also depends on
`input`, `platform` and (transitively) `types`. No lower layer depends on
`session`.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
