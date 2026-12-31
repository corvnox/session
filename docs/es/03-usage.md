# Uso de corvnox-session

[English](../en/03-usage.md) | Español

En staging local, depended de checkouts hermanos; `[patch]` mapea `corvnox/libs`
a `../libs/{types,text,vt}`:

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
host.pane_mut()
    .send_key(&KeyEvent::new(KeyCode::Up, Default::default()))
    .expect("key");
assert_eq!(backend.written(), b"\x1bOA");
```

`pane()` expone pantalla/terminal del kernel; `pane_mut()` dirige `pump`,
entrada, `resize`, `wait` y `kill`. `pump_with_output(&mut raw)` devuelve bytes
crudos de PTY para streaming conservando el límite de 256 KiB/pasada. El modo
directo mantiene la latencia de PTY local (sin buffer extra).

## Transportes

`LocalPty::spawn(&backend, &spec)` envuelve la PTY de plataforma;
`SshStdio::ssh("user@host", Some("sh"))` o `SshStdio::command("prog", &args)`
lanza un hijo por pipes stdio acotados (ring salida 1 MiB, cola entrada
256 KiB). Ambos son `PtyHandle` + `Transport` y funcionan con `Pane::new`.

## CLI y daemon

```sh
corvnox-session --state-dir /tmp/state daemon &
corvnox-session --state-dir /tmp/state new --cols 100 --rows 30 --program /bin/sh
corvnox-session --state-dir /tmp/state list
corvnox-session --state-dir /tmp/state send 1 "printf 'hi\n'"
corvnox-session --state-dir /tmp/state attach 1
corvnox-session --state-dir /tmp/state attach 1 --follow
corvnox-session --state-dir /tmp/state resize 1 120 40
corvnox-session --state-dir /tmp/state close 1
corvnox-session --state-dir /tmp/state shutdown
corvnox-session version
```

`--socket` y `--token` sobrescriben rutas IPC del cliente; por defecto viven
bajo `$XDG_STATE_HOME/corvnox` (`session.sock`, `auth.tokens`, `session.state`).
`send` agrega newline salvo `--raw`; `attach --offset N --max N` elige snapshot
acotado. Cerrar el cliente separa; paneles y salida acotada quedan en el daemon
para reattach/restauración tras reinicio.

## Cliente IPC en Rust

`IpcClient::connect(socket, token, requested_cap)` autentica con `TokenStore` y
expone `list/new_pane/send_input/resize/close/read_output/attach/shutdown/
read_event`. `NewSpec` lleva `cols`, `rows`, `program` y `args`;
`read_output`/`attach` devuelven `OutputChunk { offset, next, dropped, bytes }`.
Capabilities: read-only lista/lee/attach; own-pane solo paneles propios y crear
nuevos; control todo y shutdown. La capability pedida se recorta al techo del
token y se informa en `granted_capability`.

## Shell helpers e instalación

`corvnox_session::shell` ofrece `osc7`, `osc133`, `osc133_finished`, `osc94`,
`osc_title`, `percent_path`, `sanitize_host`, `sanitize_title` y validación de
hosts; `osc7("host", "/tmp/a b")` produce `file://host/tmp/a%20b` pero el
path-retorno conserva `/` y codifica controles como `%XX`. `corvnox-session
install-shell [dir]` escribe scripts bash/zsh/fish/nushell/PowerShell/
ssh-helper en `$XDG_CONFIG_HOME/corvnox/shell` (o `dir`) de forma idempotente y
sin root; `install-terminfo [dir]` escribe `.ti` y compila con `tic` si existe.
