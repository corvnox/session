# SPDX-License-Identifier: GPL-3.0-or-later
# Corvnox Terminal shell integration for zsh.
# Source from ~/.zshrc:  . /path/to/shell/zsh.zsh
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

__corvnox_host=${HOST:-}
if [[ -z $__corvnox_host ]]; then
    __corvnox_host=$(hostname 2>/dev/null || true)
fi
__corvnox_host=${__corvnox_host//[^A-Za-z0-9.-]/}
[[ -n $__corvnox_host ]] || __corvnox_host=localhost

# Percent-encode a path byte-wise in a non-multibyte local option scope.
__corvnox_url_path() {
    setopt localoptions no_multibyte
    local p=${1-} out= c i hex
    [[ -n $p ]] || p=/
    [[ $p == /* ]] || p="/$p"
    for ((i = 1; i <= ${#p}; i++)); do
        c=${p[i]}
        case $c in
            [A-Za-z0-9._~/-]) out+=$c ;;
            *)
                printf -v hex '%%%02X' "$(( #c ))"
                out+=$hex
                ;;
        esac
    done
    print -rn -- "$out"
}

__corvnox_emit_cwd() {
    local encoded
    encoded=$(__corvnox_url_path "$PWD")
    __corvnox_osc "7;file://${__corvnox_host}${encoded}"
}

__corvnox_strip_title() {
    setopt localoptions no_multibyte
    local text=${1-} out= c i b
    for ((i = 1; i <= ${#text}; i++)); do
        c=${text[i]}
        if [[ $c == [[:cntrl:]] ]]; then
            continue
        fi
        out+=$c
    done
    for b in $'\xe2\x80\xaa' $'\xe2\x80\xab' $'\xe2\x80\xac' $'\xe2\x80\xad' \
             $'\xe2\x80\xae' $'\xe2\x81\xa6' $'\xe2\x81\xa7' $'\xe2\x81\xa8' \
             $'\xe2\x81\xa9'; do
        out=${out//$b/}
    done
    print -rn -- "$out"
}

__corvnox_clean_title() {
    local text
    text=$(__corvnox_strip_title "${1-}")
    print -rn -- "${text[1,256]}"
}

__corvnox_ensure_prompt_marker() {
    case ${PROMPT-} in
        *'133;B'*) ;;
        *) PROMPT="${PROMPT-}"$'%{\e]133;B\a%}' ;;
    esac
}

__corvnox_precmd() {
    local ret=$?
    case $ret in
        ''|*[!0-9]*) ret=1 ;;
    esac
    if [[ -n ${__corvnox_cmd_started-} ]]; then
        __corvnox_osc "133;D;${ret}"
        __corvnox_osc "9;4;0"
        unset __corvnox_cmd_started
    fi
    __corvnox_emit_cwd
    __corvnox_osc "133;A"
    __corvnox_ensure_prompt_marker
    return "$ret"
}

__corvnox_preexec() {
    __corvnox_cmd_started=1
    __corvnox_osc "133;C"
}

if [[ -o interactive ]]; then
    autoload -Uz add-zsh-hook
    add-zsh-hook precmd __corvnox_precmd
    add-zsh-hook preexec __corvnox_preexec

    if [[ -z ${PROMPT-} ]]; then
        PROMPT='%m%# '
    fi
    __corvnox_ensure_prompt_marker
fi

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
