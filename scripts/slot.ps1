#Requires -Version 7.0
# One heavy command at a time on this machine: builds, tests, benchmarks and campaigns of every
# worktree wait here for the same slot (docs/plan.md#language-graph-migration).
#
#   pwsh -NoProfile -File scripts/slot.ps1 TARGET [--keep-affinity] PROGRAM ARGS...
#
# TARGET becomes CARGO_TARGET_DIR. The command runs with CARGO_BUILD_JOBS=12, twelve test threads and
# at most 80% of the logical processors (the owner's limit of 2026-12-19; it was 4, 4 and 70%). --keep-affinity is for a command that limits itself
# (validate-refactor.ps1). Exit code: the command's own, or 2 for bad use.
# The script declares no parameters, so a cargo option such as -p is never taken for one of its own.

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$rest = [Collections.Generic.List[string]]::new()
$args | ForEach-Object { $rest.Add([string]$_) }
if ($rest.Count -lt 2 -or -not [IO.Path]::IsPathFullyQualified($rest[0])) {
    Write-Host 'usage: slot.ps1 TARGET [--keep-affinity] PROGRAM ARGS...  (TARGET is an absolute folder)'
    exit 2
}
$target = [IO.Path]::GetFullPath($rest[0]); $rest.RemoveAt(0)
$keep = $rest[0] -eq '--keep-affinity'
if ($keep) { $rest.RemoveAt(0) }
if ($rest.Count -eq 0) { Write-Host 'slot: no command given'; exit 2 }
if ($env:UPDATE_GOLDEN -and -not $env:SLOT_ALLOW_GOLDEN) { Write-Host 'slot: UPDATE_GOLDEN is set; only the coordinator records goldens'; exit 2 }

$mutex = [Threading.Mutex]::new($false, 'Local\uknown-build-slot')
$note = Join-Path ([IO.Path]::GetTempPath()) 'uknown-build-slot.txt'
$held = $false
$me = [Diagnostics.Process]::GetCurrentProcess()
$before = $me.ProcessorAffinity
$code = 1
try {
    $waited = [Diagnostics.Stopwatch]::StartNew()
    while (-not $held) {
        try { $held = $mutex.WaitOne(30000) } catch [Threading.AbandonedMutexException] { $held = $true }
        if (-not $held) {
            $who = try { Get-Content -LiteralPath $note -Raw -ErrorAction Stop } catch { 'unknown' }
            Write-Host "slot: waiting $([int]$waited.Elapsed.TotalSeconds) s for: $($who.Trim())"
        }
    }
    "$(Get-Date -Format s) $(Split-Path -Leaf (Get-Location)) $($rest -join ' ')" | Set-Content -LiteralPath $note -Encoding utf8
    if (-not $keep) {
        $bits = @(for ($i = 0; $i -lt 63; $i++) { $bit = [long]1 -shl $i; if ($before.ToInt64() -band $bit) { $bit } })
        $mask = [long]0
        $bits | Select-Object -First ([Math]::Max(1, [int][Math]::Floor($bits.Count * 0.8))) | ForEach-Object { $mask = $mask -bor $_ }
        $me.ProcessorAffinity = [IntPtr]::new($mask)
    }
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_BUILD_JOBS = '12'
    $env:RUST_TEST_THREADS = '12'
    $program = $rest[0]
    $words = @($rest | Select-Object -Skip 1)
    Write-Host "slot: running after $([int]$waited.Elapsed.TotalSeconds) s: $($rest -join ' ')"
    $run = [Diagnostics.Stopwatch]::StartNew()
    & $program @words
    $code = $LASTEXITCODE
    Write-Host "slot: exit $code after $([int]$run.Elapsed.TotalSeconds) s"
}
finally {
    try { $me.ProcessorAffinity = $before } catch { }
    if ($held) { $mutex.ReleaseMutex() }
    $mutex.Dispose()
}
exit $code
