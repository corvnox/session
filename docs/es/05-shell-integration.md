# Shell integration y terminfo

[English](../en/05-shell-integration.md) | Español

## Scripts de shell integration

`shell/` incluye scripts opcionales que emiten secuencias de escape saneadas:

| Shell | Archivo | Hooks / notas |
|---|---|---|
| bash 4.4+ | `bash.sh` | `PROMPT_COMMAND` + `PS0`; cargar desde `~/.bashrc`. |
| zsh | `zsh.zsh` | `precmd`/`preexec` vía `add-zsh-hook`; cargar desde `~/.zshrc`. |
| fish | `fish.fish` | `fish_prompt`/`fish_preexec`/`fish_postexec`; cargar desde `config.fish`. |
| Nushell | `nushell.nu` | hooks `pre_prompt`/`pre_execution`; cargar desde `config.nu`. |
| PowerShell | `pwsh.ps1` | wrapper de `prompt` + handler Enter de PSReadLine; dot-source en `$PROFILE`. |

Cada script emite:

- **OSC 7**: `file://<host><cwd percent-encoded>` al mostrar el prompt,
  conservando `/` y codificando como `%XX` todo byte fuera de
  `A-Za-z0-9._~/-`.
- **OSC 133**: `A` inicio de prompt, `B` fin de prompt, `C` inicio de comando y
  `D;<exit>` fin de comando (estado validado como entero).
- **OSC 9;4**: progreso solo cuando se solicita; se limpia (`0`) al completar.
- **OSC 2 título**: helper opcional, sin controles C0/DEL ni controles bidi
  (U+202A–U+202E, U+2066–U+2069), truncado a 256 caracteres.

Valores no confiables de host, cwd y título nunca llegan crudos a un OSC: el
host se restringe a `[A-Za-z0-9.-]` (fallback `localhost`), cwd se codifica
porcentualmente y los títulos se limpian. Cargar los scripts después de la
configuración del prompt; los wrappers de prompt pueden perderse si un tema
reescribe `PS1`/`PROMPT`/`PROMPT_INDICATOR` después (zsh refresca su marca en
`precmd`).

### Helpers opcionales

| Shell | Progreso (OSC 9;4) | Título (OSC 2) |
|---|---|---|
| bash/zsh | `corvnox_progress <0-3> <0-100>` | `corvnox_title "texto"` |
| fish | `corvnox_progress <0-3> <0-100>` | `corvnox_title "texto"` |
| Nushell | `corvnox-progress <0-3> <0-100>` | `corvnox-title "texto"` |
| PowerShell | `Corvnox-Progress -State <0-3> -Percent <0-100>` | `Corvnox-Title "texto"` |

Estados: `0` limpiar, `1` normal, `2` error, `3` indeterminado; progreso
`0-100`. Valores inválidos devuelven error/exit 2 y no emiten nada.

## Fuentes terminfo

`terminfo/corvnox.ti` y `terminfo/xterm-corvnox.ti` definen entradas basadas en
`xterm-256color` (ncurses), agregando truecolor `RGB`/`Tc`, `setrgbf`/`setrgbb`,
estilos de subrayado (`Smulx`), colores de subrayado (`Setulc`/`setal`) y
heredando capacidades de `xterm-256color` como OSC 52 (`Ms`). Compilar con
`tic -x`; los binarios compilados no se versionan.

```sh
# Compilar e instalar local en ~/.terminfo (o $TERMINFO, o --dest DIR)
terminfo/install.sh

# Verificar
infocmp -x corvnox
infocmp -x xterm-corvnox
```

Usar `TERM=corvnox` o `TERM=xterm-corvnox` en sesiones nuevas. Elegir un nombre
en el perfil de terminal/arranque del shell; las entradas son equivalentes.

## Hosts SSH

El host remoto necesita la entrada compilada porque ssh envía el `TERM` del
cliente en el pedido de PTY. Instalarla sin requerir `tic` en el remoto:

```sh
# Compilar local y copiar los archivos compilados a REMOTO:~/.terminfo vía ssh + tar
terminfo/install.sh --remote USUARIO@HOST

# O usar el helper (instala y lanza con TERM=xterm-corvnox)
shell/ssh-helper.sh --no-launch USUARIO@HOST
shell/ssh-helper.sh --term corvnox USUARIO@HOST

# Copiar también los scripts de shell integration (no rc), luego lanzar a mano
shell/ssh-helper.sh --with-scripts --no-launch USUARIO@HOST
TERM=xterm-corvnox ssh -t USUARIO@HOST
```

`ssh-helper.sh --with-scripts` copia los scripts a
`REMOTO:~/.config/corvnox/shell/`; cargarlos desde el rc remoto por tu cuenta.
Ambos helpers validan `USUARIO@HOST` (sin `-` inicial, sin espacios), no usan
sudo, nunca editan archivos rc y solo escriben `~/.terminfo` (más el directorio
opcional de scripts). Revisar los scripts y apuntar solo a hosts confiables.

## Fronteras

Scripts y archivos terminfo son assets de release; no se enlazan en la
librería `corvnox-session` ni cambian el comportamiento de sesión/PTY. El
soporte del terminal para OSC 7/9;4/133 y las capacidades terminfo agregadas
determina lo que se ve.
