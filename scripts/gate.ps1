<#
 gate: the one check every worker and the coordinator runs (docs/tools.md).
   gate.ps1 [-Fast] [-Base REF]     the crates changed against REF (default main; committed and uncommitted): cargo test and clippy; lingua-bench --check when crates/lingua changed (the default)
                                    -Base REF: the commits of REF...HEAD (a commit, branch or tag). An unknown REF is bad use (exit 2) before anything is built. -Base applies to -Fast only.
   gate.ps1 -Full                   the whole workspace: its test binaries built once and run 8 at a time (83 s became 29 s, the same 1,935 tests), doc tests, clippy, lingua-bench --check
   gate.ps1 -Full -Sequential      the same workspace checks with test executables run sequentially by Cargo
   gate.ps1 -Measure [-Days 30]     release headless run, seeds 1 to 5, --living on --speech organic --speech-metrics: one Markdown table
   gate.ps1 -Measure -Save FILE     also writes the table to FILE; -Compare FILE prints the table with the saved values beside each change
   Every mode takes -Target DIR (CARGO_TARGET_DIR); a target on C:, inside the repository or on a drive with under 3 GB free is refused.
 Exit codes: 0 ok; 1 a failure; 2 bad use. The last line is "gate: ok (<mode>, <s> s)" or "gate: FAILED (<what>)".
 Cargo output is filtered to errors, warnings, failures and test results; -Log FILE overrides <target>\gate-last.log for the whole output.
#>
param(
    [switch]$Fast,
    [string]$Base = 'main',
    [switch]$Full,
    [switch]$Measure,
    [ValidateRange(1, 10000)][int]$Days = 30,
    [string]$Save = '',
    [string]$Compare = '',
    [string]$Target = '',
    [switch]$Sequential,
    [string]$Log = '',
    [string]$Evidence = ''
)
$ErrorActionPreference = 'Continue'
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
# The hard-link notes are this drive's incremental cache, not a problem in the code.
$Keep = '^(error|warning(?!: hard linking))|^\s*-->|^failures:|^----|test result:|FAILED|panicked'
$script:Failures = New-Object System.Collections.Generic.List[string]
$script:LogPath = ''
$Invariant = [Globalization.CultureInfo]::InvariantCulture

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
    $out = @(& cargo @CargoArgs 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $secs = [math]::Round(((Get-Date) - $t0).TotalSeconds)
    $built = @($out | Where-Object { $_ -match '^\s*Compiling ' }).Count
    Say "   ($secs s, $built crates compiled)"
    Write-StepTiming $Name $secs $built
    $out | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    foreach ($line in $out) { if ($line -match $Keep -and $line -notmatch 'ok\. 0 passed; 0 failed') { Say $line } }
    if ($code -ne 0) { $script:Failures.Add($Name) }
}

