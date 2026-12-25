#Requires -Version 7.0
# Controls for the test plan of scripts/gate.ps1: reading cargo's JSON, the plan, the runs and their reconciliation.
# No cargo and no build: the binaries are small .cmd files. Run with: pwsh -NoProfile -File scripts/test-gate-artifacts.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'gate.ps1')

$work = Join-Path ([IO.Path]::GetTempPath()) ("gate-artifacts-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
$script:LogPath = Join-Path $work 'gate.log'
$dir = $work
[IO.File]::WriteAllText($script:LogPath, '')
$checks = 0

function Assert-True($Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
    $script:checks++
}
function New-Failures { $script:Failures = New-Object System.Collections.Generic.List[string] }
function New-FakeBinary([string]$Name, [int]$Code, [string[]]$Lines) {
    $dir = Join-Path $work "pkg $Name"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $exe = Join-Path $dir "$Name.cmd"
    $body = @('@echo off') + ($Lines | ForEach-Object { "echo $_" }) + "exit /b $Code"
    [IO.File]::WriteAllLines($exe, $body)
    [pscustomobject]@{ Exe = $exe; Dir = $dir; Name = "$Name (pkg-$Name)"; Package = "pkg-$Name"; Kind = 'lib'; Target = $Name }
}
$passing = @('test a::one ... ok', 'test a::two ... ignored', 'test result: ok. 1 passed; 0 failed; 1 ignored;')
$empty = @('running 0 tests', 'test result: ok. 0 passed; 0 failed; 0 ignored;')

try {
    # 1. JSON read by object: the order of the keys does not matter, odd lines are kept.
    $artifact = '{"reason":"compiler-artifact","package_id":"x","manifest_path":"C:/w/crates/sim/Cargo.toml","target":{"kind":["lib"],"name":"sim"},"profile":{"test":true},"executable":"C:/b/sim.exe","fresh":false}'
    $shuffled = '{"executable":"C:/b/sim2.exe","fresh":true,"profile":{"test":true},"target":{"name":"sim2","kind":["bin"]},"manifest_path":"C:/w/crates/sim2/Cargo.toml","reason":"compiler-artifact"}'
    $notTest = '{"reason":"compiler-artifact","manifest_path":"C:/w/crates/dep/Cargo.toml","target":{"kind":["lib"],"name":"dep"},"profile":{"test":false},"executable":null,"fresh":true}'
    $message = '{"reason":"compiler-message","message":{"rendered":"error: boom"}}'
    $json = Read-CargoJson @($artifact, $shuffled, $notTest, $message, '   Compiling sim', '{"reason": broken', '{"reason":"build-finished","success":true}')
    $plan = @(Get-TestPlan $json.Artifacts)
    Assert-True ($plan.Count -eq 2) 'two test binaries planned from both key orders'
    Assert-True ($plan[1].Kind -eq 'bin' -and $plan[1].Package -eq 'sim2') 'the reordered object is read by its fields'
    Assert-True ($json.Unparsable.Count -eq 1 -and $json.Text.Count -eq 1 -and $json.Messages.Count -eq 1) 'odd, plain and message lines are kept apart'
    Assert-True (@(Get-TestPlan @($json.Artifacts + $json.Artifacts)).Count -eq 2) 'a repeated artifact is planned once'

    # 1b. A stream of two artifacts whose second object is cut: the first is planned, the cut record is a named problem.
    $cut = $shuffled.Substring(0, $shuffled.Length - 30)
    $json = Read-CargoJson @($artifact, $cut, '{"reason":"build-finished","success":true}')
    Assert-True (@(Get-TestPlan $json.Artifacts).Count -eq 1 -and $json.Unparsable.Count -eq 1) 'the cut second object is not planned and is kept apart'
    $problems = @(Get-StreamProblems $json)
    Assert-True ($problems.Count -eq 1 -and $problems[0] -like 'cargo JSON stream: an unparsable record*') "the cut record is a named problem: $problems"
    Assert-True (@(Get-StreamProblems (Read-CargoJson @($artifact, $shuffled, '   Compiling x'))).Count -eq 0) 'a whole stream has no problem'

    # 2. Reconciliation of results with the plan.
    $a = New-FakeBinary 'a' 0 $passing; $b = New-FakeBinary 'b' 0 $passing
    $ok = { param($x) [pscustomobject]@{ Artifact = $x; Code = 0; Text = ''; Error = $null } }
    Assert-True (@(Get-RunProblems @($a, $b) @((& $ok $a), (& $ok $b))).Count -eq 0) 'one result each is clean'
    Assert-True (@(Get-RunProblems @($a, $b) @(, (& $ok $a)))[0] -like 'no result for b*') 'a lost result is named'
    Assert-True (@(Get-RunProblems @($a) @((& $ok $a), (& $ok $a)))[0] -like '*reported 2 results') 'a repeated result is named'
    Assert-True (@(Get-RunProblems @($a) @((& $ok $a), (& $ok $b)))[0] -like 'a result for an unplanned binary*') 'an unplanned result is named'

    # 3. Runs, in both modes: complete results, evidence and codes.
    foreach ($parallelism in 1, 4) {
        New-Failures
        $script:Evidence = Join-Path $work "evidence-$parallelism.tsv"
        [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`n")
        $zero = New-FakeBinary 'zero' 0 $empty
        Invoke-PlannedTests @($a, $b, $zero) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 0) "a clean plan, parallelism $parallelism, adds no failure: $($script:Failures -join '; ')"
        $rows = @(Get-Content -LiteralPath $script:Evidence | Select-Object -Skip 1)
        Assert-True ($rows.Count -eq 4 -and ($rows -contains "pkg-a`tlib`ta`ta::two`tignored`t")) "evidence rows (empty seconds), parallelism $parallelism"
    }
    $script:Evidence = ''

    # 3b. Two processes that exit 0, the second claiming 2 passes and sending 1 row: evidence incomplete, not a failed run.
    # Evidence mode (--format pretty) is what makes the rows exist; both concurrency modes.
    foreach ($parallelism in 1, 4) {
        New-Failures
        $script:Evidence = Join-Path $work "evidence-short-$parallelism.tsv"
        [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`n")
        $lying = New-FakeBinary 'lying' 0 @('test l::one ... ok', 'test result: ok. 2 passed; 0 failed; 0 ignored;')
        Invoke-PlannedTests @($a, $lying) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like 'evidence incomplete: lying (pkg-lying) summary says 2 passed, 0 failed, 0 ignored but 1 test rows arrived*') "the short binary is named, parallelism ${parallelism}: $($script:Failures -join '; ')"
        # Rows but no passes claimed, a summary with no rows at all, and a binary with no summary.
        New-Failures
        $extra = New-FakeBinary 'extra' 0 @('test e::one ... ok', 'test result: ok. 0 passed; 0 failed; 0 ignored;')
        $norows = New-FakeBinary 'norows' 0 @('test result: ok. 3 passed; 0 failed; 0 ignored;')
        $nosummary = New-FakeBinary 'nosummary' 0 @('test n::one ... ok')
        Invoke-PlannedTests @($extra, $norows, $nosummary) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 3 -and @($script:Failures | Where-Object { $_ -like '*evidence incomplete*' }).Count -eq 3) "three evidence problems, parallelism ${parallelism}: $($script:Failures -join '; ')"
        # Legal zeros and ignored tests are clean; ignored rows must match the summary too.
        New-Failures
        $zero = New-FakeBinary 'zero' 0 $empty
        $ignoredOnly = New-FakeBinary 'ign' 0 @('test i::one ... ignored', 'test i::two ... ignored, slow', 'test result: ok. 0 passed; 0 failed; 2 ignored;')
        Invoke-PlannedTests @($zero, $ignoredOnly) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 0) "a valid zero and ignored-only binary are clean, parallelism ${parallelism}: $($script:Failures -join '; ')"
        New-Failures
        $lostIgnored = New-FakeBinary 'lostign' 0 @('test i::one ... ignored', 'test result: ok. 0 passed; 0 failed; 2 ignored;')
        Invoke-PlannedTests @($lostIgnored) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like '*evidence incomplete*2 ignored*') 'a lost ignored row is named'
        # A failing binary is an execution failure, its failed row matches its summary: no second, evidence failure.
        New-Failures
        $failing = New-FakeBinary 'failing' 101 @('test f::y ... FAILED', 'test result: FAILED. 0 passed; 1 failed;')
        Invoke-PlannedTests @($failing) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -eq 'test failing (pkg-failing)') 'execution failure stays apart from evidence'
    }
    $script:Evidence = ''

    # 3c. -Fast with --skip: a summary with "3 filtered out" and rows that leave the filtered tests out is clean (both modes).
    foreach ($parallelism in 1, 4) {
        New-Failures
        $script:SkipSlow = $true
        $script:Evidence = Join-Path $work "evidence-skip-$parallelism.tsv"
        [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`n")
        $skipping = New-FakeBinary 'skipping' 0 @('test s::one ... ok', 'test s::two ... ignored', 'test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 3 filtered out; finished in 0.31s')
        Invoke-PlannedTests @($skipping) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 0) "filtered-out tests with no rows are clean, parallelism ${parallelism}: $($script:Failures -join '; ')"
        $script:SkipSlow = $false
    }
    $script:Evidence = ''

    # 3d. The skipped count is the sum of the "filtered out" of every summary; none skipped prints nothing.
    $sum = Read-LibtestSummary 'test result: ok. 12 passed; 0 failed; 1 ignored; 0 measured; 3 filtered out; finished in 0.31s'
    Assert-True ($sum.Passed -eq 12 -and $sum.Ignored -eq 1 -and $sum.Filtered -eq 3) 'the summary line yields its filtered-out count'
    Assert-True ((Read-LibtestSummary 'test result: ok. 2 passed; 0 failed; 0 ignored;').Filtered -eq 0) 'a summary without the count has 0 filtered'
    $note = Get-SkipNote @('test result: ok. 12 passed; 0 failed; 1 ignored; 0 measured; 3 filtered out; finished in 0.31s',
        'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.01s', 'no summary here')
    Assert-True ($note -eq '   left out 7 slow tests (slow_*, slow::* and scripts/slow-tests.tsv); -Full runs them') "the note sums the binaries: $note"
    Assert-True ($null -eq (Get-SkipNote @('test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s'))) 'nothing skipped prints no note'

    # 3d2. What the quick tier leaves out: by name and by the list, exactly, and the listed names that are gone.
    $list = Join-Path $work 'slow.tsv'
    Set-Content -LiteralPath $list -Value @('# written by a script', "package`tkind`ttarget`ttest`tseconds", "p`tlib`tp`ta::long`t2.5", "p`tlib`tp`ta::gone`t9", "q`tlib`tq`ta::quick`t3")
    $slow = Read-SlowList $list
    Assert-True ($slow.Count -eq 2 -and $slow["p`tlib`tp"].Count -eq 2) 'the list is read by binary'
    $of = Get-LeftOut @('a::quick', 'a::long', 'a::long_name', 'a::slow::one', 'slow_two') $slow["p`tlib`tp"]
    Assert-True (($of.Left -join ' ') -eq 'a::long a::slow::one slow_two') "a name that only contains a listed one stays: $($of.Left)"
    Assert-True (($of.Gone -join ' ') -eq 'a::gone') 'a listed name the binary lacks is told'
    Assert-True (@((Get-LeftOut @('a::quick') $null).Left).Count -eq 0 -and (Read-SlowList (Join-Path $work 'none')).Count -eq 0) 'no list, nothing left out'
    $partial = New-FakeBinary 'partial' 0 @('a::one: test', 'a::slow::two: test', 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s')
    Set-LeftOut @($partial) @{}
    Assert-True ($partial.SkipArgs -eq ' --exact --skip a::slow::two') "the skip is exact: $($partial.SkipArgs)"
    $run = [pscustomobject]@{ Artifact = $partial; Code = 0; Error = $null; Text = 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out;' }
    Assert-True (@(Get-BinaryProblems $run $false).Count -eq 0) 'as many left out as meant is clean'
    $run.Text = 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out;'
    Assert-True (@(Get-BinaryProblems $run $false)[0] -like '*left out 2 tests, 1 were meant') 'one left out too many is named'
    $shareFile = Join-Path $work 'share.tsv'
    Set-Content -LiteralPath $shareFile -Value @($TimesHeader, "p`tlib`tp`t`t60`t90", "p`tlib`tp`ta::long`t50`t", "p`tlib`tp`ta::b`t2`t", "p`tlib`tp`ta::c`t2`t")
    $bin = [pscustomobject]@{ Package = 'p'; Kind = 'lib'; Target = 'p'; LeftOut = [Collections.Generic.HashSet[string]]::new([string[]]@('a::long')) }
    $share = Get-BinaryShare $bin (Read-TimesFile $shareFile) 10
    Assert-True ($share.Weight -eq 4 -and $share.Threads -eq 2) "the share counts only what runs: $($share.Weight), $($share.Threads)"

    # 3e. -Times: a trailing " <1.234s>" is read as seconds, and reaches the evidence rows and the report.
    $timed = @(Get-TestRows "test a::slow ... ok <1.234s>`r`ntest a::quick ... ok`ntest a::skip ... ignored, why <0.5s>`ntest a::bad ... FAILED <12s>")
    Assert-True ($timed.Count -eq 4 -and $timed[0].Name -eq 'a::slow' -and $timed[0].Outcome -eq 'ok' -and $timed[0].Seconds -eq 1.234) 'a row with <1.234s> parses to 1.234'
    Assert-True ($null -eq $timed[1].Seconds -and $timed[2].Seconds -eq 0.5 -and $timed[2].Outcome -eq 'ignored' -and $timed[3].Seconds -eq 12) 'a row without a time has none; others parse'
    foreach ($parallelism in 1, 4) {
        New-Failures
        $script:Times = $true
        $script:TimedRows.Clear()
        $script:Evidence = Join-Path $work "evidence-times-$parallelism.tsv"
        [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`n")
        # cmd needs ^< and ^> to echo the angle brackets.
        $clock = New-FakeBinary 'clock' 0 @('test c::one ... ok ^<1.234s^>', 'test c::two ... ok', 'test result: ok. 2 passed; 0 failed; 0 ignored;')
        Invoke-PlannedTests @($clock) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 0) "timed rows keep the row/summary check clean, parallelism ${parallelism}: $($script:Failures -join '; ')"
        $rows = @(Get-Content -LiteralPath $script:Evidence | Select-Object -Skip 1)
        Assert-True ($rows -contains "pkg-clock`tlib`tclock`tc::one`tok`t1.234" -and $rows -contains "pkg-clock`tlib`tclock`tc::two`tok`t") "the sixth column holds the seconds: $($rows -join ' | ')"
        $report = @(Get-TimesReport $script:TimedRows.ToArray())
        Assert-True ($report[0] -like '-- 15 slowest tests*' -and $report[1] -like '*1.234*pkg-clock*c::one' -and ($report -join "`n") -like '*per test binary*1.234 pkg-clock (clock)*') "the report lists the slowest test and the sum per binary: $($report -join ' | ')"
        $script:Times = $false
    }
    $script:Evidence = ''
    $script:TimedRows.Clear()

    # 4. A failing binary, a missing executable, no plan at all.
    New-Failures
    $bad = New-FakeBinary 'bad' 101 @('test x::y ... FAILED', 'test result: FAILED. 0 passed; 1 failed;')
    Invoke-PlannedTests @($a, $bad) 'fixture' 4 (Get-Date) 0 $true
    Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -eq 'test bad (pkg-bad)') 'a failing binary is one failure'

    New-Failures
    $gone = [pscustomobject]@{ Exe = (Join-Path $work 'absent\gone.exe'); Dir = $work; Name = 'gone (pkg-gone)'; Package = 'pkg-gone'; Kind = 'lib'; Target = 'gone' }
    Invoke-PlannedTests @($a, $gone) 'fixture' 1 (Get-Date) 0 $true
    Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like '*cannot run gone (pkg-gone)*') "a missing executable names its target: $($script:Failures -join '; ')"

    New-Failures
    Invoke-PlannedTests @() 'workspace' 8 (Get-Date) 0 $true
    Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like '*lists no test binaries*') 'an empty workspace plan is a failure'
    New-Failures
    Invoke-PlannedTests @() 'sim' 8 (Get-Date) 0 $false
    Assert-True ($script:Failures.Count -eq 0) 'a scoped run may plan nothing'

    # 5. An empty selection that is not a legal zero: a planned binary that ran no test and printed no summary is
    # evidence incomplete, in both modes; a legal zero beside it stays clean.
    foreach ($parallelism in 1, 4) {
        New-Failures
        $silent = New-FakeBinary 'silent' 0 @('running 0 tests')
        $zero = New-FakeBinary 'zero' 0 $empty
        Invoke-PlannedTests @($silent, $zero) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like '*evidence incomplete*silent (pkg-silent)*printed no libtest summary*') "an empty run with no summary is named, parallelism ${parallelism}: $($script:Failures -join '; ')"
    }

    # 5b. Stale evidence: rows of an earlier run in the evidence file do not make a binary that wrote no rows complete.
    New-Failures
    $script:Evidence = Join-Path $work 'evidence-stale.tsv'
    [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`tseconds`npkg-late`tlib`tlate`tlate::one`tok`t`n")
    $late = New-FakeBinary 'late' 0 @('test result: ok. 1 passed; 0 failed; 0 ignored;')
    Invoke-PlannedTests @($late) 'fixture' 1 (Get-Date) 0 $true
    Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -like '*evidence incomplete*late (pkg-late)*0 test rows arrived*') "an old row of the same binary is no evidence for this run: $($script:Failures -join '; ')"
    $script:Evidence = ''

    # 6. Invoke-LineAndLayerChecks: a `python` stub stands for the four tools; their exit codes decide the gate.
    $script:StubCodes = @{}
    $script:StubCalls = New-Object System.Collections.Generic.List[string]
    function python {
        $text = $args -join ' '
        $script:StubCalls.Add($text)
        $key = if ($text -like '*check_layers.py*') { 'layers' } elseif ($text -like '*check_decisions.py*') { 'decisions' } elseif ($text -like '*--mode migration*') { 'migration' } else { 'rust' }
        $global:LASTEXITCODE = if ($script:StubCodes.ContainsKey($key)) { [int]$script:StubCodes[$key] } else { 0 }
        "stub $key"
    }
    foreach ($mode in 'Fast', 'Full') {
        $baseArgs = if ($mode -eq 'Fast') { @('--base', 'main') } else { @() }
        foreach ($case in @(@('rust', 1, 'line gate (Rust)'), @('rust', 2, 'line gate (Rust)'), @('layers', 1, 'layer check'), @('layers', 2, 'layer check'), @('decisions', 1, 'decision numbers'), @('decisions', 2, 'decision numbers'))) {
            New-Failures; $script:StubCodes = @{ $case[0] = $case[1] }; $script:StubCalls.Clear()
            Invoke-LineAndLayerChecks $baseArgs
            Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -eq $case[2]) "$mode propagates exit $($case[1]) of $($case[0]): $($script:Failures -join '; ')"
        }
        New-Failures; $script:StubCodes = @{}; $script:StubCalls.Clear()
        Invoke-LineAndLayerChecks $baseArgs
        $migrations = @($script:StubCalls | Where-Object { $_ -like '*--mode migration*' })
        Assert-True ($script:Failures.Count -eq 0) "$mode with every tool green adds no failure"
        Assert-True ($migrations.Count -eq @($baseArgs).Count / 2 -and @($script:StubCalls | Where-Object { $_ -like '*--mode rust*' }).Count -eq 1) "$mode runs the Rust verdict once and the migration verdict only with a base"
    }
    New-Failures; $script:StubCodes = @{ migration = 1 }
    Invoke-LineAndLayerChecks @('--base', 'main')
    Assert-True ($script:Failures.Count -eq 1 -and $script:Failures[0] -eq 'line gate (migration)') 'a migration finding fails Fast on its own, apart from the Rust verdict'
    Remove-Item function:\python

    Write-Host "gate artifacts: $checks checks passed"
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
