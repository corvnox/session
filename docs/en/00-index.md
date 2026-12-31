# corvnox-session — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

UI-agnostic session host for Corvnox Terminal: owns PTY panes, connects bytes to
`corvnox-kernel` and input to `corvnox-input`; never depends on a window system,
renderer or GPU.

## Current milestone (Fase 2)

Single crate v0.1.0 (edition 2024, MSRV 1.100, `#![forbid(unsafe_code)]`):

- Direct mode preserved: `SessionHost::spawn`/`direct`/`*_with_config*` own one
  `Pane`; `pump`/`flush_input`/`resize`/`wait`/`kill` and input encoders keep
  the documented bounded behavior and latency; `pump_with_output` exposes raw
  bytes for the daemon.
- `Transport`: `LocalPty` reuses `corvnox-platform`, `SshStdio` spawns system
  `ssh` or a command over bounded stdio worker threads, `MemoryTransport` is
  the in-memory fake.
- `layout`: tabs own weighted horizontal/vertical split trees with hard bounds,
  validated mutations and deterministic serialize/deserialize roundtrip.
- `persist`: `/state` under `$XDG_STATE_HOME/corvnox` or
  `$HOME/.local/state/corvnox`; atomic `0600` writes; corrupt/oversize rejected.
- `ipc`: versioned bounded framing (`PROTOCOL_VERSION = 1`), token auth with
  `ReadOnly`/`OwnPane`/`Control` ceiling negotiation, per-operation checks,
  audit log and bounded payload codecs.
- `daemon`: local Unix-socket daemon with pane ownership, bounded output ring
  buffers, detach/reattach, follow streaming, graceful shutdown, state restore
  and systemd user unit template/installer.
- `cli`: binary `corvnox-session` with `daemon`, `list`, `new`, `attach`,
  `send`, `resize`, `close`, `shutdown`, `install-shell`, `install-terminfo`,
  `version`.
- `shell`: sanitized OSC 133/7/9;4/2 helpers, idempotent installers and
  `ssh-helper.sh`/remote bootstrap generation.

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

`corvnox-kernel` (`../kernel`), `corvnox-input` (`../input`),
`corvnox-platform` (`../platform`); `[patch]` maps `corvnox/libs` to
`../libs/{types,text,vt}` for offline builds. No extra crates (no serde, toml,
async runtime); threads + std Unix sockets only. Direction: `session` ->
`kernel` -> `vt` -> `text` -> `types`; no lower layer depends on `session`.

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise.
