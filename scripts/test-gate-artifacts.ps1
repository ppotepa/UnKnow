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
    Assert-True ($json.Odd.Count -eq 1 -and $json.Text.Count -eq 1 -and $json.Messages.Count -eq 1) 'odd, plain and message lines are kept apart'
    Assert-True (@(Get-TestPlan @($json.Artifacts + $json.Artifacts)).Count -eq 2) 'a repeated artifact is planned once'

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
        [IO.File]::WriteAllText($script:Evidence, "package`tkind`ttarget`ttest`toutcome`n")
        $zero = New-FakeBinary 'zero' 0 $empty
        Invoke-PlannedTests @($a, $b, $zero) 'fixture' $parallelism (Get-Date) 0 $true
        Assert-True ($script:Failures.Count -eq 0) "a clean plan, parallelism $parallelism, adds no failure: $($script:Failures -join '; ')"
        $rows = @(Get-Content -LiteralPath $script:Evidence | Select-Object -Skip 1)
        Assert-True ($rows.Count -eq 4 -and ($rows -contains "pkg-a`tlib`ta`ta::two`tignored")) "evidence rows, parallelism $parallelism"
    }
    $script:Evidence = ''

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

    Write-Host "gate artifacts: $checks checks passed"
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
