#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Compile and install Corvnox terminfo entries locally or on a remote host.
#
# Safety notes:
# - Only reads corvnox.ti and xterm-corvnox.ti from this directory.
# - Writes compiled terminfo files into ~/.terminfo (or --dest); it never edits
#   shell rc files and never requests sudo.
# - --remote connects with ssh, validates USER@HOST (no leading '-', no
#   whitespace) and only runs: umask, mkdir -p "$HOME/.terminfo", tar -xf.
#   Only use hosts you trust.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: install.sh [--dest DIR] [--remote USER@HOST] [--help]

Compile corvnox.ti and xterm-corvnox.ti with `tic -x` and install the compiled
entries. Without --remote, installs locally to $TERMINFO or $HOME/.terminfo
(or --dest DIR). With --remote, compiles locally and copies the compiled
terminfo tree into the remote $HOME/.terminfo using ssh + tar.

Options:
  --dest DIR          Local installation directory (e.g. /usr/share/terminfo).
  --remote USER@HOST  Install on a remote host over ssh; no remote tic needed.
  -h, --help          Show this help.

After installing, use TERM=corvnox or TERM=xterm-corvnox, for example:
  TERM=xterm-corvnox ssh -t USER@HOST
EOF
}

die() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
dest=
remote=
while [[ $# -gt 0 ]]; do
    case $1 in
        --dest)
            [[ $# -ge 2 && -n $2 ]] || die "--dest requires a directory"
            dest=$2
            shift 2
            ;;
        --remote)
            [[ $# -ge 2 && -n $2 ]] || die "--remote requires USER@HOST"
            remote=$2
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "unknown argument: $1 (try --help)"
            ;;
    esac
done

if [[ -n $remote ]]; then
    [[ $remote != -* ]] || die "invalid remote host: must not start with '-'"
    [[ $remote != *[[:space:]]* ]] || die "invalid remote host: contains whitespace"
    [[ -z $dest ]] || die "--dest cannot be combined with --remote"
fi

command -v tic >/dev/null 2>&1 || die "tic not found (install ncurses-bin or ncurses)"
[[ -r $script_dir/corvnox.ti ]] || die "missing $script_dir/corvnox.ti"
[[ -r $script_dir/xterm-corvnox.ti ]] || die "missing $script_dir/xterm-corvnox.ti"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
compiled=$work/terminfo
mkdir -p "$compiled"

tic -x -o "$compiled" "$script_dir/corvnox.ti"
tic -x -o "$compiled" "$script_dir/xterm-corvnox.ti"

if command -v infocmp >/dev/null 2>&1; then
    for term in corvnox xterm-corvnox; do
        infocmp -x -A "$compiled" "$term" >/dev/null \
            || die "compiled terminfo validation failed for $term"
    done
fi

if [[ -z $remote ]]; then
    dest=${dest:-${TERMINFO:-$HOME/.terminfo}}
    mkdir -p "$dest"
    cp -R "$compiled/." "$dest/"
    if command -v infocmp >/dev/null 2>&1; then
        for term in corvnox xterm-corvnox; do
            infocmp -x -A "$dest" "$term" >/dev/null \
                || die "installed terminfo validation failed for $term in $dest"
        done
    fi
    printf 'Installed corvnox and xterm-corvnox in %s\n' "$dest"
    printf 'Use: TERM=xterm-corvnox (or TERM=corvnox) in a new shell/ssh session.\n'
else
    command -v ssh >/dev/null 2>&1 || die "ssh not found"
    tar -C "$compiled" -cf - . \
        | ssh "$remote" 'umask 022; mkdir -p "$HOME/.terminfo" && tar -C "$HOME/.terminfo" -xf -' \
        || die "remote install failed for $remote"
    printf 'Installed corvnox and xterm-corvnox on %s in ~/.terminfo\n' "$remote"
    printf 'Launch with: TERM=xterm-corvnox ssh -t %s\n' "$remote"
fi
