# SPDX-License-Identifier: GPL-3.0-or-later
# Corvnox Terminal shell integration for fish.
# Source from config.fish:  source /path/to/shell/fish.fish
#
# Emits sanitized OSC 7 (percent-encoded cwd), OSC 133 A/B/C/D marks with the
# command exit status and clears OSC 9;4 progress on command completion.
# Optional helpers: corvnox_progress <state 0-3> <0-100> (OSC 9;4) and
# corvnox_title "text" (OSC 2). Untrusted paths/titles never reach OSC raw.

if set -q __corvnox_loaded
    return
end
set -g __corvnox_loaded 1

function __corvnox_osc
    printf '\033]%s\007' $argv[1]
end

set -g __corvnox_host (hostname 2>/dev/null | string replace -r -a '[^A-Za-z0-9.-]' '')
if test -z "$__corvnox_host"
    set -g __corvnox_host localhost
end

function __corvnox_url_path
    set -l p ""
    if test (count $argv) -ge 1
        set p $argv[1]
    end
    if test -z "$p"
        set p /
    end
    if not string match -q '/*' -- "$p"
        set p "/$p"
    end
    set -l out (string escape --style=url -- "$p")
    set out (string replace -a '%2F' '/' -- "$out")
    set out (string replace -a '%2f' '/' -- "$out")
    printf '%s' "$out"
end

function __corvnox_emit_cwd
    set -l encoded (__corvnox_url_path "$PWD")
    __corvnox_osc "7;file://$__corvnox_host$encoded"
end

function __corvnox_clean_title
    set -l text ""
    if test (count $argv) -ge 1
        set text $argv[1]
    end
    if test -z "$text"
        return
    end
    string replace -r -a '[\x00-\x1F\x7F]' '' -- "$text" \
        | string replace -r -a '[\x{202A}-\x{202E}\x{2066}-\x{2069}]' '' \
        | string sub --length 256
end

function __corvnox_preexec --on-event fish_preexec
    __corvnox_osc "133;C"
end

function __corvnox_postexec --on-event fish_postexec
    set -l code $status
    __corvnox_osc "133;D;$code"
    __corvnox_osc "9;4;0"
end

function __corvnox_prompt --on-event fish_prompt
    __corvnox_emit_cwd
    __corvnox_osc "133;A"
end

if functions -q fish_prompt
    if not functions -q __corvnox_orig_fish_prompt
        functions -c fish_prompt __corvnox_orig_fish_prompt
    end
else
    function __corvnox_orig_fish_prompt
        printf '%s@%s %s\n' $USER $__corvnox_host (prompt_pwd)
    end
end

function fish_prompt
    __corvnox_orig_fish_prompt
    __corvnox_osc "133;B"
end

function corvnox_progress
    set -l state 0
    set -l value 0
    if test (count $argv) -ge 1
        set state $argv[1]
    end
    if test (count $argv) -ge 2
        set value $argv[2]
    end
    if not contains -- $state 0 1 2 3
        return 2
    end
    if not string match -q -r '^(100|[0-9]{1,2})$' -- "$value"
        return 2
    end
    __corvnox_osc "9;4;$state;$value"
end

function corvnox_title
    set -l text ""
    if test (count $argv) -ge 1
        set text $argv[1]
    end
    set -l title (__corvnox_clean_title "$text")
    __corvnox_osc "2;$title"
end
