# corvnox-session — requisitos

## Funcionales

- Modo directo: API `SessionHost`/`Pane`, pump acotado (lecturas 8 KiB, 256
  KiB/pasada), entrada pendiente 4 MiB, encoders, resize/wait/kill y
  precedencia de config preservados; pruebas directas pasan sin cambios.
- Transportes: `LocalPty` reutiliza PTY de plataforma; `SshStdio` lanza `ssh` o
  comando con buffers acotados e hilos; `MemoryTransport` fake para pruebas;
  todos implementan `PtyHandle` + `Transport`.
- Layout: pestañas -> árbol de splits horizontal/vertical ponderado; paneles
  únicos; límites (<=32 pestañas, <=64 paneles, profundidad <=16, pesos
  1..=1000, hijos 2..=16); validar, mutar (add/split/remove colapsa) y
  serialize/deserialize.
- Persistencia: rutas desde `$XDG_STATE_HOME/corvnox` absoluto o
  `$HOME/.local/state/corvnox`; escritura atómica temp+rename modo `0600`;
  lectura acotada 256 KiB; corrupto/sobresize/versión mala rechazados; layout +
  registros de paneles con roundtrip.
- IPC: `PROTOCOL_VERSION = 1`; framing y timeouts acotados; handshake auth por
  token con `WELCOME`/`DENY` explícitos; capabilities `ReadOnly`/`OwnPane`/
  `Control` chequeadas en list/read/input/resize/new/close/attach/shutdown;
  entradas malformadas/excesivas/fuzz fallan seguro; auditoría acotada sin
  secretos.
- Daemon: posee paneles/layout/ring de salida en segundo plano por socket Unix
  local; múltiples clientes; separa al desconectarse; reattach snapshot acotado
  + follow opcional; sobrevive caída del cliente; backpressure por panel;
  cierre ordenado persiste estado y borra socket; restaura paneles al reiniciar;
  archivos socket/estado/auth `0600`; plantilla/instalador de unidad systemd.
- Binario CLI `corvnox-session`: `daemon`, `list`, `new`, `attach`, `send`,
  `resize`, `close`, `shutdown`, `install-shell [dir]`, `install-terminfo
  [dir]`, `version`, con pruebas de parseo, rutas, salidas e instalación.
- Shell: helpers OSC 7/133/9;4/2 saneados/percent-encoded con pruebas de cwd
  adversario; instaladores idempotentes/acotados sin root; `ssh-helper.sh`
  embebido y generación de bootstrap remoto validando hosts.

## No funcionales

- Crate único, edición 2024, MSRV 1.100, `#![forbid(unsafe_code)]`.
- RFMT: cada `.rs` escrito a mano <=100 líneas; `mod.rs` solo cableado/
  imports/exportaciones; carpetas por responsabilidad; reexportaciones
  explícitas; sin exports glob.
- Cero crates externos nuevos: códecs de texto/percent acotados en vez de
  serde/toml; solo hilos + sockets Unix de std; código no Unix con cfg/stub
  donde se requieran sockets/apps Unix.
- Cabeceras SPDX GPL-3.0-or-later en archivos nuevos; docs EN/ES <=100 líneas.

## Seguridad

- Socket local con modo `0600`; archivo de tokens `0600`; tokens nunca en logs
  ni auditoría/errores; recorte de capability evita escalada; falta de permiso
  devuelve `forbidden` y audita.
- Tamaños de request/response/event/línea/estado/layout acotados antes de
  asignar; timeouts de socket y tope de clientes; rings descartan lo más viejo
  o devuelven backpressure.
- Helpers de shell eliminan controles C0/DEL/bidi, restringen hosts a
  `[A-Za-z0-9.-]`, percent-encode cwd, rechazan hosts con inyección de opciones
  y raíces de sistema; instaladores no requieren root y omiten sin cambios.
- Sin `unsafe`; sin acceso de red salvo `ssh` del sistema invocado por usuario.

## Compatibilidad

- Publicado pre-1.0; API directa preservada. Rutas Unix de daemon/IPC/CLI con
  cfg; layout/persist(portable)/transport/shell compilan donde sea posible.
- Pruebas PTY/daemon reales requieren Linux `/dev/ptmx`, `/bin/sh`; matriz
  opcional salta apps ausentes; instaladores omiten compilación `tic` si falta.

## Intencionalmente no implementado todavía

- Gestor de perfiles SSH/Stage B, UI de host keys, runtime de plugins, UI de
  workspace, daemon Windows/macOS, runtime async, timeout de espera
  no-bloqueante más allá de `try_wait`, sincronía Kitty y UI de layouts.
