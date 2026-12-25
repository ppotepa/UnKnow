# The levels -Merge and -Full of gate.ps1 (decision 496): the workspace, the talks in one process and the town runs whose
# state hashes are compared with golden/town-organic.txt. Dot-sourced by gate.ps1; no side effects until a function is called.

$TownGoldenName = 'golden/town-organic.txt'

# The golden rows: "SEED DAYS" to the state hash. Lines that start with # and empty lines are skipped.
function Read-TownGolden([string]$Path) {
    $map = [ordered]@{}
    if (-not (Test-Path -LiteralPath $Path)) { return $map }
    foreach ($line in (Get-Content -LiteralPath $Path -Encoding utf8)) {
        if ($line -match '^\s*(\d+)\s+(\d+)\s+([0-9a-f]{16})\s*$') { $map["$($matches[1]) $($matches[2])"] = $matches[3] }
    }
    $map
}

function Write-TownGolden([string]$Path, $Map) {
    $keys = @($Map.Keys) | Sort-Object { [int]($_ -split ' ')[1] }, { [int]($_ -split ' ')[0] }
    $lines = @('# The state hash of the standing town runs (decision 496): seed, days, hash.',
        '# uknown-headless --seed SEED --days DAYS --living on --speech organic, profile lab. Re-recorded by the coordinator only:',
        '# UPDATE_GOLDEN=1 pwsh -NoProfile -File scripts/gate.ps1 -Full') + @(foreach ($k in $keys) { "$k $($Map[$k])" })
    [IO.File]::WriteAllText($Path, ($lines -join "`n") + "`n")
}

# The runs of a level as Seed, Days, Checked. -Merge: seed 1 for one day. -Full: that one, seeds 1 to 5 for two days and
# seed 1 for twenty; the runs of two days or less (but the one of -Merge) once more with the kept results checked.
# $Only ("seed:days") replaces the standing set.
function Get-TownRuns([bool]$Full, [string[]]$Only) {
    if ($Only.Count -gt 0) { $set = @($Only | ForEach-Object { , @(($_ -split ':')[0], ($_ -split ':')[1]) }) }
    elseif ($Full) { $set = @(, @(1, 20)) + @(1..5 | ForEach-Object { , @($_, 2) }) + @(, @(1, 1)) }
    else { $set = @(, @(1, 1)) }
    foreach ($r in $set) { [pscustomobject]@{ Seed = [int]$r[0]; Days = [int]$r[1]; Checked = $false } }
    if ($Full) {
        foreach ($r in $set) {
            if ([int]$r[1] -le 2 -and ($Only.Count -gt 0 -or [int]$r[1] -eq 2)) { [pscustomobject]@{ Seed = [int]$r[0]; Days = [int]$r[1]; Checked = $true } }
        }
    }
}

# What a town run printed against the golden hash: $null when it holds, else what is wrong.
function Get-TownProblem($Run, [int]$Code, [string]$Text, [string]$Golden) {
    $name = "town seed $($Run.Seed), $($Run.Days) day(s)" + $(if ($Run.Checked) { ', kept results checked' } else { '' })
    if ($Code -ne 0) { return "${name}: exit $Code" }
    if ($Text -notmatch '(?m)^state hash ([0-9a-f]{16})') { return "${name}: no state hash" }
    $hash = $matches[1]
    if (-not $Golden) { return "${name}: no row in $TownGoldenName (hash $hash)" }
    if ($hash -ne $Golden) { return "${name}: the world moved, state hash $hash, recorded $Golden" }
    $null
}

# Runs the towns, six processes at once (fewer under a smaller budget), the longest first, and compares their hashes.
function Invoke-Towns([string]$Exe, [object[]]$Runs, [bool]$Full) {
    Say "-- town runs ($(@($Runs).Count))"
    $t0 = Get-Date
    $cpu0 = Get-CpuSeconds
    $folder = Join-Path $dir ('towns\run-{0:yyyyMMdd-HHmmss-fff}-{1}' -f (Get-Date), $PID)
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $goldenPath = Join-Path $Repo $TownGoldenName
    $golden = Read-TownGolden $goldenPath
    $items = @(foreach ($r in ($Runs | Sort-Object @{ Expression = 'Days'; Descending = $true }, Checked, Seed)) {
            $tag = "s$($r.Seed)-d$($r.Days)" + $(if ($r.Checked) { '-checked' } else { '' })
            [pscustomobject]@{ Exe = $Exe; Arguments = "--seed $($r.Seed) --days $($r.Days) --living on --speech organic"; Dir = $Repo
                Env = @{ UKNOWN_KEPT = $(if ($r.Checked) { 'checked' } else { '' }) }; Threads = 1; Label = "town $tag"; LiveLog = ''; Run = $r; Tag = $tag }
        })
    $record = $env:UPDATE_GOLDEN -eq '1'
    $done = @(Invoke-Pool $items ([Math]::Min(6, $script:Budget)) 6)
    foreach ($d in ($done | Sort-Object { $_.Item.Run.Checked })) {
        $run = $d.Item.Run
        [IO.File]::WriteAllText((Join-Path $folder "$($d.Item.Tag).out"), [string]$d.Text)
        if ($d.Error) { Say "FAILED: $($d.Error)"; $script:Failures.Add($d.Error); continue }
        $key = "$($run.Seed) $($run.Days)"
        if ($record -and -not $run.Checked -and $d.Code -eq 0 -and $d.Text -match '(?m)^state hash ([0-9a-f]{16})') {
            if ($golden[$key] -ne $matches[1]) { Say "   recorded: $key $($matches[1]) (was $($golden[$key]))" }
            $golden[$key] = $matches[1]
        }
        $problem = Get-TownProblem $run $d.Code $d.Text $golden[$key]
        Say ('   {0}: {1} (cpu {2:0} s)' -f $d.Item.Tag, $(if ($problem) { 'FAILED' } else { 'hash holds' }), $d.Cpu)
        if ($problem) {
            Say "FAILED: $problem"
            if (-not $Full -and $problem -like '*the world moved*') { Say '   the world moved: this change needs gate.ps1 -Full' }
            $script:Failures.Add($problem)
        }
    }
    if ($done.Count -ne @($items).Count) { $script:Failures.Add("town runs: $($done.Count) results of $(@($items).Count)") }
    if ($record) { Write-TownGolden $goldenPath $golden }
    Say "   ($(Format-Cost ((Get-Date) - $t0).TotalSeconds $cpu0), outputs in $folder)"
}

