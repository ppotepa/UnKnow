<#
 measure-lib: what the measure-*.ps1 runners share (dot-sourced): the sequential runner of arms and the reader of one
 headless log. Nothing here deletes anything or writes outside the -Logs folder.
#>
$ErrorActionPreference = 'Stop'

# Runs every arm on every seed, one run at a time (CPU limit); one log per run: <Logs>\<arm>-<days>-s<seed>.log.
# $Arms is an ordered hashtable: arm name -> the options the arm adds (an array, or a scriptblock taking the seed).
function Invoke-Arms {
    param([string]$Exe, [string]$Logs, [int[]]$Seeds, [int]$Days, $Arms, [string[]]$Base)
    New-Item -ItemType Directory -Force $Logs | Out-Null
    if (-not (Test-Path -LiteralPath $Exe)) { throw "no headless exe at $Exe" }
    $total = $Arms.Count * $Seeds.Count; $n = 0
    foreach ($arm in $Arms.Keys) {
        foreach ($s in $Seeds) {
            $n++
            $log = Join-Path $Logs "$arm-$Days-s$s.log"
            $opts = if ($Arms[$arm] -is [scriptblock]) { & $Arms[$arm] $s } else { $Arms[$arm] }
            $a = @('--seed', $s, '--days', $Days) + $Base + @($opts)
            Write-Output ("[{0}/{1}] {2} seed {3}, {4} days: {5}" -f $n, $total, $arm, $s, $Days, ($a -join ' '))
            $clock = [Diagnostics.Stopwatch]::StartNew()
            & $Exe @a 2>&1 | Set-Content -LiteralPath $log -Encoding utf8
            Write-Output ("    done in {0:N0} s (exit {1})" -f $clock.Elapsed.TotalSeconds, $LASTEXITCODE)
        }
    }
}

function Get-Mean($v) { $v = @($v); if ($v.Count -eq 0) { return 0 }; ($v | Measure-Object -Average).Average }
function Get-Median($v) {
    $s = @($v | Sort-Object); $n = $s.Count
    if ($n -eq 0) { return 0 }
    if ($n % 2) { $s[($n - 1) / 2] } else { ($s[$n / 2 - 1] + $s[$n / 2]) / 2 }
}

# The figures of one log: the daily table, the hungry lines, the ledger, the speech metrics, the leader and the minds.
function Read-Run {
    param([string]$File, [int]$Days)
    if (-not (Test-Path -LiteralPath $File)) { throw "missing log $File" }
    $lines = Get-Content -LiteralPath $File -Encoding utf8
    $rowRx = '^\s*(\d+)\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*$'
    $talks = @(); $quar = @(); $lvl = @(); $tell = @(); $hung = @(); $reward = @(); $integ = @{}; $held = @{}
    foreach ($l in $lines) {
        if ($l -match $rowRx) { $lvl += [double]$matches[5]; $talks += [double]$matches[6]; $quar += [double]$matches[7]; $tell += [double]$matches[9] }
        elseif ($l -match '^\s+hungry (\d+) of (\d+)') { $hung += [int]$matches[1] }
        elseif ($l -match '^\s+REWARD day:\d+ .*total:(\d+)') { $reward += [int]$matches[1] }
        elseif ($l -match '^integration day=(\d+) ') { $integ[[int]$matches[1]] = $l }
        elseif ($l -match '^\s+planted-held (\w+) day (\d+) holders (\d+)') { $held[[int]$matches[2]] = [int]$matches[3] }
    }
    $first = { param($rx) ($lines | Where-Object { $_ -match $rx } | Select-Object -First 1) }
    $terrain = & $first '^living: terrain'
    $leader = & $first '^leader: kind'
    $sp = & $first '^speech-metrics replies='
    $sm = & $first '^speech-metrics residents='
    $kind = & $first 'kind_share_pm='
    $minds = & $first '^minds decisions'
    $num = { param($text, $rx) $m = [regex]::Match([string]$text, $rx); if ($m.Success) { [int64]$m.Groups[1].Value } else { $null } }
    [pscustomobject]@{
        File = $File; DayRows = $talks.Count; HungryLines = $hung.Count
        Talks = Get-Mean $talks; Quarrels = Get-Mean $quar; Mood = Get-Mean $lvl; Tellings = Get-Mean $tell
        HungryMed = Get-Median $hung; HungryMax = if ($hung.Count) { ($hung | Measure-Object -Maximum).Maximum } else { 0 }
        HungryDays = @($hung | Where-Object { $_ -gt 0 }).Count; HungryPD = if ($hung.Count) { ($hung | Measure-Object -Sum).Sum } else { 0 }
        Loaves = & $num $terrain '\bloaf \+\d+ -(\d+)'; Stews = & $num $terrain '\bstew \+\d+ -(\d+)'
        Request = & $num $kind 'request:(\d+)'; Replies = & $num $sp 'replies=(\d+)'; Lines = & $num $sm 'lines=(\d+)'
        Trades = & $num (& $first '^trades \d+') '^trades (\d+)'
        Tasks = & $num $leader ' tasks (\d+)'; Done = & $num $leader ' done (\d+)'; Wages = & $num $leader ' wages (\d+)'; Tax = & $num $leader ' tax (\d+)'
        Sittings = & $num $leader 'sittings (\d+)'
        Decisions = & $num $minds 'decisions (\d+)'; Differs = & $num $minds 'net-vs-rules (\d+)'
        Reward = $reward
        Ledger = ((& $first '^living: reconcile') -replace '^living: reconcile ', '')
        Hash = ((& $first '^state hash ') -replace '^state hash ', '')
        Bands = (& $first '^bands \(100 days\)')
        Integration = $integ; Held = $held
        Notes = @($lines | Where-Object { $_ -match '^(--integration|Error|thread .main. panicked)' })
    }
}

function Test-Run($r, [int]$Days, [string]$Name) {
    if ($r.DayRows -ne $Days -or $r.HungryLines -ne $Days) { throw "${Name}: $($r.DayRows) day rows and $($r.HungryLines) hungry lines in $($r.File), want $Days" }
}

function Format-Cell($v, [string]$f = '{0}') { if ($null -eq $v) { '-' } else { $f -f $v } }
