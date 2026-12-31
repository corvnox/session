# Shell integration and terminfo

English | [Español](../es/05-shell-integration.md)

## Shell integration scripts

`shell/` ships opt-in scripts that emit sanitized escape sequences:

| Shell | File | Hooks / notes |
|---|---|---|
| bash 4.4+ | `bash.sh` | `PROMPT_COMMAND` + `PS0`; source from `~/.bashrc`. |
| zsh | `zsh.zsh` | `precmd`/`preexec` via `add-zsh-hook`; source from `~/.zshrc`. |
| fish | `fish.fish` | `fish_prompt`/`fish_preexec`/`fish_postexec`; source from `config.fish`. |
| Nushell | `nushell.nu` | `pre_prompt`/`pre_execution` hooks; source from `config.nu`. |
| PowerShell | `pwsh.ps1` | `prompt` wrapper + PSReadLine Enter handler; dot-source from `$PROFILE`. |

Each script emits OSC 7 (`file://<host><percent-encoded cwd>` keeping `/` and
`A-Za-z0-9._~/-`, encoding other bytes `%XX`), OSC 133 (`A`/`B`/`C`/`D;exit`),
OSC 9;4 progress only when requested and cleared on completion, and optional
OSC 2 titles stripped of C0/DEL and bidi controls (U+202A–U+202E,
U+2066–U+2069) truncated to 256 chars. Hosts are restricted to `[A-Za-z0-9.-]`
(fallback `localhost`). Optional helpers: bash/zsh/fish `corvnox_progress
<0-3> <0-100>` and `corvnox_title "text"`; Nushell `corvnox-progress`/
`corvnox-title`; PowerShell `Corvnox-Progress`/`Corvnox-Title`. Invalid values
fail/exit 2 without emitting.

## Rust helpers

`corvnox_session::shell` exposes the same guarantees for hosts/tests:
`percent_path`, `sanitize_host`, `sanitize_title`, `osc7`, `osc133`,
`osc133_finished`, `osc94`, `osc_title`, `validate_ssh_host`,
`remote_attach_argv`, `remote_bootstrap_script` and `ssh_helper_source`.
Adversarial cwd/title tests assert no raw ESC/BEL/control chars leak into OSC
payloads and that invalid status/progress values return errors.

## Install helpers (no root)

```sh
# Defaults: $XDG_CONFIG_HOME/corvnox/shell and $TERMINFO or ~/.terminfo
corvnox-session install-shell [dir]
corvnox-session install-terminfo [dir]
```

`install-shell` writes the embedded bash/zsh/fish/nushell/PowerShell and
`ssh-helper.sh` assets atomically, skips unchanged files, bounds total size
and refuses system destinations (`/etc`, `/usr`, `/bin`, `/sbin`, `/boot`,
`/lib*`, `/dev`, `/proc`, `/sys`, `/root`). `install-terminfo` writes
`corvnox.ti`/`xterm-corvnox.ti` and invokes `tic -x -o <dir>` per file when
`tic` is on `PATH`; absent `tic` leaves the sources installed with a note.
Both are idempotent and report `installed`/`unchanged` lines.

## Terminfo sources

`terminfo/corvnox.ti` and `terminfo/xterm-corvnox.ti` define entries based on
`xterm-256color` (ncurses), adding `RGB`/`Tc` truecolor, `setrgbf`/`setrgbb`,
underline styles (`Smulx`), underline colors (`Setulc`/`setal`) and inheriting
`xterm-256color` capabilities such as OSC 52 (`Ms`). The shell scripts
`terminfo/install.sh` remain available (local `--dest` or `--remote`).

```sh
terminfo/install.sh
infocmp -x corvnox
infocmp -x xterm-corvnox
```

## SSH hosts and daemon integration

```sh
# Compile locally, copy compiled files to REMOTE:~/.terminfo via ssh + tar
terminfo/install.sh --remote USER@HOST

# Helper installs terminfo, optionally copies scripts (never edits rc files)
shell/ssh-helper.sh --no-launch USER@HOST
shell/ssh-helper.sh --term corvnox USER@HOST
shell/ssh-helper.sh --with-scripts --no-launch USER@HOST
```

`ssh-helper.sh` validation: `USER@HOST` must not start with `-` or contain
whitespace; no sudo, no rc edits; writes only `~/.terminfo` (plus optional
`~/.config/corvnox/shell`). `remote_bootstrap_script(host, term)` generates a
minimal `TERM=<term> ssh -t -- <host>` script after the same validation;
`SshStdio::ssh` uses system `ssh -T` as a bounded stdio transport base for
remote attach. `daemon::install_systemd_unit(Some(dir))` writes
`corvnox-session.service` from `SYSTEMD_UNIT_TEMPLATE` (default path
`$XDG_CONFIG_HOME/systemd/user` or `~/.config/systemd/user`).

## Boundaries

Scripts and terminfo files are release assets embedded into the crate for
install helpers; terminal support for OSC 7/9;4/133 and added terminfo
capabilities determines what is visible. The SSHD helper never stores
passwords or private keys and performs no host-key auto-acceptance; review
scripts and only target trusted hosts.
