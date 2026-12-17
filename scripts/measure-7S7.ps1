<#
 measure-7S7: the experiments of packet 7S7 (docs/measures/7S7.md), one table for each.
   pwsh -NoProfile -File scripts/measure-7S7.ps1 -Run -Exe D:\Temp\w-A\release\uknown-headless.exe -Logs D:\Temp\w-A\m7S7
       runs seeds 1 to 5, 30 days, --living on --speech organic --speech-metrics, one at a time; one log per run
   pwsh -NoProfile -File scripts/measure-7S7.ps1 -Logs D:\Temp\w-A\m7S7
       reads the logs and prints one markdown table for each experiment
   -Days, -Seeds and -Only (arm names, comma separated) shorten a run for a check; the read mode takes the same.
 Arms: ctl (control); e05 --plant-rumour 3:5 (with --speech-log); e06 --plant-false 3:5; e08 --remove-person cook
 (the baker of the living town is the person whose trade is "cook"; "baker" is no trade); e09 --no-talk;
 e10-16 and e10-64 --memory-cap N; e14 --integration newcomer (the generated town has no person with that trade yet,
 so the log says so and nobody is measured); e14-p0 --integration 0, the host, as a stand-in so the measure shows.
 The planted belief's holders are the "planted-held" lines the headless run prints under --plant-rumour/--plant-false.
#>
param(
    [switch]$Run,
    [string]$Exe = 'D:\Temp\w-A\release\uknown-headless.exe',
    [string]$Logs = 'D:\Temp\w-A\m7S7',
    [int]$Days = 30,
    [int[]]$Seeds = (1..5),
    [string]$Only = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'measure-lib.ps1')

$said = { param($s) $f = Join-Path $Logs "e05-s$s.said"; if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f }; $f }
$arms = [ordered]@{
    'ctl'    = @()
    'e05'    = { param($s) @('--plant-rumour', '3:5', '--speech-log', (& $said $s)) }
    'e06'    = @('--plant-false', '3:5')
    'e08'    = @('--remove-person', 'cook')
    'e09'    = @('--no-talk')
    'e10-16' = @('--memory-cap', '16')
    'e10-64' = @('--memory-cap', '64')
    'e14'    = @('--integration', 'newcomer')
    'e14-p0' = @('--integration', '0')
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

$head = '| Seed | Talks a day | Quarrels a day | Mood % | Hungry median | Days with anyone hungry | Loaves eaten | Replies | Ledger | Hash |'
$rule = '|---|---|---|---|---|---|---|---|---|---|'
function Format-Row($s, $r, $extra) {
    '| {0} | {1:N2} | {2:N2} | {3:N1} | {4} | {5} | {6} | {7} | {8} | {9} |{10}' -f $s, $r.Talks, $r.Quarrels, $r.Mood, $r.HungryMed, $r.HungryDays, (Format-Cell $r.Loaves), (Format-Cell $r.Replies), $r.Ledger, $r.Hash, $extra
}
$titles = @{
    'ctl' = 'Control (no experiment)'; 'e05' = 'E-05: a rumour planted in person 3 on day 5'; 'e06' = 'E-06: a false belief planted in person 3 on day 5'
    'e08' = 'E-08: the cook (the baker of the living town) removed'; 'e09' = 'E-09: no talk'; 'e10-16' = 'E-10: memory cap 16'; 'e10-64' = 'E-10: memory cap 64'
    'e14' = 'E-14: a newcomer (--integration newcomer)'; 'e14-p0' = 'E-14 stand-in: person 0 (the host)'
}
foreach ($arm in $arms.Keys) {
    Write-Output ''
    Write-Output "## $($titles[$arm]) (arm $arm, $Days days)"
    Write-Output ''
    $planted = $arm -in 'e05', 'e06'
    $h = $head; $r0 = $rule
    if ($planted) { $h += ' Holders day 10 | Holders day 20 | Holders day 30 |'; $r0 += '---|---|---|' }
    $rows = @()
    foreach ($s in $Seeds) {
        $r = Read-Run (Join-Path $Logs "$arm-$Days-s$s.log") $Days
        Test-Run $r $Days "$arm-s$s"
        $rows += , @($s, $r)
    }
    Write-Output $h; Write-Output $r0
    foreach ($x in $rows) {
        $extra = ''
        if ($planted) {
            $cells = foreach ($d in 10, 20, 30) { if ($x[1].Held.ContainsKey($d)) { $x[1].Held[$d] } else { '-' } }
            $extra = ' ' + ($cells -join ' | ') + ' |'
        }
        Write-Output (Format-Row $x[0] $x[1] $extra)
    }
    if ($arm -like 'e14*') {
        Write-Output ''
        foreach ($x in $rows) {
            foreach ($n in $x[1].Notes) { Write-Output "seed $($x[0]): $n" }
            foreach ($d in 10, 20, 30) { if ($x[1].Integration.ContainsKey($d)) { Write-Output ("seed {0}: {1}" -f $x[0], $x[1].Integration[$d]) } }
        }
    }
}
