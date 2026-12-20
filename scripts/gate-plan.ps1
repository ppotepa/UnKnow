# The plan of gate.ps1 -Fast: which checks the changed paths call for. Pure functions, no builds: dot-sourced by
# gate.ps1 and by scripts/test-gate-paths.ps1. Reads the folder $Root only to see which crates, tests and manifests exist.

# Names in one fixed order, whatever the culture of the machine.
function Sort-Ordinal([string[]]$Names) {
    $list = [string[]]@($Names)
    [Array]::Sort($list, [StringComparer]::Ordinal)
    $list
}

# Paths of `git status --porcelain=v1 -z --untracked-files=all`: "XY path", a rename or copy followed by its origin.
# Both ends of a rename are paths of the change.
function ConvertFrom-PorcelainZ([string]$Raw) {
    $entries = @($Raw.TrimEnd("`r", "`n") -split "`0" | Where-Object { $_ })
    for ($i = 0; $i -lt $entries.Count; $i++) {
        $e = $entries[$i]
        if ($e.Length -lt 4) { continue }
        $e.Substring(3)
        if ($e[0] -in 'R', 'C' -or $e[1] -in 'R', 'C') { $i++; if ($i -lt $entries.Count) { $entries[$i] } }
    }
}

# Paths of `git diff --name-only -z --no-renames`.
function ConvertFrom-DiffZ([string]$Raw) {
    @($Raw.TrimEnd("`r", "`n") -split "`0" | Where-Object { $_ })
}

# The union of the committed and the local paths: an array on each side of the operator (a single path from a pipeline is
# a string, and string + string concatenates), normalised to forward slashes and deduplicated only after the union, in
# one fixed order. The caller wraps the result in @() (a single path comes back as a string, none as nothing).
function Merge-ChangedPaths([object]$Committed, [object]$Local) {
    $all = @(@($Committed) + @($Local))
    $seen = @{}
    $merged = New-Object System.Collections.Generic.List[string]
    foreach ($p in $all) {
        $n = ("$p" -replace '\\', '/').Trim()
        if ($n -and -not $seen.ContainsKey($n)) { $seen[$n] = $true; $merged.Add($n) }
    }
    Sort-Ordinal $merged.ToArray()
}

# Helper modules of scripts/ that no test_<name>*.py names: the tests that really exercise them. A helper with no entry
# here and no test of its own is reported as UNMAPPED. trace_compare_mcl.py and trace-compare.py have no test today.
$script:HelperTests = @{
    'check_talk_graph.py' = @('test_check_talk.py', 'test_check_talk_run.py')
    'check-talk.py'       = @('test_check_talk.py', 'test_check_talk_run.py')
}

# Crates that read a changed golden file or the UI baseline: the crate named by the file's prefix (golden/<crate>-*.txt),
# else every crate that depends on the golden crate; docs/ui-baseline is read by the app-game tests.
function Get-GoldenCrates([string]$Root, [string]$Name) {
    $best = ''
    foreach ($d in (Get-ChildItem -LiteralPath (Join-Path $Root 'crates') -Directory -ErrorAction SilentlyContinue)) {
        if (($Name -eq $d.Name -or $Name.StartsWith($d.Name + '-')) -and $d.Name.Length -gt $best.Length) { $best = $d.Name }
    }
    if ($best) { return @($best) }
    @(Get-ReverseDependents $Root @('golden'))
}

# The crates that depend, directly or through others, on any of $Seeds (crates/<name>/Cargo.toml names them).
function Get-ReverseDependents([string]$Root, [string[]]$Seeds) {
    $manifests = @{}
    foreach ($m in (Get-ChildItem -LiteralPath (Join-Path $Root 'crates') -Directory -ErrorAction SilentlyContinue | ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -Filter 'Cargo.toml' -File })) {
        $manifests[$m.Directory.Name] = Get-Content -LiteralPath $m.FullName -Raw
    }
    $found = @{}
    foreach ($s in $Seeds) { $found[$s] = $true }
    do {
        $grew = $false
        foreach ($name in @($manifests.Keys)) {
            if ($found.ContainsKey($name)) { continue }
            foreach ($dep in @($found.Keys)) {
                if ($manifests[$name] -match "(?m)^\s*$([regex]::Escape($dep))\s*[=.]") { $found[$name] = $true; $grew = $true; break }
            }
        }
    } while ($grew)
    @(Sort-Ordinal @($found.Keys))
}

