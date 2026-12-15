<#
 measure-2S9: the measures of packet 2S9 and 2S8 (docs/measures/2S9.md).
   pwsh -NoProfile -File scripts/measure-2S9.ps1 -Run -Exe D:\Temp\w-2S9\release\uknown-headless.exe -Logs D:\Temp\w-2S9\meas
       runs seeds 1 to 5 at 30 and 100 days, living on, organic speech, with and without --without food; one log per run
   pwsh -NoProfile -File scripts/measure-2S9.ps1 -Logs D:\Temp\w-2S9\meas
       reads the logs and prints, per arm and horizon, each seed's talks, quarrels, mood, hungry days, request share, ledger, hash
 Hungry: a headless day row is followed by "hungry N of P" (app-headless, packet 2S9): people at hunger 60 or more.
#>
param(
    [switch]$Run,
    [string]$Exe = 'D:\Temp\w-2S9\release\uknown-headless.exe',
    [string]$Logs = 'D:\Temp\w-2S9\meas'
)
$ErrorActionPreference = 'Stop'

if ($Run) {
    New-Item -ItemType Directory -Force $Logs | Out-Null
    foreach ($days in 30, 100) {
        foreach ($arm in 'ctl', 'nofood') {
            $extra = if ($arm -eq 'nofood') { @('--without', 'food') } else { @() }
            1..5 | ForEach-Object -Parallel {
                $s = $_
                $log = Join-Path $using:Logs "$using:arm-$using:days-s$s.log"
                $a = @('--seed', $s, '--days', $using:days, '--living', 'on', '--speech', 'organic', '--speech-metrics') + $using:extra
                & $using:Exe @a 2>&1 | Set-Content -LiteralPath $log -Encoding utf8
            } -ThrottleLimit 5
        }
    }
}

$rowRx = '^\s*(\d+)\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*$'
function Get-Median($v) {
    $s = @($v | Sort-Object); $n = $s.Count
    if ($n % 2) { $s[($n - 1) / 2] } else { ($s[$n / 2 - 1] + $s[$n / 2]) / 2 }
}

foreach ($days in 30, 100) {
    foreach ($arm in 'ctl', 'nofood') {
        Write-Output "== $arm, $days days (ctl: control; nofood: --without food)"
        $rows = @()
        foreach ($s in 1..5) {
            $lines = Get-Content -LiteralPath (Join-Path $Logs "$arm-$days-s$s.log") -Encoding utf8
            $talks = @(); $quar = @(); $lvl = @(); $hung = @()
            foreach ($l in $lines) {
                if ($l -match $rowRx) { $lvl += [double]$matches[5]; $talks += [double]$matches[6]; $quar += [double]$matches[7] }
                elseif ($l -match '^\s+hungry (\d+) of (\d+)') { $hung += [int]$matches[1]; $people = [int]$matches[2] }
            }
            if ($talks.Count -ne $days -or $hung.Count -ne $days) { throw "${arm}-${days}-s${s}: $($talks.Count) day rows, $($hung.Count) hungry lines" }
            $kind = $lines | Where-Object { $_ -match 'kind_share_pm=' } | Select-Object -First 1
            $sp = $lines | Where-Object { $_ -match '^speech-metrics replies=' } | Select-Object -First 1
            $loaves = [regex]::Match(($lines | Where-Object { $_ -match '^living: terrain' } | Select-Object -First 1), '\bloaf \+\d+ -(\d+)').Groups[1].Value
            $rows += [pscustomobject]@{
                Seed = $s; Talks = ($talks | Measure-Object -Average).Average; Quarrels = ($quar | Measure-Object -Average).Average
                Mood = ($lvl | Measure-Object -Average).Average; Hungry = $hung; People = $people
                MedHungry = Get-Median $hung; EndHungry = $hung[-1]
                Request = [int]([regex]::Match($kind, 'request:(\d+)').Groups[1].Value)
                Replies = [int]([regex]::Match($sp, 'replies=(\d+)').Groups[1].Value)
                Curt = [int]([regex]::Match($sp, 'curt=(\d+)').Groups[1].Value)
                Loaves = $loaves
                Ledger = (($lines | Where-Object { $_ -match '^living: reconcile' } | Select-Object -First 1) -replace '^living: reconcile ', '')
                Hash = (($lines | Where-Object { $_ -match '^state hash ' } | Select-Object -First 1) -replace '^state hash ', '')
            }
        }
        foreach ($r in $rows) {
            '{0}: talks {1:N1} quarrels {2:N2} mood {3:N1} hungry median {4} of {5} (end {6}) request {7} replies {8} curt {9} loaves {10} ledger {11} hash {12}' -f $r.Seed, $r.Talks, $r.Quarrels, $r.Mood, $r.MedHungry, $r.People, $r.EndHungry, $r.Request, $r.Replies, $r.Curt, $r.Loaves, $r.Ledger, $r.Hash | Write-Output
        }
        $m = { param($k) ($rows.$k | Measure-Object -Average).Average }
        'mean over seeds: talks {0:N2} quarrels {1:N2} mood {2:N2} request {3:N1} replies {4:N1} curt {5:N1}' -f (& $m 'Talks'), (& $m 'Quarrels'), (& $m 'Mood'), (& $m 'Request'), (& $m 'Replies'), (& $m 'Curt') | Write-Output
        'hungry per day, seeds 1 to 5 (count of 30 at the end of each day row):' | Write-Output
        foreach ($r in $rows) { '  s{0}: {1}' -f $r.Seed, ($r.Hungry -join ' ') | Write-Output }
    }
}
