#Requires -Version 7.0
<#
 Runs the coordinated Windows validation window, one step at a time.
 Build output and evidence go to separate directories outside the checkout.
#>
param(
    [Parameter(Mandatory)][string]$Target,
    [Parameter(Mandatory)][string]$Logs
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
    if ($status -ne 0) { $failures.Add("$Name ($status)") }
    return $status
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
        $null = Invoke-ValidationStep 'worker-checkout' $pwsh @('-NoProfile', '-File', (Join-Path $PSScriptRoot 'test-worker-checkout.ps1'))
        $gate = Join-Path $PSScriptRoot 'gate.ps1'
        $outcomes = Join-Path $runPath 'gate-outcomes.tsv'
        $null = Invoke-ValidationStep 'gate' $pwsh @('-NoProfile', '-File', $gate, '-Full', '-Sequential',
            '-Target', $targetPath, '-Log', (Join-Path $runPath 'gate-full.log'), '-Evidence', $outcomes)
        # The gate's own status ("gate (n)") says whether it built and passed; the evidence file says what it observed.
        # Both traces are kept: a build failure and a missing record are different entries in the failures list.
        if (Test-Path -LiteralPath $outcomes -PathType Leaf) {
            $null = Invoke-ValidationStep 'gate-comparison' 'rtk' @('proxy', 'python', '-I',
                'scripts/compare-gate.py', 'docs/masterplan.md', $outcomes)
        }
        else {
            $failures.Add('gate-evidence (missing record)')
            "The gate wrote no outcome record: $outcomes" | Tee-Object -FilePath (Join-Path $runPath 'gate-comparison.log') | Out-Host
        }
        $null = Invoke-ValidationStep 'probe-build' 'rtk' @('proxy', 'cargo', 'check', '-p', 'app-game', '--features', 'probe')
        $null = Invoke-ValidationStep 'talk-tui' 'rtk' @('proxy', 'cargo', 'test', '--manifest-path', 'tools/talk-tui/Cargo.toml')
        $release = Invoke-ValidationStep 'release' 'rtk' @('proxy', 'cargo', 'build', '--release', '-p', 'app-headless', '-p', 'app-game')
        $null = Invoke-ValidationStep 'checker' 'rtk' @('proxy', 'python', '-I', 'scripts/test_check_talk.py')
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
