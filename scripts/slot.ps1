#Requires -Version 7.0
# Two heavy commands at a time on this machine: builds, tests, benchmarks and campaigns of every
# worktree wait here for one of two slots (docs/masterplan.md section 11).
#
#   pwsh -NoProfile -File scripts/slot.ps1 TARGET [--keep-affinity] [--whole] PROGRAM ARGS...
#
# TARGET becomes CARGO_TARGET_DIR. Each slot runs its command with CARGO_BUILD_JOBS=6, six test threads and
# its own half of 80% of the logical processors, so both together keep the owner's limit of 2026-12-19
# (12 of 16 threads). --whole takes both slots (first, then second: no deadlock) and runs with 12, for a
# full gate. An older copy of this script takes the first slot alone with 12 threads, inside the same 80%.
# --keep-affinity is for a command that limits itself (validate-refactor.ps1). Exit code: the command's
# own, or 2 for bad use. The script declares no parameters, so a cargo option such as -p is never taken
# for one of its own.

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
$whole = $rest.Count -gt 0 -and $rest[0] -eq '--whole'
if ($whole) { $rest.RemoveAt(0) }
if ($rest.Count -eq 0) { Write-Host 'slot: no command given'; exit 2 }
if ($env:UPDATE_GOLDEN -and -not $env:SLOT_ALLOW_GOLDEN) { Write-Host 'slot: UPDATE_GOLDEN is set; only the coordinator records goldens'; exit 2 }

$names = @('Local\uknown-build-slot', 'Local\uknown-build-slot-b')
$mutexes = @($names | ForEach-Object { [Threading.Mutex]::new($false, $_) })
$notes = @('uknown-build-slot.txt', 'uknown-build-slot-b.txt' | ForEach-Object { Join-Path ([IO.Path]::GetTempPath()) $_ })
$heldAt = [Collections.Generic.List[int]]::new()
$me = [Diagnostics.Process]::GetCurrentProcess()
$before = $me.ProcessorAffinity
$code = 1
function Get-Abandoned($err) {
    $e = $err.Exception
    while ($e -and -not ($e -is [Threading.AbandonedMutexException])) { $e = $e.InnerException }
    $e
}
function Show-Waiting($sw) {
    $who = @($notes | ForEach-Object { try { (Get-Content -LiteralPath $_ -Raw -ErrorAction Stop).Trim() } catch { 'unknown' } }) -join ' | '
    Write-Host "slot: waiting $([int]$sw.Elapsed.TotalSeconds) s for: $who"
}
try {
    $waited = [Diagnostics.Stopwatch]::StartNew()
    if ($whole) {
        foreach ($i in 0, 1) {
            $got = $false
            while (-not $got) {
                try { $got = $mutexes[$i].WaitOne(30000) } catch { if (Get-Abandoned $_) { $got = $true } else { throw } }
                if (-not $got) { Show-Waiting $waited }
            }
            $heldAt.Add($i)
        }
    } else {
        while ($heldAt.Count -eq 0) {
            $r = [Threading.WaitHandle]::WaitTimeout
            try { $r = [Threading.WaitHandle]::WaitAny([Threading.WaitHandle[]]$mutexes, 30000) }
            catch { $ab = Get-Abandoned $_; if ($ab) { $r = $ab.MutexIndex } else { throw } }
            if ($r -eq [Threading.WaitHandle]::WaitTimeout) { Show-Waiting $waited } else { $heldAt.Add([int]$r) }
        }
    }
    foreach ($i in $heldAt) {
        "$(Get-Date -Format s) $(Split-Path -Leaf (Get-Location)) $($rest -join ' ')" | Set-Content -LiteralPath $notes[$i] -Encoding utf8
    }
    if (-not $keep) {
        $bits = @(for ($i = 0; $i -lt 63; $i++) { $bit = [long]1 -shl $i; if ($before.ToInt64() -band $bit) { $bit } })
        $share = [Math]::Max(1, [int][Math]::Floor($bits.Count * 0.8))
        $half = [Math]::Max(1, [int][Math]::Floor($share / 2))
        $mask = [long]0
        foreach ($i in $heldAt) {
            $bits | Select-Object -Skip ($i * $half) -First $half | ForEach-Object { $mask = $mask -bor $_ }
        }
        $me.ProcessorAffinity = [IntPtr]::new($mask)
    }
    $jobs = if ($whole) { '12' } else { '6' }
$env:CARGO_TARGET_DIR = $target
    $env:CARGO_BUILD_JOBS = $jobs
    $env:RUST_TEST_THREADS = $jobs
    $program = $rest[0]
    $words = @($rest | Select-Object -Skip 1)
    Write-Host "slot: running in slot $($heldAt -join '+') after $([int]$waited.Elapsed.TotalSeconds) s: $($rest -join ' ')"
    $run = [Diagnostics.Stopwatch]::StartNew()
    & $program @words
    $code = $LASTEXITCODE
    Write-Host "slot: exit $code after $([int]$run.Elapsed.TotalSeconds) s"
}
finally {
    try { $me.ProcessorAffinity = $before } catch { }
    foreach ($i in $heldAt) { $mutexes[$i].ReleaseMutex() }
    $mutexes | ForEach-Object { $_.Dispose() }
}
exit $code
