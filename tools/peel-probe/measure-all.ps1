#Requires -Version 7.0
<#
.SYNOPSIS
    Runs every measure of docs/lingua.md#words-of-talk in one go, from copies of the two programs.

.DESCRIPTION
    Copies uknown-headless.exe and peel-probe.exe into OUT\bin and runs only the copies, so a later build does not
    disturb the run. Runs from the repository root: the probe measure; the matrix (write, play, score, compare);
    the generated talk; the invariance twice (peel on, peel off). Prints each command before it runs and its exit
    code. Sets no UPDATE_GOLDEN and removes one inherited from the caller: nothing here records a golden or a
    recorded result. Writes OUT\run-info.txt (commit, working tree state, hashes of the copies, the steps).

.PARAMETER Headless
    The headless program, uknown-headless.exe.

.PARAMETER Probe
    The peel probe program, peel-probe.exe.

.PARAMETER Out
    The folder for the results; created when missing.

.PARAMETER Repo
    The repository root the commands run from; the one this script is in when left out.

.EXAMPLE
    pwsh -NoProfile -File tools/peel-probe/measure-all.ps1 -Headless E:\build\uknown-headless.exe -Probe E:\build\peel-probe.exe -Out E:\measures\peel-run1
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Headless,
    [Parameter(Mandatory)] [string] $Probe,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Repo = (Join-Path $PSScriptRoot '..\..')
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

function Stop-Measure([string] $Message) {
    Write-Host "STOP: $Message" -ForegroundColor Red
    exit 2
}

$Headless = [IO.Path]::GetFullPath($Headless)
$Probe = [IO.Path]::GetFullPath($Probe)
$Out = [IO.Path]::GetFullPath($Out)
$Repo = [IO.Path]::GetFullPath($Repo)

foreach ($file in @($Headless, $Probe)) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { Stop-Measure "program not found: $file" }
}
foreach ($rel in @(
        'scripts\gen-matrix.py', 'tools\peel-probe\measure.py', 'fixtures\dialogs\intents.txt',
        'fixtures\measures\matrix-2026-12-19.txt', 'crates\town\src\features.rs')) {
    if (-not (Test-Path -LiteralPath (Join-Path $Repo $rel) -PathType Leaf)) {
        Stop-Measure "not in the repository ${Repo}: $rel (check -Repo)"
    }
}
if (-not (Get-Command python -ErrorAction SilentlyContinue)) { Stop-Measure 'python is not on the PATH' }

# The copies: every run below uses these, never the originals.
$bin = Join-Path $Out 'bin'
New-Item -ItemType Directory -Force -Path $bin | Out-Null
$hl = Join-Path $bin 'uknown-headless.exe'
$pr = Join-Path $bin 'peel-probe.exe'
Copy-Item -LiteralPath $Headless -Destination $hl -Force
Copy-Item -LiteralPath $Probe -Destination $pr -Force

# Nothing here records a result: an inherited UPDATE_GOLDEN is removed, not passed on.
Remove-Item -Path Env:UPDATE_GOLDEN -ErrorAction SilentlyContinue
$env:PYTHONUTF8 = '1'
$env:PYTHONIOENCODING = 'utf-8'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch { }

# The names of the switches come from the code, not from this script.
$features = Get-Content -LiteralPath (Join-Path $Repo 'crates\town\src\features.rs') -Raw
$m = [regex]::Match($features, 'pub const NAMES: \[&''static str; (\d+)\] = \[(.*?)\];', 'Singleline')
if (-not $m.Success) { Stop-Measure 'Organic::NAMES not found in crates/town/src/features.rs' }
$declared = [int] $m.Groups[1].Value
$names = @([regex]::Matches($m.Groups[2].Value, '"([^"]+)"') | ForEach-Object { $_.Groups[1].Value })
if ($names.Count -ne $declared) { Stop-Measure "Organic::NAMES: $($names.Count) names read, $declared declared" }
if ($names -notcontains 'peel') { Stop-Measure 'peel is not among Organic::NAMES' }
$withoutPeel = @($names | Where-Object { $_ -ne 'peel' })
$profileOn = 'full'
$profileOff = 'full+' + ($withoutPeel -join '+')

$results = [System.Collections.Generic.List[string]]::new()

