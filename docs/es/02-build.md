# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml`.
- Edición 2024; MSRV `rust-version = "1.100"`; paquete `corvnox-session` 0.1.0.
- Lints: `[lints.rust] unsafe_code = "forbid"`, `[lints.clippy] all = "warn"`;
  `src/lib.rs` tiene `#![forbid(unsafe_code)]` y `#![warn(missing_docs)]`.
- Dependencias: rutas locales `../kernel`, `../input`, `../platform`; `[patch]`
  mapea `corvnox-types/text/vt` a `../libs/*` para builds offline. Sin serde,
  toml, async ni otros crates externos agregados.
- `Cargo.lock` versionado; `deny.toml` permite GPL/MIT/Apache y niega versiones
  duplicadas/avisos yanked.

## Estructura

- `src/` sigue RFMT: cada `.rs` escrito a mano <=100 líneas; `mod.rs` solo
  cableado/imports/exportaciones explícitas; carpetas por responsabilidad.
- `src/bin/corvnox-session/main.rs` es la entrada fina de CLI; la lógica de
  comandos vive en `src/cli/`.
- `tests/` tiene pruebas de modo directo (`direct`, `config`, `backpressure`,
  `pty_apps`, `pty_apps_matrix`) más suites Fase 2: `transport_fake`,
  `transport_ssh`, `layout_roundtrip`, `layout_bounds`, `persist_paths`,
  `persist_state/`, `ipc_protocol/`, `ipc_auth`, `ipc_payload`, `ipc_fuzz`,
  `output_buffer`, `daemon_session/`, `daemon_cli/`, `cli_parse`,
  `cli_install`, `shell_osc`, `systemd_unit`.
- `docs/` bilingüe EN/ES (<=100 líneas cada una) más `docs/README.md`.

## Comandos

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## CI

`.github/workflows/ci.yml` (sin cambios) ejecuta fmt, clippy y test en
`ubuntu-latest` con toolchain `1.100.0`. Las pruebas son aptas para sandbox:
directorios temporales únicos, timeouts acotados, sin sockets fijos en `/tmp`;
casos opcionales de `tic`/matriz de apps se saltan si faltan binarios.

## Cobertura destacada

- Transportes: escritura/límite/backpressure en memoria, `LocalPty` con replay,
  `SshStdio` con `/bin/sh` stdio ida/vuelta y escritura acotada.
- Layout/persistencia: roundtrip de splits, rechazo de límites/profundidad/
  pesos, fallbacks XDG, guardado atómico `0600`, manejo corrupto/sobresize.
- IPC: roundtrip de framing, entradas malformadas/excesivas/no ASCII/truncadas,
  almacén de tokens `0600` + recorte de capability, matriz de autorización,
  auditoría acotada, payloads y casos fuzz adversarios de decoders.
- Daemon: shell PTY en proceso detach/reattach, follow stream, denegaciones de
  capability, handshake denegado, restauración de estado, cierre ordenado; flujo
  CLI subproceso (`new/list/send/attach/resize/close/shutdown`).
- Helpers: cwd/título adversarios percent/saneados, validación OSC, instalación
  idempotente `install-shell`/`install-terminfo` en temporales, unidad systemd,
  parseo CLI.

## Cabeceras de licencia

Cada fuente/prueba empieza con `// SPDX-License-Identifier: GPL-3.0-or-later`.
`LICENSE` es GNU GPL v3; `NOTICE` registra la licencia y nota de `libc`; docs
son CC-BY-SA-4.0 salvo indicación.
