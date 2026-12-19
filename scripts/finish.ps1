#Requires -Version 7.0
<#
 finish: the whole check at the end of the language graph migration, as one resumable list of steps.
   finish.ps1 -Target DIR                 resume: run the build and test steps from the first one that is not ok
   finish.ps1 -Target DIR -From STEP      run the build and test steps from STEP to the end of their list
   finish.ps1 -Target DIR -Only STEP      run one step, a post-run step included (it refuses when an input is missing)
   finish.ps1 -List                       print every step with its state and command; runs nothing

 -Target DIR   CARGO_TARGET_DIR for every cargo step: an absolute folder on a drive other than C:, with 3 GB free,
               outside the repository. Required for every run; there is no default.
 -Evidence DIR logs and post-run outputs (default E:\uknown-lingua-evidence\finish), outside the repository.
 -Engine FILE  headless release binary for the post-run steps (default <Target>\release\uknown-headless.exe).

 Build and test steps, in order: check each crate (the packet's eleven first, then the other workspace members),
 then check --all-targets, clippy --tests (the form gate.ps1 -Full runs), test each crate with four test threads,
 doc tests, lingua-bench --check, the two release builds and the sizes of the binaries.
 Every cargo call goes through scripts/slot.ps1 (one heavy command at a time, CARGO_BUILD_JOBS=4, four test threads).

 Post-run steps (check-talk, cases-generate, cases-check, probe-native, campaign-run, campaign-analyze) are never
 run by a sweep: a sweep prints their command. Each runs only with -Only NAME, and refuses when an input file is
 missing or when its output already exists (use a new -Evidence folder for a retry).

 One log per step: <Evidence>\<step>.log. The first line holds the tree fingerprint (HEAD plus the diff against
 HEAD, hashed); the last line holds the exit code and seconds. A step is ok only when its last line says exit 0;
 a log without that line is "interrupted", and a step with no log is "pending" (build and test) or "printed" (post-run).
 A summary line per step: state, seconds, first error (file:line and the message), and errors per file.

 Exit codes: 0 complete (every step ok on one tree); 1 a step failed (the run stopped there; run again without
 arguments to go on from it); 2 bad use or a refused -Only; 3 incomplete (nothing failed, but some steps are not run
 or ran on different trees).
#>
param(
    [string]$Target = '',
    [string]$Evidence = 'E:\uknown-lingua-evidence\finish',
    [string]$Engine = '',
    [string]$From = '',
    [string]$Only = '',
    [switch]$List
)

$ErrorActionPreference = 'Continue'
$PSNativeCommandUseErrorActionPreference = $false
$Repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).ProviderPath
$Slot = Join-Path $Repo 'scripts\slot.ps1'
$Probe = Join-Path $Repo 'scripts\probe.ps1'
$Utf8 = [Text.UTF8Encoding]::new($false)
$Evidence = [IO.Path]::GetFullPath($Evidence)

function Say([string]$Text) { [Console]::Out.WriteLine($Text) }

function Stop-BadUse([string]$Text) {
    Say "finish: bad use: $Text"
    exit 2
}

function New-Step([string]$Name, [string]$Group, [string[]]$Argv, [string[]]$Requires = @(), [string[]]$Fresh = @(),
    [string]$Kind = 'native', [string]$Note = '') {
    [pscustomobject]@{ Name = $Name; Group = $Group; Argv = $Argv; Requires = $Requires; Fresh = $Fresh; Kind = $Kind; Note = $Note }
}

