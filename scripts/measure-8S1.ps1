<#
 measure-8S1: the council beside the leaders (columns of docs/measures/6S10.md, plus the leader's own figures).
   pwsh -NoProfile -File scripts/measure-8S1.ps1 -Run -Exe D:\Temp\w-A\release\uknown-headless.exe -Logs D:\Temp\w-A\m8S1
       runs seeds 1 to 5, 30 days, --living on --speech organic --speech-metrics --state, one at a time, for the arms
       calm (--leader calm), neurotic (--leader neurotic), council3 (--council 3) and council5 (--council 5)
   pwsh -NoProfile -File scripts/measure-8S1.ps1 -Logs D:\Temp\w-A\m8S1
       reads the logs and prints one table for each arm
   -Days, -Seeds and -Only (arm names, comma separated) shorten a run for a check; the read mode takes the same.
 The reward columns are the total of the 10th and the 30th REWARD line (day 10 and day 30 of the run; "-" when the run is shorter).
#>
param(
    [switch]$Run,
    [string]$Exe = 'D:\Temp\w-A\release\uknown-headless.exe',
    [string]$Logs = 'D:\Temp\w-A\m8S1',
    [int]$Days = 30,
    [int[]]$Seeds = (1..5),
    [string]$Only = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'measure-lib.ps1')

$arms = [ordered]@{
    'calm'     = @('--leader', 'calm')
    'neurotic' = @('--leader', 'neurotic')
    'council3' = @('--council', '3')
    'council5' = @('--council', '5')
}
if ($Only) {
    $want = $Only -split ','
    $keep = [ordered]@{}
    foreach ($k in $arms.Keys) { if ($want -contains $k) { $keep[$k] = $arms[$k] } }
    $arms = $keep
}

if ($Run) {
    Invoke-Arms -Exe $Exe -Logs $Logs -Seeds $Seeds -Days $Days -Arms $arms -Base @('--living', 'on', '--speech', 'organic', '--speech-metrics', '--state')
}

foreach ($arm in $arms.Keys) {
    Write-Output ''
    Write-Output "## Arm $arm ($($arms[$arm] -join ' '), $Days days)"
    Write-Output ''
    Write-Output '| Seed | Talks a day | Quarrels a day | Mood % | Loaves eaten | Stews eaten | Hungry, max | Reward day 10 | Reward day 30 | Tasks | Done | Wages | Tax | Sittings | Trades | Ledger | State hash |'
    Write-Output '|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|'
    $all = @()
    foreach ($s in $Seeds) {
        $r = Read-Run (Join-Path $Logs "$arm-$Days-s$s.log") $Days
        Test-Run $r $Days "$arm-s$s"
        $all += $r
        $rw = $r.Reward
        $d10 = if ($rw.Count -ge 10) { $rw[9] } else { '-' }
        $d30 = if ($rw.Count -ge 30) { $rw[29] } else { '-' }
        Write-Output ('| {0} | {1:N1} | {2:N1} | {3:N1} | {4} | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} | {13} | {14} | {15} | {16} |' -f $s, $r.Talks, $r.Quarrels, $r.Mood, (Format-Cell $r.Loaves), (Format-Cell $r.Stews), $r.HungryMax, $d10, $d30, (Format-Cell $r.Tasks), (Format-Cell $r.Done), (Format-Cell $r.Wages), (Format-Cell $r.Tax), (Format-Cell $r.Sittings), (Format-Cell $r.Trades), $r.Ledger, $r.Hash)
    }
    Write-Output ('mean over seeds: talks {0:N2} quarrels {1:N2} mood {2:N2} loaves {3:N1}' -f (Get-Mean ($all | ForEach-Object { $_.Talks })), (Get-Mean ($all | ForEach-Object { $_.Quarrels })), (Get-Mean ($all | ForEach-Object { $_.Mood })), (Get-Mean ($all | ForEach-Object { $_.Loaves })))
}
