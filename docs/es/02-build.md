# Compilación y pruebas

## Toolchain y edición

- Toolchain `1.100.0` fijado en `rust-toolchain.toml` (solo canal).
- Edición 2024; MSRV `rust-version = "1.100"`; paquete `corvnox-session` v0.1.0.
- Lints: `[lints.rust] unsafe_code = "forbid"` y `[lints.clippy] all = "warn"`
  en `Cargo.toml`; `src/lib.rs` además tiene `#![forbid(unsafe_code)]` y
  `#![warn(missing_docs)]`.
- Las dependencias resuelven a rutas locales de staging: `corvnox-kernel`
  (`../kernel`), `corvnox-input` (`../input`), `corvnox-platform`
  (`../platform`).
- `[patch."https://github.com/corvnox/libs"]` mapea `corvnox-types`,
  `corvnox-text` y `corvnox-vt` a `../libs/{types,text,vt}` para builds sin red.
- `Cargo.lock` se versiona en la raíz del repositorio.
- `deny.toml` permite `GPL-3.0-or-later`, `MIT` y `Apache-2.0` (`libc`
  transitivo vía platform), ignora crates privados, niega versiones duplicadas y
  avisos yanked.

## Estructura

- `src/` sigue RFMT: `lib.rs` cableado/reexportaciones, `error.rs`, `host.rs`,
  `pane.rs`, `direct.rs` (los dos archivos `impl Pane` separan estado/codificación
  de pump/flush/resize/wait).
- `tests/` tiene cinco archivos de integración: `direct.rs`, `config.rs`,
  `backpressure.rs`, `pty_apps.rs`, `pty_apps_matrix.rs`.
- `docs/` contiene documentación bilingüe EN/ES más `docs/README.md`.

## Comandos

Desde la raíz del repositorio:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## CI

`.github/workflows/ci.yml` ejecuta `cargo fmt --all -- --check`, `cargo clippy
--workspace --all-targets -- -D warnings` y `cargo test --workspace` en
`ubuntu-latest` con toolchain `1.100.0`. Las pruebas PTY reales usan `/bin/sh`
y `/dev/ptmx` del runner. `deny.toml` está configurado pero no conectado a un
job de CI.

## Pruebas

Dieciocho pruebas de integración:

- `direct.rs` (5): pump/kernel/sincronía de modos y codificación de teclas con
  replay, enrutado de respuestas de protocolo del kernel, pegado con corchetes/
  foco/IME, condicionamiento de ratón por modo, redimensionado que actualiza PTY
  y rejilla del kernel.
- `config.rs` (4): tope de scrollback y precedencia de dimensiones PTY,
  normalización de config en `Pane`, resize que conserva scrollback/política,
  `decrqcra` apagado por defecto y comportamiento al activarlo.
- `backpressure.rs` (1): backend bloqueado llena la cola pendiente de 4 MiB y
  devuelve `InputBackpressure` sin descartar entrada.
- `pty_apps.rs` (2): ida y vuelta real con `/bin/sh` y `stty size` tras resize.
- `pty_apps_matrix.rs` (6): pruebas de humo opcionales de `less`, `vim`, `tmux`,
  `htop`, `fzf` y `dialog`; cada una retorna pronto si la app no está en `PATH`.
- Las pruebas PTY reales necesitan `UnixBackend` de `corvnox-platform`, `/bin/sh`,
  `/dev/ptmx` + `/dev/pts` y `stty`; la matriz además crea un archivo temporal de
  vim y usa sockets de `tmux`. Los plazos son de 3-10 segundos con esperas cortas.

## Cabeceras de licencia

Cada archivo fuente y de prueba empieza con
`// SPDX-License-Identifier: GPL-3.0-or-later`. `LICENSE` es el texto completo de
GNU GPL v3; `NOTICE` declara la concesión GPL-3.0-or-later y la nota de licencia
de `libc`. La documentación es CC-BY-SA-4.0 salvo que se indique otra cosa.
