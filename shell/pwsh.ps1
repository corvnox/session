# SPDX-License-Identifier: GPL-3.0-or-later
# Corvnox Terminal shell integration for PowerShell.
# Dot-source from $PROFILE:  . /path/to/shell/pwsh.ps1
#
# Emits sanitized OSC 7 (percent-encoded cwd), OSC 133 A/B/C/D marks with the
# command exit status and clears OSC 9;4 progress on command completion.
# Optional helpers: Corvnox-Progress -State <0-3> -Percent <0-100> (OSC 9;4)
# and Corvnox-Title "text" (OSC 2). Untrusted paths/titles never reach OSC raw.

if ($global:__CorvnoxLoaded) { return }
$global:__CorvnoxLoaded = $true
$global:__CorvnoxEsc = [char]27
$global:__CorvnoxBel = [char]7
$global:__CorvnoxCmdStarted = $false
$global:__CorvnoxAtPrompt = $false

function global:__Corvnox-Osc([string]$Payload) {
    [Console]::Write("$($global:__CorvnoxEsc)]$Payload$($global:__CorvnoxBel)")
}

$global:__CorvnoxHost = $null
try { $global:__CorvnoxHost = [System.Net.Dns]::GetHostName() } catch { }
if (-not $global:__CorvnoxHost) { $global:__CorvnoxHost = $env:COMPUTERNAME }
if (-not $global:__CorvnoxHost) { $global:__CorvnoxHost = 'localhost' }
$global:__CorvnoxHost = ($global:__CorvnoxHost -replace '[^A-Za-z0-9.-]', '')
if (-not $global:__CorvnoxHost) { $global:__CorvnoxHost = 'localhost' }

function global:__Corvnox-UrlPath([string]$PathValue) {
    if (-not $PathValue) { $PathValue = '/' }
    $p = $PathValue -replace '\\', '/'
    if (-not $p.StartsWith('/')) { $p = '/' + $p }
    $enc = [System.Uri]::EscapeDataString($p)
    return ($enc -replace '%2F', '/')
}

function global:__Corvnox-EmitCwd {
    $cwd = (Get-Location).Path
    $enc = __Corvnox-UrlPath $cwd
    __Corvnox-Osc "7;file://$($global:__CorvnoxHost)$enc"
}

function global:__Corvnox-CleanTitle([string]$Text) {
    if ($null -eq $Text) { $Text = '' }
    $clean = [regex]::Replace($Text, '[\x00-\x1F\x7F\u202A-\u202E\u2066-\u2069]', '')
    if ($clean.Length -gt 256) {
        $n = 256
        if ([char]::IsHighSurrogate($clean[$n - 1])) { $n-- }
        $clean = $clean.Substring(0, $n)
    }
    return $clean
}

function global:Corvnox-Title([string]$Text) {
    __Corvnox-Osc "2;$(__Corvnox-CleanTitle $Text)"
}

function global:Corvnox-Progress {
    param(
        [ValidateRange(0, 3)][int]$State = 0,
        [ValidateRange(0, 100)][int]$Percent = 0
    )
    __Corvnox-Osc "9;4;$State;$Percent"
}

if (Get-Command prompt -CommandType Function -ErrorAction SilentlyContinue) {
    $global:__CorvnoxOrigPrompt = $function:prompt
} else {
    $global:__CorvnoxOrigPrompt = { "PS $($executionContext.SessionState.Path.CurrentLocation)> " }
}

function global:prompt {
    $ok = $?
    $code = 0
    if (-not $ok) {
        if (($global:LASTEXITCODE -is [int]) -and ($global:LASTEXITCODE -ne 0)) {
            $code = $global:LASTEXITCODE
        } else {
            $code = 1
        }
    }
    if ($global:__CorvnoxCmdStarted) {
        __Corvnox-Osc "133;D;$code"
        __Corvnox-Osc "9;4;0"
        $global:__CorvnoxCmdStarted = $false
    }
    __Corvnox-EmitCwd
    __Corvnox-Osc "133;A"
    & $global:__CorvnoxOrigPrompt
    __Corvnox-Osc "133;B"
    $global:__CorvnoxAtPrompt = $true
}

if (-not (Get-Command Set-PSReadLineKeyHandler -ErrorAction SilentlyContinue)) {
    Import-Module PSReadLine -ErrorAction SilentlyContinue
}
if (Get-Command Set-PSReadLineKeyHandler -ErrorAction SilentlyContinue) {
    Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
        param($key, $arg)
        if ($global:__CorvnoxAtPrompt) {
            __Corvnox-Osc "133;C"
            $global:__CorvnoxAtPrompt = $false
            $global:__CorvnoxCmdStarted = $true
        }
        [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine()
    }
}
