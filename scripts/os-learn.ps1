# Adaptive, frozen and rules residents: the preregistered comparison (packet L3, wave O06).
# Usage: powershell -File scripts\os-learn.ps1 [-Set development|reserved] [-SkipBuild]
#   development  seeds 201-204: checks that the script works; writes only under D:\Temp\os-l4
#   reserved     seeds 301-316: the result; the summary replaces the block between the markers in
#                docs/organic-speech-learning.md (the preregistration in that doc comes first)
# Arms (same binary, same common options): rules = --will rules; frozen = --will net --learn off;
# adaptive = --will net --learn bandit. Slices: the Missing Flour fixture (--fixture flour-no-player,
# 2 days) for H2 and H3, and a generated town (6 days) for context. Prediction Brier and calibration
# bins: since packet L4 the driver writes each resolved prediction with `--predict-log`, and H1 is
# read from its `pred-day` lines of the town slice (6 days, adaptive arm).
# Builds only into D:\Temp\os-l4 (never C:, never inside the repository); a build broken by other
# workers is retried after one minute, up to ten times.
param(
    [ValidateSet('development', 'reserved')] [string]$Set = 'development',
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\os-l4'
$env:CARGO_TARGET_DIR = $base
$exe = Join-Path $base 'release\uknown-headless.exe'
$doc = Join-Path $repo 'docs\organic-speech-learning.md'
$runs = Join-Path $base "runs-$Set"
$begin = '<!-- os-learn:begin -->'
$end = '<!-- os-learn:end -->'
$townDays = 6
$flourDays = 2
$window = 600      # seconds: a request is answered usefully if a hand-over follows within this
$marginSecs = 60   # H3: the adaptive mean time to meet may exceed the rules mean by this much
$seeds = if ($Set -eq 'reserved') { @(301..316) } else { @(201..204) }
$arms = [ordered]@{
    rules    = @('--will', 'rules')
    frozen   = @('--will', 'net', '--learn', 'off')
    adaptive = @('--will', 'net', '--learn', 'bandit')
}
$inv = [Globalization.CultureInfo]::InvariantCulture

$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if ($full.StartsWith('C:', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-learn: refusing a target folder on C:'; exit 1 }
if ($full.StartsWith($repoFull, [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-learn: refusing a target folder inside the repository'; exit 1 }
New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo
$clock = [System.Diagnostics.Stopwatch]::StartNew()
$startedUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd HH:mm') + ' UTC'
$commit = [string](& git rev-parse --short HEAD 2>$null | Out-String).Trim()
$dirty = @(& git status --short | Where-Object { $_ -ne '' }).Count

# 1. Build the headless driver once.
$buildNote = 'build skipped (-SkipBuild, existing binary)'
if (-not $SkipBuild) {
    $attempt = 0
    $buildOk = $false
    while ($true) {
        $null = (& cargo build --release -p app-headless 2>&1 | ForEach-Object { "$_" })
        if ($LASTEXITCODE -eq 0) { $buildOk = $true; break }
        if ($attempt -ge 10) { break }
        $attempt++
        Start-Sleep -Seconds 60
    }
    $buildNote = if ($buildOk) { "build ok after $attempt " + $(if ($attempt -eq 1) { 'retry' } else { 'retries' }) } else { "build FAILED after $attempt retries" }
    Write-Output "os-learn: $buildNote"
    if (-not $buildOk) { exit 1 }
}
if (-not (Test-Path $exe)) { Write-Output "os-learn: missing $exe"; exit 1 }

# 2. Helpers.
function Invoke-Headless([string]$dir, [string[]]$flags) {
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $speechPath = Join-Path $dir 'speech.txt'
    $predictPath = Join-Path $dir 'predict.txt'
    $out = @(& $exe @flags '--speech' 'organic' '--living' 'on' '--speech-log' $speechPath '--predict-log' $predictPath '--speech-metrics' 2>&1 | ForEach-Object { "$_" })
    $exit = $LASTEXITCODE
    $out | Set-Content -Encoding utf8 (Join-Path $dir 'stdout.txt')
    [pscustomobject]@{ Exit = $exit; Out = $out; Speech = $speechPath; Predict = $predictPath }
}

function Get-At([string]$line) {
    $m = [regex]::Match($line, ' at=(\d+) ')
    if ($m.Success) { [int64]$m.Groups[1].Value } else { $null }
}

function Get-StateHash([string[]]$out) {
    $line = [string](@($out | Where-Object { $_ -match '^state hash ' }) | Select-Object -First 1)
    if ($line -match '^state hash ([0-9a-f]+)') { $Matches[1] } else { '' }
}

function Get-Reconcile([string[]]$out) {
    $line = [string](@($out | Where-Object { $_ -match '^living: reconcile ' }) | Select-Object -First 1)
    if ($line) { ($line -replace '^living: reconcile ', '').Trim() } else { 'not printed' }
}

# The flour slice: keeper p0 asks for wheat or flour; farmer p1 hands over to p0.
function Get-FlourMeasures([string]$speechPath) {
    $emits = @(Get-Content -Encoding utf8 $speechPath -ErrorAction SilentlyContinue | Where-Object { $_ -match '^emit id=' })
    $reqs = @($emits | Where-Object { $_ -match 'speaker=p0 .*text="Can you bring me some (wheat|flour)' } | ForEach-Object { Get-At $_ } | Where-Object { $null -ne $_ })
    $hands = @($emits | Where-Object { $_ -match 'speaker=p1 target=p0 .*text="Here you are\.' } | ForEach-Object { Get-At $_ } | Where-Object { $null -ne $_ })
    $answered = 0
    foreach ($r in $reqs) {
        if (@($hands | Where-Object { $_ -ge $r -and $_ -le ($r + $window) }).Count -gt 0) { $answered++ }
    }
    $share = if ($reqs.Count -gt 0) { $answered / $reqs.Count } else { $null }
    $met = $null
    $secs = $null
    if ($reqs.Count -gt 0) {
        $first = $reqs[0]
        $after = @($hands | Where-Object { $_ -ge $first })
        $met = $after.Count -gt 0
        if ($met) { $secs = $after[0] - $first }
    }
    [pscustomobject]@{ Requests = $reqs.Count; Answered = $answered; Share = $share; Met = $met; Secs = $secs; Emissions = $emits.Count }
}

# The town slice: the speech metrics the driver prints.
function Get-TownMeasures([string[]]$out) {
    $h = @{}
    foreach ($l in @($out | Where-Object { $_ -match '^speech-metrics ' })) {
        foreach ($m in [regex]::Matches($l, '(\w+)=(\S+)')) { $h[$m.Groups[1].Value] = $m.Groups[2].Value }
    }
    $h
}

function Get-Stat($xs) {
    $v = @($xs | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    if ($v.Count -eq 0) { return [pscustomobject]@{ N = 0; Mean = $null; Min = $null; Max = $null; Sd = $null } }
    $m = ($v | Measure-Object -Average).Average
    $sd = $null
    if ($v.Count -gt 1) {
        $ss = 0.0
        foreach ($x in $v) { $ss += ($x - $m) * ($x - $m) }
        $sd = [math]::Sqrt($ss / ($v.Count - 1))
    }
    [pscustomobject]@{ N = $v.Count; Mean = $m; Min = ($v | Measure-Object -Minimum).Minimum; Max = ($v | Measure-Object -Maximum).Maximum; Sd = $sd }
}

function Fmt($x, [int]$d = 1) {
    if ($null -eq $x) { return 'n/a' }
    ([double]$x).ToString('F' + $d, $inv)
}

function Pct($x) {
    if ($null -eq $x) { return 'n/a' }
    (100 * [double]$x).ToString('F1', $inv) + ' %'
}

function Spread($s, [bool]$pct = $false) {
    if ($s.N -eq 0) { return 'n/a (0 seeds)' }
    $f = if ($pct) { { param($v) Pct $v } } else { { param($v) Fmt $v } }
    $sd = if ($null -eq $s.Sd) { 'n/a' } else { & $f $s.Sd }
    "{0} (range {1} to {2}, sd {3}, n {4})" -f (& $f $s.Mean), (& $f $s.Min), (& $f $s.Max), $sd, $s.N
}

# 3. Runs. Each arm on each seed, flour and town.
$rows = New-Object System.Collections.Generic.List[object]
$brierDays = New-Object System.Collections.Generic.List[object]
foreach ($seed in $seeds) {
    foreach ($arm in $arms.Keys) {
        $flags = @('--fixture', 'flour-no-player', '--seed', "$seed", '--days', "$flourDays") + $arms[$arm]
        $r = Invoke-Headless (Join-Path $runs "flour\$arm\s$seed") $flags
        $f = Get-FlourMeasures $r.Speech
        $rows.Add([pscustomobject]@{
            Slice = 'flour'; Arm = $arm; Seed = $seed; Exit = $r.Exit
            Requests = $f.Requests; Answered = $f.Answered; Share = $f.Share; Met = $f.Met; Secs = $f.Secs
            Emissions = $f.Emissions; Reconcile = (Get-Reconcile $r.Out); State = (Get-StateHash $r.Out)
            Lines = $null; NoMotive = $null; WithMotive = $null; ChatAnswered = $null
        })

        $flags = @('--seed', "$seed", '--days', "$townDays") + $arms[$arm]
        $r = Invoke-Headless (Join-Path $runs "town\$arm\s$seed") $flags
        $t = Get-TownMeasures $r.Out
        if ($arm -eq 'adaptive') {
            foreach ($pl in @(Get-Content -Encoding utf8 $r.Predict -ErrorAction SilentlyContinue | Where-Object { $_ -match '^pred-day ' })) {
                if ($pl -match 'day=(\d+) n=(\d+) mean_brier=([0-9.]+)') { $brierDays.Add([pscustomobject]@{ Seed = $seed; Day = [int]$Matches[1]; N = [int]$Matches[2]; Mean = [double]::Parse($Matches[3], $inv) }) }
            }
        }
        $rows.Add([pscustomobject]@{
            Slice = 'town'; Arm = $arm; Seed = $seed; Exit = $r.Exit
            Requests = $null; Answered = $null; Share = $null; Met = $null; Secs = $null
            Emissions = $null; Reconcile = (Get-Reconcile $r.Out); State = (Get-StateHash $r.Out)
            Lines = $t['lines_per_resident_day_mean_pm']; NoMotive = $t['no_motive_pm']
            WithMotive = $t['motive_share_pm']; ChatAnswered = $t['answered_content_pm']
        })
        Write-Output ("os-learn: {0} {1} seed {2} done at {3:N0} s" -f 'pair', $arm, $seed, $clock.Elapsed.TotalSeconds)
    }
}

# 4. Determinism (T35): the first seed's adaptive runs twice more; the hashes must match.
$d1 = $seeds[0]
$detFlour = Invoke-Headless (Join-Path $runs "det\flour") (@('--fixture', 'flour-no-player', '--seed', "$d1", '--days', "$flourDays") + $arms['adaptive'])
$ref = $rows | Where-Object { $_.Slice -eq 'flour' -and $_.Arm -eq 'adaptive' -and $_.Seed -eq $d1 } | Select-Object -First 1
$detOk = (($detFlour.Out | Out-String).Length -gt 0) -and ((Get-StateHash $detFlour.Out) -eq $ref.State)
$detSpeech = [System.IO.File]::ReadAllText((Join-Path $runs "flour\adaptive\s$d1\speech.txt")) -ceq [System.IO.File]::ReadAllText($detFlour.Speech)
$det = if ($detOk -and $detSpeech) { 'identical' } else { 'DIFFERENT' }

# 5. Per-seed table, saved with the runs.
$perSeed = New-Object System.Collections.Generic.List[string]
$perSeed.Add('| Slice | Arm | Seed | Exit | Requests | Answered | Share | Met | Seconds to meet | Emissions | Reconcile | Lines/resident/day (pm) | No motive (pm) | State hash |')
$perSeed.Add('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
foreach ($x in $rows) {
    $perSeed.Add(('| {0} | {1} | {2} | {3} | {4} | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} | `{13}` |' -f $x.Slice, $x.Arm, $x.Seed, $x.Exit, $x.Requests, $x.Answered, (Pct $x.Share), $x.Met, (Fmt $x.Secs 0), $x.Emissions, $x.Reconcile, $x.Lines, $x.NoMotive, $x.State))
}
New-Item -ItemType Directory -Force -Path $runs | Out-Null
Set-Content -Encoding utf8 (Join-Path $runs 'per-seed.md') $perSeed

# 6. Summary per arm and the preregistered decisions.
$summary = New-Object System.Collections.Generic.List[string]
$flourRows = @($rows | Where-Object { $_.Slice -eq 'flour' })
$townRows = @($rows | Where-Object { $_.Slice -eq 'town' })

$summary.Add('| Arm | Requests per seed | Share answered (per seed, seeds with a request) | Need met (seeds) | Seconds to meet (met seeds) | Town: lines per resident-day (pm) | Town: no motive (pm) | Town: with motive (pm) |')
$summary.Add('|---|---|---|---|---|---|---|---|')
$armStats = @{}
foreach ($arm in $arms.Keys) {
    $fr = @($flourRows | Where-Object { $_.Arm -eq $arm })
    $tr = @($townRows | Where-Object { $_.Arm -eq $arm })
    $req = Get-Stat ($fr | ForEach-Object { $_.Requests })
    $share = Get-Stat ($fr | ForEach-Object { $_.Share })
    $metN = @($fr | Where-Object { $_.Met -eq $true }).Count
    $secs = Get-Stat ($fr | ForEach-Object { $_.Secs })
    $armStats[$arm] = [pscustomobject]@{ Share = $share; Met = $metN; Seeds = $fr.Count; Secs = $secs }
    $summary.Add(('| {0} | {1} | {2} | {3} of {4} | {5} | {6} | {7} | {8} |' -f $arm, (Spread $req), (Spread $share $true), $metN, $fr.Count, (Spread $secs), (Spread (Get-Stat ($tr | ForEach-Object { $_.Lines }))), (Spread (Get-Stat ($tr | ForEach-Object { $_.NoMotive }))), (Spread (Get-Stat ($tr | ForEach-Object { $_.WithMotive })))))
}

# H2: paired by seed, adaptive minus frozen, over seeds where both arms have a request.
$pairs = @()
foreach ($seed in $seeds) {
    $a = $flourRows | Where-Object { $_.Arm -eq 'adaptive' -and $_.Seed -eq $seed } | Select-Object -First 1
    $fz = $flourRows | Where-Object { $_.Arm -eq 'frozen' -and $_.Seed -eq $seed } | Select-Object -First 1
    if ($null -ne $a.Share -and $null -ne $fz.Share) { $pairs += ($a.Share - $fz.Share) }
}
$pos = @($pairs | Where-Object { $_ -gt 0 }).Count
$neg = @($pairs | Where-Object { $_ -lt 0 }).Count
$h2Mean = $armStats['adaptive'].Share.Mean
$h2Fz = $armStats['frozen'].Share.Mean
$h2 = if ($pairs.Count -eq 0 -or $null -eq $h2Mean -or $null -eq $h2Fz) { 'not measurable (no seed with a request in both arms)' }
    elseif ($h2Mean -gt $h2Fz -and $pos -gt $neg) { 'supported' }
    elseif ($h2Mean -eq $h2Fz) { 'not supported (no difference)' }
    else { 'not supported' }

# H3: adaptive no worse than rules: need met at least as often, and mean time to meet within the margin.
$rMet = $armStats['rules'].Met
$aMet = $armStats['adaptive'].Met
$rSecs = $armStats['rules'].Secs.Mean
$aSecs = $armStats['adaptive'].Secs.Mean
$h3 = if ($rMet -eq 0 -or $aMet -eq 0 -or $null -eq $rSecs -or $null -eq $aSecs) { 'not measurable (no seed meets the need in one arm)' }
    elseif (($aMet -ge $rMet) -and ($aSecs -le ($rSecs + $marginSecs))) { 'supported (no worse)' }
    else { 'not supported (adaptive worse)' }

# H1: prequential Brier of the adaptive arm's own labels, days 1-3 against days 4-6 (town slice),
# pooled over seeds and weighted by the number of labels each day scored.
function Get-Window($lo, $hi) {
    $d = @($brierDays | Where-Object { $_.Day -ge $lo -and $_.Day -le $hi -and $_.N -gt 0 })
    $n = ($d | Measure-Object -Property N -Sum).Sum
    if (-not $n) { return [pscustomobject]@{ N = 0; Mean = $null } }
    $sum = 0.0
    foreach ($x in $d) { $sum += $x.Mean * $x.N }
    [pscustomobject]@{ N = $n; Mean = $sum / $n }
}
$w1 = Get-Window 1 3
$w2 = Get-Window 4 6
$h1 = if ($w1.N -eq 0 -or $w2.N -eq 0) { "not measurable (labels days 1-3: $($w1.N), days 4-6: $($w2.N))" }
    elseif ($w2.Mean -lt $w1.Mean) { "supported (days 4-6 $(Fmt $w2.Mean 4) below days 1-3 $(Fmt $w1.Mean 4); labels $($w2.N) and $($w1.N))" }
    else { "not supported (days 4-6 $(Fmt $w2.Mean 4), days 1-3 $(Fmt $w1.Mean 4); labels $($w2.N) and $($w1.N))" }

$runNote = "Run $startedUtc at commit $commit with $dirty changed paths in the tree; $buildNote; set $Set, seeds $($seeds[0])-$($seeds[-1]) ($($seeds.Count) seeds); $([math]::Round($clock.Elapsed.TotalMinutes, 1).ToString($inv)) minutes wall time."
$verdicts = New-Object System.Collections.Generic.List[string]
$verdicts.Add("- **H1** (Brier falls from days 1-3 to days 4-6): **$h1**.")
$verdicts.Add("- **H2** (adaptive share answered above frozen): adaptive $(Pct $h2Mean), frozen $(Pct $h2Fz); paired per seed adaptive above frozen on $pos seeds, below on $neg; **$h2**.")
$verdicts.Add("- **H3** (adaptive no worse than rules): need met adaptive $aMet of $($armStats['adaptive'].Seeds), rules $rMet of $($armStats['rules'].Seeds); mean seconds to meet adaptive $(Fmt $aSecs 0), rules $(Fmt $rSecs 0) (margin $marginSecs s); **$h3**.")
$verdicts.Add("- Determinism (T35): the first seed's adaptive flour run repeated: **$det** (state $(Get-StateHash $detFlour.Out), speech file compared).")
$verdicts.Add("- Not measured: calibration bins, Brier per head (the prediction log has the lines; this script does not bin them), the head ablation in a relevant and an irrelevant fixture (T39).")

$block = New-Object System.Collections.Generic.List[string]
$block.Add($begin)
$block.Add('')
$block.Add($runNote)
$block.Add('')
$block.Add('Flour slice (2 days) and generated town slice (6 days), per arm, mean with range, sd and n:')
$block.Add('')
$block.AddRange([string[]]$summary)
$block.Add('')
$block.AddRange([string[]]$verdicts)
$block.Add('')
$block.Add('Per-seed numbers: the run folder under D:\Temp\os-l4 (per-seed.md).')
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
        Write-Output "os-learn: wrote the reserved summary into $doc"
    } else {
        Write-Output "os-learn: markers not found in $doc; summary not written"
    }
}
Write-Output ("os-learn: finished in {0:N1} minutes" -f $clock.Elapsed.TotalMinutes)
