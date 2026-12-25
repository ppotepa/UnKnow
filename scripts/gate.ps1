<#
 gate: the one check every worker and the coordinator runs.
   gate.ps1 [-Fast] [-Base REF]     the crates changed against REF (default main; committed and uncommitted): cargo test and clippy; lingua-bench --check when crates/lingua changed (the default)
                                    -Base REF: the commits of REF...HEAD (a commit, branch or tag). An unknown REF is bad use (exit 2) before anything is built. -Base applies to -Fast only.
   gate.ps1 -Merge                  before a merge: the whole workspace without the slow tests, doc tests, clippy, lingua-bench --check, the line and
                                    layer checks, every talk of docs/dialogs/all.txt in one process with a sample in processes of their own, and the town
                                    of seed 1 for one day, whose state hash is compared with golden/town-organic.txt (moved: the gate fails, run -Full)
   gate.ps1 -Full                   all of -Merge, the slow tests, the standing town runs (seeds 1 to 5 for two days, seed 1 for twenty; the two-day ones again
                                    with UKNOWN_KEPT=checked), every talk in a process of its own as well, the solid check and the v4 suites
   gate.ps1 -Full -Sequential      the same with test executables run one after another
   Test binaries run from the heaviest down (by <target>\gate-times.tsv) with --test-threads whose sum stays within -Budget (default 10; inside a slot,
   the slot's). Test and tool processes run below normal priority. Each step prints wall and processor seconds.
   -Known FILE     test names, one a line, red before a wave: they are counted and do not fail the gate (`slow` segments are ignored)
   -Packages a,b   -Cases "basic-*"   -Towns 1:1,2:2   limit -Merge and -Full to a small scope; the last line then says "limited", so it is no gate.
   -Fast and -Merge leave out the slow tests (a module `slow`, names slow_*, and scripts/slow-tests.tsv: what took a second or more) and print how many.
   -Times (with -Fast, -Merge or -Full): the seconds of every test and the processor seconds of every binary in <target>\gate-times.tsv (the next run takes its order
   from it; per-test rows also in -Evidence when given); prints the 15 slowest and the sum per binary.
   gate.ps1 -Measure [-Days 30]    release headless run, seeds 1 to 5, --living on --speech organic --speech-metrics: one Markdown table
   gate.ps1 -Measure -Save FILE     also writes the table to FILE; -Compare FILE prints the table with the saved values beside each change
   Every mode takes -Target DIR (CARGO_TARGET_DIR); a target on C:, inside the repository or on a drive with under 3 GB free is refused.
 Exit codes: 0 ok; 1 a failure; 2 bad use. The last line is "gate: ok (<mode>, <s> s)" or "gate: FAILED (<what>)".
 Cargo output is filtered to errors, warnings, failures and test results; -Log FILE overrides <target>\gate-last.log for the whole output.
#>
param(
    [switch]$Fast,
    [switch]$Merge,
    [ValidateRange(0, 256)][int]$Budget = 0,
    [string[]]$Packages = @(),
    [string[]]$Cases = @(),
    [string[]]$Towns = @(),
    [int]$Sample = 20,
    [string]$Known = '',
    [string]$Base = 'main',
    [switch]$Full,
    [switch]$Measure,
    [ValidateRange(1, 10000)][int]$Days = 30,
    [string]$Save = '',
    [string]$Compare = '',
    [string]$Target = '',
    [switch]$Sequential,
    [string]$Log = '',
    [string]$Evidence = '',
    [switch]$Times
)
$ErrorActionPreference = 'Continue'
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
# The hard-link notes are this drive's incremental cache, not a problem in the code.
$Keep = '^(error|warning(?!: hard linking))|^\s*-->|^failures:|^----|test result:|FAILED|panicked'
$script:Failures = New-Object System.Collections.Generic.List[string]
$script:LogPath = ''
# Set by Invoke-Fast and by -Merge: test binaries leave out the slow tests (gate-times.ps1). -Full never sets it.
$script:SkipSlow = $false
$Invariant = [Globalization.CultureInfo]::InvariantCulture
. (Join-Path $PSScriptRoot 'gate-run.ps1')
# The thread budget: -Budget, else the slot's (scripts/slot.ps1 sets RUST_TEST_THREADS), else 10.
$script:Budget = if ($Budget) { $Budget } elseif ($env:RUST_TEST_THREADS -as [int]) { [int]$env:RUST_TEST_THREADS } else { 10 }
$script:TimesPath = ''
$script:TimedBins = New-Object System.Collections.Generic.List[object]
$script:Times = [bool]$Times

function Say([string]$Text) { [Console]::Out.WriteLine($Text) }

function Stop-BadUse([string]$Text) {
    Say "gate: FAILED (bad use: $Text)"
    exit 2
}

# Keep measurements beside the chosen log, including for a standalone gate.
function Write-StepTiming([string]$Name, [int]$Seconds, [int]$Built) {
    $timings = [IO.Path]::ChangeExtension($script:LogPath, 'times.csv')
    $entry = '{0:yyyy-MM-dd HH:mm},{1},{2},{3},{4}' -f (Get-Date), (Split-Path -Leaf $dir), $Name, $Seconds, $Built
    try { Add-Content -LiteralPath $timings -Encoding utf8 -Value $entry -ErrorAction Stop }
    catch { Say "warning: could not record gate timing in '$timings': $_" }
}

# One cargo call: prints the filtered lines, appends the whole output to the log, records a failure.
function Invoke-Step([string]$Name, [string[]]$CargoArgs) {
    Say "-- $Name"
    $t0 = Get-Date
    $cpu0 = Get-CpuSeconds
    $out = @(& cargo @CargoArgs 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $secs = [math]::Round(((Get-Date) - $t0).TotalSeconds)
    $built = @($out | Where-Object { $_ -match '^\s*Compiling ' }).Count
    Say "   ($(Format-Cost ((Get-Date) - $t0).TotalSeconds $cpu0), $built crates compiled)"
    Write-StepTiming $Name $secs $built
    $out | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    foreach ($line in $out) { if ($line -match $Keep -and $line -notmatch 'ok\. 0 passed; 0 failed') { Say $line } }
    if ($code -ne 0) { $script:Failures.Add($Name) }
}

. (Join-Path $PSScriptRoot 'gate-plan.ps1')
. (Join-Path $PSScriptRoot 'gate-times.ps1')
. (Join-Path $PSScriptRoot 'gate-merge.ps1')
. (Join-Path $PSScriptRoot 'gate-known.ps1')

# The paths changed on this branch against $Base (main by default), committed or not, both ends of a rename.
function Get-ChangedPaths {
    $committed = & git -C $Repo diff --name-only -z --no-renames "$Base...HEAD" | Out-String
    if ($LASTEXITCODE -ne 0) { throw "git cannot diff against $Base" }
    $status = & git -C $Repo status --porcelain=v1 -z --untracked-files=all | Out-String
    if ($LASTEXITCODE -ne 0) { throw 'git status failed' }
    # An array on each side: one path from a pipeline is a string, and string + string would glue two paths into one.
    return , @(Merge-ChangedPaths @(ConvertFrom-DiffZ $committed) @(ConvertFrom-PorcelainZ $status))
}

# One command that is not cargo: its last lines go to the output, the whole to the log, a failure is recorded.
function Invoke-Tool([string]$Name, [string]$Program, [string[]]$ToolArgs) {
    Say "-- $Name"
    $t0 = Get-Date
    $cpu0 = Get-CpuSeconds
    Push-Location -LiteralPath $Repo
    try { $out = @(& $Program @ToolArgs 2>&1 | ForEach-Object { $_.ToString() }); $code = $LASTEXITCODE }
    finally { Pop-Location }
    $out | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    if ($code -ne 0) { @($out | Select-Object -Last 12) | ForEach-Object { Say $_ }; $script:Failures.Add($Name) }
    Say "   ($(Format-Cost ((Get-Date) - $t0).TotalSeconds $cpu0))"
}

# The 600-line rule (scripts/line_gate.py), the crate layers (scripts/check_layers.py) and one number for one decision
# (scripts/check_decisions.py): exit 1 or 2 of any fails the gate.
# A Rust file over the limit fails; the all-text migration verdict (given a -Base) is its own check and never waives Rust.
function Invoke-LineAndLayerChecks([string[]]$BaseArgs) {
    $line = @('-I', '-B', 'scripts/line_gate.py', '--source', 'worktree')
    Invoke-Tool 'line gate (Rust)' 'python' ($line + @('--mode', 'rust') + $BaseArgs)
    if ($BaseArgs.Count -gt 0) { Invoke-Tool 'line gate (migration)' 'python' ($line + @('--mode', 'migration') + $BaseArgs) }
    Invoke-Tool 'layer check' 'python' @('-I', '-B', 'scripts/check_layers.py', '--cargo', '.')
    Invoke-Tool 'decision numbers' 'python' @('-I', '-B', 'scripts/check_decisions.py')
}

function Invoke-Fast {
    $script:SkipSlow = $true
    $plan = Get-FastPlan (Get-ChangedPaths) $Repo
    Say "fast plan against ${Base}:"
    Format-FastPlan $plan | ForEach-Object { Say $_ }
    if ($plan.Crates.Count -gt 0) {
        $pArgs = @(foreach ($c in $plan.Crates) { '-p'; $c })
        Invoke-TestsParallel $pArgs ($plan.Crates -join ' ')
        Invoke-Step ("clippy " + ($plan.Crates -join ' ')) (@('clippy') + $pArgs + '--tests')
    }
    if ($plan.Bench) {
        Invoke-Step 'lingua-bench --check' @('run', '--profile', 'lab', '-p', 'lingua-bench', '--', '--check')
    }
    foreach ($t in $plan.Tools) { Invoke-Step "test tools/$t" @('test', '--manifest-path', "tools/$t/Cargo.toml") }
    foreach ($t in $plan.Python) { Invoke-Tool "python $t" 'python' @('-I', '-B', "scripts/$t") }
    Invoke-LineAndLayerChecks @('--base', $Base)
    $pwshPath = (Get-Process -Id $PID).Path
    foreach ($t in $plan.Pwsh) { Invoke-Tool "pwsh $t" $pwshPath @('-NoProfile', '-File', "scripts/$t") }
}

# Cargo's --message-format=json output, read by parsing each line that looks like an object, never by a literal prefix:
# the order of the keys is cargo's to change. Lines that are not objects or do not parse are kept for the log, not dropped.
function Read-CargoJson([string[]]$Lines) {
    $artifacts = New-Object System.Collections.Generic.List[object]
    $messages = New-Object System.Collections.Generic.List[object]
    $text = New-Object System.Collections.Generic.List[string]
    $unparsable = New-Object System.Collections.Generic.List[string]
    foreach ($l in $Lines) {
        if (-not "$l".TrimStart().StartsWith('{')) { $text.Add($l); continue }
        try { $o = $l | ConvertFrom-Json -ErrorAction Stop }
        catch { $unparsable.Add($l); continue }
        if ($o.reason -eq 'compiler-artifact') { $artifacts.Add($o) }
        elseif ($o.reason -eq 'compiler-message') { $messages.Add($o) }
    }
    [pscustomobject]@{ Artifacts = $artifacts.ToArray(); Messages = $messages.ToArray(); Text = $text.ToArray(); Unparsable = $unparsable.ToArray() }
}

# A line that starts like an object and does not parse is a cut or damaged record: the artifact it carried may be
# missing from the plan, so it is a problem that fails the run, never a note. Guarantee, and its limit: this and
# Get-RunProblems / Get-BinaryProblems prove the integrity of the stream and the results that were RECEIVED. A whole
# artifact that never arrived, or a whole result that vanished without a trace, is caught only by an independent
# list of the expected targets; none exists yet, so the gate does not claim it.
function Get-StreamProblems([object]$Json) {
    foreach ($l in @($Json.Unparsable)) {
        $shown = if ("$l".Length -gt 80) { "$l".Substring(0, 80) + '...' } else { "$l" }
        "cargo JSON stream: an unparsable record (an artifact may be lost): $shown"
    }
}

# The planned test binaries: one entry per executable (cargo may name the same file twice).
function Get-TestPlan([object[]]$Artifacts) {
    $seen = @{}
    foreach ($a in $Artifacts) {
        if (-not ($a.profile.test -and $a.executable) -or $seen.ContainsKey("$($a.executable)".ToLowerInvariant())) { continue }
        $seen["$($a.executable)".ToLowerInvariant()] = $true
        $package = Split-Path -Leaf (Split-Path -Parent $a.manifest_path)
        [pscustomobject]@{ Exe = $a.executable; Dir = Split-Path -Parent $a.manifest_path
            Name = "$($a.target.name) ($package)"; Package = $package; Kind = @($a.target.kind)[0]; Target = $a.target.name }
    }
}

# The problems of one run against its plan: every planned binary has exactly one result, and none ran that was not planned.
function Get-RunProblems([object[]]$Bins, [object[]]$Results) {
    $problems = New-Object System.Collections.Generic.List[string]
    $planned = @{}
    foreach ($b in @($Bins)) { $planned[$b.Exe.ToLowerInvariant()] = $b }
    $count = @{}
    foreach ($r in @($Results)) {
        $key = "$($r.Artifact.Exe)".ToLowerInvariant()
        $count[$key] = 1 + [int]$count[$key]
        if (-not $planned.ContainsKey($key)) { $problems.Add("a result for an unplanned binary: $($r.Artifact.Exe)") }
        if ($r.Error) { $problems.Add([string]$r.Error) }
    }
    foreach ($key in ($planned.Keys | Sort-Object)) {
        $n = [int]$count[$key]
        if ($n -eq 0) { $problems.Add("no result for $($planned[$key].Name)") }
        elseif ($n -gt 1) { $problems.Add("$($planned[$key].Name) reported $n results") }
    }
    return $problems.ToArray()
}

# The workspace's test binaries, built once and run side by side (cargo runs them one after another:
# 53 s in all on 2026-12-15, the longest 16 s). Each runs in its package's folder with the variables
# cargo gives it, as `cargo test` would; doc tests run after, through cargo.
function Invoke-TestsParallel([string[]]$Scope = @('--workspace'), [string]$Label = 'workspace', [int]$Parallelism = 8) {
    Say "-- test $Label (budget $($script:Budget) threads, at most $Parallelism test binaries at a time)"
    $t0 = Get-Date
    $script:StepCpu = Get-CpuSeconds
    # Stderr goes to its own file: only stdout is the machine stream, so a human line can neither corrupt a record nor
    # pass for one. The stderr text is appended to the log.
    $errFile = "$($script:LogPath).cargo-stderr"
    $raw = @(& cargo test @Scope --no-run --message-format=json 2> $errFile | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    if (Test-Path -LiteralPath $errFile) { Get-Content -LiteralPath $errFile | Add-Content -LiteralPath $script:LogPath -Encoding utf8 }
    $json = Read-CargoJson $raw
    $json.Text | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    foreach ($problem in @(Get-StreamProblems $json)) {
        Say "FAILED: $problem"
        $script:Failures.Add("test $Label ($problem)")
    }
    $json.Unparsable | ForEach-Object { "unparsed: $_" } | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    $bins = @(Get-TestPlan $json.Artifacts)
    $built = @($json.Artifacts | Where-Object { $_.fresh -eq $false }).Count
    if ($code -ne 0) {
        foreach ($m in $json.Messages) {
            $rendered = $m.message.rendered
            if ($rendered) {
                Add-Content -LiteralPath $script:LogPath -Value $rendered -Encoding utf8
                if ($rendered -match '^error') { Say $rendered }
            }
        }
        $script:Failures.Add("test $Label (build)"); return
    }
    Invoke-PlannedTests $bins $Label $Parallelism $t0 $built ($Label -eq 'workspace')
    # The workspace has no doc tests today (2026-12-15: 0 in every crate); -Full still runs them, -Fast does not.
    if ($Label -eq 'workspace') { Invoke-Step 'doc tests' (@('test') + $Scope + '--doc') }
}

# libtest's own summary line(s) of one binary, summed: Passed, Failed, Ignored (-1 when the line has no ignored count).
function Read-LibtestSummary([string]$Text) {
    # Filtered ("N filtered out", what --skip removed) is in no pass/fail/ignored count and has no row; 0 when the line lacks it.
    $found = [regex]::Matches($Text, '(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed(?:; (\d+) ignored)?(?:; \d+ measured)?(?:; (\d+) filtered out)?')
    if ($found.Count -eq 0) { return $null }
    $sum = [pscustomobject]@{ Lines = $found.Count; Passed = 0; Failed = 0; Ignored = 0; Filtered = 0 }
    foreach ($m in $found) {
        $sum.Passed += [int]$m.Groups[1].Value; $sum.Failed += [int]$m.Groups[2].Value
        if ($m.Groups[4].Success) { $sum.Filtered += [int]$m.Groups[4].Value }
        if ($m.Groups[3].Success) { if ($sum.Ignored -ge 0) { $sum.Ignored += [int]$m.Groups[3].Value } } else { $sum.Ignored = -1 }
    }
    $sum
}

# "Evidence incomplete" problems of one binary, apart from "execution failed" (its exit code, handled by the caller):
# the binary ran to the end (exit 0, or at least a summary line) and its own summary is compared with the named test rows
# received. A legal zero is allowed: a summary of 0 with 0 rows is clean. Rows exist only with --format pretty, so
# $HaveRows is false for the quiet run, and only the presence of the summary is checked then.
function Get-BinaryProblems([object]$Result, [bool]$HaveRows) {
    if ($Result.Error) { return }
    $name = $Result.Artifact.Name
    $summary = Read-LibtestSummary $Result.Text
    if (-not $summary) {
        if ($Result.Code -eq 0) { "evidence incomplete: $name exited 0 and printed no libtest summary" }
        return
    }
    # Exactly the tests meant to be left out were: with those that ran they are all the binary has.
    $left = $Result.Artifact.LeftOut
    if ($null -ne $left -and $summary.Filtered -ne $left.Count) { "evidence incomplete: $name left out $($summary.Filtered) tests, $($left.Count) were meant" }
    if (-not $HaveRows) { return }
    $rows = [regex]::Matches($Result.Text, '(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)\b')
    $ok = @($rows | Where-Object { $_.Groups[2].Value -eq 'ok' }).Count
    $bad = @($rows | Where-Object { $_.Groups[2].Value -eq 'FAILED' }).Count
    $ign = @($rows | Where-Object { $_.Groups[2].Value -eq 'ignored' }).Count
    $same = ($ok -eq $summary.Passed) -and ($bad -eq $summary.Failed) -and ($summary.Ignored -lt 0 -or $ign -eq $summary.Ignored)
    if (-not $same) {
        $claimed = if ($summary.Ignored -ge 0) { "$($summary.Passed) passed, $($summary.Failed) failed, $($summary.Ignored) ignored" } else { "$($summary.Passed) passed, $($summary.Failed) failed" }
        "evidence incomplete: $name summary says $claimed but $($rows.Count) test rows arrived ($ok ok, $bad failed, $ign ignored)"
    }
}

# Runs the plan, records the evidence and the failures, and reconciles the results with the plan.
# A scoped run may plan nothing; the whole workspace never may.
function Invoke-PlannedTests([object[]]$Bins, [string]$Label, [int]$Parallelism, [datetime]$Started, [int]$Built, [bool]$RequireBinaries) {
    $bins = @($Bins)
    if ($RequireBinaries -and $bins.Count -eq 0) {
        $script:Failures.Add("test $Label (the plan lists no test binaries)"); return
    }
    $testArgs = if ($Evidence -or $Times) { '--format pretty' } else { '-q' }
    if ($Times) { $testArgs += ' -Z unstable-options --report-time' }
    # Filtered tests print no rows and are in no summary count, so the row/summary check below stays valid.
    if ($script:SkipSlow) { Set-LeftOut $bins (Read-SlowList $script:SlowListPath) }
    $liveLog = if ($Sequential -and $Evidence) { "$Evidence.live" } else { '' }
    if ($liveLog) { [IO.File]::WriteAllText($liveLog, '') }
    $passed = 0; $failed = 0
    $results = New-Object System.Collections.Generic.List[object]
    Invoke-BinaryRuns $bins $testArgs $liveLog $Parallelism ([bool]$Times) | ForEach-Object {
        $r = $_
        $results.Add($r)
        $artifact = $r.Artifact
        if ($script:Times -and -not $r.Error) {
            $script:TimedBins.Add([pscustomobject]@{ Package = $artifact.Package; Kind = $artifact.Kind; Target = $artifact.Target; Wall = $r.Wall; Cpu = $r.Cpu })
        }
        Add-Content -LiteralPath $script:LogPath -Value "== $($artifact.Name)`n$($r.Text)" -Encoding utf8
        if ($Evidence -or $Times) {
            foreach ($t in @(Get-TestRows $r.Text)) {
                if ($Evidence) {
                    $row = ($artifact.Package, $artifact.Kind, $artifact.Target, $t.Name, $t.Outcome, (Format-SecondsCell $t.Seconds)) -join "`t"
                    Add-Content -LiteralPath $Evidence -Value $row -Encoding utf8
                }
                if ($Times) {
                    $script:TimedRows.Add([pscustomobject]@{ Package = $artifact.Package; Kind = $artifact.Kind; Target = $artifact.Target
                            Binary = "$($artifact.Package) ($($artifact.Target))"; Test = $t.Name; Outcome = $t.Outcome; Seconds = $t.Seconds })
                }
            }
        }
        foreach ($m in [regex]::Matches($r.Text, '(\d+) passed; (\d+) failed')) { $passed += [int]$m.Groups[1].Value; $failed += [int]$m.Groups[2].Value }
        if (-not $r.Error -and $r.Code -ne 0 -and -not (Test-KnownFailure $r)) {
            Say "FAILED: $($artifact.Name)"
            foreach ($line in ($r.Text -split "`n")) { if ($line -match $Keep) { Say $line.TrimEnd() } }
            $script:Failures.Add("test $($artifact.Name)")
        }
    }
    foreach ($r in $results) {
        foreach ($problem in @(Get-BinaryProblems $r ($testArgs -like '*pretty*'))) {
            Say "FAILED: $problem"
            $script:Failures.Add($problem)
        }
    }
    foreach ($problem in @(Get-RunProblems $bins $results.ToArray())) {
        Say "FAILED: $problem"
        $script:Failures.Add("test $Label ($problem)")
    }
    $secs = [math]::Round(((Get-Date) - $Started).TotalSeconds)
    Say "   test result: $passed passed; $failed failed; $($bins.Count) binaries ($(Format-Cost ((Get-Date) - $Started).TotalSeconds $script:StepCpu), $Built crates compiled)"
    if ($script:SkipSlow) {
        $note = Get-SkipNote @($results | ForEach-Object { $_.Text })
        if ($note) { Say $note }
    }
    Write-StepTiming "test $Label" $secs $Built
}

# The v4 dialogue suites (docs/dialogs/v4-*.txt, with their .expect.txt rows): REPORTING ONLY, they never fail the gate.
# Each is played by the headless binary and checked by scripts/check-owner.py; the counts go to the output for the coordinator.
# Only this run's own files are read: a run directory of its own, the exit code of every command taken at once, and a
# suite whose build or run failed is reported as not run, never from an older file.
function Invoke-V4Suites {
    $files = @(Get-ChildItem -LiteralPath (Join-Path $Repo 'docs\dialogs') -Filter 'v4-*.txt' | Where-Object { $_.Name -notlike '*.expect.txt' })
    if ($files.Count -eq 0) { return }
    Say '-- v4 dialogue suites (reporting only)'
    $runDir = Join-Path $dir ('v4\run-{0:yyyyMMdd-HHmmss}-{1}' -f (Get-Date), $PID)
    New-Item -ItemType Directory -Force -Path $runDir | Out-Null
    & cargo build --release -p app-headless *> (Join-Path $runDir 'build.log')
    $buildCode = $LASTEXITCODE
    $exe = Join-Path $dir 'release\uknown-headless.exe'
    foreach ($line in (Get-V4Report $files $exe $runDir $buildCode (Join-Path $PSScriptRoot 'check-owner.py'))) { Say $line }
}

# One line per suite: its counts, or why it was not run. $BuildCode is the exit code of the build just made.
function Get-V4Report([object[]]$Files, [string]$Exe, [string]$RunDir, [int]$BuildCode, [string]$Checker) {
    if ($BuildCode -ne 0) { return @("   note: the build of uknown-headless failed (exit $BuildCode, see $RunDir\build.log); the v4 suites were not run") }
    if (-not (Test-Path -LiteralPath $Exe)) { return @('   note: uknown-headless was not built; the v4 suites were not run') }
    foreach ($f in $Files) {
        $name = $f.BaseName
        $out = Join-Path $RunDir $name
        New-Item -ItemType Directory -Force -Path $out | Out-Null
        $errFile = Join-Path $out 'dialogs.stderr.txt'
        & $Exe dialogs --suite $f.FullName --profile full --out $out > (Join-Path $out 'dialogs.stdout.txt') 2> $errFile
        $runCode = $LASTEXITCODE
        if ($runCode -ne 0) { "   ${name}: not run, dialogs exited $runCode (stderr kept in $errFile)"; continue }
        $made = @(Get-ChildItem -LiteralPath $out -Filter '*.dialogue.txt')
        $dialogue = @($made | Where-Object { $_.Name -eq "$name.full.dialogue.txt" })
        if ($made.Count -ne 1 -or $dialogue.Count -ne 1) { "   ${name}: not read, $($made.Count) dialogue files made ($($made.Name -join ', '))"; continue }
        $expect = Join-Path $Repo "docs\dialogs\$name.expect.txt"
        if (-not (Test-Path -LiteralPath $expect)) { "   ${name}: no expectations file"; continue }
        $checkErr = Join-Path $out 'check-owner.stderr.txt'
        $checked = @(& python $Checker $dialogue[0].FullName $expect 2> $checkErr)
        $checkCode = $LASTEXITCODE
        $last = if ($checked.Count) { "$($checked[-1])" } else { '' }
        # Exit 1 with a counts line is a finding about the dialogues; anything else is the tool failing.
        if ($last -match '^expectations: \d+ rows, checks: \d+, failed: \d+$' -and $checkCode -in 0, 1) { "   ${name}: $last" }
        else { "   ${name}: checker error (exit $checkCode, stderr kept in $checkErr)" }
    }
}

# One seed's output: the daily rows (12 numbers each), the living line, the speech measures and the hash.
function Read-Run($Run, [int]$Days) {
    $lines = @($Run.Lines)
    $rowRx = '^\s*(\d+)\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)%\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*$'
    $talks = New-Object System.Collections.Generic.List[int]
    $quarrels = New-Object System.Collections.Generic.List[int]
    $levels = New-Object System.Collections.Generic.List[int]
    foreach ($l in $lines) {
        if ($l -match $rowRx) {
            $levels.Add([int]$matches[5]); $talks.Add([int]$matches[6]); $quarrels.Add([int]$matches[7])
        }
    }
    if ($talks.Count -ne $Days) { throw "seed $($Run.Seed): $($talks.Count) day rows, expected $Days" }
    $living = $lines | Where-Object { $_ -match '^living: terrain ' } | Select-Object -First 1
    if (-not $living) { throw "seed $($Run.Seed): no living line" }
    $loaves = 0
    if ($living -match '\bloaf \+\d+ -(\d+)') { $loaves = [int]$matches[1] }
    $ledger = 'missing'
    $rec = $lines | Where-Object { $_ -match '^living: reconcile (.*)$' } | Select-Object -First 1
    if ($rec -and $rec -match '^living: reconcile (.*)$') { $ledger = $matches[1] }
    $replies = '-'; $refusals = '-'; $curt = '-'
    $sp = $lines | Where-Object { $_ -match '^speech-metrics replies=' } | Select-Object -First 1
    if ($sp -and $sp -match 'replies=(\d+) refusals=(\d+) curt=(\d+)') { $replies = $matches[1]; $refusals = $matches[2]; $curt = $matches[3] }
    $hash = '-'
    $hl = $lines | Where-Object { $_ -match '^state hash ([0-9a-f]+)' } | Select-Object -First 1
    if ($hl -and $hl -match '^state hash ([0-9a-f]+)') { $hash = $matches[1] }
    if ($hash -eq '-') { throw "seed $($Run.Seed): no state hash" }
    [pscustomobject]@{
        Seed = [int]$Run.Seed
        Talks = ($talks | Measure-Object -Average).Average
        Quarrels = ($quarrels | Measure-Object -Average).Average
        Mood = ($levels | Measure-Object -Average).Average
        Loaves = $loaves
        Ledger = $ledger
        Replies = $replies; Refusals = $refusals; Curt = $curt
        Hash = $hash
    }
}

function Format-Num($Value, [int]$Decimals) {
    if ($Value -is [string]) { return $Value }
    return ([double]$Value).ToString('F' + $Decimals, $Invariant)
}

# The table cells of one run or of the mean row (mean = $null).
function Get-Cells($Row) {
    if ($null -eq $Row.Seed) { return $null }
    return @(
        "$($Row.Seed)", (Format-Num $Row.Talks 1), (Format-Num $Row.Quarrels 1), (Format-Num $Row.Mood 1), "$($Row.Loaves)",
        $Row.Ledger, "$($Row.Replies)", "$($Row.Refusals)", "$($Row.Curt)", $Row.Hash
    )
}

function Get-MeanRow($Runs) {
    $n = @($Runs).Count
    function Mean($values) {
        $v = @($values | Where-Object { "$_" -ne '-' } | ForEach-Object { [double]$_ })
        if ($v.Count -eq 0 -or $v.Count -ne $n) { return '-' }
        return ($v | Measure-Object -Average).Average
    }
    $bad = @($Runs | Where-Object { $_.Ledger -ne 'ok' }).Count
    return [pscustomobject]@{
        Seed = 'mean'; Talks = (Mean @($Runs.Talks)); Quarrels = (Mean @($Runs.Quarrels)); Mood = (Mean @($Runs.Mood))
        Loaves = (Mean @($Runs.Loaves)); Ledger = $(if ($bad -eq 0) { 'ok' } else { "$bad not ok" })
        Replies = (Mean @($Runs.Replies)); Refusals = (Mean @($Runs.Refusals)); Curt = (Mean @($Runs.Curt)); Hash = '-'
    }
}

$TableHeader = '| Seed | Talks a day | Quarrels a day | Mood (mean level %) | Loaves eaten | Ledger | Replies | Refusals | Curt | State hash |'
$TableRule = '|---|---|---|---|---|---|---|---|---|---|'

# The saved table: row key (the seed, or mean) to its cells.
function Read-Saved([string]$Path) {
    $map = @{}
    foreach ($l in (Get-Content -LiteralPath $Path -Encoding utf8)) {
        if ($l -notmatch '^\|') { continue }
        $cells = @($l.Trim().Trim('|').Split('|') | ForEach-Object { $_.Trim() })
        if ($cells[0] -eq 'Seed' -or $cells[0] -match '^-+$') { continue }
        $map[$cells[0]] = $cells
    }
    return $map
}

# Each cell "now (was saved, change)" where it differs from the saved table.
function Join-Compare($Now, $Saved) {
    $out = @($Now[0])
    for ($j = 1; $j -lt $Now.Count; $j++) {
        $cell = $Now[$j]
        if ($null -ne $Saved -and $j -lt $Saved.Count -and $Saved[$j] -ne $cell) {
            $old = $Saved[$j]
            $a = 0.0; $b = 0.0
            $numeric = [double]::TryParse($cell, [Globalization.NumberStyles]::Float, $Invariant, [ref]$a) -and [double]::TryParse($old, [Globalization.NumberStyles]::Float, $Invariant, [ref]$b)
            if ($numeric) { $cell = '{0} (was {1}, {2:+0.0;-0.0})' -f $cell, $old, ($a - $b) }
            else { $cell = "$cell (was $old)" }
        }
        $out += $cell
    }
    return , $out
}

function Invoke-Measure {
    $sha = (& git -C $Repo rev-parse --short HEAD).Trim()
    Invoke-Step 'build uknown-headless (release)' @('build', '--release', '-p', 'app-headless')
    if ($script:Failures.Count -gt 0) { throw 'the release build failed' }
    $exe = Join-Path $dir 'release\uknown-headless.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "binary not found: $exe" }
    $runs = @(1..5 | ForEach-Object -Parallel {
            $seed = $_
            $lines = @(& $using:exe --seed $seed --days $using:Days --living on --speech organic --speech-metrics 2>&1 | ForEach-Object { $_.ToString() })
            $code = $LASTEXITCODE
            $lines | Set-Content -LiteralPath (Join-Path $using:dir "gate-measure-$seed.log") -Encoding utf8
            [pscustomobject]@{ Seed = $seed; Code = $code; Lines = $lines }
        } -ThrottleLimit 5 | Sort-Object Seed)
    foreach ($r in @($runs | Where-Object { $_.Code -ne 0 })) { $script:Failures.Add("measure seed $($r.Seed): exit $($r.Code)") }
    if ($script:Failures.Count -gt 0) { throw 'a measured run failed' }
    $rows = @($runs | ForEach-Object { Read-Run $_ $Days })
    $mean = Get-MeanRow $rows
    $title = "Measure: 5 seeds, $Days days, organic speech, living on, commit $sha, release build"
    $table = @($TableHeader, $TableRule)
    $cellRows = @()
    foreach ($row in $rows) { $cellRows += , (Get-Cells $row) }
    $meanCells = @('mean', (Format-Num $mean.Talks 1), (Format-Num $mean.Quarrels 1), (Format-Num $mean.Mood 1), (Format-Num $mean.Loaves 1), $mean.Ledger, (Format-Num $mean.Replies 1), (Format-Num $mean.Refusals 1), (Format-Num $mean.Curt 1), '-')
    $cellRows += , $meanCells
    $table += @($cellRows | ForEach-Object { '| ' + ($_ -join ' | ') + ' |' })
    if ($Compare) {
        $saved = Read-Saved $Compare
        $ct = @($TableHeader, $TableRule)
        $ct += @($cellRows | ForEach-Object { '| ' + ((Join-Compare $_ $saved[$_[0]]) -join ' | ') + ' |' })
        Say "Compare with ${Compare}: each cell is now (was saved, change)"
        Say $title
        $ct | ForEach-Object { Say $_ }
    }
    else {
        Say $title
        $table | ForEach-Object { Say $_ }
    }
    if ($Save) {
        $full = [IO.Path]::GetFullPath([IO.Path]::Combine((Get-Location).ProviderPath, $Save))
        try {
            @($title) + $table | Set-Content -LiteralPath $full -Encoding utf8 -ErrorAction Stop
            Say "saved the table to $full"
        }
        catch { throw "cannot save the table to ${full}: $($_.Exception.Message)" }
    }
}

# Dot-sourced (by scripts/test-gate-*.ps1), the file defines its functions and stops here.
if ($MyInvocation.InvocationName -eq '.') { return }

# --- main ---
$modes = @($Fast, $Merge, $Full, $Measure) | Where-Object { $_ }
if (@($modes).Count -gt 1) { Stop-BadUse 'choose one of -Fast, -Merge, -Full, -Measure' }
$Packages = @($Packages | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$Cases = @($Cases | ForEach-Object { $_ -split '[,\s]+' } | Where-Object { $_ })
$Towns = @($Towns | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$limited = $Packages.Count -gt 0 -or $Cases.Count -gt 0 -or $Towns.Count -gt 0
if ($Known -and $Measure) { Stop-BadUse '-Known needs -Fast, -Merge or -Full' }
if ($Known -and -not (Test-Path -LiteralPath $Known)) { Stop-BadUse "no file '$Known'" }
if ($Known) { $script:KnownTests = Read-KnownList $Known }
if ($limited -and -not ($Merge -or $Full)) { Stop-BadUse '-Packages, -Cases and -Towns need -Merge or -Full' }
foreach ($t in $Towns) { if ($t -notmatch '^\d+:\d+$') { Stop-BadUse "-Towns takes SEED:DAYS, not '$t'" } }
if (($Save -or $Compare) -and -not $Measure) { Stop-BadUse '-Save and -Compare need -Measure' }
if ($Sequential -and -not $Full) { Stop-BadUse '-Sequential needs -Full' }
if ($Times -and $Measure) { Stop-BadUse '-Times needs -Fast, -Merge or -Full' }
$mode = if ($Full) { 'full' } elseif ($Merge) { 'merge' } elseif ($Measure) { 'measure' } else { 'fast' }
if ($PSBoundParameters.ContainsKey('Base')) {
    if ($mode -ne 'fast') { Stop-BadUse '-Base applies to -Fast only' }
    if ([string]::IsNullOrWhiteSpace($Base)) { Stop-BadUse '-Base needs a ref' }
    & git -C $Repo rev-parse --verify --quiet "$Base^{commit}" 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) { Stop-BadUse "'$Base' is not a commit" }
}

$targetText = if ($Target) { $Target } elseif ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Repo 'target' }
$dir = [IO.Path]::GetFullPath($targetText)
$letter = $dir.Substring(0, 1)
if ($letter -ieq 'C') { Stop-BadUse "'$dir' is on C:, which is full; pass -Target D:\Temp\<name>" }
# With the separator: 'uknown-lingua-wt' beside the repository is not inside 'uknown-lingua'.
$sep = [IO.Path]::DirectorySeparatorChar
if (($dir.TrimEnd($sep) + $sep).StartsWith($Repo.TrimEnd($sep) + $sep, [StringComparison]::OrdinalIgnoreCase)) { Stop-BadUse "'$dir' is inside the repository; pass -Target outside it" }
$drive = Get-PSDrive $letter -ErrorAction SilentlyContinue
if ($drive -and $drive.Free -lt 3GB) { Stop-BadUse "'$dir' is on a drive with less than 3 GB free" }
$env:CARGO_TARGET_DIR = $dir
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$script:LogPath = if ($Log) { [IO.Path]::GetFullPath($Log) } else { Join-Path $dir 'gate-last.log' }
[IO.File]::WriteAllText($script:LogPath, "gate $mode $(Get-Date -Format s)`n")
# The tests of saving publish a file by a hard link and an atomic replace: on a file system without them (exFAT) five of
# them fail whatever the code is (measured 2026-12-25: they pass with TEMP on NTFS and fail with TEMP on exFAT).
$tempRoot = [IO.Path]::GetPathRoot([IO.Path]::GetFullPath([IO.Path]::GetTempPath()))
$tempKind = try { ([IO.DriveInfo]::new($tempRoot)).DriveFormat } catch { '' }
if ($tempKind -and $tempKind -ne 'NTFS' -and $mode -ne 'measure') {
    Say "   warning: TEMP is on $tempKind ($tempRoot): the tests of saving fail there; set TEMP and TMP to a folder on an NTFS drive"
}
$script:TimesPath = Join-Path $dir 'gate-times.tsv'
if ($Evidence) {
    [IO.File]::WriteAllText($Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`n")
}

# Everything this gate starts inherits its priority; its processor time is counted by a job object.
$me = [Diagnostics.Process]::GetCurrentProcess()
$priority = $me.PriorityClass
try { $me.PriorityClass = 'BelowNormal' } catch { }
Start-CpuMeter
$sw = [Diagnostics.Stopwatch]::StartNew()
$cpuStart = Get-CpuSeconds
try {
    switch ($mode) {
        'fast' { Invoke-Fast }
        'merge' { Invoke-Level $false }
        'full' { Invoke-Level $true }
        'measure' { Invoke-Measure }
    }
}
catch {
    $script:Failures.Add($_.Exception.Message)
}
$secs = [int][math]::Round($sw.Elapsed.TotalSeconds)
if ($Times) {
    foreach ($l in (Get-TimesReport $script:TimedRows.ToArray())) { Say $l }
    Save-TimesFile $script:TimesPath $script:TimedBins.ToArray() $script:TimedRows.ToArray()
    Say "   times file: $($script:TimesPath)"
}
if ($Known) { Get-KnownReport | ForEach-Object { Say $_ } }
Say "gate cost: $(Format-Cost $sw.Elapsed.TotalSeconds $cpuStart)"
try { $me.PriorityClass = $priority } catch { }
if ($limited) { $mode = "$mode, limited: a trial and no gate" }
if ($Known) { $mode = "$mode, against a list of known failures" }
if ($script:Failures.Count -gt 0) {
    Say "gate: FAILED ($($script:Failures -join '; '))$(if ($Known) { ', against a list of known failures' })"
    exit 1
}
Say "gate: ok ($mode, $secs s)"
exit 0