# Every talk of docs/dialogs/all.txt in one process, $Sample of them also in processes of their own. Flagged turns are
# the suite's findings and do not fail the gate; a talk suite that did not finish, a talk that was not played (it panics,
# refuses a line or does not answer: exit 4; no talk of the reference does) or one that differs between the two ways
# (exit 3) does.
# The batch of talks does not get faster past six threads: all 1,038 talks took 306 s of wall time and 1,312 processor
# seconds with six, 381 s and 1,656 with ten, 644 s and 623 with one (one run each, 2026-12-25). Every thread builds its
# own towns and warms its own reader, so more threads cost more processor time.
$TalkJobs = 6
function Invoke-Talks([string]$Exe, [string[]]$Only, [int]$Sample) {
    $alone = if ($Sample -ge 1000000) { 'every one' } else { "$Sample" }
    Say "-- talk suite, all talks in one process, $alone also in a process of its own"
    $t0 = Get-Date
    $cpu0 = Get-CpuSeconds
    $folder = Join-Path $dir ('talks\run-{0:yyyyMMdd-HHmmss-fff}-{1}' -f (Get-Date), $PID)
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $folder) | Out-Null
    $toolArgs = @('-I', '-B', (Join-Path $PSScriptRoot 'check-talk.py'), '--engine', $Exe, '--out', $folder, '--suite', 'all',
        '--jobs', "$([Math]::Min($script:Budget, $TalkJobs))", '--verify-sample', "$Sample")
    if ($Only.Count -gt 0) { $toolArgs += @('--cases') + $Only }
    $out = @(& python @toolArgs 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $out | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    @($out | Select-Object -Last 6) | ForEach-Object { Say "   $_" }
    # 3, 4 and 5 of check-talk.py: a talk differs, a talk was not played, the one process failed. Their names are here.
    @($out | Where-Object { $_ -match 'not played|differ [a-z]' }) | Select-Object -First 3 | ForEach-Object { Say "FAILED: $_" }
    if ($code -notin 0, 1 -or -not (Test-Path -LiteralPath (Join-Path $folder 'summary.txt'))) {
        $script:Failures.Add("talk suite (exit $code, see $folder)")
    }
    Say "   ($(Format-Cost ((Get-Date) - $t0).TotalSeconds $cpu0), replies in $folder\replies.txt)"
}

# -Merge, and with $Full -Full.
function Invoke-Level([bool]$Full) {
    $script:SkipSlow = -not $Full
    $parallelism = if ($Sequential) { 1 } else { 8 }
    if ($Packages.Count -eq 0) {
        $scope = @('--workspace')
        Invoke-TestsParallel -Parallelism $parallelism
    }
    else {
        $scope = @(foreach ($c in $Packages) { '-p'; $c })
        Invoke-TestsParallel $scope ($Packages -join ' ') $parallelism
        Invoke-Step 'doc tests' (@('test') + $scope + '--doc')
    }
    Invoke-Step ('clippy ' + $(if ($Packages.Count) { $Packages -join ' ' } else { 'workspace' })) (@('clippy') + $scope + '--tests')
    # The probe is behind a feature no workspace command turns on: it stopped compiling twice unseen (found 2026-12-24).
    if ($Packages.Count -eq 0) { Invoke-Step 'check app-game --features probe' @('check', '-p', 'app-game', '--features', 'probe') }
    Invoke-Step 'lingua-bench --check' @('run', '--profile', 'lab', '-p', 'lingua-bench', '--', '--check')
    Invoke-LineAndLayerChecks @()
    $before = $script:Failures.Count
    Invoke-Step 'build uknown-headless (lab)' @('build', '--profile', 'lab', '-p', 'app-headless')
    if ($script:Failures.Count -eq $before) {
        $exe = Join-Path $dir 'lab\uknown-headless.exe'
        Invoke-Talks $exe $Cases $(if ($Full) { 1000000 } else { $Sample })
        Invoke-Towns $exe @(Get-TownRuns $Full $Towns) $Full
    }
    if ($Full -and $limited) { Say '   a limited trial leaves out the solid check and the v4 suites' }
    elseif ($Full) {
        Invoke-Tool 'solid check' ((Get-Process -Id $PID).Path) @('-NoProfile', '-File', 'scripts/solid_check.ps1', '-NoSlot', '-Target', $dir)
        Invoke-V4Suites
        Say "   -Full does not run: $((Get-FullGaps) -join '; '); -Fast runs the ones a change calls for"
    }
    else { Say '   -Merge does not run the slow tests, the standing town runs, the solid check or the v4 suites; -Full does' }
}
