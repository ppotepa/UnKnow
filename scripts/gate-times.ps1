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

# --- the tests the quick tier leaves out -------------------------------------------------------------------------------
# By name (slow_*, or a module `slow`) and by measurement: scripts/slow-tests.tsv, written by scripts/slow-tests.ps1.
$script:SlowListPath = Join-Path $PSScriptRoot 'slow-tests.tsv'

# "package<tab>kind<tab>target" to the names listed for that binary; empty without a file.
function Read-SlowList([string]$Path) {
    $map = @{}
    if (-not (Test-Path -LiteralPath $Path)) { return $map }
    foreach ($line in (Get-Content -LiteralPath $Path -Encoding utf8)) {
        $c = $line.Split("`t")
        if ($line.StartsWith('#') -or $c.Count -lt 5 -or $c[0] -eq 'package') { continue }
        $key = "$($c[0])`t$($c[1])`t$($c[2])"
        if (-not $map.ContainsKey($key)) { $map[$key] = [Collections.Generic.HashSet[string]]::new() }
        [void]$map[$key].Add($c[3])
    }
    $map
}

# Of the names a binary has: those left out, and the listed ones it does not have (renamed or deleted since).
function Get-LeftOut([string[]]$Names, $Listed) {
    $have = [Collections.Generic.HashSet[string]]::new([string[]]@($Names))
    [pscustomobject]@{
        Left = @($Names | Where-Object { $_.Contains('slow_') -or $_.Contains('slow::') -or ($Listed -and $Listed.Contains($_)) })
        Gone = @($Listed | Where-Object { $_ -and -not $have.Contains($_) })
    }
}

# Gives every binary what it leaves out: LeftOut (a set of names) and SkipArgs. The names are asked of the binary itself
# and matched exactly: a plain --skip would also take the tests whose names only contain a listed one. A binary that lists
# nothing keeps the skip by parts of names.
function Set-LeftOut([object[]]$Bins, [hashtable]$SlowList) {
    foreach ($b in @($Bins)) {
        $names = @(& $b.Exe --list --format terse 2>$null | ForEach-Object { if ("$_" -match '^(.+): test$') { $matches[1] } })
        $of = Get-LeftOut $names $SlowList["$($b.Package)`t$($b.Kind)`t$($b.Target)"]
        $skip = ' --skip slow_ --skip slow::'
        $left = $null
        if ($names.Count -gt 0) {
            $left = [Collections.Generic.HashSet[string]]::new([string[]]$of.Left)
            $skip = if ($left.Count) { ' --exact' + (-join @($of.Left | ForEach-Object { " --skip $_" })) } else { '' }
            if ($of.Gone.Count) { Say "   warning: scripts/slow-tests.tsv names $($of.Gone.Count) tests $($b.Name) does not have: $(@($of.Gone | Select-Object -First 3) -join ', ')" }
        }
        # A command line in Windows ends at 32,767 characters.
        if ($skip.Length -gt 31000) { throw "the names left out of $($b.Name) are too long for one command line ($($skip.Length) characters)" }
        $b | Add-Member -NotePropertyMembers @{ LeftOut = $left; SkipArgs = $skip } -Force
    }
}

# The -Fast note: the "N filtered out" of every binary's libtest summary, summed. $null when nothing was skipped.
function Get-SkipNote([string[]]$Texts) {
    $n = 0
    foreach ($t in @($Texts)) {
        $s = Read-LibtestSummary $t
        if ($s) { $n += $s.Filtered }
    }
    if ($n -le 0) { return $null }
    return "   left out $n slow tests (slow_*, slow::* and scripts/slow-tests.tsv); -Full runs them"
}