# The checks the paths call for, and what they leave unchecked. Python and PowerShell tests of a script are the files
# test_<name>*.py and test-<name>*.ps1 beside it.
function Get-FastPlan([string[]]$Paths, [string]$Root) {
    $crates = @{}; $tools = @{}; $python = @{}; $pwsh = @{}
    $bench = $false; $world = $false; $docs = 0; $outside = 0
    $skipped = New-Object System.Collections.Generic.List[string]
    $unmapped = New-Object System.Collections.Generic.List[string]
    foreach ($p in $Paths) {
        $n = $p -replace '\\', '/'
        if ($n -match '^languages/') {
            foreach ($c in 'grammar', 'lingua', 'town') { $crates[$c] = $true }
            $bench = $true
        } elseif ($n -match '^crates/([^/]+)/') {
            $crates[$matches[1]] = $true
            if ($matches[1] -in 'grammar', 'lingua') { $crates['lingua'] = $true; $crates['town'] = $true; $bench = $true }
        } elseif ($n -match '^golden/([^/]+)$') {
            $stem = $matches[1] -replace '\.[^.]*$', ''
            foreach ($c in (Get-GoldenCrates $Root $stem)) { $crates[$c] = $true }
        } elseif ($n -match '^docs/ui-baseline/') {
            $crates['app-game'] = $true
        } elseif ($n -match '^world/') {
            $world = $true
        } elseif ($n -match '^tools/([^/]+)/') {
            $tools[$matches[1]] = $true
        } elseif ($n -match '^scripts/([^/]+)\.(py|ps1)$') {
            $base = $matches[1]; $ext = $matches[2]
            $dashed = if ($ext -eq 'py') { $base -replace '-', '_' } else { $base }
            $stem = if ($ext -eq 'py') { $dashed -replace '^test_', '' } else { $dashed -replace '^test-', '' }
            $glob = if ($ext -eq 'py') { "test_$stem*.py" } else { "test-$stem*.ps1" }
            $tests = @(Get-ChildItem -LiteralPath (Join-Path $Root 'scripts') -Filter $glob -File -ErrorAction SilentlyContinue)
            # A helper of a family (gate-plan.ps1) runs the tests of the family (test-gate-*.ps1).
            if ($tests.Count -eq 0 -and $ext -eq 'ps1' -and $stem -match '^([^-]+)-') {
                $tests = @(Get-ChildItem -LiteralPath (Join-Path $Root 'scripts') -Filter "test-$($matches[1])-*.ps1" -File -ErrorAction SilentlyContinue)
            }
            $names = @($tests | ForEach-Object { $_.Name })
            if ($script:HelperTests.ContainsKey("$base.$ext")) {
                $names += @($script:HelperTests["$base.$ext"] | Where-Object { Test-Path -LiteralPath (Join-Path $Root "scripts/$_") })
            }
            if ($names.Count -eq 0) { $skipped.Add("scripts/$base.$ext (no local test)"); $unmapped.Add($n) }
            foreach ($t in $names) { if ($t -like '*.py') { $python[$t] = $true } else { $pwsh[$t] = $true } }
        } elseif ($n -match '^docs/|^[^/]+\.md$') {
            $docs++
        } else {
            $outside++
            $unmapped.Add($n)
        }
    }
    if ($world) { foreach ($c in (Get-ReverseDependents $Root @('worldgraph'))) { $crates[$c] = $true } }
    # A deleted crate or tool has no Cargo.toml any more: nothing to test. Both ends of a move are kept when both exist.
    $liveCrates = @(Sort-Ordinal @($crates.Keys | Where-Object { Test-Path -LiteralPath (Join-Path $Root "crates/$_/Cargo.toml") }))
    $liveTools = @(Sort-Ordinal @($tools.Keys | Where-Object { Test-Path -LiteralPath (Join-Path $Root "tools/$_/Cargo.toml") }))
    foreach ($t in (Sort-Ordinal @($tools.Keys | Where-Object { $_ -notin $liveTools }))) { $skipped.Add("tools/$t (no Cargo.toml)") }
    if ($docs -gt 0) { $skipped.Add("$docs documentation paths (nothing to run)") }
    if ($outside -gt 0) { $skipped.Add("$outside other paths outside crates/ (-Full covers the workspace)") }
    [pscustomobject]@{
        Crates = $liveCrates; Bench = $bench; World = $world; Tools = $liveTools
        Python = @(Sort-Ordinal @($python.Keys)); Pwsh = @(Sort-Ordinal @($pwsh.Keys)); Skipped = $skipped.ToArray()
        Unmapped = @(Sort-Ordinal $unmapped.ToArray())
    }
}

# What -Fast says it will run and what it leaves out, one line each.
function Format-FastPlan($Plan) {
    $run = New-Object System.Collections.Generic.List[string]
    if ($Plan.Crates.Count) { $run.Add("cargo test + clippy: $($Plan.Crates -join ' ')" + $(if ($Plan.World) { ' (world data changed: worldgraph and its dependents)' } else { '' })) }
    if ($Plan.Bench) { $run.Add('lingua-bench --check') }
    foreach ($t in $Plan.Tools) { $run.Add("cargo test tools/$t") }
    foreach ($t in $Plan.Python) { $run.Add("python scripts/$t") }
    foreach ($t in $Plan.Pwsh) { $run.Add("pwsh scripts/$t") }
    if ($run.Count -eq 0) { $run.Add('nothing') }
    @($run | ForEach-Object { "   run: $_" }) + @($Plan.Skipped | ForEach-Object { "   not run: $_" }) +
        @($Plan.Unmapped | ForEach-Object { "   UNMAPPED: $_" })
}

# The checks -Full does not contain, so that its result is never read as covering them.
function Get-FullGaps {
    @('talk-tui and the other tools/ tests', 'the Python tests of scripts/', 'the PowerShell tests of scripts/ (test-*.ps1)')
}
