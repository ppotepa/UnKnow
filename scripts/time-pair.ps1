<#
Times two builds of the headless binary against each other, alternating, so that load on the
machine falls on both alike.

  pwsh -NoProfile -File scripts/time-pair.ps1 -A D:\Temp\lead\release\uknown-headless.exe -B D:\Temp\w-X\release\uknown-headless.exe [-Runs 8] [-RunArgs "--seed 4 --days 30 --living on --speech organic"]

Prints each pair, the medians, the ratio B/A, and the pairs where both ran under 1.2 times the
fastest run seen (the quiet pairs), with their medians: on a busy machine those are the ones to
trust. A is usually main's build: `gate.ps1 -Measure -Target D:/Temp/lead` leaves it in
D:\Temp\lead\release.
#>
param(
    [Parameter(Mandatory)][string]$A,
    [Parameter(Mandatory)][string]$B,
    [int]$Runs = 8,
    [string]$RunArgs = '--seed 4 --days 30 --living on --speech organic'
)
$ErrorActionPreference = 'Stop'
foreach ($p in $A, $B) { if (-not (Test-Path $p)) { throw "no such binary: $p" } }
$argv = $RunArgs -split ' '
$ta = @(); $tb = @()
for ($i = 1; $i -le $Runs; $i++) {
    $ta += [math]::Round((Measure-Command { & $A @argv *> $null }).TotalSeconds, 2)
    $tb += [math]::Round((Measure-Command { & $B @argv *> $null }).TotalSeconds, 2)
    Write-Host ("pair {0}: A {1,6:N2}  B {2,6:N2}" -f $i, $ta[-1], $tb[-1])
}
function Get-Median($xs) { $s = $xs | Sort-Object; $n = $s.Count; if ($n % 2) { $s[($n - 1) / 2] } else { ($s[$n / 2 - 1] + $s[$n / 2]) / 2 } }
$ma = Get-Median $ta; $mb = Get-Median $tb
Write-Host ("median: A {0:N2}  B {1:N2}  B/A {2:N3}" -f $ma, $mb, ($mb / $ma))
$floor = (($ta + $tb) | Measure-Object -Minimum).Minimum
$qa = @(); $qb = @()
for ($i = 0; $i -lt $Runs; $i++) { if ($ta[$i] -le 1.2 * $floor -and $tb[$i] -le 1.2 * $floor) { $qa += $ta[$i]; $qb += $tb[$i] } }
if ($qa.Count -gt 0) {
    $qma = Get-Median $qa; $qmb = Get-Median $qb
    Write-Host ("quiet pairs: {0} of {1}; median A {2:N2}  B {3:N2}  B/A {4:N3}" -f $qa.Count, $Runs, $qma, $qmb, ($qmb / $qma))
} else { Write-Host "quiet pairs: none; the machine was busy throughout" }
