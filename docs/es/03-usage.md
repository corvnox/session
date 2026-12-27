# Uso de corvnox-session

[English](../en/03-usage.md) | Español

En staging local, depende de los checkouts hermanos; `corvnox-session` parchea
`corvnox/libs` a los locales `../libs/{types,text,vt}`:

```toml
[dependencies]
corvnox-session = { path = "../session" }
corvnox-kernel = { path = "../kernel" }
corvnox-input = { path = "../input" }
corvnox-platform = { path = "../platform" }
```

## Ejemplo directo con replay

```rust
use corvnox_input::{KeyCode, KeyEvent};
use corvnox_platform::{PtySize, ReplayBackend, SpawnSpec};
use corvnox_session::SessionHost;
let backend = ReplayBackend::new();
backend.push_output(b"\x1b[?1hhello");
let spec = SpawnSpec::new("replay").size(PtySize::new(24, 80));
let mut host = SessionHost::direct(&backend, spec).expect("host");
let report = host.pane_mut().pump().expect("pump");
assert_eq!(report.output_bytes, 10);
assert!(host.pane().screen().row_text(0).starts_with("hello"));
assert!(host.pane().terminal().modes().application_cursor_keys());
host.pane_mut()
    .send_key(&KeyEvent::new(KeyCode::Up, Default::default()))
    .expect("key");
assert_eq!(backend.written(), b"\x1bOA");
```

`pane()` expone la pantalla/terminal del kernel para renderizar; `pane_mut()`
dirige `pump`, entrada y resize. `take_events()` drena los `CoreEvent` en cola.

## Ida y vuelta con PTY real

```rust
use corvnox_platform::{PtySize, SpawnSpec, UnixBackend};
use corvnox_session::SessionHost;
let spec = SpawnSpec::new("/bin/sh")
    .arg("-c")
    .arg("IFS= read -r line; printf 'got:%s\\n' \"$line\"")
    .size(PtySize::new(24, 80));
let mut host = SessionHost::direct(&UnixBackend::new(), spec).expect("host");
host.pane_mut().send_paste("hola\n").expect("paste");
let exit = host.pane_mut().wait().expect("wait");
assert!(exit.success());
let report = host.pane_mut().pump().expect("pump");
assert!(report.eof);
```

`pump` está acotado (256 KiB de salida por llamada). En un bucle de UI, llámalo
repetidamente hasta que `report.output_budget_exhausted` sea falso y se alcance
`WouldBlock`; las respuestas de protocolo del kernel se encolan y vacían
automáticamente como entrada PTY. `send_mouse` y `send_focus` devuelven
`Ok(false)` cuando los modos del kernel no piden informar.

## Configuración de terminal y redimensionado

```rust
use corvnox_kernel::TerminalConfig;
use corvnox_platform::{PtySize, ReplayBackend, SpawnSpec};
use corvnox_session::SessionHost;
let backend = ReplayBackend::new();
let spec = SpawnSpec::new("replay").size(PtySize::new(3, 20));
let mut config = TerminalConfig::new(1, 1);
config.scrollback_lines = 5;
config.policy.decrqcra = true;
let mut host = SessionHost::direct_with_config(&backend, spec, config).expect("host");
host.pane_mut().pump().expect("pump");
let screen = host.pane().screen().size();
assert_eq!((screen.cols, screen.rows), (20, 3)); // gana el tamaño PTY
assert_eq!(host.pane().screen().scrollback_len(), 5);
host.pane_mut().resize(30, 10).expect("resize");
assert_eq!(host.pane().size(), PtySize::new(10, 30));
```

`TerminalConfig::cols`/`rows` se ignoran en favor del tamaño PTY; el resto de
campos de config se conserva, incluido en `resize`.

## Backpressure y errores

`SessionError` tiene `Pty(PtyError)`, `Input(InputError)` e
`InputBackpressure { limit }`. `MAX_PENDING_INPUT_BYTES` es `4 * 1024 * 1024`.
Cuando una PTY no acepta escrituras, la entrada de usuario y las respuestas del
kernel se encolan hasta ese tope; el siguiente encolado devuelve
`SessionError::InputBackpressure` y deja intactos los bytes en cola hasta que
`flush_input` o `pump` los reintenten. La entrada vacía no produce escritura.

## Notas de comportamiento

- `Pane` es agnóstico de UI: sin ventana, renderer ni GPU, y sin `unsafe`.
- EOF de PTY y exit del hijo se informan por separado (`PumpReport::eof`,
  `exit`); `wait()` cachea el exit. Las respuestas del kernel usan la misma cola
  acotada de entrada.
