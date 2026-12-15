# Replay gate (packet R2, throughout the organic-speech waves). Read-only on the repository: it builds
# only under D:\Temp\os-r2 (never C:, never inside the repository), records each configuration at seeds
# 201 and 202 for two days, verifies each record strictly with --verify-run, and checks that three broken
# copies of each record are refused (non-zero exit):
#   truncated        the last line removed (the trailer is lost)
#   reordered        two input or digest lines swapped (two choice rows when a record has none, as in TOWN-RUN-2)
#   foreign seed     the seed field of the header changed
# A fixture configuration is also compared with a generated-town control at the same seed (organic, no
# fixture): a fixture record byte-identical to the control did not take the fixture. The gate counts that
# as a failure. Writes the records to D:\Temp\os-r2\records and the table between markers in
# docs/organic-speech-replay.md (the prose around the table is written by hand).
# A build broken by other workers is retried after one minute, up to ten times.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\os-r2'
$env:CARGO_TARGET_DIR = $base
$exe = Join-Path $base 'release\uknown-headless.exe'
$recs = Join-Path $base 'records'
$doc = Join-Path $repo 'docs\organic-speech-replay.md'
$days = 2
$seeds = @(201, 202)
$foreignSeed = '4242'
$begin = '<!-- os-replay:begin -->'
$end = '<!-- os-replay:end -->'
$utf8 = New-Object System.Text.UTF8Encoding($false)

