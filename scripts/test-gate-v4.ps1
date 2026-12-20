#Requires -Version 7.0
# Controls for the v4 report of scripts/gate.ps1: it reads this run's files only. No cargo, no game binary:
# the headless engine and the checker are small fakes. Run with: pwsh -NoProfile -File scripts/test-gate-v4.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'gate.ps1')

$work = Join-Path ([IO.Path]::GetTempPath()) ("gate-v4-" + [Guid]::NewGuid().ToString('N'))
$dir = Join-Path $work 'target'
New-Item -ItemType Directory -Path $dir | Out-Null
$checks = 0
function Assert-True($Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
    $script:checks++
}

# The fake engine: `dialogs --suite F --profile full --out D`. FAKE_MODE: ok | crash | partial | none.
$engine = Join-Path $work 'fake-engine.cmd'
[IO.File]::WriteAllLines($engine, @(
        '@echo off',
        'set NAME=%~n3',
        'if "%FAKE_MODE%"=="crash" (echo engine blew up 1>&2 & exit /b 3)',
        'if "%FAKE_MODE%"=="none" exit /b 0',
        'echo dialogue made> "%~7\%NAME%.full.dialogue.txt"',
        'if "%FAKE_MODE%"=="partial" (echo half 1>&2 & exit /b 4)',
        'exit /b 0'))
$exeDir = Join-Path $dir 'release'
New-Item -ItemType Directory -Path $exeDir | Out-Null
$exe = Join-Path $exeDir 'uknown-headless.exe'
Copy-Item -LiteralPath $engine -Destination (Join-Path $exeDir 'uknown-headless.cmd')

# The report function starts $Exe directly; a .cmd cannot be named .exe, so the fake is reached through $Exe being the .cmd.
$cmdExe = Join-Path $exeDir 'uknown-headless.cmd'
$suite = Get-Item -LiteralPath (Get-ChildItem -LiteralPath (Join-Path $Repo 'docs\dialogs') -Filter 'v4-*.txt' |
        Where-Object { $_.Name -notlike '*.expect.txt' } | Select-Object -First 1).FullName
$name = $suite.BaseName
$goodChecker = Join-Path $work 'checker-ok.py'
[IO.File]::WriteAllText($goodChecker, "print('expectations: 5 rows, checks: 7, failed: 1')`nraise SystemExit(1)`n")
$brokenChecker = Join-Path $work 'checker-broken.py'
[IO.File]::WriteAllText($brokenChecker, "raise RuntimeError('boom')`n")

function New-StaleReport([string]$RunDir) {
    # An old report from an earlier run, in the old fixed layout and in an older run directory.
    foreach ($old in (Join-Path $dir "v4\$name"), (Join-Path $dir "v4\run-old\$name")) {
        New-Item -ItemType Directory -Force -Path $old | Out-Null
        Set-Content -LiteralPath (Join-Path $old "$name.full.dialogue.txt") -Value 'STALE dialogue'
    }
}

try {
    New-StaleReport
    $run = Join-Path $dir 'v4\run-now'

    # 1. A failed build: nothing from the old file may appear.
    $lines = @(Get-V4Report @($suite) $cmdExe $run 101 $goodChecker)
    Assert-True ($lines.Count -eq 1 -and $lines[0] -like '*build of uknown-headless failed (exit 101*') "a failed build reports no suite: $lines"
    Assert-True (-not ($lines -match 'checks:')) 'no count from a stale file after a failed build'

    # 2. A crashing dialogs run: not run, stderr kept; the stale file stays unread.
    $env:FAKE_MODE = 'crash'
    $lines = @(Get-V4Report @($suite) $cmdExe $run 0 $goodChecker)
    Assert-True ($lines.Count -eq 1 -and $lines[0] -like "*${name}: not run, dialogs exited 3*") "a crash is reported as not run: $lines"
    Assert-True ((Get-Content -LiteralPath (Join-Path $run "$name\dialogs.stderr.txt") -Raw) -like '*engine blew up*') 'stderr of the crash is kept'

    # 3. A run that wrote a file and then failed: still not read.
    $env:FAKE_MODE = 'partial'
    $lines = @(Get-V4Report @($suite) $cmdExe (Join-Path $dir 'v4\run-partial') 0 $goodChecker)
    Assert-True ($lines[0] -like '*not run, dialogs exited 4*') "a failing run's partial file is not read: $lines"

    # 4. A run that made no dialogue: the stale file is not found by name or by pattern.
    $env:FAKE_MODE = 'none'
    $lines = @(Get-V4Report @($suite) $cmdExe (Join-Path $dir 'v4\run-none') 0 $goodChecker)
    Assert-True ($lines[0] -like "*${name}: not read, 0 dialogue files made*") "no dialogue made is said: $lines"

    # 5. A good run: the checker's counts, a finding (exit 1) being a result and not a tool error.
    $env:FAKE_MODE = 'ok'
    $lines = @(Get-V4Report @($suite) $cmdExe (Join-Path $dir 'v4\run-ok') 0 $goodChecker)
    Assert-True ($lines[0] -eq "   ${name}: expectations: 5 rows, checks: 7, failed: 1") "the counts of this run: $lines"

    # 6. A broken checker is a tool error, not a result.
    $lines = @(Get-V4Report @($suite) $cmdExe (Join-Path $dir 'v4\run-tool') 0 $brokenChecker)
    Assert-True ($lines[0] -like "*${name}: checker error (exit 1*") "a checker traceback is a tool error: $lines"
    Assert-True ((Get-Content -LiteralPath (Join-Path $dir "v4\run-tool\$name\check-owner.stderr.txt") -Raw) -like '*boom*') 'the checker stderr is kept'

    # 7. A missing binary after a good build.
    $lines = @(Get-V4Report @($suite) (Join-Path $dir 'release\absent.exe') $run 0 $goodChecker)
    Assert-True ($lines[0] -like '*was not built*') 'a missing binary is said'

    Write-Host "gate v4: $checks checks passed"
}
finally {
    $env:FAKE_MODE = $null
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
