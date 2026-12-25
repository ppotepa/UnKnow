#Requires -Version 7.0
# Writes scripts/slow-tests.tsv, the tests -Fast and -Merge leave out, from the times of a gate run with -Times.
#
#   pwsh -NoProfile -File scripts/slow-tests.ps1 -Times <target>\gate-times.tsv [-Least 1.0]
#
# Tests already slow by name (slow_*, a module `slow`) are not listed. Measure on a quiet machine: the seconds of a test
# count the waiting for others too. The whole file is written anew, so a test that became quick returns to the quick tier.
param([Parameter(Mandatory)][string]$Times, [double]$Least = 1.0, [string]$Out = (Join-Path $PSScriptRoot 'slow-tests.tsv'))
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'gate-run.ps1')
$rows = [Collections.Generic.List[string]]::new()
$all = 0; $kept = 0.0; $left = 0.0
$map = Read-TimesFile $Times
if ($map.Count -eq 0) { throw "no times in '$Times'" }
foreach ($key in $map.Keys) {
    foreach ($name in $map[$key].Rows.Keys) {
        if ($name -eq '' -or $name.Contains('slow_') -or $name.Contains('slow::')) { continue }
        $all++
        $secs = [double]::Parse($map[$key].Rows[$name].Split("`t")[4], $Invariant)
        if ($secs -lt $Least) { $kept += $secs; continue }
        $left += $secs
        $rows.Add("$key`t$name`t$($secs.ToString('0.0', $Invariant))")
    }
}
$rows.Sort([StringComparer]::Ordinal)
$head = @("# Tests of $($Least.ToString($Invariant)) s or more, left out by gate.ps1 -Fast and -Merge and run by -Full. Written by scripts/slow-tests.ps1.",
    "package`tkind`ttarget`ttest`tseconds")
[IO.File]::WriteAllText($Out, ((@($head) + $rows) -join "`n") + "`n")
"slow-tests: $($rows.Count) of $all tests listed, $([int]$left) s of $([int]($left + $kept)) s"
