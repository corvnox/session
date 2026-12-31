# corvnox-session — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

Host de sesión agnóstico de UI para Corvnox Terminal: posee paneles PTY, conecta
bytes con `corvnox-kernel` y entrada con `corvnox-input`; nunca depende de
sistema de ventanas, renderer ni GPU.

## Hito actual (Fase 2)

Crate único v0.1.0 (edición 2024, MSRV 1.100, `#![forbid(unsafe_code)]`):

- Modo directo preservado: `SessionHost::spawn`/`direct`/`*_with_config*` poseen
  un `Pane`; `pump`/`flush_input`/`resize`/`wait`/`kill` y encoders mantienen
  límites y latencia; `pump_with_output` expone bytes crudos al daemon.
- `Transport`: `LocalPty` reutiliza `corvnox-platform`, `SshStdio` lanza `ssh`
  del sistema o un comando por stdio acotado con hilos, `MemoryTransport` es el
  fake en memoria.
- `layout`: pestañas con árbol de splits horizontal/vertical ponderado, límites
  duros, mutaciones validadas y roundtrip serialize/deserialize determinista.
- `persist`: rutas `/state` bajo `$XDG_STATE_HOME/corvnox` o
  `$HOME/.local/state/corvnox`; escrituras atómicas `0600`; corrupto/sobresize
  rechazados.
- `ipc`: framing versionado y acotado (`PROTOCOL_VERSION = 1`), auth por token
  con techo `ReadOnly`/`OwnPane`/`Control`, chequeo por operación, log de
  auditoría y codecs acotados.
- `daemon`: socket Unix local con dueño por panel, ring de salida acotado,
  detach/reattach, streaming follow, cierre ordenado, restauración de estado y
  plantilla/instalador de unidad systemd de usuario.
- `cli`: binario `corvnox-session` con `daemon`, `list`, `new`, `attach`,
  `send`, `resize`, `close`, `shutdown`, `install-shell`, `install-terminfo`,
  `version`.
- `shell`: helpers OSC 133/7/9;4/2 saneados, instaladores idempotentes y
  generación de bootstrap/`ssh-helper.sh`.

## Mapa de documentación

| # | English | Español |
|---|---|---|
| 00 | [Index](../en/00-index.md) | [Índice](00-index.md) |
| 01 | [Specification](../en/01-specification.md) | [Especificación](01-specification.md) |
| 02 | [Build](../en/02-build.md) | [Compilación](02-build.md) |
| 03 | [Usage](../en/03-usage.md) | [Uso](03-usage.md) |
| 04 | [Requirements](../en/04-requirements.md) | [Requisitos](04-requirements.md) |
| 05 | [Shell integration and terminfo](../en/05-shell-integration.md) | [Shell integration y terminfo](05-shell-integration.md) |

## Dependencias y dirección

`corvnox-kernel` (`../kernel`), `corvnox-input` (`../input`),
`corvnox-platform` (`../platform`); `[patch]` mapea `corvnox/libs` a
`../libs/{types,text,vt}` para builds offline. Sin crates extra (sin serde,
toml ni runtime async); solo hilos + sockets Unix de std. Dirección: `session`
-> `kernel` -> `vt` -> `text` -> `types`; ninguna capa inferior depende de
`session`.

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa.
