# Helpers of scripts/gate.ps1 for -Times (per-test seconds) and the -Fast skip note. Dot-sourced by gate.ps1; no side effects.
# libtest with --report-time prints "test some::name ... ok <2.884s>"; without it the same row has no time.

# Every "test NAME ... ok|FAILED|ignored" row of one binary's output: Name, Outcome, Seconds ($null when the row has no time).
function Get-TestRows([string]$Text) {
    foreach ($m in [regex]::Matches($Text, '(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)\b(.*)$')) {
        $secs = $null
        $t = [regex]::Match($m.Groups[3].Value, '<(\d+(?:\.\d+)?)s>\s*$')
        if ($t.Success) { $secs = [double]::Parse($t.Groups[1].Value, [Globalization.CultureInfo]::InvariantCulture) }
        [pscustomobject]@{ Name = $m.Groups[1].Value; Outcome = $m.Groups[2].Value; Seconds = $secs }
    }
}

# The evidence cell of a time: three decimals, invariant culture, empty when the row has none.
function Format-SecondsCell($Seconds) {
    if ($null -eq $Seconds) { return '' }
    return ([double]$Seconds).ToString('0.###', [Globalization.CultureInfo]::InvariantCulture)
}

# The rows collected for the -Times report (one object per test row: Package, Kind, Target, Binary, Test, Outcome, Seconds).
$script:TimedRows = New-Object System.Collections.Generic.List[object]

# The report lines: the $Top slowest tests, then the sum of seconds per test binary.
function Get-TimesReport([object[]]$Rows, [int]$Top = 15) {
    $inv = [Globalization.CultureInfo]::InvariantCulture
    $timed = @($Rows | Where-Object { $null -ne $_.Seconds })
    if ($timed.Count -eq 0) { return @('   -Times: no test reported a time') }
    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add("-- $Top slowest tests (seconds, package, test)")
    foreach ($r in @($timed | Sort-Object Seconds -Descending | Select-Object -First $Top)) {
        $lines.Add(('   {0,9} {1}  {2}' -f $r.Seconds.ToString('F3', $inv), $r.Package, $r.Test))
    }
    $lines.Add('-- seconds per test binary (sum of its tests)')
    $sums = foreach ($g in ($timed | Group-Object Binary)) {
        [pscustomobject]@{ Binary = $g.Name; Sum = ($g.Group | Measure-Object Seconds -Sum).Sum }
    }
    foreach ($s in @($sums | Sort-Object Sum -Descending)) { $lines.Add(('   {0,9} {1}' -f $s.Sum.ToString('F3', $inv), $s.Binary)) }
    return $lines.ToArray()
}

# The -Fast note: the "N filtered out" of every binary's libtest summary, summed. $null when nothing was skipped.
function Get-SkipNote([string[]]$Texts) {
    $n = 0
    foreach ($t in @($Texts)) {
        $s = Read-LibtestSummary $t
        if ($s) { $n += $s.Filtered }
    }
    if ($n -le 0) { return $null }
    return "   -Fast skipped $n slow tests (names slow_* or slow::*); -Full runs them"
}
