# SPDX-License-Identifier: GPL-3.0-or-later
# Corvnox Terminal shell integration for Nushell.
# Source from config.nu:  source /path/to/shell/nushell.nu
#
# Emits sanitized OSC 7 (percent-encoded cwd), OSC 133 A/B/C/D marks with the
# command exit status and clears OSC 9;4 progress on command completion.
# Optional helpers: corvnox-progress <state 0-3> <0-100> (OSC 9;4) and
# corvnox-title "text" (OSC 2). Untrusted paths/titles never reach OSC raw.

def corvnox-osc [payload: string] {
    print -n $"(char esc)]($payload)(char bel)"
}

def corvnox-url-path [p: string] {
    let raw = (if ($p | is-empty) { "/" } else { $p | str replace --all '\' '/' })
    let prefixed = (if ($raw | str starts-with '/') { $raw } else { $"/($raw)" })
    $prefixed | url encode
}

def corvnox-clean-title [text: string] {
    let cleaned = ($text
        | str replace --all --regex '[\x00-\x1F\x7F]' ''
        | str replace --all --regex '[\x{202A}-\x{202E}\x{2066}-\x{2069}]' '')
    if (($cleaned | str length) > 256) {
        $cleaned | str substring --grapheme-clusters 0..255
    } else {
        $cleaned
    }
}

def corvnox-marker [] {
    $"(char esc)]133;B(char bel)"
}

def corvnox-wrap-indicator [value: any] {
    let kind = ($value | describe)
    if ($kind == 'string') {
        $value + (corvnox-marker)
    } else if ($kind == 'closure') {
        let inner = $value
        {|| (do $inner) + (corvnox-marker)}
    } else {
        $value
    }
}

def corvnox-progress [state: int = 0, value: int = 0] {
    if ($state < 0 or $state > 3) {
        error make { msg: "corvnox-progress: state must be 0..3" }
    }
    if ($value < 0 or $value > 100) {
        error make { msg: "corvnox-progress: value must be 0..100" }
    }
    corvnox-osc $"9;4;($state);($value)"
}

def corvnox-title [text: string] {
    corvnox-osc $"2;(corvnox-clean-title $text)"
}

let host = (try { sys host | get hostname } catch { "localhost" })
let safe_host = (($host | default "localhost" | str replace --all --regex '[^A-Za-z0-9.-]' ''))
$env.CORVNOX_HOST = (if ($safe_host | is-empty) { "localhost" } else { $safe_host })

$env.config = ($env | get -o config | default {})
$env.config.hooks = ($env.config | get -o hooks | default {})

let installed = ($env | get -o CORVNOX_INSTALLED | default false)

let existing_pre_prompt = ($env.config.hooks | get -o pre_prompt | default [])
$env.config.hooks.pre_prompt = (if $installed {
    $existing_pre_prompt
} else {
    $existing_pre_prompt | append {||
        if ($env | get -o CORVNOX_CMD_STARTED | default false) {
            let code = ($env | get -o LAST_EXIT_CODE | default 0)
            corvnox-osc $"133;D;($code)"
            corvnox-osc "9;4;0"
            $env.CORVNOX_CMD_STARTED = false
        }
        let cwd = ($env | get -o PWD | default "/")
        let host = ($env | get -o CORVNOX_HOST | default "localhost")
        corvnox-osc $"7;file://($host)(corvnox-url-path $cwd)"
        corvnox-osc "133;A"
    }
})

let existing_pre_exec = ($env.config.hooks | get -o pre_execution | default [])
$env.config.hooks.pre_execution = (if $installed {
    $existing_pre_exec
} else {
    $existing_pre_exec | append {||
        $env.CORVNOX_CMD_STARTED = true
        corvnox-osc "133;C"
    }
})

let indicator = ($env | get -o PROMPT_INDICATOR | default "> ")
$env.PROMPT_INDICATOR = (if $installed { $indicator } else { corvnox-wrap-indicator $indicator })

let vi_insert = ($env | get -o PROMPT_INDICATOR_VI_INSERT)
if ($vi_insert != null) {
    $env.PROMPT_INDICATOR_VI_INSERT = (if $installed { $vi_insert } else { corvnox-wrap-indicator $vi_insert })
}

let vi_normal = ($env | get -o PROMPT_INDICATOR_VI_NORMAL)
if ($vi_normal != null) {
    $env.PROMPT_INDICATOR_VI_NORMAL = (if $installed { $vi_normal } else { corvnox-wrap-indicator $vi_normal })
}

let multiline = ($env | get -o PROMPT_MULTILINE_INDICATOR)
if ($multiline != null) {
    $env.PROMPT_MULTILINE_INDICATOR = (if $installed { $multiline } else { corvnox-wrap-indicator $multiline })
}

$env.CORVNOX_INSTALLED = true
