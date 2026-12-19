<#
 same_run: shows that two builds of the headless run do the same things, without comparing a single hash
 (docs/lingua.md 13.9, section 3). Written for packet 4L1, where every state hash moves once.
   same_run.ps1 -Old <exe|repo> -New <exe|repo> [-OldTarget DIR] [-NewTarget DIR] [-Days 30] [-Seeds 1,2,3,4,5] [-Work DIR] [-Sequential] [-ExactState]
 -Old and -New are each a built uknown-headless.exe, or a repository directory that is built here
 (cargo build --release -p app-headless) into -OldTarget / -NewTarget (CARGO_TARGET_DIR; on D:, outside the
 repository, with 3 GB free). Give a built exe of a commit to compare an older commit.
 Each seed runs with --living on --speech organic --speech-metrics --log FILE --events FILE, and four streams are
 compared row by row, every run of 16 hex digits cut out (state hash, world hash, build id, END hash):
   events    one row for each happening of the simulation (--events)
   said      the lines said and heard, speaker and words (--events PATH.said)
   chronicle the --log file, every word and number
   measure   the standard output: the daily rows, the living line, the speech measures (a superset of the
             gate -Measure table, whose hash column is among the cut)
 For each stream and seed it prints equal (with the row count) or the first differing row, with its day, and both rows.
 -Sequential runs one seed at a time. -ExactState also compares world and final state hashes and checks event coverage.
 Exit codes: 0 all equal; 1 something differs; 2 bad use or a failed run.
#>
param(
    [Parameter(Mandatory = $true)][string]$Old,
    [Parameter(Mandatory = $true)][string]$New,
    [string]$OldTarget = '',
    [string]$NewTarget = '',
    [ValidateRange(1, 10000)][int]$Days = 30,
    [int[]]$Seeds = @(1, 2, 3, 4, 5),
    [string]$Work = '',
    [switch]$Sequential,
    [switch]$ExactState
)
$ErrorActionPreference = 'Stop'
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
function Say([string]$Text) { [Console]::Out.WriteLine($Text) }
function Stop-BadUse([string]$Text) { Say "same_run: FAILED ($Text)"; exit 2 }