# The steps in run order. $T is the target folder, $E the evidence folder, $X the headless release binary.
function Get-Steps([string]$T, [string]$E, [string]$X) {
    $first = @('kernel', 'grammar', 'lingua', 'world', 'sim', 'mind', 'know', 'overmind', 'town', 'app-headless', 'app-game')
    $others = @(Get-ChildItem -LiteralPath (Join-Path $Repo 'crates') -Directory |
        Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'Cargo.toml') } |
        ForEach-Object { $_.Name } | Where-Object { $_ -notin $first } | Sort-Object)
    $crates = @($first + $others)
    $cargo = @('pwsh', '-NoProfile', '-File', $Slot, $T, 'cargo')
    $viaSlot = @('pwsh', '-NoProfile', '-File', $Slot, $T)
    $py = @('python', '-B')
    $steps = [Collections.Generic.List[object]]::new()

    foreach ($c in $crates) { $steps.Add((New-Step "check-$c" 'build' ($cargo + @('check', '-p', $c)))) }
    $steps.Add((New-Step 'check-workspace' 'build' ($cargo + @('check', '--workspace', '--all-targets'))))
    $steps.Add((New-Step 'clippy-workspace' 'build' ($cargo + @('clippy', '--workspace', '--tests'))))
    foreach ($c in $crates) { $steps.Add((New-Step "test-$c" 'build' ($cargo + @('test', '-p', $c, '--', '--test-threads=4')))) }
    $steps.Add((New-Step 'doc-tests' 'build' ($cargo + @('test', '--workspace', '--doc'))))
    $steps.Add((New-Step 'lingua-bench-check' 'build' ($cargo + @('run', '--release', '-p', 'lingua-bench', '--', '--check'))))
    $steps.Add((New-Step 'release-headless' 'build' ($cargo + @('build', '--release', '-p', 'app-headless'))))
    $steps.Add((New-Step 'release-game' 'build' ($cargo + @('build', '--release', '-p', 'app-game'))))
    $steps.Add((New-Step 'release-sizes' 'build' @('sizes') -Kind 'sizes'))

    $talkOut = Join-Path $E 'post\check-talk'
    $cases = Join-Path $E 'post\cases.jsonl'
    $trace = Join-Path $E 'post\trace.jsonl'
    $session = Join-Path $E 'probe-session.txt'
    $manifest = Join-Path $E 'campaign\manifest.json'
    $base = Join-Path $E 'campaign\base-run'
    $paired = Join-Path $E 'campaign\paired'
    $report = Join-Path $E 'campaign\report'
    $talk = Join-Path $Repo 'scripts\check-talk.py'
    $gen = Join-Path $Repo 'scripts\generate-cases.py'
    $camp = Join-Path $Repo 'scripts\dialogue-campaign.py'
    $ana = Join-Path $Repo 'scripts\analyze-dialogue-campaign.py'

    $steps.Add((New-Step 'check-talk' 'post' ($viaSlot + $py + @($talk, '--engine', $X, '--out', $talkOut)) `
        -Requires @($X) -Fresh @($talkOut) -Note 'the fifty scenarios; a new -Evidence folder for a retry'))
    $steps.Add((New-Step 'cases-generate' 'post' ($py + @($gen, 'generate', '--seed', '1', '--count', '200', '--out', $cases))))
    $steps.Add((New-Step 'cases-check' 'post' ($py + @($gen, 'check', $cases, $trace)) -Requires @($cases, $trace) `
        -Note "trace.jsonl is not made by this list: turn-trace.py --engine $X --setup ... --file <input lines> > trace.jsonl. The per-case /time setups are not replayed by one session."))
    $steps.Add((New-Step 'probe-native' 'post' ($viaSlot + @('pwsh', '-NoProfile', '-File', $Probe, '-Start', '-NoWindow',
            '-Target', (Join-Path $T 'probe'), '-GameArgs', '--profile full --seed 1', '-File', $session, '-Stop')) `
        -Requires @($session) -Note 'probe-session.txt is written by hand for the seed; the game is built with the probe into <target>\probe'))
    $steps.Add((New-Step 'campaign-run' 'post' ($viaSlot + $py + @($camp, 'run', '--manifest', $manifest, '--engine', $X,
            '--out', $paired, '--state-digests', '--replay-from', $base)) `
        -Requires @($manifest, (Join-Path $base 'run.json')) -Fresh @($paired) -Note 'the paired run against the frozen baseline (runbook 11.3)'))
    $steps.Add((New-Step 'campaign-analyze' 'post' ($viaSlot + $py + @($ana, '--manifest', $manifest, '--run', $base,
            '--out', $report, '--compare', $paired)) -Requires @((Join-Path $paired 'run.json')) -Fresh @($report)))
    return $steps.ToArray()
}

function Format-Command($Step) {
    if ($Step.Kind -eq 'sizes') { return 'sizes and SHA-256 of release\uknown-headless.exe and release\uknown.exe' }
    return (@($Step.Argv) | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }) -join ' '
}

