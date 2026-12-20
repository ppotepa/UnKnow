<#
 probe: drive the game through its development probe (protocol in docs/tools.md#probe).
 The game must be built with the probe feature; -Start builds it into D:\Temp\lw-probe-client (the main
 checkout) or D:\Temp\probe-<checkout folder> (a worktree), and each worktree has its own default port,
 so workers running at once neither rebuild each other's game nor talk to it. -Target and -Port override.
 Examples:
   probe.ps1 -Start -NoWindow -GameArgs "--scenario road" -Command "state" -Stop
   probe.ps1 -Start -Port 47111 -GameArgs "--living on --seed 3"          # leaves the game running
   probe.ps1 -Command "state","look"                                   # attach to a running game
   probe.ps1 -File D:\Temp\session.txt -Stop
   probe.ps1 -Stop                                                    # quit a running game
 Exit codes: 0 every response is ok; 1 an err response, a timeout, or no game answers; 2 bad use.
 Diagnostics go to stderr; responses go to stdout as the game sent them.
#>
param(
    [switch]$Start,
    [ValidateRange(0, 65535)][int]$Port = 0,
    [string]$Target = '',
    [switch]$NoWindow,
    # Passed through to the game, for example "--living on --seed 3" or "--probe-log D:\Temp\p.log".
    # A flagless game is the complete game (--profile full: living world, organic speech, net minds, memory, leader, attention);
    # "--profile dev" is the game as it was before profiles. An option given here beats the profile.
    [string]$GameArgs = '',
    # Commands, sent in order: "state","look" or one string per command.
    [string[]]$Command = @(),
    # A file of commands, one per line; blank lines and lines starting with # are skipped.
    [string]$File = '',
    [switch]$Stop,
    [ValidateRange(1, 3600)][int]$TimeoutSec = 120
)
$ErrorActionPreference = 'Continue'
$Repo = Split-Path -Parent $PSScriptRoot
$Leaf = Split-Path -Leaf $Repo
$Main = -not (Test-Path -LiteralPath (Join-Path $Repo '.git') -PathType Leaf)   # a worktree's .git is a file
if (-not $Target) { $Target = if ($Main) { 'D:\Temp\lw-probe-client' } else { "D:\Temp\probe-$Leaf" } }
if ($Port -eq 0) {
    $Port = 47110
    if (-not $Main) { $sum = 0; foreach ($c in $Leaf.ToCharArray()) { $sum = ($sum * 31 + [int]$c) % 800 }; $Port = 47111 + $sum }
}
$Exe = Join-Path $Target 'release\uknown.exe'
$Utf8 = New-Object System.Text.UTF8Encoding $false
# Responses and diagnostics leave as UTF-8 whatever the console code page is (PowerShell 7 and Windows PowerShell 5).
try { [Console]::OutputEncoding = $Utf8; $OutputEncoding = $Utf8 } catch { }

function Say([string]$Text) { [Console]::Error.WriteLine("probe: $Text") }

function Assert-Target {
    $full = [System.IO.Path]::GetFullPath($Target)
    $letter = $full.Substring(0, 1)
    if ($letter -ieq 'C') { throw "'$full' is on C:, which is full. Build on D:." }
    if ($full.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { throw "'$full' is inside the repository." }
    $drive = Get-PSDrive $letter -ErrorAction SilentlyContinue
    if ($drive -and $drive.Free -lt 3GB) { throw "'$full' is on a drive with less than 3 GB free." }
}

# One request on its own connection: send the line, read until the line "end".
# Returns the response lines (without "end"). Throws with a plain reason on failure.
function Invoke-Probe {
    param([string]$Line, [int]$Seconds = $TimeoutSec)
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $client.ReceiveTimeout = $Seconds * 1000
        $client.SendTimeout = $Seconds * 1000
        try { $client.Connect('127.0.0.1', $Port) }
        catch { throw "no game answers on 127.0.0.1:$Port ($($_.Exception.Message))" }
        $stream = $client.GetStream()
        $bytes = $Utf8.GetBytes($Line + "`n")
        $stream.Write($bytes, 0, $bytes.Length)
        $stream.Flush()
        $reader = New-Object System.IO.StreamReader($stream, $Utf8)
        $lines = New-Object System.Collections.Generic.List[string]
        while ($true) {
            try { $text = $reader.ReadLine() }
            catch [System.IO.IOException] { throw "no 'end' line within $Seconds s after '$Line'" }
            if ($null -eq $text) { throw "connection closed before 'end' after '$Line'" }
            if ($text -eq 'end') { break }
            $lines.Add($text)
        }
        return , $lines.ToArray()
    }
    finally { $client.Close() }
}

function Test-Answers {
    try { Invoke-Probe 'ping' -Seconds 2 | Out-Null; return $true } catch { return $false }
}

function Test-ErrLine([string]$Text) { $Text -match '^err( |$)' }

function Get-CommandList {
    $list = New-Object System.Collections.Generic.List[string]
    foreach ($c in $Command) { if ($c -and $c.Trim() -ne '') { $list.Add($c.Trim()) } }
    if ($File) {
        if (-not (Test-Path -LiteralPath $File)) { throw "command file not found: $File" }
        # Read as UTF-8 whatever the PowerShell edition (no code page guess); a leading byte order mark is dropped.
        $text = [System.IO.File]::ReadAllText((Resolve-Path -LiteralPath $File).ProviderPath, $Utf8).TrimStart([char]0xFEFF)
        foreach ($l in ($text -split "\r?\n")) {
            $t = $l.Trim()
            if ($t -ne '' -and -not $t.StartsWith('#')) { $list.Add($t) }
        }
    }
    foreach ($c in $list) {
        if ($c -match "[`r`n]") { throw "a command must be one line: '$c'" }
    }
    return , $list.ToArray()
}

function Build-Probe {
    Assert-Target
    Say "building app-game with --features probe into $Target"
    $log = & cargo build --release --manifest-path "$Repo\Cargo.toml" --target-dir $Target -p app-game --features probe 2>&1
    if ($LASTEXITCODE -ne 0) {
        $tail = ($log | Out-String)
        if ($tail.Length -gt 3000) { $tail = $tail.Substring($tail.Length - 3000) }
        throw "cargo build failed. Tail:`n$tail"
    }
    if (-not (Test-Path -LiteralPath $Exe)) { throw "binary not found: $Exe" }
}

function Test-PortOpen {
    $client = New-Object System.Net.Sockets.TcpClient
    try { $client.Connect('127.0.0.1', $Port); return $true }
    catch { return $false }
    finally { $client.Close() }
}

function Start-Game {
    if (Test-PortOpen) {
        throw "something already listens on 127.0.0.1:$Port; stop it (-Stop) or pick another -Port"
    }
    Build-Probe
    $argText = "--probe-port $Port"
    if ($NoWindow) { $argText += ' --no-window' }
    if ($GameArgs) { $argText += ' ' + $GameArgs }
    $params = @{ FilePath = $Exe; ArgumentList = $argText; PassThru = $true }
    if ($NoWindow) { $params.WindowStyle = 'Hidden' }
    $p = Start-Process @params
    Say "started PID $($p.Id): $Exe $argText"
    $deadline = (Get-Date).AddSeconds(30)
    try {
        while ($true) {
            if ($p.HasExited) { throw "the game exited with code $($p.ExitCode) before it answered" }
            if (Test-Answers) { break }
            if ((Get-Date) -gt $deadline) { throw "the game did not answer on port $Port within 30 s" }
            Start-Sleep -Milliseconds 300
        }
    }
    catch {
        if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
        throw
    }
    return $p
}

# Sends quit, waits up to 20 s, then kills the process if it is still running.
# Attached games are found by the process that listens on the port; only one named uknown is touched.
function Stop-Game($Proc) {
    if ($Proc) { $id = $Proc.Id }
    else {
        $owner = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $owner) { Say "no game listens on port $Port; nothing to stop"; return $true }
        $id = $owner.OwningProcess
    }
    $p = Get-Process -Id $id -ErrorAction SilentlyContinue
    if (-not $p) { return $true }
    if ($p.ProcessName -ne 'uknown') { Say "PID $id is not uknown; not sending quit or killing it"; return $false }
    try { foreach ($l in (Invoke-Probe 'quit')) { Write-Output $l } }
    catch { Say "quit: $($_.Exception.Message)" }
    if ($p.WaitForExit(20000)) { Say "game PID $id has exited"; return $true }
    Say "PID $id still running after 20 s; killing it"
    Stop-Process -Id $id -Force -ErrorAction SilentlyContinue
    return $true
}

if (-not $Start -and -not $Stop -and $Command.Count -eq 0 -and -not $File) {
    Say 'nothing to do. Use -Start, -Command, -File or -Stop (see the header of scripts/probe.ps1).'
    exit 2
}

$code = 0
$proc = $null
try {
    $list = Get-CommandList
    if ($Start) { $proc = Start-Game }
    foreach ($c in $list) {
        $lines = Invoke-Probe $c
        foreach ($l in $lines) { Write-Output $l }
        if ($lines | Where-Object { Test-ErrLine $_ }) { $code = 1 }
    }
}
catch {
    Say $_.Exception.Message
    $code = 1
}
finally {
    if ($Stop) {
        if (-not (Stop-Game $proc)) { $code = 1 }
    }
    elseif ($proc) {
        Say "left running: PID $($proc.Id) on port $Port (stop it with -Stop)"
    }
}
exit $code