# Runs one command, prints it and its exit code, and returns the exit code. Stdout (and stderr) go to -Save when given.
function Invoke-Step {
    param([string] $Name, [string] $Exe, [string[]] $Arguments, [string] $Save = '')
    $shown = (@($Exe) + $Arguments | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join ' '
    Write-Host ''
    Write-Host "[$Name] $shown" -ForegroundColor Cyan
    $global:LASTEXITCODE = 0
    if ($Save) {
        & $Exe @Arguments 2>&1 | Tee-Object -FilePath $Save | Out-Host
    } else {
        & $Exe @Arguments 2>&1 | Out-Host
    }
    $code = $LASTEXITCODE
    $colour = if ($code -eq 0) { 'Green' } else { 'Red' }
    Write-Host "[$Name] exit code $code" -ForegroundColor $colour
    $results.Add("${Name}: exit $code")
    return $code
}

# True when the step before it succeeded and wrote what the next step reads; otherwise says it is skipped.
function Skip-Unless([bool] $Ok, [string] $Name, [string] $Path) {
    if ($Ok -and (Test-Path -LiteralPath $Path -PathType Leaf)) { return $true }
    Write-Host "[skipped] ${Name}: $Path is not there" -ForegroundColor Yellow
    $results.Add("${Name}: skipped")
    return $false
}

Push-Location -LiteralPath $Repo
try {
    # a. The probe: the layer alone, without the game.
    $probeTsv = Join-Path $Out 'probe.tsv'
    $c = Invoke-Step -Name 'probe' -Exe 'python' `
        -Arguments @('tools/peel-probe/measure.py', '--exe', $pr, '--out', $probeTsv) `
        -Save (Join-Path $Out 'probe.txt')

    # b. The matrix: 384 cells, written, played on profile full, scored, and compared with the baseline.
    $matrix = Join-Path $Out 'matrix.txt'
    $mdir = Join-Path $Out 'matrix'
    $transcript = Join-Path $mdir 'matrix.full.transcript.txt'
    $score = Join-Path $Out 'matrix-score.txt'
    $compare = Join-Path $Out 'matrix-compare.txt'
    $written = Invoke-Step -Name 'matrix-write' -Exe 'python' -Arguments @('scripts/gen-matrix.py', '--out', $matrix)
    $played = 1
    if (Skip-Unless ($written -eq 0) 'matrix-play' $matrix) {
        $played = Invoke-Step -Name 'matrix-play' -Exe $hl `
            -Arguments @('dialogs', '--suite', $matrix, '--profile', 'full', '--out', $mdir) `
            -Save (Join-Path $Out 'matrix-play.txt')
    }
    if (Skip-Unless ($played -eq 0) 'matrix-score' $transcript) {
        $scored = Invoke-Step -Name 'matrix-score' -Exe 'python' `
            -Arguments @('scripts/gen-matrix.py', '--score', $transcript, '--exe', $hl) -Save $score
        if (Skip-Unless ($scored -eq 0) 'matrix-compare' $score) {
            $null = Invoke-Step -Name 'matrix-compare' -Exe 'python' `
                -Arguments @('scripts/gen-matrix.py', '--compare', 'fixtures/measures/matrix-2026-12-19.txt', $score) `
                -Save $compare
        }
    }

    # c. The generated talk: 2000 lines, the dev-talk and full profiles.
    $gen = Join-Path $Out 'generated'
    $c = Invoke-Step -Name 'generated' -Exe $hl `
        -Arguments @('dialogs', '--generate', '--intents', 'fixtures/dialogs/intents.txt', '--seed', '1', '--n', '2000',
            '--profile', 'dev-talk,full', '--out', $gen) `
        -Save (Join-Path $Out 'generated-stdout.txt')

    # d. The invariance twice: peel on (full) and peel off (full with the other 22 names, read from features.rs).
    foreach ($case in @(@('inv-on', $profileOn), @('inv-off', $profileOff))) {
        $c = Invoke-Step -Name $case[0] -Exe $hl `
            -Arguments @('dialogs', '--invariance', '--intents', 'fixtures/dialogs/intents.txt', '--seed', '1', '--n', '200',
                '--profile', $case[1], '--out', (Join-Path $Out $case[0])) `
            -Save (Join-Path $Out "$($case[0]).txt")
    }

    # The record of the run: what was measured, from which commit and which copies.
    $head = (git --no-optional-locks rev-parse HEAD) -join ' '
    $tree = (git --no-optional-locks status --short) -join "`n"
    $info = @(
        "run: $(Get-Date -Format o)"
        "repository: $Repo"
        "HEAD: $head"
        'working tree (git status --short):'
        $tree
        "headless copy: $hl sha256 $((Get-FileHash -Algorithm SHA256 -LiteralPath $hl).Hash)"
        "probe copy: $pr sha256 $((Get-FileHash -Algorithm SHA256 -LiteralPath $pr).Hash)"
        "profile on: $profileOn"
        "profile off: $profileOff"
        'steps:'
    ) + @($results)
    Set-Content -LiteralPath (Join-Path $Out 'run-info.txt') -Value $info -Encoding utf8
}
finally {
    Pop-Location
}

Write-Host ''
Write-Host 'Summary:'
$results | ForEach-Object { Write-Host "  $_" }
$bad = @($results | Where-Object { $_ -notmatch ': exit 0$' })
if ($bad.Count -gt 0) {
    Write-Host "$($bad.Count) step(s) failed or were skipped; see the lines above and $Out" -ForegroundColor Red
    exit 1
}
Write-Host "all steps exit 0; results in $Out" -ForegroundColor Green
exit 0
