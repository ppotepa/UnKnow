# Missing Flour branches (packet F3, wave O05; branch B added by packet R2). Read-only on the repository: it
# builds only under D:\Temp\os-f3 (never C:, never inside the repository) and runs the fixture in paired branches:
#   A   --fixture flour-no-player, --will rules          (autonomous attempt, two days)
#   A2  the same again                                   (determinism, T35)
#   C   the same with --will net                         (the fixture may ignore the flag; measured)
#   A-s / B-s  seeds 201 to 204, --fixture flour-no-player (A, farmer in earshot) against
#        --fixture flour-far-no-player (B, farmer out of earshot), --will rules, paired by seed
# A, A2 and C keep the fixture's default seed (town::fixtures::SEED); the paired runs pass --seed.
# Writes artefacts to D:\Temp\os-f3\runs and the summary table between markers in
# docs/organic-speech-flour.md (the prose around the table is written by hand).
# A build broken by other workers is retried after one minute, up to ten times.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\os-f3'
$env:CARGO_TARGET_DIR = $base
$runs = Join-Path $base 'runs'
$exe = Join-Path $base 'release\uknown-headless.exe'
$trace = Join-Path $base 'release\trace.exe'
$doc = Join-Path $repo 'docs\organic-speech-flour.md'
$days = 2
$begin = '<!-- os-flour:begin -->'
$end = '<!-- os-flour:end -->'

