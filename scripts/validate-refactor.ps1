#Requires -Version 7.0
<#
 Runs the coordinated Windows validation window, one step at a time.
 Build output and evidence go to separate directories outside the checkout.
 Order: the rules registry check first (read-only, never syncs; a failure stops the window before anything is generated or
 compiled), the line gate (Rust verdict, then migration), the PowerShell tests, the gate, the builds, then the whole Python discovery with
 UKNOWN_TEST_BIN set to the release folder. Every step logs to its own file <step>.log with its exit code in run.log.
#>
param(
    [Parameter(Mandatory)][string]$Target,
    [Parameter(Mandatory)][string]$Logs,
    [string]$Base = 'main'
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).ProviderPath
$targetPath = [IO.Path]::GetFullPath($Target)
$logsPath = [IO.Path]::GetFullPath($Logs)

function Test-Within([string]$Path, [string]$Parent) {
    $relative = [IO.Path]::GetRelativePath($Parent, $Path)
    return -not [IO.Path]::IsPathRooted($relative) -and $relative -ne '..' -and
        -not $relative.StartsWith('..\', [StringComparison]::Ordinal)
}

if ((Test-Within $targetPath $repo) -or (Test-Within $logsPath $repo) -or
    (Test-Within $logsPath $targetPath) -or (Test-Within $targetPath $logsPath)) {
    throw 'Build output and logs require separate directories outside the checkout.'
}
if ($env:UPDATE_GOLDEN -eq '1') { throw 'Validation cannot record new goldens.' }

$lock = [Threading.Mutex]::new($false, 'Local\uknown-refactor-validation')
$locked = $false
$runner = [Diagnostics.Process]::GetCurrentProcess()
$previousAffinity = $runner.ProcessorAffinity
$previousJobs = $env:CARGO_BUILD_JOBS
$previousThreads = $env:RUST_TEST_THREADS
$previousTarget = $env:CARGO_TARGET_DIR
$failures = [Collections.Generic.List[string]]::new()

function Invoke-ValidationStep([string]$Name, [string]$Program, [string[]]$Arguments) {
    Write-Host "== $Name"
    & $Program @Arguments 2>&1 | Tee-Object -FilePath (Join-Path $runPath "$Name.log") | Out-Host
    $status = $LASTEXITCODE
    "$Name exit $status" | Add-Content -LiteralPath (Join-Path $runPath 'run.log')
    if ($status -ne 0) { $failures.Add("$Name ($status)") }
    return $status
}

# The whole Python discovery. The recovery integration test needs the real binaries: UKNOWN_TEST_BIN is the release folder
# when it holds uknown-headless.exe and trace.exe; without them that test is skipped and the skip is listed, never silent.
function Invoke-PythonDiscovery([int]$ReleaseCode) {
    $bin = Join-Path $targetPath 'release'
    # Only binaries of the release build of this window count: after a failed build the folder may hold an older one.
    $have = $ReleaseCode -eq 0 -and (Test-Path -LiteralPath (Join-Path $bin 'uknown-headless.exe') -PathType Leaf) -and (Test-Path -LiteralPath (Join-Path $bin 'trace.exe') -PathType Leaf)
    $previousBin = $env:UKNOWN_TEST_BIN
    try {
        $env:UKNOWN_TEST_BIN = if ($have) { $bin } else { $null }
        $null = Invoke-ValidationStep 'python-discovery' 'rtk' @('proxy', 'python', '-I', '-B', '-m', 'unittest', 'discover', '-v',
            '-s', 'scripts', '-p', 'test_*.py')
    }
    finally { $env:UKNOWN_TEST_BIN = $previousBin }
    $log = Join-Path $runPath 'python-discovery.log'
    $skipped = @(Select-String -LiteralPath $log -Pattern '\.\.\. skipped' | ForEach-Object { $_.Line.Trim() })
    if (-not $have) { $skipped += "recovery integration: no fresh uknown-headless.exe and trace.exe in $bin (release exit $ReleaseCode), UKNOWN_TEST_BIN was not set" }
    $skipped | Set-Content -LiteralPath (Join-Path $runPath 'python-skipped.log')
    Write-Host "Python tests skipped: $($skipped.Count)"
    $skipped | ForEach-Object { Write-Host "  $_" }
}

try {
    try { $locked = $lock.WaitOne(0) }
    catch [Threading.AbandonedMutexException] { $locked = $true }
    if (-not $locked) { throw 'A refactor validation window is already running.' }

    $allowed = @(
        for ($i = 0; $i -lt [IntPtr]::Size * 8; $i++) {
            $bit = [long]1 -shl $i
            if ($previousAffinity.ToInt64() -band $bit) { $bit }
        }
    )
    $budget = [int][Math]::Floor($allowed.Count * 0.70)
    if ($budget -lt 1) { throw 'At least two available logical processors are required for a 70% affinity limit.' }
    $mask = [long]0
    for ($i = 0; $i -lt $budget; $i++) { $mask = $mask -bor $allowed[$i] }
    $runner.ProcessorAffinity = [IntPtr]::new($mask)
    $runner.Refresh()
    if ($runner.ProcessorAffinity.ToInt64() -ne $mask) { throw 'Could not establish the validation affinity.' }

    $env:CARGO_TARGET_DIR = $targetPath
    $env:CARGO_BUILD_JOBS = [string][Math]::Min(2, $budget)
    $env:RUST_TEST_THREADS = $env:CARGO_BUILD_JOBS

    $runName = '{0:yyyyMMdd-HHmmss}-{1}' -f (Get-Date), $PID
    $runPath = (New-Item -ItemType Directory -Path (Join-Path $logsPath $runName) -Force).FullName
    "Affinity: $budget of $($allowed.Count) available logical processors. Cargo jobs: $env:CARGO_BUILD_JOBS." |
        Tee-Object -FilePath (Join-Path $runPath 'run.log') | Out-Host

    Push-Location -LiteralPath $repo
    try {
        $pwsh = (Get-Process -Id $PID).Path
        # The registry check comes before anything is generated or compiled. It is read-only and never syncs; a stale
        # index is repaired by K (`rules.py register`), not here, so a failure ends the window with the tree untouched.
        $rules = Invoke-ValidationStep 'rules-validate' 'rtk' @('proxy', 'python', '-I', '-B', 'scripts/rules.py', 'validate')
        if ($rules -ne 0) { throw "Validation stopped before generation and compilation: rules.py validate failed (exit $rules). Evidence: $runPath" }
        # The 600-line rule: a Rust file over the limit or a tool error (exit 1 or 2) is a failure; the all-text migration
        # verdict is a separate step, so a migration allowance never waives a Rust file. Both logs hold the per-file report.
        $line = Invoke-ValidationStep 'line-gate' 'rtk' @('proxy', 'python', '-I', '-B', 'scripts/line_gate.py', '--source', 'worktree',
            '--base', $Base, '--mode', 'rust')
        Write-Host "line gate exit $line (0 = no Rust file over the limit, 1 = a Rust file over it, 2 = BLOCKED or tool error; 1 and 2 are failures); the files and the difference from $Base are in line-gate.log"
        $null = Invoke-ValidationStep 'line-gate-migration' 'rtk' @('proxy', 'python', '-I', '-B', 'scripts/line_gate.py', '--source', 'worktree',
            '--base', $Base, '--mode', 'migration')
        $null = Invoke-ValidationStep 'worker-checkout' $pwsh @('-NoProfile', '-File', (Join-Path $PSScriptRoot 'test-worker-checkout.ps1'))
        foreach ($t in 'artifacts', 'paths', 'v4') {
            $null = Invoke-ValidationStep "gate-test-$t" $pwsh @('-NoProfile', '-File', (Join-Path $PSScriptRoot "test-gate-$t.ps1"))
        }
        $gate = Join-Path $PSScriptRoot 'gate.ps1'
        $outcomes = Join-Path $runPath 'gate-outcomes.tsv'
        $null = Invoke-ValidationStep 'gate' $pwsh @('-NoProfile', '-File', $gate, '-Full', '-Sequential',
            '-Target', $targetPath, '-Log', (Join-Path $runPath 'gate-full.log'), '-Evidence', $outcomes)
        # The gate's own status ("gate (n)") says whether it built and passed; the evidence file says what it observed.
        # Both traces are kept: a build failure and a missing record are different entries in the failures list.
        if (Test-Path -LiteralPath $outcomes -PathType Leaf) {
            $null = Invoke-ValidationStep 'gate-comparison' 'rtk' @('proxy', 'python', '-I',
                'scripts/compare-gate.py', 'scripts/historical-failures.txt', $outcomes)
        }
        else {
            $failures.Add('gate-evidence (missing record)')
            "The gate wrote no outcome record: $outcomes" | Tee-Object -FilePath (Join-Path $runPath 'gate-comparison.log') | Out-Host
        }
        $null = Invoke-ValidationStep 'probe-build' 'rtk' @('proxy', 'cargo', 'check', '-p', 'app-game', '--features', 'probe')
        $null = Invoke-ValidationStep 'talk-tui' 'rtk' @('proxy', 'cargo', 'test', '--manifest-path', 'tools/talk-tui/Cargo.toml')
        $release = Invoke-ValidationStep 'release' 'rtk' @('proxy', 'cargo', 'build', '--release', '-p', 'app-headless', '-p', 'app-game', '-p', 'app-trace')
        Invoke-PythonDiscovery $release
        if ($release -eq 0) {
            $engine = Join-Path $targetPath 'release\uknown-headless.exe'
            $game = Join-Path $targetPath 'release\uknown.exe'
            $previousHeadless = $env:UKNOWN_HEADLESS
            try {
                $env:UKNOWN_HEADLESS = $engine
                $null = Invoke-ValidationStep 'talk-tui-handshake' 'rtk' @('proxy', 'cargo', 'test',
                    '--manifest-path', 'tools/talk-tui/Cargo.toml', 'engine::tests::the_real_engine_says_hello_back',
                    '--', '--ignored', '--exact', '--test-threads', '1')
            }
            finally {
                $env:UKNOWN_HEADLESS = $previousHeadless
            }
            Get-Item -LiteralPath $engine, $game | ForEach-Object { "$($_.Name) $($_.Length) bytes" } |
                Tee-Object -FilePath (Join-Path $runPath 'release-size.log') | Out-Host
            $dialogues = @('proxy', 'python', '-I', 'scripts/check-talk.py', '--engine', $engine, '--jobs', '1')
            $null = Invoke-ValidationStep 'dialogues' 'rtk' ($dialogues + @('--out', (Join-Path $runPath 'dialogues')))
            $null = Invoke-ValidationStep 'complex' 'rtk' ($dialogues + @('--complex', '--out', (Join-Path $runPath 'complex')))
            $referenceTarget = Join-Path $targetPath 'reference-step'
            $reference = Invoke-ValidationStep 'reference-build' 'rtk' @('proxy', 'cargo', 'build', '--release',
                '-p', 'app-headless', '--features', 'sim/reference-step', '--target-dir', $referenceTarget)
            if ($reference -eq 0) {
                $referenceEngine = Join-Path $referenceTarget 'release\uknown-headless.exe'
                $sameRun = Join-Path $PSScriptRoot 'same_run.ps1'
                $null = Invoke-ValidationStep 'reference-replay' $pwsh @('-NoProfile', '-File', $sameRun,
                    '-Old', $engine, '-New', $referenceEngine, '-Days', '2',
                    '-Sequential', '-ExactState', '-Work', (Join-Path $runPath 'reference-replay'))
            }
        }
        $null = Invoke-ValidationStep 'native-mouse' 'rtk' @('proxy', 'cargo', 'test', '-p', 'platform-win32',
            'tests::native_mouse_capture_survives_nested_messages_and_releases_outside', '--', '--ignored', '--exact',
            '--test-threads', '1')
    }
    finally { Pop-Location }

    if ($failures.Count) {
        "Failed: $($failures -join ', ')" | Add-Content -LiteralPath (Join-Path $runPath 'run.log')
        throw "Validation failed. Evidence: $runPath. $($failures -join ', ')"
    }
    Write-Host "Validation evidence: $runPath"
}
finally {
    $env:CARGO_BUILD_JOBS = $previousJobs
    $env:RUST_TEST_THREADS = $previousThreads
    $env:CARGO_TARGET_DIR = $previousTarget
    if ($locked) {
        try { $runner.ProcessorAffinity = $previousAffinity }
        finally { $lock.ReleaseMutex() }
    }
    $runner.Dispose()
    $lock.Dispose()
}
