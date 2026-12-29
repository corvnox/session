# Shell integration and terminfo

English | [Español](../es/05-shell-integration.md)

## Shell integration scripts

`shell/` ships opt-in scripts that emit sanitized terminal escape sequences:

| Shell | File | Hooks / notes |
|---|---|---|
| bash 4.4+ | `bash.sh` | `PROMPT_COMMAND` + `PS0`; source from `~/.bashrc`. |
| zsh | `zsh.zsh` | `precmd`/`preexec` via `add-zsh-hook`; source from `~/.zshrc`. |
| fish | `fish.fish` | `fish_prompt`/`fish_preexec`/`fish_postexec`; source from `config.fish`. |
| Nushell | `nushell.nu` | `pre_prompt`/`pre_execution` hooks; source from `config.nu`. |
| PowerShell | `pwsh.ps1` | `prompt` wrapper + PSReadLine Enter handler; dot-source from `$PROFILE`. |

Each script emits:

- **OSC 7**: `file://<host><percent-encoded cwd>` on prompt, keeping `/` and
  encoding every other byte outside `A-Za-z0-9._~/-` as `%XX`.
- **OSC 133**: `A` prompt start, `B` prompt end, `C` command start, and
  `D;<exit>` command finished (status validated as an integer).
- **OSC 9;4**: progress only when requested; cleared (`0`) on completion.
- **OSC 2 title**: optional helper, stripped of C0/DEL controls and bidi
  controls (U+202A–U+202E, U+2066–U+2069), truncated to 256 characters.

Untrusted host, cwd and title values never reach an OSC payload raw: the host
is restricted to `[A-Za-z0-9.-]` (fallback `localhost`), cwd is
percent-encoded, and titles are stripped. Source scripts after prompt
configuration; prompt wrappers can be lost if a theme rewrites
`PS1`/`PROMPT`/`PROMPT_INDICATOR` later (zsh refreshes its marker on `precmd`).

### Optional helpers

| Shell | Progress (OSC 9;4) | Title (OSC 2) |
|---|---|---|
| bash/zsh | `corvnox_progress <0-3> <0-100>` | `corvnox_title "text"` |
| fish | `corvnox_progress <0-3> <0-100>` | `corvnox_title "text"` |
| Nushell | `corvnox-progress <0-3> <0-100>` | `corvnox-title "text"` |
| PowerShell | `Corvnox-Progress -State <0-3> -Percent <0-100>` | `Corvnox-Title "text"` |

States: `0` clear, `1` normal, `2` error, `3` indeterminate; progress is
`0-100`. Invalid values return an error/exit 2 and emit nothing.

## Terminfo sources

`terminfo/corvnox.ti` and `terminfo/xterm-corvnox.ti` define entries based on
`xterm-256color` (ncurses), adding `RGB`/`Tc` truecolor, `setrgbf`/`setrgbb`,
underline styles (`Smulx`), underline colors (`Setulc`/`setal`) and inheriting
`xterm-256color` capabilities such as OSC 52 (`Ms`). Compile with `tic -x`;
compiled binary files are not committed.

```sh
# Compile and install locally into ~/.terminfo (or $TERMINFO, or --dest DIR)
terminfo/install.sh

# Verify
infocmp -x corvnox
infocmp -x xterm-corvnox
```

Use `TERM=corvnox` or `TERM=xterm-corvnox` for new sessions. Choose one name
in the terminal profile/shell startup; the entries are otherwise identical.

## SSH hosts

The remote host needs the compiled entry because ssh sends the client `TERM`
in the pty request. Install it without requiring `tic` on the remote:

```sh
# Compile locally, copy compiled files to REMOTE:~/.terminfo via ssh + tar
terminfo/install.sh --remote USER@HOST

# Or use the helper (installs, then launches with TERM=xterm-corvnox)
shell/ssh-helper.sh --no-launch USER@HOST
shell/ssh-helper.sh --term corvnox USER@HOST

# Copy shell integration scripts too (not rc files), then launch manually
shell/ssh-helper.sh --with-scripts --no-launch USER@HOST
TERM=xterm-corvnox ssh -t USER@HOST
```

`ssh-helper.sh --with-scripts` copies scripts to
`REMOTE:~/.config/corvnox/shell/`; source them from the remote rc yourself.
Both helpers validate `USER@HOST` (no leading `-`, no whitespace), do not use
sudo, never edit rc files and only write `~/.terminfo` (plus the optional
script directory). Review the scripts and only target hosts you trust.

## Boundaries

Scripts and terminfo files are release assets; they are not linked into the
`corvnox-session` library and do not change session/PTY behavior. Terminal
support for OSC 7/9;4/133 and the added terminfo capabilities determines what
is visible.