$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if ($full.StartsWith('C:', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-flour: refusing a target folder on C:'; exit 1 }
if ($full.StartsWith($repoFull, [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'os-flour: refusing a target folder inside the repository'; exit 1 }

New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo
$startedUtc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd HH:mm') + ' UTC'
$commit = (& git rev-parse --short HEAD 2>$null | Out-String).Trim()
$dirty = @(& git status --short | Where-Object { $_ -ne '' }).Count

# 1. Build the two binaries once; retry while other workers' edits break the build.
$attempt = 0
$buildOk = $false
while ($true) {
    $null = (& cargo build --release -p app-headless -p app-trace --locked 2>&1 | ForEach-Object { "$_" })
    if ($LASTEXITCODE -eq 0) { $buildOk = $true; break }
    if ($attempt -ge 10) { break }
    $attempt++
    Start-Sleep -Seconds 60
}
$buildNote = if ($buildOk) { "build ok after $attempt " + $(if ($attempt -eq 1) { 'retry' } else { 'retries' }) } else { "build FAILED after $attempt retries" }
Write-Output "os-flour: $buildNote"
if (-not $buildOk) { exit 1 }

# 2. One branch: run the headless driver with the speech log, the journal and the metrics, then
#    validate the speech log with `trace speech`, and pull the numbers the report needs.
function Invoke-Branch([string]$name, [string[]]$flags, [string]$fixture = 'flour-no-player') {
    $dir = Join-Path $runs $name
    if (Test-Path $dir) { Remove-Item -Recurse -Force $dir }
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $speechPath = Join-Path $dir 'speech.txt'
    $journalPath = Join-Path $dir 'journal.log'
    $runArgs = @('--fixture', $fixture, '--speech', 'organic', '--living', 'on') + $flags + @('--days', "$days", '--speech-log', $speechPath, '--log', $journalPath, '--speech-metrics')
    $started = Get-Date
    $stdout = @(& $exe @runArgs 2>&1 | ForEach-Object { "$_" })
    $exit = $LASTEXITCODE
    $seconds = [math]::Round(((Get-Date) - $started).TotalSeconds, 1)
    $stdout | Set-Content -Encoding utf8 (Join-Path $dir 'stdout.txt')
    $traceOut = @(& $trace speech $speechPath 2>&1 | ForEach-Object { "$_" })
    $traceExit = $LASTEXITCODE
    $traceOut | Set-Content -Encoding utf8 (Join-Path $dir 'trace.txt')

    $speech = @(Get-Content -Encoding utf8 $speechPath -ErrorAction SilentlyContinue)
    $emits = @($speech | Where-Object { $_ -match '^emit id=' })
    $heards = @($speech | Where-Object { $_ -match '^heard id=' })
    $journalLines = @(Get-Content -Encoding utf8 $journalPath -ErrorAction SilentlyContinue).Count

    # Causal lines: every emission by or to the keeper (p0) or the farmer (p1) that touches the trade,
    # with the seconds since the keeper's first request (the speech log's clock is in seconds).
    $trade = 'wheat|flour|bread|coins|gladly|cost|measures|here you are|have|bring|food|wood|buy|sell|pay|price'
    $asks = @($emits | Where-Object { $_ -match 'speaker=p0 .*text="(Will|Can|Could|Would) you bring me' })
    $askedTo = (@($asks | ForEach-Object { if ($_ -match 'target=(\S+)') { $Matches[1] } })) -join ','
    $firstReq = $asks | Select-Object -First 1
    $t0 = if ($firstReq -match ' at=(\d+) ') { [int64]$Matches[1] } else { 0 }
    $causal = New-Object System.Collections.Generic.List[string]
    foreach ($l in $emits) {
        if ($l -notmatch '(speaker=p[01] |target=p[01] )') { continue }
        if ($l -notmatch "text=`"[^`"]*($trade)") { continue }
        $at = if ($l -match ' at=(\d+) ') { [int64]$Matches[1] } else { 0 }
        $causal.Add(('+{0,7}s  {1}' -f ($at - $t0), $l))
    }
    Set-Content -Encoding utf8 (Join-Path $dir 'causal.txt') $causal

    $count = { param($pattern) @($emits | Where-Object { $_ -match $pattern }).Count }
    $keeperAsks = $asks.Count
    $prices = & $count 'speaker=p[1-9] .*text="[^"]*cost \d+ coins'
    $accepts = & $count 'speaker=p0 .*text="Yes(, )?gladly\.'
    $handovers = & $count 'speaker=p[1-9] .*text="Here you are\.'
    $refusals = & $count "text=`"I don't have"
    # Seconds from the keeper's first ask to the first handover line by anyone but the keeper (empty if none),
    # and who handed over (the farmer p1 or the stranger p2 when the farmer is far).
    $firstHand = $emits | Where-Object { $_ -match 'speaker=p[1-9] .*text="Here you are\.' } | Select-Object -First 1
    $handSecs = if ($firstHand -and $firstHand -match ' at=(\d+) ') { [int64]$Matches[1] - $t0 } else { '' }
    $handFrom = if ($firstHand -and $firstHand -match 'speaker=(p\d+)') { $Matches[1] } else { '' }
    # Journal trades of flour: `#n day hh:mm - OP TRADE seller buyer flour qty:Q price:P`.
    $journalAll = @(Get-Content -Encoding utf8 $journalPath -ErrorAction SilentlyContinue)
    $flourTrades = @($journalAll | Where-Object { $_ -match 'OP TRADE \S+ \S+ flour qty:' })
    $firstTrade = ''
    if ($flourTrades.Count -gt 0 -and $flourTrades[0] -match '(d\d+ \d\d:\d\d) - OP TRADE (\S+) (\S+) flour qty:(\d+) price:(\d+)') {
        $firstTrade = "$($Matches[1]) $($Matches[2]) to $($Matches[3]), qty $($Matches[4]), price $($Matches[5])"
    }

    # Ledger lines (the ledger lists production as +, consumption as -, and the balance as =).
    $terrain = @($stdout | Where-Object { $_ -match '^living: terrain' }) | Select-Object -First 1
    $flow = @{}
    foreach ($k in 'grain', 'flour', 'coins') { $flow[$k] = $null }
    if ($terrain) {
        foreach ($m in [regex]::Matches($terrain, '(\w+) \+(\d+) -(\d+) =(\d+)')) {
            if ($m.Groups[1].Value -in 'grain', 'flour') { $flow[$m.Groups[1].Value] = @([int]$m.Groups[2].Value, [int]$m.Groups[3].Value, [int]$m.Groups[4].Value) }
        }
        if ($terrain -match 'coins (\d+) of (\d+) declared') { $flow['coins'] = @([int]$Matches[1], [int]$Matches[2]) }
    }
    $reconcile = (@($stdout | Where-Object { $_ -match '^living: reconcile' }) | Select-Object -First 1)
    $stateHash = (@($stdout | Where-Object { $_ -match '^state hash ' }) | Select-Object -First 1)
    $stateHash = if ($stateHash -match '^state hash ([0-9a-f]+)') { $Matches[1] } else { '' }
    $stores = @($stdout | Where-Object { $_ -match '^\s+stores ' }) | Select-Object -Last 1

    [pscustomobject]@{
        Name = $name
        Flags = ($flags -join ' ')
        Exit = $exit
        Seconds = $seconds
        TraceExit = $traceExit
        Trace = ($traceOut | Select-Object -First 1)
        Emissions = $emits.Count
        Deliveries = $heards.Count
        Journal = $journalLines
        KeeperAsks = $keeperAsks
        AskedTo = $askedTo
        Prices = $prices
        Accepts = $accepts
        Handovers = $handovers
        HandSecs = $handSecs
        HandFrom = $handFrom
        Trades = $flourTrades.Count
        FirstTrade = $firstTrade
        Refusals = $refusals
        Causal = $causal.Count
        Grain = $flow['grain']
        Flour = $flow['flour']
        Coins = $flow['coins']
        Reconcile = if ($reconcile) { ($reconcile -replace '^living: reconcile ', '') } else { 'not printed' }
        StateHash = $stateHash
        SpeechHash = (Get-FileHash -Algorithm SHA256 $speechPath).Hash.Substring(0, 12)
        Stores = if ($stores) { $stores.Trim() } else { '' }
    }
}

$base0 = @('--will', 'rules')
$results = [ordered]@{}
$results['A'] = Invoke-Branch 'A' $base0
$results['A2'] = Invoke-Branch 'A2' $base0
$results['C'] = Invoke-Branch 'C' @('--will', 'net')

# 2b. Paired branches by seed: A (farmer in earshot) against B (farmer out of earshot), --will rules.
$pairSeeds = @(201, 202, 203, 204)
$paired = [ordered]@{}
foreach ($seed in $pairSeeds) {
    $paired["A-$seed"] = Invoke-Branch "A-$seed" @('--seed', "$seed", '--will', 'rules') 'flour-no-player'
    $paired["B-$seed"] = Invoke-Branch "B-$seed" @('--seed', "$seed", '--will', 'rules') 'flour-far-no-player'
}

# 3. Determinism and resource integrity, read from the runs.
$a = $results['A']; $a2 = $results['A2']
$sameSpeech = (Get-FileHash (Join-Path $runs 'A\speech.txt')).Hash -eq (Get-FileHash (Join-Path $runs 'A2\speech.txt')).Hash
$det = if ($sameSpeech -and $a.StateHash -eq $a2.StateHash) { 'identical' } else { 'DIFFERENT' }
$cSame = ($results['C'].StateHash -eq $a.StateHash) -and ($results['C'].SpeechHash -eq $a.SpeechHash)

function Format-Flow($v) { if ($null -eq $v) { 'not printed' } elseif ($v.Count -eq 3) { "+{0} -{1} ={2}" -f $v[0], $v[1], $v[2] } else { "{0} of {1} declared" -f $v[0], $v[1] } }
function Implied-Start($v) { if ($null -eq $v -or $v.Count -ne 3) { 'n/a' } else { $v[2] - $v[0] + $v[1] } }

$rows = New-Object System.Collections.Generic.List[string]
$rows.Add('| Branch | Command (after the common prefix) | Exit | `trace speech` | Emissions | Heard | Keeper asks | Prices (any seller) | Keeper accepts | Hand-overs (any seller) | Handover s after first ask | Refusals (town-wide) | Causal lines | Journal lines | Grain (ledger) | Flour (ledger) | Coins | Reconcile | State hash | Speech log SHA-256 |')
$rows.Add('|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|')
foreach ($r in $results.Values) {
    $rows.Add(('| {0} | `{1}` | {2} | {3} (exit {4}) | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} | {13} | {14} | {15} | {16} | {17} | {18} | `{19}` | `{20}` |' -f $r.Name, $r.Flags, $r.Exit, ($r.Trace), $r.TraceExit, $r.Emissions, $r.Deliveries, $r.KeeperAsks, $r.Prices, $r.Accepts, $r.Handovers, $r.HandSecs, $r.Refusals, $r.Causal, $r.Journal, (Format-Flow $r.Grain), (Format-Flow $r.Flour), (Format-Flow $r.Coins), $r.Reconcile, $r.StateHash, $r.SpeechHash))
}

$lines = New-Object System.Collections.Generic.List[string]
$lines.Add($begin)
$lines.Add('')
$lines.Add("Run $startedUtc at commit $commit with $dirty changed paths in the tree; $buildNote. Common prefix: ``--fixture flour-no-player --speech organic --living on`` (A, A2, C, default seed); then ``--days $days --speech-log <run>/speech.txt --log <run>/journal.log --speech-metrics``.")
$lines.Add('')
$lines.AddRange([string[]]$rows)
$lines.Add('')
$lines.Add('Paired branches, seeds 201 to 204, `--will rules`: A is `--fixture flour-no-player --seed S`, B is `--fixture flour-far-no-player --seed S`. Asks are the keeper (p0) lines that begin "Will/Can/Could/Would you bring me"; a trade is a journal line `OP TRADE seller buyer flour`; the handover is the first "Here you are." by anyone but the keeper.')
$lines.Add('')
$lines.Add('| Seed | Branch | Keeper asks (asked to) | Flour trades (journal) | First trade (journal clock) | Handover s after first ask | Handover from | State hash | Speech log SHA-256 |')
$lines.Add('|---|---|---|---|---|---|---|---|---|')
foreach ($k in $paired.Keys) {
    $p = $paired[$k]
    $branchOf, $seedOf = $k -split '-'
    $lines.Add(('| {0} | {1} | {2} ({3}) | {4} | {5} | {6} | {7} | `{8}` | `{9}` |' -f $seedOf, $branchOf, $p.KeeperAsks, $p.AskedTo, $p.Trades, $(if ($p.FirstTrade) { $p.FirstTrade } else { 'none' }), $(if ($p.HandSecs -ne '') { $p.HandSecs } else { 'none' }), $(if ($p.HandFrom) { $p.HandFrom } else { 'none' }), $p.StateHash, $p.SpeechHash))
}
$lines.Add('')
$lines.Add("Determinism (T35): A and A2 speech logs and state hashes are **$det** (A $($a.SpeechHash), A2 $($a2.SpeechHash); state $($a.StateHash) and $($a2.StateHash)).")
$lines.Add("Will (C): the state and speech of C equal A: **$(if ($cSame) { 'yes, the flag changes nothing in this fixture' } else { 'no' })**.")
$lines.Add("Resource integrity (E): implied start before the run (ledger balance minus flows): grain $(Implied-Start $a.Grain), flour $(Implied-Start $a.Flour); coins $(Format-Flow $a.Coins).")
$lines.Add('')
$lines.Add($end)
$block = $lines -join "`n"

# 4. Write the block between the markers in the doc (create the file with the markers if absent).
$utf8 = New-Object System.Text.UTF8Encoding($false)
if (-not (Test-Path $doc)) { [System.IO.File]::WriteAllText($doc, "# Missing Flour: paired branches`n`n$begin`n$end`n", $utf8) }
$text = [System.IO.File]::ReadAllText($doc)
$pattern = [regex]::Escape($begin) + '[\s\S]*?' + [regex]::Escape($end)
if ($text -match $pattern) {
    $new = [regex]::Replace($text, $pattern, { param($m) $block }, 1)
} else {
    $new = $text.TrimEnd() + "`n`n" + $block + "`n"
}
[System.IO.File]::WriteAllText($doc, $new, $utf8)
Write-Output "os-flour: wrote $doc"
Write-Output "os-flour: determinism $det; C equals A: $cSame"
foreach ($r in $results.Values) { Write-Output ('{0}: exit {1}, trace {2}, emissions {3}, state {4}, {5} s' -f $r.Name, $r.Exit, $r.Trace, $r.Emissions, $r.StateHash, $r.Seconds) }
foreach ($r in $paired.Values) { Write-Output ('{0}: exit {1}, trace {2}, asks {3}, trades {4}, handover {5} from {6}, state {7}' -f $r.Name, $r.Exit, $r.TraceExit, $r.KeeperAsks, $r.Trades, $r.HandSecs, $r.HandFrom, $r.StateHash) }
