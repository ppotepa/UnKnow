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
    New-File 'crates/golden/Cargo.toml' "[package]`nname = `"golden`"`n"
    New-File 'crates/reader/Cargo.toml' "[package]`nname = `"reader`"`n[dependencies]`ngolden = { path = `"../golden`" }`n"
    New-File 'crates/app-game/Cargo.toml' "[package]`nname = `"app-game`"`n"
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
    $p = Plan @('docs/lingua.md', 'README.md')
    Assert-True ($p.Crates.Count -eq 0 -and (Text $p) -match 'run: nothing' -and (Text $p) -match 'not run: 2 documentation paths') 'docs run nothing and say so'
    Assert-True ((Text (Plan @())) -match 'run: nothing') 'no change runs nothing'
    $p = Plan @('Cargo.toml', 'misc/x.txt')
    Assert-True ((Text $p) -match 'not run: 2 other paths') 'unmapped paths are counted as not run'

    # git output: spaces, renames across packages, untracked files.
    $porcelain = " M crates/sim/src/a b.rs`0R  crates/b/src/new.rs`0crates/a/src/old.rs`0?? scripts/new one.py`0D  crates/old/src/x.rs`0"
    $paths = @(ConvertFrom-PorcelainZ $porcelain)
    Assert-True ($paths.Count -eq 5) "five paths, both ends of the rename: $($paths -join '|')"
    Assert-True ($paths -contains 'crates/a/src/old.rs' -and $paths -contains 'crates/b/src/new.rs' -and $paths -contains 'crates/sim/src/a b.rs') 'rename ends and a space survive'
    Assert-True (@(ConvertFrom-DiffZ "scripts/a b.py`0docs/x.md`0`r`n").Count -eq 2) 'diff -z paths are split on NUL'
    $p = Plan $paths
    Assert-True (($p.Crates -join ',') -eq 'a,b,sim') 'the rename across packages selects both'

    # The real union of the pipelines: a committed crates/town/src/features.rs and a local scripts/check_talk_graph.py.
    # One path on each side must stay two paths (string + string would glue them), and check_talk_graph.py maps to its tests.
    $u = @(Merge-ChangedPaths @(ConvertFrom-DiffZ "crates/town/src/features.rs`0") @(ConvertFrom-PorcelainZ " M scripts/check_talk_graph.py`0"))
    Assert-True ($u.Count -eq 2 -and $u -contains 'crates/town/src/features.rs' -and $u -contains 'scripts/check_talk_graph.py') "one path per side stays two paths: $($u -join '|')"
    $p = Plan $u
    Assert-True (($p.Crates -join ',') -eq 'town' -and ($p.Python -join ',') -eq 'test_check_talk.py,test_check_talk_run.py') "the helper runs its real tests: $($p.Python -join ',')"
    Assert-True ($p.Unmapped.Count -eq 0) 'nothing is unmapped there'

    # 0, 1 and many paths on each side; duplicates across sides; spaces; backslashes; renames.
    Assert-True (@(Merge-ChangedPaths @() @()).Count -eq 0) 'zero and zero'
    Assert-True (@(Merge-ChangedPaths @() @(ConvertFrom-PorcelainZ "?? a b.py`0")).Count -eq 1) 'zero and one'
    Assert-True (@(Merge-ChangedPaths @(ConvertFrom-DiffZ "x.rs`0") @()).Count -eq 1) 'one and zero'
    $u = @(Merge-ChangedPaths @(ConvertFrom-DiffZ "b.rs`0a.rs`0c d.rs`0") @(ConvertFrom-PorcelainZ " M a.rs`0?? e.rs`0 M c d.rs`0"))
    Assert-True (($u -join '|') -eq 'a.rs|b.rs|c d.rs|e.rs') "many and many, deduplicated after the union, in order: $($u -join '|')"
    $u = @(Merge-ChangedPaths @('crates\a\x.rs') @(ConvertFrom-DiffZ "crates/a/x.rs`0"))
    Assert-True ($u.Count -eq 1 -and $u[0] -eq 'crates/a/x.rs') 'backslashes are normalised before the duplicates go'
    $u = @(Merge-ChangedPaths @() @(ConvertFrom-PorcelainZ "R  crates/b/new.rs`0crates/a/old.rs`0"))
    Assert-True (($u -join '|') -eq 'crates/a/old.rs|crates/b/new.rs') 'both ends of a rename survive the union'

    # trace_compare_mcl.py and trace-compare.py have no test: they are named, not silently dropped.
    $p = Plan @('scripts/trace_compare_mcl.py', 'scripts/trace-compare.py', 'Cargo.toml')
    Assert-True ($p.Python.Count -eq 0 -and ($p.Unmapped -join '|') -eq 'Cargo.toml|scripts/trace-compare.py|scripts/trace_compare_mcl.py') "unassigned paths: $($p.Unmapped -join '|')"
    Assert-True ((Text $p) -match 'UNMAPPED: scripts/trace_compare_mcl.py') 'the printout says UNMAPPED'

    # Golden-only and ui-baseline-only changes select the compiled tests that read them.
    $p = Plan @('golden/town-pin-lines.txt')
    Assert-True (($p.Crates -join ',') -eq 'town' -and $p.Unmapped.Count -eq 0) 'a golden file with a crate prefix selects that crate'
    $p = Plan @('golden/town-organic.txt')
    Assert-True (($p.Crates -join ',') -eq 'town') 'the standing town hashes belong to the town (their runs are of -Merge and -Full)'
    $p = Plan @('golden/profile-full.txt')
    Assert-True (($p.Crates -join ',') -eq 'golden,reader') "a golden file with no crate prefix selects the readers of the golden crate: $($p.Crates -join ',')"
    $p = Plan @('docs/ui-baseline/before/x.png')
    Assert-True (($p.Crates -join ',') -eq 'app-game') 'the ui baseline selects the app-game tests'

    # -Full says what it does not contain.
    Assert-True ((Get-FullGaps) -join ';' -match 'talk-tui' -and (Get-FullGaps) -join ';' -match 'Python') 'Full lists its gaps'

    Write-Host "gate paths: $checks checks passed"
}
finally {
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
