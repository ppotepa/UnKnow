# Settlements' ways of speaking under organic speech: the preregistered experiment (packet K2, wave O10, T40).
# Usage: powershell -File scripts\os-culture.ps1 [-Set development|reserved] [-Days N] [-SkipBuild]
#   development  seeds 201-204: checks that the script works; writes only under D:\Temp\os-k2
#   reserved     seeds 321-332: the result; the summary replaces the block between the markers in
#                docs/organic-speech-culture.md (the preregistration in that doc comes first)
# Unit: one settlement is one generated town (one world seed, living on, organic speech). The driver
# prints no settlement or variant preferences, so everything is read from the speech log: pure
# greeting lines (the greeting forms of the realizer) and item words, per town, on the last day.
# Arms (same binary): base = --will rules --learn off (the default); off = --will net --learn off;
# on = --will net --learn bandit. H1 uses base; H2 compares on with off.
# Builds only into D:\Temp\os-k2 (never C:, never inside the repository).
param(
    [ValidateSet('development', 'reserved')] [string]$Set = 'development',
    [int]$Days = 6,
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\os-k2'
$env:CARGO_TARGET_DIR = $base
$exe = Join-Path $base 'release\uknown-headless.exe'
$doc = Join-Path $repo 'docs\organic-speech-culture.md'
$runs = Join-Path $base "runs-$Set"
$begin = '<!-- os-culture:begin -->'
$end = '<!-- os-culture:end -->'
$seeds = if ($Set -eq 'reserved') { @(321..332) } else { @(201..204) }
$arms = [ordered]@{
    base = @('--will', 'rules', '--learn', 'off')
    off  = @('--will', 'net', '--learn', 'off')
    on   = @('--will', 'net', '--learn', 'bandit')
}
$forms = @('Good morning', 'Good day', 'Good evening', 'Good afternoon', 'Greetings', 'Hello', 'Hey', 'Hi')
$minTown = 5     # greetings on the last day needed for a settlement to count
$minHalf = 3     # greetings on the last day needed for each half of a settlement
$minPairs = 4    # paired seeds needed for a sign-flip test
$alpha = 0.05
$inv = [Globalization.CultureInfo]::InvariantCulture

$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if ($full.StartsWith('C:', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-culture: refusing a target folder on C:'; exit 1 }
if ($full.StartsWith($repoFull, [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-culture: refusing a target folder inside the repository'; exit 1 }
New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo
$clock = [System.Diagnostics.Stopwatch]::StartNew()
$startedUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd HH:mm') + ' UTC'
$commit = [string](& git rev-parse --short HEAD 2>$null | Out-String).Trim()
$dirty = @(& git status --short | Where-Object { $_ -ne '' }).Count

# 1. Build the headless driver once (retried a few times if other work holds the target).
$buildNote = 'build skipped (-SkipBuild, existing binary)'
if (-not $SkipBuild) {
    $attempt = 0
    $buildOk = $false
    while ($true) {
        $null = (& cargo build --release -p app-headless 2>&1 | ForEach-Object { "$_" })
        if ($LASTEXITCODE -eq 0) { $buildOk = $true; break }
        if ($attempt -ge 3) { break }
        $attempt++
        Start-Sleep -Seconds 30
    }
    $buildNote = if ($buildOk) { "build ok after $attempt " + $(if ($attempt -eq 1) { 'retry' } else { 'retries' }) } else { "build FAILED after $attempt retries" }
    Write-Output "os-culture: $buildNote"
    if (-not $buildOk) { exit 1 }
}
if (-not (Test-Path $exe)) { Write-Output "os-culture: missing $exe"; exit 1 }

# 2. One town run: writes the speech log and the run's stdout under $runs.
function Invoke-Town([string]$dir, [int]$seed, [string[]]$flags) {
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $speech = Join-Path $dir 'speech.txt'
    $out = @(& $exe '--seed' "$seed" '--days' "$Days" '--speech' 'organic' '--living' 'on' '--speech-log' $speech @flags 2>&1 | ForEach-Object { "$_" })
    $exit = $LASTEXITCODE
    $out | Set-Content -Encoding utf8 (Join-Path $dir 'stdout.txt')
    [pscustomobject]@{ Exit = $exit; Speech = $speech; Out = $out }
}

# Emitted lines: day index (day 0 starts at 06:00 of START_DAY 60, crates/sim/src/lib.rs and
# app-headless save.rs START), speaker, text.
$gameStart = [int64]60 * 86400 + 6 * 3600
function Read-Emits([string]$path) {
    $list = New-Object System.Collections.Generic.List[object]
    if (-not (Test-Path $path)) { return , $list }
    foreach ($l in [System.IO.File]::ReadLines($path)) {
        $m = [regex]::Match($l, '^emit id=\d+ at=(\d+) speaker=(\S+) .* text="(.*)"$')
        if (-not $m.Success) { continue }
        $list.Add([pscustomobject]@{
            Day = [int][math]::Floor(([int64]$m.Groups[1].Value - $gameStart) / 86400)
            Speaker = $m.Groups[2].Value
            Text = $m.Groups[3].Value
        })
    }
    , $list
}

# A pure greeting line of the realizer: the form, an optional name, the punctuation. Else null.
function Get-Form([string]$text) {
    $m = [regex]::Match($text, '^(Good morning|Good day|Good evening|Good afternoon|Greetings|Hello|Hey|Hi)(, [A-Za-z]+( [A-Za-z]+)*)?[.!]?$')
    if ($m.Success) { $m.Groups[1].Value } else { $null }
}

function New-Dist {
    $h = [ordered]@{}
    foreach ($f in $forms) { $h[$f] = 0 }
    $h
}

function Add-Forms($rows) {
    $h = New-Dist
    foreach ($r in $rows) { if ($r.Form) { $h[$r.Form]++ } }
    $h
}

function Get-N($h) { [int](($h.Values | Measure-Object -Sum).Sum) }

# Total variation distance between two greeting-form distributions (0 to 1), null if one is empty.
function Get-Tvd($a, $b) {
    $na = Get-N $a
    $nb = Get-N $b
    if ($na -eq 0 -or $nb -eq 0) { return $null }
    $s = 0.0
    foreach ($f in $forms) { $s += [math]::Abs($a[$f] / $na - $b[$f] / $nb) }
    0.5 * $s
}

function Fmt($x, [int]$d = 3) {
    if ($null -eq $x) { return 'n/a' }
    ([double]$x).ToString('F' + $d, $inv)
}

# Exact sign-flip test on paired differences. 'greater': one-sided, mean above 0. 'both': two-sided on |mean|.
function Get-FlipP([double[]]$d, [string]$tail) {
    $n = $d.Count
    $obs = ($d | Measure-Object -Average).Average
    $total = [math]::Pow(2, $n)
    $cnt = 0
    for ($mask = 0; $mask -lt $total; $mask++) {
        $sum = 0.0
        for ($i = 0; $i -lt $n; $i++) {
            if ((([int64]$mask -shr $i) -band 1) -eq 1) { $sum -= $d[$i] } else { $sum += $d[$i] }
        }
        $mean = $sum / $n
        if ($tail -eq 'greater') {
            if ($mean -ge ($obs - 1e-12)) { $cnt++ }
        } elseif ([math]::Abs($mean) -ge ([math]::Abs($obs) - 1e-12)) { $cnt++ }
    }
    $cnt / $total
}

# 3. Runs: every arm on every seed.
$towns = @{}     # "arm|seed" -> rows of the last day, with the form and half fields
$perTown = New-Object System.Collections.Generic.List[string]
$perTown.Add('| Arm | Seed | Exit | Greetings per day (days 0..last) | Last day: greetings | Last day: even / odd speakers | Last day: wheat / flour | Last day: wood / timber |')
$perTown.Add('|---|---|---|---|---|---|---|---|')
$last = $Days - 1
foreach ($seed in $seeds) {
    foreach ($arm in $arms.Keys) {
        $r = Invoke-Town (Join-Path $runs "$arm\s$seed") $seed $arms[$arm]
        $emits = Read-Emits $r.Speech
        $rows = @($emits | ForEach-Object {
            [pscustomobject]@{ Day = $_.Day; Speaker = $_.Speaker; Form = (Get-Form $_.Text); Text = $_.Text }
        })
        $lastRows = @($rows | Where-Object { $_.Day -eq $last })
        $perDay = @(0..$last | ForEach-Object { $d = $_; @($rows | Where-Object { $_.Day -eq $d -and $_.Form }).Count })
        $even = @($lastRows | Where-Object { $_.Form -and ([int]($_.Speaker.TrimStart('p')) % 2 -eq 0) })
        $odd = @($lastRows | Where-Object { $_.Form -and ([int]($_.Speaker.TrimStart('p')) % 2 -eq 1) })
        $wheat = @($lastRows | Where-Object { $_.Text -match '\bwheat\b' }).Count
        $flour = @($lastRows | Where-Object { $_.Text -match '\bflour\b' }).Count
        $wood = @($lastRows | Where-Object { $_.Text -match '\bwood\b' }).Count
        $timber = @($lastRows | Where-Object { $_.Text -match '\btimber\b' }).Count
        $towns["$arm|$seed"] = [pscustomobject]@{
            Dist = (Add-Forms $lastRows); Even = (Add-Forms $even); Odd = (Add-Forms $odd)
            Items = "$wheat / $flour"; Wood = "$wood / $timber"; Emits = $emits.Count; PerDay = $perDay
        }
        $t = $towns["$arm|$seed"]
        $perTown.Add(('| {0} | {1} | {2} | {3} | {4} | {5} / {6} | {7} | {8} |' -f $arm, $seed, $r.Exit, ($perDay -join ', '), (Get-N $t.Dist), (Get-N $t.Even), (Get-N $t.Odd), $t.Items, $t.Wood))
        Write-Output ("os-culture: {0} seed {1} done at {2:N0} s ({3} greetings on day {4})" -f $arm, $seed, $clock.Elapsed.TotalSeconds, (Get-N $t.Dist), $last)
    }
}
New-Item -ItemType Directory -Force -Path $runs | Out-Null
Set-Content -Encoding utf8 (Join-Path $runs 'per-town.md') $perTown

# 4. Statistics per arm. A settlement counts if it has at least $minTown greetings on the last day.
# between(s) = mean TVD from settlement s to the other counted settlements of the arm;
# within(s)  = TVD between its even-numbered and odd-numbered speakers (both at least $minHalf).
function Get-Arm([string]$arm) {
    $inc = @($seeds | Where-Object { (Get-N $towns["$arm|$_"].Dist) -ge $minTown })
    $between = @{}
    $within = @{}
    foreach ($s in $inc) {
        $others = @($inc | Where-Object { $_ -ne $s })
        $vals = @($others | ForEach-Object { Get-Tvd $towns["$arm|$s"].Dist $towns["$arm|$_"].Dist } | Where-Object { $null -ne $_ })
        if ($vals.Count -gt 0) { $between[$s] = ($vals | Measure-Object -Average).Average }
        $t = $towns["$arm|$s"]
        if ((Get-N $t.Even) -ge $minHalf -and (Get-N $t.Odd) -ge $minHalf) { $within[$s] = Get-Tvd $t.Even $t.Odd }
    }
    $pairVals = New-Object System.Collections.Generic.List[double]
    for ($i = 0; $i -lt $inc.Count; $i++) {
        for ($j = $i + 1; $j -lt $inc.Count; $j++) {
            $v = Get-Tvd $towns["$arm|$($inc[$i])"].Dist $towns["$arm|$($inc[$j])"].Dist
            if ($null -ne $v) { $pairVals.Add($v) }
        }
    }
    [pscustomobject]@{
        Included = $inc; Between = $between; Within = $within
        PairMean = if ($pairVals.Count -gt 0) { ($pairVals | Measure-Object -Average).Average } else { $null }
        Pairs = $pairVals.Count
    }
}

$stat = @{}
foreach ($arm in $arms.Keys) { $stat[$arm] = Get-Arm $arm }

# H1 (base arm): between(s) - within(s) > 0 across settlements with both values; one-sided sign flip.
$b = $stat['base']
$h1Seeds = @($b.Included | Where-Object { $b.Between.ContainsKey($_) -and $b.Within.ContainsKey($_) })
$h1Diff = @($h1Seeds | ForEach-Object { $b.Between[$_] - $b.Within[$_] })
$h1Verdict = if ($h1Seeds.Count -lt $minPairs) { "not measurable ($($h1Seeds.Count) settlements with both distances)" }
    else {
        $m = ($h1Diff | Measure-Object -Average).Average
        $p = Get-FlipP ([double[]]$h1Diff) 'greater'
        if ($m -gt 0 -and $p -lt $alpha) { "supported (mean between minus within $(Fmt $m), sign-flip p $(Fmt $p 4), n $($h1Seeds.Count))" }
        else { "not supported (mean between minus within $(Fmt $m), sign-flip p $(Fmt $p 4), n $($h1Seeds.Count))" }
    }

# H2: on minus off, per settlement (between-settlement distance of each settlement in each arm), two-sided.
$on = $stat['on']
$off = $stat['off']
$h2Seeds = @($seeds | Where-Object { $on.Between.ContainsKey($_) -and $off.Between.ContainsKey($_) })
$h2Diff = @($h2Seeds | ForEach-Object { $on.Between[$_] - $off.Between[$_] })
$h2Verdict = if ($h2Seeds.Count -lt $minPairs) { "not measurable ($($h2Seeds.Count) paired settlements)" }
    else {
        $m = ($h2Diff | Measure-Object -Average).Average
        $p = Get-FlipP ([double[]]$h2Diff) 'both'
        if ($p -lt $alpha) { "supported: the arms differ (mean on minus off $(Fmt $m), two-sided sign-flip p $(Fmt $p 4), n $($h2Seeds.Count))" }
        else { "not supported: no difference (mean on minus off $(Fmt $m), two-sided sign-flip p $(Fmt $p 4), n $($h2Seeds.Count))" }
    }

# 5. Summary.
$summary = New-Object System.Collections.Generic.List[string]
$summary.Add('| Arm | Settlements counted | Mean TVD between settlements (pairs) | Mean between(s) | Mean within(s) | Settlements with both halves |')
$summary.Add('|---|---|---|---|---|---|')
foreach ($arm in $arms.Keys) {
    $a = $stat[$arm]
    $bw = if ($a.Between.Count) { Fmt (($a.Between.Values | Measure-Object -Average).Average) } else { 'n/a' }
    $wi = if ($a.Within.Count) { Fmt (($a.Within.Values | Measure-Object -Average).Average) } else { 'n/a' }
    $summary.Add("| $arm | $($a.Included.Count) of $($seeds.Count) | $(Fmt $a.PairMean) (over $($a.Pairs) pairs) | $bw | $wi | $($a.Within.Count) |")
}
$runNote = "Run $startedUtc at commit $commit with $dirty changed paths in the tree; $buildNote; set $Set, seeds $($seeds[0])-$($seeds[-1]) ($($seeds.Count) seeds); $Days days; last day $last; $([math]::Round($clock.Elapsed.TotalMinutes, 1).ToString($inv)) minutes wall time."
$block = New-Object System.Collections.Generic.List[string]
$block.Add($begin)
$block.Add('')
$block.Add($runNote)
$block.Add('')
$block.AddRange([string[]]$summary)
$block.Add('')
$block.Add("- **H1** (between-settlement distance exceeds within-settlement distance, base arm): **$h1Verdict**.")
$block.Add("- **H2** (learning on against off, between-settlement distance, two-sided): **$h2Verdict**.")
$block.Add('')
$block.Add('Per-town numbers: the run folder under D:\Temp\os-k2 (per-town.md, runs-<set>).')
$block.Add('')
$block.Add($end)
$text = $block -join "`n"
Set-Content -Encoding utf8 (Join-Path $runs 'summary.md') $text
Write-Output $text

if ($Set -eq 'reserved') {
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    $doctext = [System.IO.File]::ReadAllText($doc)
    $pattern = [regex]::Escape($begin) + '[\s\S]*?' + [regex]::Escape($end)
    if ($doctext -match $pattern) {
        $new = [regex]::Replace($doctext, $pattern, { param($m) $text }, 1)
        [System.IO.File]::WriteAllText($doc, $new, $utf8)
        Write-Output "os-culture: wrote the reserved summary into $doc"
    } else {
        Write-Output "os-culture: markers not found in $doc; summary not written"
    }
}
Write-Output ("os-culture: finished in {0:N1} minutes" -f $clock.Elapsed.TotalMinutes)
