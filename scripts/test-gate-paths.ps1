#Requires -Version 7.0
# Controls for the plan of gate.ps1 -Fast (scripts/gate-plan.ps1): paths in, checks out, on a synthetic checkout.
# No git, no cargo. Run with: pwsh -NoProfile -File scripts/test-gate-paths.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'gate-plan.ps1')

$root = Join-Path ([IO.Path]::GetTempPath()) ("gate paths " + [Guid]::NewGuid().ToString('N'))
$checks = 0
function Assert-True($Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
    $script:checks++
}
function New-File([string]$Relative, [string]$Text = '') {
    $full = Join-Path $root $Relative
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $full) | Out-Null
    [IO.File]::WriteAllText($full, $Text)
}
function Plan([string[]]$Paths) { Get-FastPlan $Paths $root }
function Text($Plan) { (Format-FastPlan $Plan) -join "`n" }

try {
    foreach ($c in 'sim', 'a', 'b', 'grammar', 'lingua', 'town') { New-File "crates/$c/Cargo.toml" "[package]`nname = `"$c`"`n" }
    New-File 'crates/worldgraph/Cargo.toml' "[package]`nname = `"worldgraph`"`n"
    New-File 'crates/world/Cargo.toml' "[package]`nname = `"world`"`n[dependencies]`nworldgraph = { path = `"../worldgraph`" }`n"
    New-File 'crates/consumer/Cargo.toml' "[package]`nname = `"consumer`"`n[dependencies]`nworld = { path = `"../world`" }`n"
    New-File 'tools/talk-tui/Cargo.toml'
    New-File 'tools/loose/readme.txt'
    foreach ($f in 'check-talk.py', 'test_check_talk.py', 'test_check_talk_run.py', 'compare-gate.py', 'test_compare_gate.py', 'lone-script.py',
        'gate.ps1', 'test-gate-artifacts.ps1', 'test-gate-v4.ps1', 'test-gate-paths.ps1', 'validate-refactor.ps1') { New-File "scripts/$f" }

    # Only world data: worldgraph and everything that depends on it, through others too.
    $p = Plan @('world/packs/town/new.txt')
    Assert-True (($p.Crates -join ',') -eq 'consumer,world,worldgraph') "world selects worldgraph and dependents: $($p.Crates -join ',')"
    Assert-True ((Text $p) -match 'world data changed') 'the line says why'

    # Only talk-tui.
    $p = Plan @('tools/talk-tui/src/main.rs')
    Assert-True ($p.Crates.Count -eq 0 -and ($p.Tools -join ',') -eq 'talk-tui') 'talk-tui runs its own manifest'
    Assert-True ((Text $p) -match 'run: cargo test tools/talk-tui') 'and says so'
    $p = Plan @('tools/loose/readme.txt', 'tools/gone/x.rs')
    Assert-True ($p.Tools.Count -eq 0 -and ($p.Skipped -join '|') -match 'tools/loose \(no Cargo.toml\)') 'a tool without a manifest is skipped by name'

    # Only check-talk.py, and its tests changed alone.
    $p = Plan @('scripts/check-talk.py')
    Assert-True (($p.Python -join ',') -eq 'test_check_talk.py,test_check_talk_run.py') "check-talk.py runs both Python tests: $($p.Python -join ',')"
    $p = Plan @('scripts/test_check_talk_run.py')
    Assert-True (($p.Python -join ',') -eq 'test_check_talk_run.py') 'a test file runs itself'
    $p = Plan @('scripts/compare-gate.py')
    Assert-True (($p.Python -join ',') -eq 'test_compare_gate.py') 'a dash in the script name becomes an underscore'
    $p = Plan @('scripts/lone-script.py', 'scripts/validate-refactor.ps1')
    Assert-True ($p.Python.Count -eq 0 -and $p.Pwsh.Count -eq 0 -and $p.Skipped.Count -eq 2) 'scripts without a local test are listed as not run'
    Assert-True ((Text $p) -match 'not run: scripts/lone-script.py \(no local test\)') 'the printout says it'

    # gate.ps1 runs the three PowerShell tests.
    $p = Plan @('scripts/gate.ps1')
    Assert-True (($p.Pwsh -join ',') -eq 'test-gate-artifacts.ps1,test-gate-paths.ps1,test-gate-v4.ps1') "gate.ps1 runs its tests: $($p.Pwsh -join ',')"

    $p = Plan @('scripts/gate-plan.ps1')
    Assert-True ($p.Pwsh.Count -eq 3) 'the plan helper runs the tests of its family'

    # A move between two crates, a deletion, and a crate with a space in a path.
    $p = Plan @('crates/a/src/x.rs', 'crates/b/src/x.rs', 'crates/old/src/x.rs', 'crates/sim/src/with space.rs')
    Assert-True (($p.Crates -join ',') -eq 'a,b,sim') "both live ends of a move; the deleted crate is dropped: $($p.Crates -join ',')"
    $p = Plan @('crates/lingua/src/lib.rs')
    Assert-True ($p.Bench -and ($p.Crates -join ',') -eq 'lingua,town') 'lingua selects town and the bench'

    # Documentation only, and nothing at all.
    $p = Plan @('docs/lingua.md', 'LOG.md')
    Assert-True ($p.Crates.Count -eq 0 -and (Text $p) -match 'run: nothing' -and (Text $p) -match 'not run: 2 documentation paths') 'docs run nothing and say so'
    Assert-True ((Text (Plan @())) -match 'run: nothing') 'no change runs nothing'
    $p = Plan @('Cargo.toml', 'golden/x.txt')
    Assert-True ((Text $p) -match 'not run: 2 other paths') 'unmapped paths are counted as not run'

    # git output: spaces, renames across packages, untracked files.
    $porcelain = " M crates/sim/src/a b.rs`0R  crates/b/src/new.rs`0crates/a/src/old.rs`0?? scripts/new one.py`0D  crates/old/src/x.rs`0"
    $paths = @(ConvertFrom-PorcelainZ $porcelain)
    Assert-True ($paths.Count -eq 5) "five paths, both ends of the rename: $($paths -join '|')"
    Assert-True ($paths -contains 'crates/a/src/old.rs' -and $paths -contains 'crates/b/src/new.rs' -and $paths -contains 'crates/sim/src/a b.rs') 'rename ends and a space survive'
    Assert-True (@(ConvertFrom-DiffZ "scripts/a b.py`0docs/x.md`0`r`n").Count -eq 2) 'diff -z paths are split on NUL'
    $p = Plan $paths
    Assert-True (($p.Crates -join ',') -eq 'a,b,sim') 'the rename across packages selects both'

    # -Full says what it does not contain.
    Assert-True ((Get-FullGaps) -join ';' -match 'talk-tui' -and (Get-FullGaps) -join ';' -match 'Python') 'Full lists its gaps'

    Write-Host "gate paths: $checks checks passed"
}
finally {
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