# The documents (decision 300): set, sizes, headings and every reference to docs/. No cargo involved.
function Invoke-DocsCheck {
    Say '-- docs-check'
    $out = @(& python -I (Join-Path $Repo 'scripts/docs-check.py') 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $out | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    foreach ($line in $out) { if ($line -notmatch '^docs-check: .* KB') { Say "   $line" } }
    if ($code -ne 0) { $script:Failures.Add('docs-check') }
}

# The paths changed on this branch against $Base (main by default), committed or not. Status lines are "XY path".
function Get-ChangedPaths {
    $committed = @(& git -C $Repo diff --name-only "$Base...HEAD")
    if ($LASTEXITCODE -ne 0) { throw "git cannot diff against $Base" }
    $status = @(& git -C $Repo status --porcelain)
    if ($LASTEXITCODE -ne 0) { throw 'git status failed' }
    $paths = New-Object System.Collections.Generic.List[string]
    foreach ($p in $committed) { if ($p) { $paths.Add($p.Trim()) } }
    foreach ($s in $status) {
        if ($s.Length -lt 4) { continue }
        $p = $s.Substring(3).Trim('"')
        if ($p -match ' -> ') { $p = ($p -split ' -> ')[-1] }
        $paths.Add($p.Trim('"'))
    }
    return , $paths.ToArray()
}

function Invoke-Fast {
    Invoke-DocsCheck
    $paths = Get-ChangedPaths
    $names = @{}
    $linguaChanged = $false
    $outside = 0
    foreach ($p in $paths) {
        $n = $p -replace '\\', '/'
        if ($n -match '^languages/') {
            foreach ($package in 'grammar', 'lingua', 'town') { $names[$package] = $true }
            $linguaChanged = $true
        } elseif ($n -match '^crates/([^/]+)/') {
            $names[$matches[1]] = $true
            if ($matches[1] -in 'grammar', 'lingua') {
                $names['lingua'] = $true
                $names['town'] = $true
                $linguaChanged = $true
            }
        }
        else { $outside++ }
    }
    # A deleted crate has no Cargo.toml any more: nothing to test.
    $crates = @($names.Keys | Where-Object { Test-Path -LiteralPath (Join-Path $Repo "crates/$_/Cargo.toml") } | Sort-Object)
    if ($crates.Count -eq 0 -and -not $linguaChanged) {
        Say "no crate changed against $Base or in the worktree: nothing to check"
    }
    if ($crates.Count -gt 0) {
        $pArgs = @(foreach ($c in $crates) { '-p'; $c })
        Invoke-TestsParallel $pArgs ($crates -join ' ')
        Invoke-Step ("clippy " + ($crates -join ' ')) (@('clippy') + $pArgs + '--tests')
    }
    if ($linguaChanged) {
        Invoke-Step 'lingua-bench --check' @('run', '--release', '-p', 'lingua-bench', '--', '--check')
    }
    if ($outside -gt 0) { Say "note: $outside changed paths outside crates/ are not mapped to a crate; -Full covers them" }
}

# The workspace's test binaries, built once and run side by side (cargo runs them one after another:
# 53 s in all on 2026-12-15, the longest 16 s). Each runs in its package's folder with the variables
# cargo gives it, as `cargo test` would; doc tests run after, through cargo.
function Invoke-TestsParallel([string[]]$Scope = @('--workspace'), [string]$Label = 'workspace', [int]$Parallelism = 8) {
    Say "-- test $Label ($Parallelism test binaries at a time)"
    $t0 = Get-Date
    $raw = @(& cargo test @Scope --no-run --message-format=json 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $raw | Where-Object { $_ -notmatch '^\{' } | Add-Content -LiteralPath $script:LogPath -Encoding utf8
    $bins = @(foreach ($l in $raw) {
            if ($l -notmatch '^\{"reason":"compiler-artifact"') { continue }
            $a = $l | ConvertFrom-Json
            if ($a.profile.test -and $a.executable) {
                $package = Split-Path -Leaf (Split-Path -Parent $a.manifest_path)
                $kind = $a.target.kind[0]
                [pscustomobject]@{ Exe = $a.executable; Dir = Split-Path -Parent $a.manifest_path
                    Name = "$($a.target.name) ($package)"; Package = $package; Kind = $kind; Target = $a.target.name }
            }
        })
    $built = @($raw | Where-Object { $_ -match '"reason":"compiler-artifact"' -and $_ -match '"fresh":false' }).Count
    if ($code -ne 0) {
        foreach ($l in $raw) {
            if ($l -notmatch '^\{"reason":"compiler-message"') { continue }
            $rendered = ($l | ConvertFrom-Json).message.rendered
            if ($rendered) {
                Add-Content -LiteralPath $script:LogPath -Value $rendered -Encoding utf8
                if ($rendered -match '^error') { Say $rendered }
            }
        }
        $script:Failures.Add("test $Label (build)"); return
    }
    $testArgs = if ($Evidence) { '--format pretty' } else { '-q' }
    $liveLog = if ($Sequential -and $Evidence) { "$Evidence.live" } else { '' }
    if ($liveLog) { [IO.File]::WriteAllText($liveLog, '') }
    $passed = 0; $failed = 0
    $bins | ForEach-Object -Parallel {
            $b = $_
            $psi = [Diagnostics.ProcessStartInfo]::new($b.Exe, $using:testArgs)
            $psi.WorkingDirectory = $b.Dir
            $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true; $psi.UseShellExecute = $false
            $psi.Environment['CARGO_MANIFEST_DIR'] = $b.Dir
            $p = [Diagnostics.Process]::Start($psi)
            $err = $p.StandardError.ReadToEndAsync()
            $progress = $using:liveLog
            if ($progress) {
                $live = [IO.StreamWriter]::new($progress, $true)
                $live.AutoFlush = $true
                $buffer = [Text.StringBuilder]::new()
                try {
                    $live.WriteLine("== $($b.Name)")
                    while ($null -ne ($line = $p.StandardOutput.ReadLine())) {
                        [void]$buffer.AppendLine($line)
                        $live.WriteLine($line)
                    }
                    $out = $buffer.ToString()
                } finally { $live.Dispose() }
            } else {
                $out = $p.StandardOutput.ReadToEnd()
            }
            $p.WaitForExit()
            [pscustomobject]@{ Artifact = $b; Code = $p.ExitCode; Text = $out + $err.Result }
        } -ThrottleLimit $Parallelism | ForEach-Object {
        $r = $_
        $artifact = $r.Artifact
        Add-Content -LiteralPath $script:LogPath -Value "== $($artifact.Name)`n$($r.Text)" -Encoding utf8
        if ($Evidence) {
            foreach ($m in [regex]::Matches($r.Text, '(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)\b')) {
                $row = ($artifact.Package, $artifact.Kind, $artifact.Target, $m.Groups[1].Value, $m.Groups[2].Value) -join "`t"
                Add-Content -LiteralPath $Evidence -Value $row -Encoding utf8
            }
        }
        foreach ($m in [regex]::Matches($r.Text, '(\d+) passed; (\d+) failed')) { $passed += [int]$m.Groups[1].Value; $failed += [int]$m.Groups[2].Value }
        if ($r.Code -ne 0) {
            Say "FAILED: $($artifact.Name)"
            foreach ($line in ($r.Text -split "`n")) { if ($line -match $Keep) { Say $line.TrimEnd() } }
            $script:Failures.Add("test $($artifact.Name)")
        }
    }
    $secs = [math]::Round(((Get-Date) - $t0).TotalSeconds)
    Say "   test result: $passed passed; $failed failed; $($bins.Count) binaries ($secs s, $built crates compiled)"
    Write-StepTiming "test $Label" $secs $built
    # The workspace has no doc tests today (2026-12-15: 0 in every crate); -Full still runs them, -Fast does not.
    if ($Label -eq 'workspace') { Invoke-Step 'doc tests' (@('test') + $Scope + '--doc') }
}

function Invoke-Full {
    Invoke-DocsCheck
    $parallelism = if ($Sequential) { 1 } else { 8 }
    Invoke-TestsParallel -Parallelism $parallelism
    Invoke-Step 'clippy workspace' @('clippy', '--workspace', '--tests')
    Invoke-Step 'lingua-bench --check' @('run', '--release', '-p', 'lingua-bench', '--', '--check')
    Invoke-V4Suites
}

# The v4 dialogue suites (fixtures/dialogs/v4-*.txt, with their .expect.txt rows): REPORTING ONLY, they never fail the gate.
# Each is played by the headless binary and checked by scripts/check-owner.py; the counts go to the output for the coordinator.
function Invoke-V4Suites {
    $files = @(Get-ChildItem -LiteralPath (Join-Path $Repo 'fixtures\dialogs') -Filter 'v4-*.txt' | Where-Object { $_.Name -notlike '*.expect.txt' })
    if ($files.Count -eq 0) { return }
    Say '-- v4 dialogue suites (reporting only)'
    & cargo build --release -p app-headless 2>&1 | Out-Null
    $exe = Join-Path $dir 'release\uknown-headless.exe'
    if (-not (Test-Path -LiteralPath $exe)) { Say '   note: uknown-headless was not built; the v4 suites were not run'; return }
    foreach ($f in $files) {
        $name = $f.BaseName
        $out = Join-Path $dir "v4\$name"
        New-Item -ItemType Directory -Force -Path $out | Out-Null
        & $exe dialogs --suite $f.FullName --profile full --out $out 2>&1 | Out-Null
        $dialogue = Get-ChildItem -LiteralPath $out -Filter '*.dialogue.txt' | Select-Object -First 1
        $expect = Join-Path $Repo "fixtures\dialogs\$name.expect.txt"
        if ($dialogue -and (Test-Path -LiteralPath $expect)) {
            $line = (& python (Join-Path $PSScriptRoot 'check-owner.py') $dialogue.FullName $expect 2>&1 | Select-Object -Last 1)
            Say "   ${name}: $line"
        } else { Say "   ${name}: no dialogue made" }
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

# --- main ---
$modes = @($Fast, $Full, $Measure) | Where-Object { $_ }
if (@($modes).Count -gt 1) { Stop-BadUse 'choose one of -Fast, -Full, -Measure' }
if (($Save -or $Compare) -and -not $Measure) { Stop-BadUse '-Save and -Compare need -Measure' }
if ($Sequential -and -not $Full) { Stop-BadUse '-Sequential needs -Full' }
$mode = if ($Full) { 'full' } elseif ($Measure) { 'measure' } else { 'fast' }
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
if ($Evidence) {
    [IO.File]::WriteAllText($Evidence, "package`tkind`ttarget`ttest`toutcome`n")
}

$sw = [Diagnostics.Stopwatch]::StartNew()
try {
    switch ($mode) {
        'fast' { Invoke-Fast }
        'full' { Invoke-Full }
        'measure' { Invoke-Measure }
    }
}
catch {
    $script:Failures.Add($_.Exception.Message)
}
$secs = [int][math]::Round($sw.Elapsed.TotalSeconds)
if ($script:Failures.Count -gt 0) {
    Say "gate: FAILED ($($script:Failures -join '; '))"
    exit 1
}
Say "gate: ok ($mode, $secs s)"
exit 0