# The state of a step from its log only: a log without a last line "exit N S s" is interrupted.
function Get-State($Step) {
    $log = Join-Path $Evidence "$($Step.Name).log"
    if (-not (Test-Path -LiteralPath $log)) {
        $none = if ($Step.Group -eq 'post') { 'printed' } else { 'pending' }
        return [pscustomobject]@{ State = $none; Tree = ''; Secs = ''; Lines = @() }
    }
    $lines = @(Get-Content -LiteralPath $log -Encoding utf8)
    $head = if ($lines.Count) { $lines[0] } else { '' }
    $last = if ($lines.Count) { $lines[-1] } else { '' }
    $tree = ''
    if ($head -match ' tree (\S+) command: ') { $tree = $Matches[1] }
    $state = 'interrupted'
    $secs = ''
    if ($tree -and $last -match '^=== finish step \S+ exit (-?\d+) (\d+) s$') {
        $secs = $Matches[2]
        $state = if ([int]$Matches[1] -eq 0) { 'ok' } else { 'FAILED' }
    }
    [pscustomobject]@{ State = $state; Tree = $tree; Secs = $secs; Lines = $lines }
}

# Cargo and clippy diagnostics and test panics: file, line and text. A warning clears the pending error.
function Get-Findings([string[]]$Lines) {
    $found = [Collections.Generic.List[object]]::new()
    $pending = ''
    foreach ($l in $Lines) {
        if ($l -match '^error(\[\w+\])?: (.+)$') {
            $pending = if ($l -match '^error: (could not compile|test failed|aborting|process didn)') { '' } else { $l }
            continue
        }
        if ($l -match '^warning') { $pending = ''; continue }
        if ($pending -and $l -match '^\s*--> (.+?):(\d+):\d+') {
            $found.Add([pscustomobject]@{ File = $Matches[1]; Line = [int]$Matches[2]; Text = $pending })
            $pending = ''
            continue
        }
        if ($l -match 'panicked at (.+?):(\d+):\d+') {
            $found.Add([pscustomobject]@{ File = $Matches[1]; Line = [int]$Matches[2]; Text = "panic: $($l.Trim())" })
            continue
        }
        if ($l -match '^test (.+) \.\.\. FAILED$') {
            $found.Add([pscustomobject]@{ File = '(test)'; Line = 0; Text = "failed test $($Matches[1])" })
        }
    }
    return $found.ToArray()
}

function Show-Line($Step) {
    $info = Get-State $Step
    $f = @(Get-Findings $info.Lines)
    $first = '-'
    if ($f.Count) {
        $text = $f[0].Text
        if ($text.Length -gt 140) { $text = $text.Substring(0, 140) + '...' }
        $first = "$($f[0].File):$($f[0].Line) $text"
    }
    elseif ($info.State -eq 'FAILED') { $first = 'no error line found: read the log' }
    $files = @($f | Group-Object File | ForEach-Object { "$($_.Name)=$($_.Count)" }) -join ', '
    if (-not $files) { $files = '-' }
    Say ('{0,-11} {1,-22} {2,5}s  first: {3}  files: {4}' -f $info.State, $Step.Name, $info.Secs, $first, $files)
}

function Show-List($Steps) {
    foreach ($s in $Steps) {
        $info = Get-State $s
        Say ('{0,-11} {1,-6} {2,-22} {3}' -f $info.State, $s.Group, $s.Name, (Format-Command $s))
        if ($s.Note) { Say ('            note: ' + $s.Note) }
    }
}

