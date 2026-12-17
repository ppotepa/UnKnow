<#
 measure-4S11: the network against the rules, with speech decisions (the columns of the table in docs/overmind.md section 16).
   pwsh -NoProfile -File scripts/measure-4S11.ps1 -Run -Exe D:\Temp\w-A\release\uknown-headless.exe -Logs D:\Temp\w-A\m4S11
       runs seeds 1 to 5, 30 days, --living on --speech organic --speech-metrics, one at a time, for --will rules, net and compare
   pwsh -NoProfile -File scripts/measure-4S11.ps1 -Logs D:\Temp\w-A\m4S11
       reads the logs and prints the table per arm (a row per seed and the sum over the seeds, as the section 16 table gives it)
   -Days, -Seeds and -Only (arm names, comma separated) shorten a run for a check; the read mode takes the same.
 Lines said is the speech metric "lines"; talks and quarrels are a day (the mean over the days, summed over the seeds in the sum row).
#>
param(
    [switch]$Run,
    [string]$Exe = 'D:\Temp\w-A\release\uknown-headless.exe',
    [string]$Logs = 'D:\Temp\w-A\m4S11',
    [int]$Days = 30,
    [int[]]$Seeds = (1..5),
    [string]$Only = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'measure-lib.ps1')

$arms = [ordered]@{
    'rules'   = @('--will', 'rules')
    'net'     = @('--will', 'net')
    'compare' = @('--will', 'compare')
}
if ($Only) {
    $want = $Only -split ','
    $keep = [ordered]@{}
    foreach ($k in $arms.Keys) { if ($want -contains $k) { $keep[$k] = $arms[$k] } }
    $arms = $keep
}

if ($Run) {
    Invoke-Arms -Exe $Exe -Logs $Logs -Seeds $Seeds -Days $Days -Arms $arms -Base @('--living', 'on', '--speech', 'organic', '--speech-metrics')
}

Write-Output '| Will | Seed | Talks a day | Quarrels a day | Mood level % | Loaves eaten | Lines said | Ledger balances | Speech decisions | Net choice differs from the rules |'
Write-Output '|---|---|---|---|---|---|---|---|---|---|'
foreach ($arm in $arms.Keys) {
    $all = @()
    foreach ($s in $Seeds) {
        $r = Read-Run (Join-Path $Logs "$arm-$Days-s$s.log") $Days
        Test-Run $r $Days "$arm-s$s"
        $all += $r
        $diff = if ($r.Decisions) { '{0} ({1} per mille)' -f $r.Differs, [int](1000 * $r.Differs / [math]::Max(1, $r.Decisions)) } else { '' }
        Write-Output ('| {0} | {1} | {2:N1} | {3:N1} | {4:N1} | {5} | {6} | {7} | {8} | {9} |' -f $arm, $s, $r.Talks, $r.Quarrels, $r.Mood, (Format-Cell $r.Loaves), (Format-Cell $r.Lines), $r.Ledger, (Format-Cell $r.Decisions), $diff)
    }
    $sum = { param($k) ($all | ForEach-Object { $_.$k } | Where-Object { $null -ne $_ } | Measure-Object -Sum).Sum }
    $ok = @($all | Where-Object { $_.Ledger -eq 'ok' }).Count
    $dec = & $sum 'Decisions'; $dif = & $sum 'Differs'
    $diffText = if ($dec) { '{0} ({1} per mille)' -f $dif, [int](1000 * $dif / $dec) } else { '' }
    Write-Output ('| **{0}, sum** | 1 to {1} | {2:N1} | {3:N1} | {4:N1} | {5} | {6} | {7} of {8} | {9} | {10} |' -f $arm, $Seeds.Count, (& $sum 'Talks'), (& $sum 'Quarrels'), (Get-Mean ($all | ForEach-Object { $_.Mood })), (& $sum 'Loaves'), (& $sum 'Lines'), $ok, $all.Count, (Format-Cell $dec), $diffText)
}
