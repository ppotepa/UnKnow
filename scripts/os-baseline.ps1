# Organic speech baseline (packet B0, wave O00). Read-only on the repository: it builds and
# runs only under D:\Temp\os-b0 (never C:, never inside the repository) and locked to
# Cargo.lock. Writes a Markdown digest to D:\Temp\os-b0\facts.md and prints the same text.
# Records: toolchain, commit, dirty-tree count (before and after), the workspace path
# dependency edges, per-crate test counts from `cargo test --workspace --no-fail-fast`,
# and the town hash of seeds 1 to 3 after five days from the headless driver.
# A build broken by other workers is retried after two minutes, up to eight times.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\os-b0'
$env:CARGO_TARGET_DIR = $base
$out = Join-Path $base 'facts.md'
$exe = Join-Path $base 'debug\uknown-headless.exe'
# Town hashes of the probe test (app-headless/src/probe.rs GOLD, culture off, town scenario, five days).
$golden = @{ 1 = '16e9f860096b26e9'; 2 = '9b44f7105e3dd259'; 3 = '2cc253f62d6a1de9' }

$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if ($full.StartsWith('C:', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-baseline: refusing a target folder on C:'; exit 1 }
if ($full.StartsWith($repoFull, [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-baseline: refusing a target folder inside the repository'; exit 1 }

New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo
$lines = New-Object System.Collections.Generic.List[string]
function Add-Line([string]$text) { $lines.Add($text) }

# 1. Identity.
$rustc = (& rustc -V 2>&1 | ForEach-Object { "$_" }) -join ' '
$cargo = (& cargo -V 2>&1 | ForEach-Object { "$_" }) -join ' '
$commit = (& git rev-parse HEAD 2>&1 | ForEach-Object { "$_" }) -join ''
$dirtyBefore = @(& git status --short | Where-Object { $_ -ne '' }).Count

# 2. Dependency DAG from cargo metadata (no network, no lock changes).
$metaText = (& cargo metadata --no-deps --format-version 1 --locked 2>$null | Out-String)
$meta = $metaText | ConvertFrom-Json
$memberIds = @($meta.workspace_members)
$members = @($meta.packages | Where-Object { $memberIds -contains $_.id })
$memberNames = @($members | ForEach-Object { $_.name })
$edges = New-Object System.Collections.Generic.List[string]
foreach ($p in ($members | Sort-Object name)) {
    foreach ($d in $p.dependencies) {
        if ($d.path -and ($memberNames -contains $d.name)) {
            $kind = if ($d.kind) { $d.kind } else { 'normal' }
            $edges.Add(('{0} -> {1} ({2})' -f $p.name, $d.name, $kind))
        }
    }
}

# 3. Build the test binaries; retry when other workers' edits break the build.
$attempt = 0
$buildOk = $false
while ($true) {
    $buildText = (& cargo test --workspace --no-run --locked 2>&1 | ForEach-Object { "$_" }) -join "`n"
    if ($LASTEXITCODE -eq 0) { $buildOk = $true; break }
    if ($attempt -ge 8) { break }
    $attempt++
    Start-Sleep -Seconds 120
}
$buildNote = if ($buildOk) { "test build ok after $attempt retr" + $(if ($attempt -eq 1) { 'y' } else { 'ies' }) } else { "test build FAILED after $attempt retries" }

# 4. Test counts per crate.
$norm = @{}
# Every target (lib, bin, integration test) maps to its package; test binaries are named after the target.
foreach ($p in $members) {
    foreach ($t in $p.targets) { $norm[($t.name -replace '-', '_')] = $p.name }
}
$counts = [ordered]@{}
foreach ($n in $memberNames) { $counts[$n] = [pscustomobject]@{ passed = 0; failed = 0; ignored = 0; results = 0 } }
$unmapped = New-Object System.Collections.Generic.List[string]
$failedNames = New-Object System.Collections.Generic.List[string]
$testText = ''
$testExit = -1
if ($buildOk) {
    $testText = (& cargo test --workspace --no-fail-fast --locked 2>&1 | ForEach-Object { "$_" }) -join "`n"
    $testExit = $LASTEXITCODE
    $current = $null
    foreach ($line in ($testText -split "`n")) {
        if ($line -match '^test (\S+) \.\.\. FAILED$') { $failedNames.Add(('{0}: {1}' -f $current, $Matches[1])) }
        if ($line -match 'Running .*[\\/]deps[\\/]([A-Za-z0-9_]+)-[0-9a-f]+\.exe\)') {
            $exeName = $Matches[1]
            $current = $null
            if ($norm.ContainsKey($exeName)) { $current = $norm[$exeName] }
            else { $unmapped.Add($exeName) }
        }
        elseif ($line -match 'Doc-tests (\S+)') {
            $docName = $Matches[1] -replace '-', '_'
            $current = if ($norm.ContainsKey($docName)) { $norm[$docName] } else { $null }
        }
        elseif ($line -match 'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored') {
            if ($current) {
                $c = $counts[$current]
                $c.passed += [int]$Matches[1]; $c.failed += [int]$Matches[2]; $c.ignored += [int]$Matches[3]; $c.results++
            }
        }
    }
}

# 5. Seeds 1 to 3: five-day town hash from the headless driver (default options: town, living off, culture off).
$hashRows = New-Object System.Collections.Generic.List[string]
$hashOk = $false
if ($buildOk) {
    & cargo build -p app-headless --locked 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0 -and (Test-Path $exe)) {
        foreach ($seed in 1..3) {
            $text = (& $exe --seed $seed --days 5 2>$null | Out-String)
            $h = if ($text -match 'state hash ([0-9a-f]{16})') { $Matches[1] } else { 'none' }
            $same = if ($h -eq $golden[$seed]) { 'same as GOLD' } else { 'differs from GOLD' }
            $hashRows.Add(('| {0} | {1} | {2} | {3} |' -f $seed, $h, $golden[$seed], $same))
        }
        $hashOk = $true
    }
}

# 6. Digest.
Add-Line '# Organic speech baseline: raw facts (os-baseline.ps1)'
Add-Line ''
Add-Line ('Generated {0} by `scripts/os-baseline.ps1`; target `{1}`.' -f (Get-Date -Format 'yyyy-MM-dd HH:mm'), $base)
Add-Line ''
Add-Line '## Identity'
Add-Line ''
Add-Line ('- commit: `{0}`' -f $commit)
Add-Line ('- rustc: `{0}`' -f $rustc)
Add-Line ('- cargo: `{0}`' -f $cargo)
Add-Line ('- dirty entries before run: {0}' -f $dirtyBefore)
Add-Line ('- build: {0}' -f $buildNote)
Add-Line ''
Add-Line ('## Workspace path dependency edges ({0} members, {1} edges)' -f $members.Count, $edges.Count)
Add-Line ''
foreach ($e in $edges) { Add-Line ('- {0}' -f $e) }
Add-Line ''
Add-Line '## Test counts (cargo test --workspace --no-fail-fast)'
Add-Line ''
Add-Line '| Crate | Passed | Failed | Ignored | Result lines |'
Add-Line '|---|---:|---:|---:|---:|'
$tp = 0; $tf = 0; $ti = 0
foreach ($k in $counts.Keys) {
    $c = $counts[$k]
    $tp += $c.passed; $tf += $c.failed; $ti += $c.ignored
    Add-Line ('| {0} | {1} | {2} | {3} | {4} |' -f $k, $c.passed, $c.failed, $c.ignored, $c.results)
}
Add-Line ('| **total** | **{0}** | **{1}** | **{2}** | |' -f $tp, $tf, $ti)
Add-Line ''
Add-Line ('test run exit code: {0}; unmapped test binaries: {1}' -f $testExit, $(if ($unmapped.Count) { $unmapped -join ', ' } else { 'none' }))
Add-Line ''
Add-Line ('Failing tests: {0}' -f $(if ($failedNames.Count) { '' } else { 'none' }))
foreach ($f in $failedNames) { Add-Line ('- {0}' -f $f) }
Add-Line ''
Add-Line '## Town hash, seeds 1 to 3, five days (headless, culture off)'
Add-Line ''
if ($hashOk) {
    Add-Line '| Seed | State hash | GOLD (probe.rs) | Comparison |'
    Add-Line '|---:|---|---|---|'
    foreach ($r in $hashRows) { Add-Line $r }
} else {
    Add-Line 'Not run: the headless driver did not build. The hash is also asserted in app-headless/src/probe.rs GOLD (test only).'
}
Add-Line ''
Add-Line '## Working tree after run'
Add-Line ''
$dirtyAfter = @(& git status --short | Where-Object { $_ -ne '' }).Count
Add-Line ('- dirty entries after run: {0} (the run must not change the tree)' -f $dirtyAfter)

Set-Content -Path $out -Value $lines -Encoding utf8
$lines | ForEach-Object { Write-Output $_ }
Write-Output ''
Write-Output ('os-baseline: facts in {0}' -f $out)
if (-not $buildOk) { exit 1 }
exit 0