function Get-Tree {
    $head = (& git -C $Repo rev-parse HEAD 2>$null | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $head.Length -lt 10) { Stop-BadUse 'git cannot read HEAD of the worktree' }
    $diff = (& git -C $Repo diff HEAD 2>$null | Out-String)
    if ($LASTEXITCODE -ne 0) { Stop-BadUse 'git cannot read the worktree diff' }
    $files = @(& git -c core.quotepath=false -C $Repo ls-files --others --exclude-standard)
    if ($LASTEXITCODE -ne 0) { Stop-BadUse 'git cannot enumerate untracked files' }
    $extra = foreach ($file in $files) {
        $digest = Get-FileHash -LiteralPath (Join-Path $Repo $file) -Algorithm SHA256 -ErrorAction Stop
        "$file $($digest.Hash)"
    }
    $hash = [Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes("$head`n$diff`n$($extra -join "`n")"))
    return $head.Substring(0, 10) + '-' + [Convert]::ToHexString($hash).Substring(0, 12).ToLowerInvariant()
}

# Runs one command with its output in the log (appended line by line). Returns its exit code.
function Invoke-Native([string[]]$Argv, [string]$Log) {
    $program = [string]$Argv[0]
    $rest = @($Argv | Select-Object -Skip 1)
    $code = 1
    $writer = [IO.StreamWriter]::new($Log, $true, $Utf8)
    try {
        & $program @rest 2>&1 | ForEach-Object { $writer.WriteLine($_.ToString()) }
        $code = $LASTEXITCODE
    }
    catch { $writer.WriteLine("finish: cannot run ${program}: $($_.Exception.Message)") }
    finally { $writer.Dispose() }
    return $code
}

# The release binaries must exist; the log records each size and hash. A missing binary is exit 1.
function Invoke-Sizes([string]$Log, [string]$T) {
    $lines = [Collections.Generic.List[string]]::new()
    $ok = $true
    foreach ($exe in 'uknown-headless.exe', 'uknown.exe') {
        $path = Join-Path $T "release\$exe"
        if (Test-Path -LiteralPath $path) {
            $size = (Get-Item -LiteralPath $path).Length
            $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
            $lines.Add("size $size bytes $path sha256 $hash")
        }
        else {
            $ok = $false
            $lines.Add("missing: $path")
        }
    }
    [IO.File]::AppendAllText($Log, (($lines -join "`n") + "`n"), $Utf8)
    if ($ok) { return 0 } else { return 1 }
}

function Invoke-One($Step, [string]$Tree) {
    $log = Join-Path $Evidence "$($Step.Name).log"
    if (Test-Path -LiteralPath $log) {
        $archive = Join-Path $Evidence 'attempts'
        New-Item -ItemType Directory -Force -Path $archive -ErrorAction Stop | Out-Null
        $attempt = Join-Path $archive "$($Step.Name)-$([guid]::NewGuid().ToString('N')).log"
        Copy-Item -LiteralPath $log -Destination $attempt -ErrorAction Stop
    }
    [IO.File]::WriteAllText($log, "=== finish step $($Step.Name) start $(Get-Date -Format s) tree $Tree command: $(Format-Command $Step)`n", $Utf8)
    $t0 = Get-Date
    if ($Step.Kind -eq 'sizes') { $code = Invoke-Sizes $log $T } else { $code = Invoke-Native $Step.Argv $log }
    $secs = [int][math]::Round(((Get-Date) - $t0).TotalSeconds)
    [IO.File]::AppendAllText($log, "=== finish step $($Step.Name) exit $code $secs s`n", $Utf8)
    return $code
}

# Empty when the step may run; otherwise the reason it is refused.
function Test-Preconditions($Step) {
    foreach ($p in $Step.Requires) { if (-not (Test-Path -LiteralPath $p)) { return "missing input: $p" } }
    foreach ($p in $Step.Fresh) { if (Test-Path -LiteralPath $p) { return "output exists, use a new -Evidence folder: $p" } }
    return ''
}

# --- main ---
if ($List -and ($From -or $Only)) { Stop-BadUse '-List runs nothing; drop -From or -Only' }
if ($From -and $Only) { Stop-BadUse 'choose one of -From and -Only' }
if ($env:UPDATE_GOLDEN) { Stop-BadUse 'UPDATE_GOLDEN is set; only the coordinator records goldens' }

if ($List) {
    $steps = @(Get-Steps '<target>' ([IO.Path]::GetFullPath($Evidence)) (Join-Path '<target>' 'release\uknown-headless.exe'))
    Show-List $steps
    exit 0
}

if (-not $Target) { Stop-BadUse '-Target DIR is required (an absolute folder on a drive other than C:, outside the repository)' }
if (-not [IO.Path]::IsPathFullyQualified($Target) -or $Target -notmatch '^[A-Za-z]:\\') { Stop-BadUse "-Target must be an absolute drive path: $Target" }
$T = [IO.Path]::GetFullPath($Target)
$E = [IO.Path]::GetFullPath($Evidence)
$X = if ($Engine) { [IO.Path]::GetFullPath($Engine) } else { Join-Path $T 'release\uknown-headless.exe' }
if ($T.Substring(0, 1) -ieq 'C') { Stop-BadUse "'$T' is on C:, which is full; pass a folder on another drive" }
if ($T.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { Stop-BadUse "'$T' is inside the repository" }
if ($E.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { Stop-BadUse "'$E' is inside the repository" }
if ($E.StartsWith($T + '\', [StringComparison]::OrdinalIgnoreCase) -or $T.StartsWith($E + '\', [StringComparison]::OrdinalIgnoreCase)) {
    Stop-BadUse 'the target and the evidence folder must not be inside each other'
}
$drive = Get-PSDrive -Name $T.Substring(0, 1) -ErrorAction SilentlyContinue
if (-not $drive) { Stop-BadUse "cannot read the free space of $($T.Substring(0, 1)):" }
if ($drive.Free -lt 3GB) { Stop-BadUse "'$T' is on a drive with less than 3 GB free" }

New-Item -ItemType Directory -Force -Path $T, $E, (Join-Path $E 'post') | Out-Null
Set-Location -LiteralPath $Repo
$steps = @(Get-Steps $T $E $X)
$build = @($steps | Where-Object { $_.Group -eq 'build' })
$tree = Get-Tree
Say "finish: tree $tree; target $T; evidence $E"

if ($Only) {
    $step = $steps | Where-Object { $_.Name -eq $Only } | Select-Object -First 1
    if (-not $step) { Stop-BadUse "no step named $Only (see -List)" }
    $why = Test-Preconditions $step
    if ($why) { Say "finish: refused $($step.Name): $why"; exit 2 }
    Say "running $($step.Name): $(Format-Command $step)"
    if ($step.Note) { Say ('note: ' + $step.Note) }
    $code = Invoke-One $step $tree
    Show-Line $step
    if ($code -eq 0) { exit 0 } else { exit 1 }
}

$startAt = -1
if ($From) {
    for ($i = 0; $i -lt $build.Count; $i++) { if ($build[$i].Name -eq $From) { $startAt = $i; break } }
    if ($startAt -lt 0) {
        if ($steps.Name -contains $From) { Stop-BadUse "$From is a post-run step: run it with -Only $From" }
        Stop-BadUse "no build or test step named $From (see -List)"
    }
}
else {
    for ($i = 0; $i -lt $build.Count; $i++) {
        $info = Get-State $build[$i]
        if ($info.State -ne 'ok' -or $info.Tree -ne $tree) { $startAt = $i; break }
    }
    if ($startAt -lt 0) { $startAt = $build.Count }
}

for ($i = $startAt; $i -lt $build.Count; $i++) {
    $step = $build[$i]
    Say "running $($step.Name)"
    $code = Invoke-One $step $tree
    Show-Line $step
    if ($code -ne 0) {
        Say "finish: stopped at $($step.Name); run without arguments to go on from it"
        exit 1
    }
}

foreach ($step in @($steps | Where-Object { $_.Group -eq 'post' })) {
    Say "printed (not run) $($step.Name): $(Format-Command $step)"
    if ($step.Note) { Say ('    note: ' + $step.Note) }
}

$states = @($steps | ForEach-Object { [pscustomobject]@{ Name = $_.Name; Info = (Get-State $_) } })
$notOk = @($states | Where-Object { $_.Info.State -ne 'ok' } | ForEach-Object { $_.Name })
$trees = @($states | Where-Object { $_.Info.State -eq 'ok' } | ForEach-Object { $_.Info.Tree } | Sort-Object -Unique)
if ($notOk.Count -eq 0 -and $trees.Count -eq 1 -and $trees[0] -eq $tree) {
    Say "finish: complete: all $($steps.Count) steps ok on tree $tree"
    exit 0
}
if ($notOk.Count -eq 0) {
    Say "finish: incomplete: steps ran on $($trees.Count) trees ($($trees -join ', ')); rerun from the earliest one with -From"
    exit 3
}
Say "finish: incomplete: not ok: $($notOk -join ', ')"
exit 3
