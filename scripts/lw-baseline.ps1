# Living-world baseline (packet B0). Builds the bulk headless tool, runs One More
# Bowl's seven-day town for seeds 1 to 32 with a chronicle and a run record, then
# strictly replays each record. Output stays under D:\Temp\lw-baseline.
# Writes a Markdown digest table to D:\Temp\lw-baseline\table.md and exits 1 if
# any replay fails. Fixed seeds and fixed flags: two runs give the same digests.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\lw-baseline'
$env:CARGO_TARGET_DIR = $base
$runs = Join-Path $base 'runs'
$table = Join-Path $base 'table.md'
$exe = Join-Path $base 'bulk\uknown-headless.exe'
$days = 7
$size = 96
$people = 30

New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo

cargo build --profile bulk -p app-headless -p app-trace
if ($LASTEXITCODE -ne 0) { Write-Output 'lw-baseline: build failed'; exit 1 }

if (Test-Path $runs) { Remove-Item -Recurse -Force $runs }
New-Item -ItemType Directory -Force -Path $runs | Out-Null

$rows = New-Object System.Collections.Generic.List[string]
$failed = 0
$sw = [System.Diagnostics.Stopwatch]::new()
for ($seed = 1; $seed -le 32; $seed++) {
    $dir = Join-Path $runs ('seed-{0:D2}' -f $seed)
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $log = Join-Path $dir 'chronicle.log'
    $rec = Join-Path $dir 'decisions.run'
    $runOut = Join-Path $dir 'run.out'
    $verOut = Join-Path $dir 'verify.out'

    $sw.Restart()
    & $exe --seed $seed --size $size --people $people --days $days --log $log --record-run $rec > $runOut 2> (Join-Path $dir 'run.err')
    $runCode = $LASTEXITCODE
    $sw.Stop()
    $runMs = $sw.ElapsedMilliseconds
    $runText = Get-Content -Raw -Path $runOut

    $state = ''; $digest = ''; $choices = ''
    if ($runText -match 'state hash ([0-9a-f]{16})') { $state = $Matches[1] }
    if ($runText -match 'recorded run .*choices:(\d+) digest:([0-9a-f]{16})') { $choices = $Matches[1]; $digest = $Matches[2] }

    $sw.Restart()
    & $exe --verify-run $rec > $verOut 2> (Join-Path $dir 'verify.err')
    $verifyCode = $LASTEXITCODE
    $sw.Stop()
    $verifyMs = $sw.ElapsedMilliseconds
    $verifyText = Get-Content -Raw -Path $verOut

    $ok = ($runCode -eq 0) -and ($verifyCode -eq 0) -and $state -and $digest -and
        ($verifyText -match "verified run .*choices:$choices digest:$digest policy:town-rules-1") -and
        ($verifyText -match "state:$state ")
    if ($ok) { $status = 'ok' } else { $status = 'failed'; $failed++ }
    $rows.Add(('| {0} | {1} | {2} | {3} | {4} | {5} | {6} |' -f $seed, $state, $digest, $choices, $runMs, $verifyMs, $status))
}

$sizeLines = New-Object System.Collections.Generic.List[string]
$candidates = @($exe, (Join-Path $repo 'target\release\uknown.exe'))
foreach ($path in $candidates) {
    if (Test-Path $path) { $sizeLines.Add(('{0}: {1} bytes' -f $path, (Get-Item $path).Length)) }
}
$sizeLines | ForEach-Object { Write-Output $_ }

$head = @(
    '# Living-world baseline: One More Bowl digests',
    '',
    ('Command per seed: `uknown-headless --seed N --size {0} --people {1} --days {2} --log chronicle.log --record-run decisions.run`, then `--verify-run decisions.run`.' -f $size, $people, $days),
    '',
    '| Seed | Final domain digest | Decision trace digest | Choices | Run ms | Verify ms | Replay |',
    '|---:|---|---|---:|---:|---:|---|'
)
$body = @($head) + @($rows) + @('') + @($sizeLines | ForEach-Object { '- ' + $_ })
Set-Content -Path $table -Value $body -Encoding utf8

$total = $rows.Count
Write-Output ('lw-baseline: {0} seeds, replays ok {1}, failed {2}, table {3}' -f $total, ($total - $failed), $failed, $table)
if ($failed -gt 0) { exit 1 }
exit 0
