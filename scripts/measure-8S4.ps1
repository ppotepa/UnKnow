<#
 measure-8S4: the town for 100 days without a player on 10 seeds (docs/measures/8S4.md), against the owner's bands.
   pwsh -NoProfile -File scripts/measure-8S4.ps1 -Run -Exe D:\Temp\w-A\release\uknown-headless.exe -Logs D:\Temp\w-A\m8S4
       runs seeds 1 to 10, 100 days, --living on --speech organic --speech-metrics --log <Logs>\chronicle-sN.log, one at a time
   pwsh -NoProfile -File scripts/measure-8S4.ps1 -Logs D:\Temp\w-A\m8S4
       reads the logs: the table of 8S4.md, the verdict against the bar (hungry median under 3 of 30, ledger ok) and the bands
 The bands are the constants of crates/app-headless/src/bands.rs (repeated below; the run prints its own "bands (100 days)" line too):
   talks a day 38 to 62, quarrels a day 5 to 13, mood 25 to 41 percent, loaves eaten 1850 to 1870 (all inclusive, integer parts).
 -Days and -Seeds shorten a run for a check (the bands are for 100 days; a shorter run is shown without a verdict).
#>
param(
    [switch]$Run,
    [string]$Exe = 'D:\Temp\w-A\release\uknown-headless.exe',
    [string]$Logs = 'D:\Temp\w-A\m8S4',
    [int]$Days = 100,
    [int[]]$Seeds = (1..10)
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'measure-lib.ps1')

if ($Run) {
    New-Item -ItemType Directory -Force $Logs | Out-Null
    Invoke-Arms -Exe $Exe -Logs $Logs -Seeds $Seeds -Days $Days -Arms ([ordered]@{ 'seed' = { param($s) $c = Join-Path $Logs "chronicle-s$s.log"; if (Test-Path -LiteralPath $c) { Remove-Item -LiteralPath $c }; @('--log', $c) } }) -Base @('--living', 'on', '--speech', 'organic', '--speech-metrics')
}

$bands = @{ Talks = @(38, 62); Quarrels = @(5, 13); Mood = @(25, 41); Loaves = @(1850, 1870) }
function Test-Band($v, $b) { if ($null -ne $v -and [int][math]::Floor($v) -ge $b[0] -and [int][math]::Floor($v) -le $b[1]) { 'inside' } else { 'OUTSIDE' } }

Write-Output '| Seed | Talks a day | Quarrels a day | Mood % | Tellings a day | Hungry median of 30 | Days with anyone hungry | Loaves eaten | Request share (per mille) | Replies | Ledger | State hash | Bands |'
Write-Output '|---|---|---|---|---|---|---|---|---|---|---|---|---|'
$all = @(); $out = 0
foreach ($s in $Seeds) {
    $r = Read-Run (Join-Path $Logs "seed-$Days-s$s.log") $Days
    Test-Run $r $Days "seed-s$s"
    $all += $r
    $verdict = if ($Days -eq 100) {
        $v = @((Test-Band $r.Talks $bands.Talks), (Test-Band $r.Quarrels $bands.Quarrels), (Test-Band $r.Mood $bands.Mood), (Test-Band $r.Loaves $bands.Loaves))
        $out += @($v | Where-Object { $_ -eq 'OUTSIDE' }).Count
        if ($v -contains 'OUTSIDE') { 'OUTSIDE' } else { 'inside' }
    } else { 'n/a (not 100 days)' }
    Write-Output ('| {0} | {1:N2} | {2:N2} | {3:N1} | {4:N2} | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} |' -f $s, $r.Talks, $r.Quarrels, $r.Mood, $r.Tellings, $r.HungryMed, $r.HungryDays, (Format-Cell $r.Loaves), (Format-Cell $r.Request), (Format-Cell $r.Replies), $r.Ledger, $r.Hash, $verdict)
}
$m = { param($k) Get-Mean ($all | ForEach-Object { $_.$k }) }
Write-Output ('| **Mean** | {0:N2} | {1:N2} | {2:N1} | {3:N2} | {4} | {5} | {6:N0} | {7:N0} | {8:N0} | {9} of {10} | | |' -f (& $m 'Talks'), (& $m 'Quarrels'), (& $m 'Mood'), (& $m 'Tellings'), (Get-Median ($all | ForEach-Object { $_.HungryMed })), (Get-Median ($all | ForEach-Object { $_.HungryDays })), (& $m 'Loaves'), (& $m 'Request'), (& $m 'Replies'), @($all | Where-Object { $_.Ledger -eq 'ok' }).Count, $all.Count)
Write-Output ''
Write-Output "The run's own band line (printed by the headless run at day 100):"
foreach ($r in $all) { Write-Output ('  {0}' -f $(if ($r.Bands) { $r.Bands } else { '(none: not a 100-day run)' })) }
Write-Output ''
$hungry = ($all | ForEach-Object { $_.HungryMax } | Measure-Object -Maximum).Maximum
$medOk = @($all | Where-Object { $_.HungryMed -lt 3 }).Count
Write-Output ('Verdict: hungry median under 3 of 30 on {0} of {1} seeds (largest count on any day {2}); ledger ok on {3} of {1}; runs outside a band: {4} figure(s).' -f $medOk, $all.Count, $hungry, @($all | Where-Object { $_.Ledger -eq 'ok' }).Count, $out)
