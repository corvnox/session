# Shell integration y terminfo

[English](../en/05-shell-integration.md) | Español

## Scripts de shell integration

`shell/` incluye scripts opcionales que emiten secuencias saneadas:

| Shell | Archivo | Hooks / notas |
|---|---|---|
| bash 4.4+ | `bash.sh` | `PROMPT_COMMAND` + `PS0`; cargar desde `~/.bashrc`. |
| zsh | `zsh.zsh` | `precmd`/`preexec` vía `add-zsh-hook`; cargar desde `~/.zshrc`. |
| fish | `fish.fish` | `fish_prompt`/`fish_preexec`/`fish_postexec`; cargar desde `config.fish`. |
| Nushell | `nushell.nu` | hooks `pre_prompt`/`pre_execution`; cargar desde `config.nu`. |
| PowerShell | `pwsh.ps1` | wrapper `prompt` + handler Enter de PSReadLine; dot-source en `$PROFILE`. |

Cada script emite OSC 7 (`file://<host><cwd percent-encoded>` conservando `/`
y `A-Za-z0-9._~/-`, codificando otros bytes `%XX`), OSC 133 (`A`/`B`/`C`/`D;
exit`), progreso OSC 9;4 solo si se solicita y limpiado al terminar, y títulos
OSC 2 opcionales sin controles C0/DEL ni bidi (U+202A–U+202E, U+2066–U+2069)
truncados a 256 caracteres. Hosts restringidos a `[A-Za-z0-9.-]` (fallback
`localhost`). Helpers opcionales: bash/zsh/fish `corvnox_progress <0-3>
<0-100>` y `corvnox_title "texto"`; Nushell `corvnox-progress`/`corvnox-title`;
PowerShell `Corvnox-Progress`/`Corvnox-Title`. Valores inválidos fallan/expulsan
con exit 2 sin emitir.

## Helpers en Rust

`corvnox_session::shell` expone las mismas garantías para hosts/pruebas:
`percent_path`, `sanitize_host`, `sanitize_title`, `osc7`, `osc133`,
`osc133_finished`, `osc94`, `osc_title`, `validate_ssh_host`,
`remote_attach_argv`, `remote_bootstrap_script` y `ssh_helper_source`. Pruebas
con cwd/título adversarios verifican que no salen ESC/BEL/controles crudos en
payloads OSC y que estado/progreso inválidos devuelven error.

## Instaladores (sin root)

```sh
# Por defecto: $XDG_CONFIG_HOME/corvnox/shell y $TERMINFO o ~/.terminfo
corvnox-session install-shell [dir]
corvnox-session install-terminfo [dir]
```

`install-shell` escribe los assets embebidos bash/zsh/fish/nushell/PowerShell/
`ssh-helper.sh` de forma atómica, omite archivos sin cambios, acota tamaño total
y rechaza destinos de sistema (`/etc`, `/usr`, `/bin`, `/sbin`, `/boot`,
`/lib*`, `/dev`, `/proc`, `/sys`, `/root`). `install-terminfo` escribe
`corvnox.ti`/`xterm-corvnox.ti` e invoca `tic -x -o <dir>` por archivo si `tic`
está en `PATH`; si falta, deja fuentes instaladas con una nota. Ambos son
idempotentes y reportan líneas `installed`/`unchanged`.

## Fuentes terminfo

`terminfo/corvnox.ti` y `terminfo/xterm-corvnox.ti` definen entradas basadas en
`xterm-256color` (ncurses), agregando truecolor `RGB`/`Tc`, `setrgbf`/`setrgbb`,
estilos de subrayado (`Smulx`), colores de subrayado (`Setulc`/`setal`) y
heredando capacidades como OSC 52 (`Ms`). Los scripts `terminfo/install.sh`
siguen disponibles (local `--dest` o `--remote`).

```sh
terminfo/install.sh
infocmp -x corvnox
infocmp -x xterm-corvnox
```

## Hosts SSH e integración con daemon

```sh
# Compilar local y copiar archivos compilados a REMOTO:~/.terminfo vía ssh+tar
terminfo/install.sh --remote USUARIO@HOST

# Helper instala terminfo y opcionalmente scripts (nunca edita rc)
shell/ssh-helper.sh --no-launch USUARIO@HOST
shell/ssh-helper.sh --term corvnox USUARIO@HOST
shell/ssh-helper.sh --with-scripts --no-launch USUARIO@HOST
```

Validación de `ssh-helper.sh`: `USUARIO@HOST` no empieza con `-` ni tiene
espacios; sin sudo, sin editar rc; escribe solo `~/.terminfo` (y opcional
`~/.config/corvnox/shell`). `remote_bootstrap_script(host, term)` genera un
script mínimo `TERM=<term> ssh -t -- <host>` tras la misma validación;
`SshStdio::ssh` usa `ssh -T` del sistema como transporte stdio acotado base para
attach remoto. `daemon::install_systemd_unit(Some(dir))` escribe
`corvnox-session.service` desde `SYSTEMD_UNIT_TEMPLATE` (ruta por defecto
`$XDG_CONFIG_HOME/systemd/user` o `~/.config/systemd/user`).

## Fronteras

Scripts y terminfo son assets de release embebidos en el crate para los
instaladores; el soporte del terminal para OSC 7/9;4/133 y capacidades terminfo
agregadas determina lo visible. `ssh-helper.sh` nunca guarda contraseñas ni
claves privadas y no acepta host keys automáticamente; revisar scripts y apuntar
solo a hosts confiables.