function Test-Target([string]$Dir) {
    $full = [IO.Path]::GetFullPath($Dir)
    if ($full.Substring(0, 1) -ieq 'C') { Stop-BadUse "'$full' is on C:; use a folder on D:" }
    if ($full.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { Stop-BadUse "'$full' is inside the repository" }
    $drive = Get-PSDrive $full.Substring(0, 1) -ErrorAction SilentlyContinue
    if ($drive -and $drive.Free -lt 3GB) { Stop-BadUse "'$full' is on a drive with less than 3 GB free" }
    return $full
}

# The exe of a side: given, or built from a repository directory.
function Get-Exe([string]$What, [string]$Target, [string]$Side) {
    if (Test-Path -LiteralPath $What -PathType Leaf) { return (Resolve-Path -LiteralPath $What).ProviderPath }
    if (-not (Test-Path -LiteralPath (Join-Path $What 'Cargo.toml') -PathType Leaf)) { Stop-BadUse "-$Side '$What' is neither an exe nor a repository directory" }
    if (-not $Target) { Stop-BadUse "-$Side is a directory: give -${Side}Target (a folder on D:)" }
    $dir = Test-Target $Target
    $env:CARGO_TARGET_DIR = $dir
    Say "-- build $Side ($What) into $dir"
    Push-Location -LiteralPath $What
    try { & cargo build --release -p app-headless 2>&1 | ForEach-Object { $_.ToString() } | Where-Object { $_ -match '^(error|warning: unused)|^\s*-->|Finished' } | ForEach-Object { Say $_ } }
    finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { Stop-BadUse "the $Side build failed" }
    $exe = Join-Path $dir 'release\uknown-headless.exe'
    if (-not (Test-Path -LiteralPath $exe)) { Stop-BadUse "no binary at $exe" }
    return $exe
}

$oldExe = Get-Exe $Old $OldTarget 'Old'
$newExe = Get-Exe $New $NewTarget 'New'
if (-not $Work) {
    $base = if ($NewTarget) { $NewTarget } elseif ($OldTarget) { $OldTarget } else { Split-Path -Parent $newExe }
    $Work = Join-Path (Test-Target $base) ('same-run-' + (Get-Date -Format 'HHmmss'))
}
$Work = Test-Target $Work
New-Item -ItemType Directory -Force -Path $Work | Out-Null

# One side's runs, in parallel; files <Work>/<side>-<seed>.{out,log,ev,ev.said}.
function Invoke-Side([string]$Side, [string]$Exe) {
    $parallelism = if ($Sequential) { 1 } else { 5 }
    $failed = $Seeds | ForEach-Object -Parallel {
        $p = Join-Path $using:Work "$using:Side-$_"
        foreach ($x in '.out', '.log', '.ev', '.ev.said') { Remove-Item -LiteralPath ($p + $x) -ErrorAction SilentlyContinue }
        & $using:Exe --seed $_ --days $using:Days --living on --speech organic --speech-metrics --log ($p + '.log') --events ($p + '.ev') 2>&1 |
            ForEach-Object { $_.ToString() } | Set-Content -LiteralPath ($p + '.out') -Encoding utf8
        if ($LASTEXITCODE -ne 0) { "seed ${_}: exit $LASTEXITCODE" }
    } -ThrottleLimit $parallelism
    if ($failed) { Stop-BadUse "$Side run failed: $($failed -join '; ')" }
}
Say "same_run: $Days days, seeds $($Seeds -join ','), old $oldExe, new $newExe, files in $Work"
Invoke-Side 'old' $oldExe
Invoke-Side 'new' $newExe

$hex = [regex]'(?<![0-9A-Za-z])[0-9a-f]{16}(?![0-9A-Za-z])'
function Read-Rows([string]$Path, [string]$Stream) {
    if ($ExactState -and $Stream -in 'events', 'said') { return [IO.File]::ReadAllLines($Path) }
    return @([IO.File]::ReadAllLines($Path) | ForEach-Object { $hex.Replace($_, '#') })
}

# The day a row belongs to, or '?'.
function Get-Day([string]$Stream, [string]$Row) {
    switch ($Stream) {
        'events' { if ($Row -match '^E (\d+) ') { return $matches[1] } }
        'said' { if ($Row -match ' at=(\d+) ') { return [string][math]::Floor([long]$matches[1] / 86400) } }
        'chronicle' { if ($Row -match '^#\d+ d(\d+) ') { return $matches[1] } }
        'measure' { if ($Row -match '^\s*(\d+)\s') { return $matches[1] } }
    }
    return '?'
}

$streams = [ordered]@{ events = '.ev'; said = '.ev.said'; chronicle = '.log'; measure = '.out' }
$differs = 0
if ($ExactState) {
    foreach ($seed in $Seeds) {
        $oldRows = [IO.File]::ReadAllLines((Join-Path $Work "old-$seed.out"))
        $newRows = [IO.File]::ReadAllLines((Join-Path $Work "new-$seed.out"))
        foreach ($pattern in '^world .* hash ([0-9a-f]{16})$', '^state hash ([0-9a-f]{16})$') {
            $a = @($oldRows | Select-String -Pattern $pattern)
            $b = @($newRows | Select-String -Pattern $pattern)
            if ($a.Count -ne 1 -or $b.Count -ne 1 -or $a[0].Matches[0].Groups[1].Value -cne $b[0].Matches[0].Groups[1].Value) {
                $differs++
                Say "seed $seed digest missing or different for $pattern"
            } else {
                Say "seed $seed digest equal: $($a[0].Line)"
            }
        }
        $events = [IO.File]::ReadAllLines((Join-Path $Work "old-$seed.ev"))
        $seconds = $events | Select-String -Pattern '^E \d+ (\d+) ' | ForEach-Object { $_.Matches[0].Groups[1].Value }
        if (-not ($events -match '^E \d+ \d+ DayTurned ') -or -not ($events -match '^E \d+ \d+ Arrived ') -or
            -not ($seconds | Group-Object -NoElement | Where-Object Count -gt 1 | Select-Object -First 1)) {
            $differs++
            Say "seed $seed lacks a midnight, an arrival or a same-second event group"
        }
    }
}
foreach ($seed in $Seeds) {
    foreach ($name in $streams.Keys) {
        $a = @(Read-Rows (Join-Path $Work "old-$seed$($streams[$name])") $name)
        $b = @(Read-Rows (Join-Path $Work "new-$seed$($streams[$name])") $name)
        $n = [math]::Min($a.Count, $b.Count)
        $at = -1
        for ($i = 0; $i -lt $n; $i++) { if ($a[$i] -cne $b[$i]) { $at = $i; break } }
        if ($at -lt 0 -and $a.Count -ne $b.Count) { $at = $n }
        if ($at -lt 0) { Say "seed $seed $name : equal ($($a.Count) rows)"; continue }
        $differs++
        $l = if ($at -lt $a.Count) { $a[$at] } else { '<end of file>' }
        $r = if ($at -lt $b.Count) { $b[$at] } else { '<end of file>' }
        $day = Get-Day $name $(if ($at -lt $a.Count) { $a[$at] } else { $b[$at] })
        Say "seed $seed $name : DIFFERS at row $($at + 1) (day $day; $($a.Count) old rows, $($b.Count) new)"
        Say "  old: $l"
        Say "  new: $r"
    }
}
if ($differs -gt 0) { Say "same_run: DIFFERENT ($differs mismatches)"; exit 1 }
$scope = if ($ExactState) { 'with exact world and state digests' } else { 'hashes cut' }
Say "same_run: equal ($($Seeds.Count * $streams.Count) streams, $scope)"
exit 0
