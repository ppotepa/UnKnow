# gate.ps1 -Known FILE: the tests that were red before a wave (AGENTS.md, "How we keep it quick", rule 5). A failed
# test in the list is counted as known and does not fail the gate; every other failure does. Dot-sourced by gate.ps1.

$script:KnownTests = $null
$script:KnownCount = 0
$script:Unknown = New-Object System.Collections.Generic.List[string]

# A test name without its `slow` module segments: tests moved under `slow::` keep their place in a list made before.
function Get-KnownKey([string]$Name) { (@($Name.Trim() -split '::' | Where-Object { $_ -cne 'slow' }) -join '::') }

function Read-KnownList([string]$Path) {
    $set = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::Ordinal)
    foreach ($line in (Get-Content -LiteralPath $Path -Encoding utf8)) {
        if ($line.Trim() -and -not $line.TrimStart().StartsWith('#')) { [void]$set.Add((Get-KnownKey $line)) }
    }
    , $set
}

# The names libtest lists under its last "failures:" heading.
function Get-FailedNames([string]$Text) {
    $lines = $Text -split "`r?`n"
    for ($i = $lines.Count - 1; $i -ge 0; $i--) {
        if ($lines[$i] -cne 'failures:') { continue }
        for ($j = $i + 1; $j -lt $lines.Count -and $lines[$j] -match '^    (\S.*)$'; $j++) { $matches[1].Trim() }
        return
    }
}

# Whether a binary that failed did so only in tests of the list; counts the known and the others. A binary that did not
# run to its end, or whose names do not add up to its summary, is not excused.
function Test-KnownFailure($Result) {
    if ($null -eq $script:KnownTests) { return $false }
    $names = @(Get-FailedNames $Result.Text)
    $summary = Read-LibtestSummary $Result.Text
    $others = @($names | Where-Object { -not $script:KnownTests.Contains((Get-KnownKey $_)) })
    $script:KnownCount += $names.Count - $others.Count
    foreach ($n in $others) { $script:Unknown.Add("$($Result.Artifact.Name): $n") }
    $whole = $Result.Code -eq 101 -and $summary -and $names.Count -gt 0 -and $summary.Failed -eq $names.Count
    if (-not $whole) { $script:Unknown.Add("$($Result.Artifact.Name): exit $($Result.Code), its failures cannot all be named") }
    $excused = $whole -and $others.Count -eq 0
    if ($excused) { Say "   known failures: $($Result.Artifact.Name), $($names.Count)" }
    return [bool]$excused
}

# The counts and every failure that is not in the list.
function Get-KnownReport {
    "   failed tests in the list (known): $($script:KnownCount); not known: $($script:Unknown.Count)"
    foreach ($u in $script:Unknown) { "   NOT KNOWN: $u" }
}
