# corvnox-session — requisitos

## Funcionales

- `SessionHost` arranca un hijo mediante cualquier `PtyBackend` usando
  `SpawnSpec` y posee el `Pane` resultante; los constructores directos con y sin
  `TerminalConfig` explícito exponen `pane`, `pane_mut` e `into_pane`.
- `Pane::new_with_config` normaliza las dimensiones del kernel desde `PtySize`
  (mínimo 1 por eje) y conserva `scrollback_lines`, `parser_limits` y `policy`.
- `Pane::pump` hace una pasada acotada de como máximo 256 KiB de salida en
  lecturas de 8 KiB: alimenta el kernel, sincroniza modos del encoder desde los
  modos del kernel, encola `terminal.take_replies()` como entrada PTY acotada,
  vacía la entrada pendiente y consulta el exit del hijo.
- Los métodos de entrada codifican tecla, ratón, foco, pegado con corchetes y
  commit IME con `corvnox-input`; ratón/foco devuelven `false` si los modos
  actuales no lo informan; `send_protocol_reply` encola bytes crudos con el
  mismo tope.
- `MAX_PENDING_INPUT_BYTES` es 4 MiB; añadir bytes más allá devuelve
  `SessionError::InputBackpressure { limit }` sin descartar datos en cola.
- `flush_input` reintenta escrituras en cola hasta vaciar/`WouldBlock` y detecta
  escrituras nulas o sobreinformadas; `resize(cols, rows)` redimensiona PTY y
  rejilla del kernel; `wait` cachea el exit del hijo; `take_events` drena
  `CoreEvent`s.
- `SessionError` envuelve `PtyError` e `InputError` con `Display`,
  `Error::source` y conversiones `From`.

## No funcionales

- Crate único `corvnox-session`; sin dependencia de UI, ventana, renderer, GPU,
  runtime asíncrono, persistencia, IPC ni daemon; `unsafe` prohibido en el crate.
- Diseño RFMT bajo `src/`; `lib.rs` de solo cableado; `Pane` dividido entre
  `pane.rs` (estado/codificación) y `direct.rs` (pump/flush/resize/wait).
- Documentación bilingüe EN/ES de como máximo 100 líneas cada una con enlaces
  relativos válidos.
- GPL-3.0-or-later con cabecera SPDX en fuente/pruebas; docs CC-BY-SA-4.0.

## Seguridad

- La entrada pendiente acotada limita el crecimiento de memoria por escrituras
  PTY bloqueadas; las respuestas del kernel comparten el mismo tope y no lo
  evitan.
- Sin `unsafe`; sin acceso a archivos, red ni entorno en la librería; el crate
  solo impulsa un `PtyHandle` y código de kernel/input.
- Las anomalías de escritura del backend se rechazan (`Written(0)` como
  `Closed`, recuentos sobreinformados como `InvalidData`); entradas vacías son
  no-op.
- EOF de PTY y exit del hijo se rastrean por separado, de modo que un flujo
  cerrado no oculta el estado de salida ni al revés; `kill`/cosecha pertenecen al
  handle de plataforma.
- Las rutas `[patch]` locales solo afectan al build de staging local; los
  consumidores publicados resuelven `corvnox/libs` desde git.

## Compatibilidad

- Edición 2024, toolchain fijado 1.100.0, MSRV 1.100.
- Depende de rutas locales hermanas `../kernel`, `../input`, `../platform` y
  parchea `../libs/{types,text,vt}` en este workspace; los consumidores deben
  aportar versiones/rutas de crates compatibles.
- API pública pre-1.0 (`0.1.0`); puede haber cambios incompatibles antes de 1.0.
- Las pruebas PTY reales requieren `/dev/ptmx` + `/dev/pts` escribibles,
  `/bin/sh`, `stty` y backend Unix; la matriz opcional salta apps ausentes.

## Intencionalmente no implementado todavía

- Sin múltiples paneles, pestañas, layouts, redimensionado dividido, cambio de
  foco ni gestión multi-sesión.
- Sin separar/reconectar, persistencia, serialización de sesión, socket IPC,
  daemon ni API de control remoto.
- Sin timeout de espera no bloqueante (solo sondeo `try_wait` vía `pump` y
  `wait` bloqueante), ni política de shell/entorno de login más allá de
  `SpawnSpec`.
- Sin sincronización del estado de página del teclado Kitty al kernel; sin
  integración de ventana/GPU (los hosts llaman a `screen()`/`terminal()`).
- Los assets de shell/terminfo en `shell/` y `terminfo/` se documentan en
  [05-shell-integration](05-shell-integration.md) y no los compila Cargo.

## Pruebas y próximos pasos

- Dieciocho pruebas de integración cubren contratos de replay (pump, respuestas,
  modos, entrada, resize), precedencia de config de terminal y retención de
  política, backpressure, ida y vuelta/resize con `/bin/sh` real y matriz
  opcional de apps; las pruebas saltan casos si faltan binarios y usan plazos
  acotados.
- `.github/workflows/ci.yml` ejecuta las barreras fmt, clippy y test en
  `ubuntu-latest`; `deny.toml` sigue sin conectar. Próximos pasos: dividir
  `pane.rs` según RFMT cuando crezca más y añadir pruebas multi-panel/sesión
  cuando se implementen.
