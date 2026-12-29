#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Install Corvnox terminfo (and optionally shell integration scripts) on an SSH
# host, then optionally launch a session with TERM=corvnox/xterm-corvnox.
#
# Safety notes:
# - Only reads the terminfo sources in ../terminfo and the shell scripts here.
# - Remote writes are limited to ~/.terminfo (compiled terminfo files) and,
#   with --with-scripts, ~/.config/corvnox/shell (shell integration scripts).
# - This helper never edits remote shell rc files, never uses sudo and never
#   runs arbitrary remote commands beyond mkdir/tar.
# - USER@HOST is validated (no leading '-', no whitespace) and quoted. Only
#   connect to hosts you trust; ssh may still prompt for keys/passwords.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: ssh-helper.sh [options] USER@HOST [-- command [args...]]

Compiles and installs the corvnox and xterm-corvnox terminfo entries into the
remote host's ~/.terminfo, then launches: TERM=<term> ssh -t USER@HOST ...
Pass --no-launch to only install.

Options:
  --term NAME       Terminfo entry to use when launching: xterm-corvnox (default)
                    or corvnox.
  --with-scripts    Also copy bash/zsh/fish/nushell/PowerShell integration
                    scripts to REMOTE:~/.config/corvnox/shell. Source them from
                    the remote shell rc yourself; this helper does not edit rc.
  --no-launch       Install only; do not start ssh.
  -h, --help        Show this help.

Examples:
  ssh-helper.sh --no-launch alice@example.org
  ssh-helper.sh --term corvnox alice@example.org
  ssh-helper.sh --with-scripts --no-launch alice@example.org
EOF
}

die() {
    printf 'ssh-helper.sh: %s\n' "$*" >&2
    exit 1
}

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
install_sh=$script_dir/../terminfo/install.sh
term=xterm-corvnox
with_scripts=0
no_launch=0

while [[ $# -gt 0 ]]; do
    case $1 in
        --term)
            [[ $# -ge 2 && -n $2 ]] || die "--term requires a name"
            term=$2
            shift 2
            ;;
        --with-scripts)
            with_scripts=1
            shift
            ;;
        --no-launch)
            no_launch=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            break
            ;;
        -*)
            die "unknown option: $1 (try --help)"
            ;;
        *)
            break
            ;;
    esac
done

[[ $# -ge 1 ]] || { usage >&2; exit 2; }
host=$1
shift
[[ $host != -* ]] || die "invalid host: must not start with '-'"
[[ $host != *[[:space:]]* ]] || die "invalid host: contains whitespace"
if [[ $# -gt 0 && $1 == -- ]]; then
    shift
fi
remote_cmd=("$@")

case $term in
    corvnox|xterm-corvnox) ;;
    *) die "invalid --term: $term (expected corvnox or xterm-corvnox)" ;;
esac

command -v ssh >/dev/null 2>&1 || die "ssh not found"
[[ -r $install_sh ]] || die "missing $install_sh"
bash "$install_sh" --remote "$host"

if [[ $with_scripts -eq 1 ]]; then
    tar -C "$script_dir" -cf - bash.sh zsh.zsh fish.fish nushell.nu pwsh.ps1 \
        | ssh "$host" 'umask 022; mkdir -p "$HOME/.config/corvnox/shell" && tar -C "$HOME/.config/corvnox/shell" -xf -' \
        || die "failed to copy shell integration scripts to $host"
    printf 'Copied shell integration scripts to %s:~/.config/corvnox/shell\n' "$host"
    printf 'Source them from the remote shell rc; this helper never edits rc files.\n'
fi

if [[ $no_launch -eq 1 ]]; then
    printf 'Launch with: TERM=%s ssh -t %s\n' "$term" "$host"
    exit 0
fi

if [[ ${#remote_cmd[@]} -gt 0 ]]; then
    exec env TERM="$term" ssh -t "$host" "${remote_cmd[@]}"
else
    exec env TERM="$term" ssh -t "$host"
fi
