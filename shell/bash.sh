# SPDX-License-Identifier: GPL-3.0-or-later
# Corvnox Terminal shell integration for bash (4.4+).
# Source from ~/.bashrc:  . /path/to/shell/bash.sh
#
# Emits sanitized OSC 7 (percent-encoded cwd), OSC 133 A/B/C/D marks with the
# command exit status and clears OSC 9;4 progress on command completion.
# Optional helpers: corvnox_progress <state 0-3> <0-100> (OSC 9;4) and
# corvnox_title "text" (OSC 2). Untrusted paths/titles never reach OSC raw.

[[ -n ${__corvnox_loaded-} ]] && return 0
__corvnox_loaded=1

__corvnox_osc() {
    printf '\033]%s\007' "$1"
}

__corvnox_host=${HOSTNAME:-}
if [[ -z $__corvnox_host ]]; then
    __corvnox_host=$(hostname 2>/dev/null || true)
fi
__corvnox_host=${__corvnox_host//[^A-Za-z0-9.-]/}
[[ -n $__corvnox_host ]] || __corvnox_host=localhost

# Percent-encode a path byte-wise in the C locale; keep unreserved chars and '/'.
__corvnox_url_path() {
    local path=${1-} out= c i hex
    [[ -n $path ]] || path=/
    [[ $path == /* ]] || path="/$path"
    local LC_ALL=C
    for ((i = 0; i < ${#path}; i++)); do
        c=${path:i:1}
        case $c in
            [A-Za-z0-9._~/-]) out+=$c ;;
            *)
                printf -v hex '%%%02X' "'$c"
                out+=$hex
                ;;
        esac
    done
    printf '%s' "$out"
}

__corvnox_emit_cwd() {
    local encoded
    encoded=$(__corvnox_url_path "$PWD")
    __corvnox_osc "7;file://${__corvnox_host}${encoded}"
}

# Strip control bytes and bidi controls from an untrusted title.
__corvnox_strip_title() {
    local text=${1-} out= c i b
    local LC_ALL=C
    for ((i = 0; i < ${#text}; i++)); do
        c=${text:i:1}
        case $c in
            [[:cntrl:]]) ;;
            *) out+=$c ;;
        esac
    done
    for b in $'\xe2\x80\xaa' $'\xe2\x80\xab' $'\xe2\x80\xac' $'\xe2\x80\xad' \
             $'\xe2\x80\xae' $'\xe2\x81\xa6' $'\xe2\x81\xa7' $'\xe2\x81\xa8' \
             $'\xe2\x81\xa9'; do
        out=${out//"$b"/}
    done
    printf '%s' "$out"
}

__corvnox_clean_title() {
    local text
    text=$(__corvnox_strip_title "${1-}")
    printf '%s' "${text:0:256}"
}

__corvnox_precmd() {
    local status=$?
    case $status in
        ''|*[!0-9]*) status=1 ;;
    esac
    if [[ -v __corvnox_cmd_started ]]; then
        __corvnox_osc "133;D;${status}"
        __corvnox_osc "9;4;0"
        unset __corvnox_cmd_started
    fi
    __corvnox_emit_cwd
    __corvnox_osc "133;A"
    return "$status"
}

# PS0 runs after a non-empty command line is read and before execution.
# The empty assignment marks a started command without printing visible text.
PS0='${__corvnox_cmd_started:=}\e]133;C\a'"${PS0-}"

if [[ -z ${PS1+x} ]]; then
    PS1='\s-\v\$ '
fi
case $PS1 in
    *'133;B'*) ;;
    *) PS1="${PS1}\[\e]133;B\a\]" ;;
esac

case " ${PROMPT_COMMAND[*]-} " in
    *" __corvnox_precmd "*) ;;
    *)
        if [[ $(declare -p PROMPT_COMMAND 2>/dev/null || true) == "declare -a"* ]]; then
            PROMPT_COMMAND=(__corvnox_precmd "${PROMPT_COMMAND[@]}")
        elif [[ -n ${PROMPT_COMMAND-} ]]; then
            PROMPT_COMMAND="__corvnox_precmd; ${PROMPT_COMMAND}"
        else
            PROMPT_COMMAND=__corvnox_precmd
        fi
        ;;
esac

corvnox_progress() {
    local state=${1:-0} value=${2:-0}
    case $state in
        [0-3]) ;;
        *) return 2 ;;
    esac
    case $value in
        ''|*[!0-9]*) return 2 ;;
    esac
    [[ ${#value} -le 3 ]] || return 2
    (( 10#$value <= 100 )) || return 2
    value=$(( 10#$value ))
    __corvnox_osc "9;4;${state};${value}"
}

corvnox_title() {
    local title
    title=$(__corvnox_clean_title "${1-}")
    __corvnox_osc "2;${title}"
}