$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if ($full.StartsWith('C:', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-replay: refusing a target folder on C:'; exit 1 }
if ($full.StartsWith($repoFull, [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-replay: refusing a target folder inside the repository'; exit 1 }

New-Item -ItemType Directory -Force -Path $recs | Out-Null
Set-Location $repo
$startedUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd HH:mm') + ' UTC'
$commit = (& git rev-parse --short HEAD 2>$null | Out-String).Trim()
$dirty = @(& git status --short | Where-Object { $_ -ne '' }).Count

# 1. Build the headless binary once in release; retry while other workers' edits break the build.
$attempt = 0
$buildOk = $false
while ($true) {
    $null = (& cargo build --release -p app-headless 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -eq 0) { $buildOk = $true; break }
    if ($attempt -ge 10) { break }
    $attempt++
    Start-Sleep -Seconds 60
}
$buildNote = if ($buildOk) { "build ok after $attempt " + $(if ($attempt -eq 1) { 'retry' } else { 'retries' }) } else { "build FAILED after $attempt retries" }
Write-Output "os-replay: $buildNote"
if (-not $buildOk) { exit 1 }

# 2. The configurations. The organic ones use --speech organic and --living on, as the flour runs do.
$configs = @(
    [pscustomobject]@{ Name = 'old'; Label = 'old (no organic options; the default speech path)'; Flags = @(); Control = $false },
    [pscustomobject]@{ Name = 'organic'; Label = 'organic'; Flags = @('--speech', 'organic', '--living', 'on'); Control = $false },
    [pscustomobject]@{ Name = 'organic-net-bandit'; Label = 'organic + will net + learn bandit'; Flags = @('--speech', 'organic', '--living', 'on', '--will', 'net', '--learn', 'bandit'); Control = $false },
    [pscustomobject]@{ Name = 'organic-flour-no-player'; Label = 'organic, fixture flour-no-player'; Flags = @('--speech', 'organic', '--fixture', 'flour-no-player'); Control = $true },
    [pscustomobject]@{ Name = 'organic-flour-far-no-player'; Label = 'organic, fixture flour-far-no-player'; Flags = @('--speech', 'organic', '--fixture', 'flour-far-no-player'); Control = $true }
)

function Invoke-Exe([string[]]$arguments) {
    $out = @(& $exe @arguments 2>&1 | ForEach-Object { "$_" })
    [pscustomobject]@{ Exit = $LASTEXITCODE; Out = $out }
}

function Write-Lines([string]$path, [string[]]$lines) {
    [System.IO.File]::WriteAllText($path, (($lines -join "`n") + "`n"), $utf8)
}

function Get-Message($result) {
    $hit = @($result.Out | Where-Object { $_ -match 'Error|line \d+' }) | Select-Object -First 1
    if ($hit) { return ($hit -replace '\s+', ' ').Trim() }
    return ''
}

# 3. Records, verification and broken copies, per configuration and seed.
$rows = New-Object System.Collections.Generic.List[object]
$cmds = New-Object System.Collections.Generic.List[string]
$copies = New-Object System.Collections.Generic.List[object]
$controls = @{}
foreach ($seed in $seeds) {
    # The generated-town control for the fixture comparison (same seed, organic, no fixture, no living).
    $controlPath = Join-Path $recs "control-organic-$seed.rec"
    if (Test-Path $controlPath) { Remove-Item -Force $controlPath }
    $controlArgs = @('--seed', "$seed", '--days', "$days", '--speech', 'organic')
    $null = Invoke-Exe ($controlArgs + @('--record-run', $controlPath))
    $controls[$seed] = $controlPath
}

foreach ($cfg in $configs) {
    foreach ($seed in $seeds) {
        $name = "$($cfg.Name)-$seed"
        $rec = Join-Path $recs "$name.rec"
        if (Test-Path $rec) { Remove-Item -Force $rec }   # our own file from an earlier run of this script
        $recordArgs = @('--seed', "$seed", '--days', "$days") + $cfg.Flags
        $recordCmd = "$exe $($recordArgs -join ' ') --record-run $rec"
        $verifyCmd = "$exe --verify-run $rec"
        $rec0 = Invoke-Exe ($recordArgs + @('--record-run', $rec))
        $recorded = (Test-Path $rec) -and ($rec0.Exit -eq 0)

        $verifyOk = $false
        $verifyMsg = ''
        $world = ''
        $state = ''
        if ($recorded) {
            $v = Invoke-Exe @('--verify-run', $rec)
            $verifyOk = ($v.Exit -eq 0)
            $verifyMsg = if ($verifyOk) { ($v.Out | Select-Object -First 1) } else { Get-Message $v }
            $orig = [System.IO.File]::ReadAllLines($rec)
            $world = ($orig[0].Split('|'))[5]
            $state = if ($orig[-1] -match '^TOWN-END-2\|\d+\|[0-9a-f]+\|([0-9a-f]+)$') { $Matches[1] } else { '' }
        }

        # Broken copies. Each must differ from the original and be refused.
        $orig = if ($recorded) { [System.IO.File]::ReadAllLines($rec) } else { @() }
        $made = [ordered]@{}
        if ($recorded) {
            $made['truncated'] = @($orig | Select-Object -SkipLast 1)
            $cand = @(0..($orig.Count - 1) | Where-Object { $orig[$_].StartsWith("in`t") -or $orig[$_].StartsWith('TOWN-DAY-1|') })
            if ($cand.Count -lt 2) { $cand = @(0..($orig.Count - 1) | Where-Object { $orig[$_].StartsWith('TOWN-CHOICE-1|') }) }
            $a = $cand[0]
            $b = @($cand | Where-Object { $_ -ne $a -and $orig[$_] -ne $orig[$a] }) | Select-Object -First 1
            if ($null -ne $a -and $null -ne $b) {
                $swapped = @($orig)
                $swapped[$a] = $orig[$b]
                $swapped[$b] = $orig[$a]
                $made['reordered'] = $swapped
            }
            $foreign = @($orig)
            $parts = $foreign[0].Split('|')
            $parts[1] = $foreignSeed
            $foreign[0] = $parts -join '|'
            $made['foreign seed'] = $foreign
        }
        $refused = [ordered]@{}
        foreach ($kind in @('truncated', 'reordered', 'foreign seed')) {
            $copyName = "$name-" + ($kind -replace ' ', '-') + '.rec'
            $copyPath = Join-Path $recs $copyName
            if (Test-Path $copyPath) { Remove-Item -Force $copyPath }
            if (-not $made.Contains($kind)) {
                $refused[$kind] = [pscustomobject]@{ Ok = $false; Msg = 'copy could not be built'; Path = '' }
                continue
            }
            Write-Lines $copyPath $made[$kind]
            $changed = (([System.IO.File]::ReadAllText($copyPath)) -ne (([System.IO.File]::ReadAllText($rec))))
            $c = Invoke-Exe @('--verify-run', $copyPath)
            $ok = ($c.Exit -ne 0) -and $changed
            $refused[$kind] = [pscustomobject]@{ Ok = $ok; Msg = $(if ($c.Exit -eq 0) { 'ACCEPTED' } elseif (-not $changed) { 'copy identical to the record' } else { Get-Message $c }); Path = $copyPath }
            $copies.Add([pscustomobject]@{ Config = $cfg.Name; Seed = $seed; Kind = $kind; Exit = $c.Exit; Msg = $refused[$kind].Msg; Cmd = "$exe --verify-run $copyPath" })
        }

        # A fixture record must differ from the generated-town control at the same seed.
        $taken = 'n/a'
        $takenOk = $true
        if ($cfg.Control) {
            $same = (Get-FileHash -Algorithm SHA256 $rec).Hash -eq (Get-FileHash -Algorithm SHA256 $controls[$seed]).Hash
            $taken = if ($same) { 'NO (identical to the generated control)' } else { 'yes' }
            $takenOk = -not $same
        }

        $gate = $recorded -and $verifyOk -and $refused['truncated'].Ok -and $refused['reordered'].Ok -and $refused['foreign seed'].Ok -and $takenOk
        $rows.Add([pscustomobject]@{
            Config = $cfg.Name; Label = $cfg.Label; Seed = $seed; Recorded = $recorded; Verify = $verifyOk; VerifyMsg = $verifyMsg
            World = $world; State = $state; Truncated = $refused['truncated']; Reordered = $refused['reordered']; Foreign = $refused['foreign seed']
            Taken = $taken; Gate = [bool]$gate; RecordCmd = $recordCmd; VerifyCmd = $verifyCmd
        })
        $cmds.Add("$($cfg.Name) seed $seed`n$recordCmd`n$verifyCmd")
    }
}

$yn = { param($b) if ($b) { 'yes' } else { 'no' } }
$pass = @($rows | Where-Object { $_.Gate }).Count
$fail = $rows.Count - $pass

# 4. The block for the doc.
$lines = New-Object System.Collections.Generic.List[string]
$lines.Add($begin)
$lines.Add('')
$lines.Add("Run $startedUtc at commit $commit with $dirty changed paths in the tree; $buildNote. Two days, seeds $($seeds -join ' and '), release build of ``app-headless`` only. Gate per row: recorded, verified, all three broken copies refused, and (fixture rows) the record differs from the generated control. **$pass of $($rows.Count) rows pass.**")
$lines.Add('')
$lines.Add('| Configuration | Seed | World (header) | Final state | Verify ok | Truncated refused | Reordered refused | Foreign seed refused | Fixture taken | Gate |')
$lines.Add('|---|---|---|---|---|---|---|---|---|---|')
foreach ($r in $rows) {
    $lines.Add(('| {0} | {1} | `{2}` | `{3}` | {4} | {5} | {6} | {7} | {8} | {9} |' -f $r.Label, $r.Seed, $r.World, $r.State, (& $yn $r.Verify), (& $yn $r.Truncated.Ok), (& $yn $r.Reordered.Ok), (& $yn $r.Foreign.Ok), $r.Taken, $(if ($r.Gate) { 'pass' } else { '**FAIL**' })))
}
$lines.Add('')
$lines.Add('Verifier messages (the first line of the refusal, or of the verified record):')
$lines.Add('')
$lines.Add('| Configuration | Seed | Verify | Truncated | Reordered | Foreign seed |')
$lines.Add('|---|---|---|---|---|---|')
foreach ($r in $rows) {
    $lines.Add(('| {0} | {1} | `{2}` | `{3}` | `{4}` | `{5}` |' -f $r.Config, $r.Seed, $r.VerifyMsg, $r.Truncated.Msg, $r.Reordered.Msg, $r.Foreign.Msg))
}
$lines.Add('')
$lines.Add('Commands (record, then verify; the broken copies are verified with `--verify-run` on the copy):')
$lines.Add('')
$lines.Add('```powershell')
foreach ($c in $cmds) { $lines.Add($c) }
$lines.Add('')
foreach ($c in $copies) { $lines.Add("# $($c.Config) seed $($c.Seed) $($c.Kind): exit $($c.Exit)"); $lines.Add($c.Cmd) }
$lines.Add('```')
$lines.Add('')
$lines.Add($end)
$block = $lines -join "`n"

# 5. Write the block between the markers in the doc (create the file with the markers if absent).
if (-not (Test-Path $doc)) { [System.IO.File]::WriteAllText($doc, "# Organic speech: replay gate`n`n$begin`n$end`n", $utf8) }
$text = [System.IO.File]::ReadAllText($doc)
$pattern = [regex]::Escape($begin) + '[\s\S]*?' + [regex]::Escape($end)
if ($text -match $pattern) {
    $new = [regex]::Replace($text, $pattern, { param($m) $block }, 1)
} else {
    $new = $text.TrimEnd() + "`n`n" + $block + "`n"
}
[System.IO.File]::WriteAllText($doc, $new, $utf8)
Write-Output "os-replay: wrote $doc"
Write-Output "os-replay: $pass of $($rows.Count) rows pass"
foreach ($r in $rows) {
    Write-Output ('{0} {1}: verify {2}, truncated {3}, reordered {4}, foreign {5}, fixture {6}, gate {7}' -f $r.Config, $r.Seed, (& $yn $r.Verify), (& $yn $r.Truncated.Ok), (& $yn $r.Reordered.Ok), (& $yn $r.Foreign.Ok), $r.Taken, $(if ($r.Gate) { 'pass' } else { 'FAIL' }))
}
if ($fail -gt 0) { exit 1 }
exit 0
