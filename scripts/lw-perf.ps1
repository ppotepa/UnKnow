# Living-world performance (rule W9). Builds app-headless with the bulk profile into
# D:\Temp\lw-perf, then times headless runs with wall clock of the process only.
# Every run passes --timing (per game-minute tick latency, microseconds) and the process's
# working set is sampled every 50 ms (lower bound of peak). Road rows show people as n/a.
# Runs: 30 and 16 people for configurations A to G on seeds 1 to 3, 3 repetitions each,
# 30 days (16 people at size 44, 30 people at size 96). 100 and 200 people at size 128
# for A and G only, 10 days. Only --days is passed: no log, record or save options, so the
# runs write no files; stdout and stderr are read into memory and discarded.
# Writes D:\Temp\lw-perf\table.md and runs.csv. Exit 1 if the build fails for good.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\lw-perf'
$env:CARGO_TARGET_DIR = $base
$exe = Join-Path $base 'bulk\uknown-headless.exe'
$table = Join-Path $base 'table.md'
$csv = Join-Path $base 'runs.csv'
$releaseExe = 'D:\Temp\lw-probe-client\release\uknown.exe'
$timeoutMs = 20 * 60 * 1000
$reps = 3
$seeds = @(1, 2, 3)

# Guards: the target must be on D:\Temp and must not be the repository or inside it.
$full = [System.IO.Path]::GetFullPath($base).TrimEnd('\')
$repoFull = [System.IO.Path]::GetFullPath($repo).TrimEnd('\')
if (-not $full.StartsWith('D:\Temp\', [StringComparison]::OrdinalIgnoreCase)) {
    Write-Output "lw-perf: refused target $full (must be under D:\Temp)"; exit 1
}
if ($full.Equals($repoFull, [StringComparison]::OrdinalIgnoreCase) -or $full.StartsWith($repoFull + '\', [StringComparison]::OrdinalIgnoreCase)) {
    Write-Output "lw-perf: refused target $full (inside the repository)"; exit 1
}
New-Item -ItemType Directory -Force -Path $base | Out-Null
Set-Location $repo

# Build: up to 8 attempts, two minutes apart, while other workers may be editing crates.
$built = $false
for ($try = 1; $try -le 8; $try++) {
    $log = Join-Path $base ("build-{0}.log" -f $try)
    cargo build --profile bulk -p app-headless > $log 2>&1
    if ($LASTEXITCODE -eq 0) { $built = $true; break }
    Write-Output ("lw-perf: build attempt {0} failed, log {1}" -f $try, $log)
    if ($try -lt 8) { Start-Sleep -Seconds 120 }
}
if (-not $built -or -not (Test-Path $exe)) { Write-Output 'lw-perf: build failed'; exit 1 }

function Invoke-Timed([string[]]$argList) {
    $psi = [System.Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $exe
    foreach ($a in $argList) { $psi.ArgumentList.Add($a) }
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $p = [System.Diagnostics.Process]::new()
    $p.StartInfo = $psi
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $null = $p.Start()
    $outTask = $p.StandardOutput.ReadToEndAsync()
    $null = $p.StandardError.ReadToEndAsync()
    # Peak memory is SAMPLED: Process.WorkingSet64 every 50 ms while the process runs; the
    # largest value seen. A run shorter than the interval, or a spike between two samples,
    # is missed, so this is a lower bound of the true peak working set.
    $peak = [int64]0
    $exited = $false
    $deadline = $timeoutMs
    while ($true) {
        try { $p.Refresh(); $ws = [int64]$p.WorkingSet64; if ($ws -gt $peak) { $peak = $ws } } catch {}
        if ($p.WaitForExit(50)) { $exited = $true; break }
        if ($sw.ElapsedMilliseconds -ge $deadline) { break }
    }
    if (-not $exited) {
        try { $p.Kill($true) } catch {}
        $null = $p.WaitForExit(10000)
    }
    $sw.Stop()
    $code = $null
    if ($exited) { $code = $p.ExitCode }
    $text = ''
    try { if ($outTask.Wait(10000)) { $text = $outTask.Result } } catch {}
    $p.Dispose()
    $status = 'failed'
    if (-not $exited) { $status = 'timeout' } elseif ($code -eq 0) { $status = 'ok' }
    $tm = @{ P50 = $null; P95 = $null; Max = $null; MornP50 = $null }
    foreach ($line in ($text -split "`r?`n")) {
        if ($line -match '^timing unit=(\S+) n=\d+ p50_us=(\d+) p95_us=(\d+) p99_us=\d+ max_us=(\d+)') {
            if ($Matches[1] -eq 'game_minute') { $tm.P50 = [int64]$Matches[2]; $tm.P95 = [int64]$Matches[3]; $tm.Max = [int64]$Matches[4] }
            elseif ($Matches[1] -eq 'morning') { $tm.MornP50 = [int64]$Matches[2] }
        }
    }
    return [pscustomobject]@{ Status = $status; Code = $code; Ms = $sw.Elapsed.TotalMilliseconds; Peak = $peak; P50 = $tm.P50; P95 = $tm.P95; MaxUs = $tm.Max; MornP50 = $tm.MornP50 }
}

$rows = New-Object System.Collections.Generic.List[object]
# The road scenario ignores --people (it always has 32), so its rows carry People = 'n/a'.
function Measure-Config {
    param([string]$label, [string[]]$opts, [int]$people, [int]$size, [int]$days)
    $road = $opts -contains 'road'
    $shown = if ($road) { 'n/a' } else { "$people" }
    foreach ($seed in $seeds) {
        for ($rep = 1; $rep -le $reps; $rep++) {
            $argList = @('--seed', "$seed", '--size', "$size", '--people', "$people", '--days', "$days", '--timing') + $opts
            $r = Invoke-Timed $argList
            $rows.Add([pscustomobject]@{ Config = $label; People = $shown; Size = $size; Days = $days; Seed = $seed; Rep = $rep; Status = $r.Status; Code = $r.Code; Ms = [math]::Round($r.Ms, 1); Peak = $r.Peak; P50us = $r.P50; P95us = $r.P95; MaxUs = $r.MaxUs; MornP50us = $r.MornP50 })
            Write-Output ("{0} people={1} seed={2} rep={3}: {4} {5:N0} ms p50 {6} us p95 {7} us" -f $label, $shown, $seed, $rep, $r.Status, $r.Ms, $r.P50, $r.P95)
        }
    }
}

# Configuration E: --culture on --living on. If the program refuses it, E uses the road scenario.
$eOpts = @('--culture', 'on', '--living', 'on')
$eLabel = 'E culture+living'
$pf = Invoke-Timed @('--seed', '1', '--size', '44', '--people', '16', '--days', '1', '--culture', 'on', '--living', 'on')
if ($pf.Status -ne 'ok') {
    $eOpts = @('--scenario', 'road')
    $eLabel = 'E road (fallback: culture refused)'
    Write-Output ("lw-perf: E preflight status {0}, exit {1}: using --scenario road" -f $pf.Status, $pf.Code)
} else { Write-Output 'lw-perf: E preflight ok: --culture on --living on accepted' }

$configs = [ordered]@{
    'A default'                  = @()
    'B net+bandit'               = @('--will', 'net', '--learn', 'bandit')
    'C affect'                   = @('--affect', 'on')
    'D living'                   = @('--living', 'on')
    'E'                          = $eOpts
    'F road'                     = @('--scenario', 'road')
    'G all'                      = @('--will', 'net', '--learn', 'bandit', '--affect', 'on', '--living', 'on', '--culture', 'on', '--scenario', 'road')
}
$labels = @{}
foreach ($k in $configs.Keys) { $labels[$k] = $k }
$labels['E'] = $eLabel

foreach ($k in $configs.Keys) {
    Measure-Config -label $labels[$k] -opts $configs[$k] -people 16 -size 44 -days 30
    Measure-Config -label $labels[$k] -opts $configs[$k] -people 30 -size 96 -days 30
}
# 100 and 200 people for A only; the road scenario cannot scale people, so G runs once at size 128.
foreach ($k in @('A default')) {
    Measure-Config -label $labels[$k] -opts $configs[$k] -people 100 -size 128 -days 10
    Measure-Config -label $labels[$k] -opts $configs[$k] -people 200 -size 128 -days 10
}
Measure-Config -label $labels['G all'] -opts $configs['G all'] -people 32 -size 128 -days 10

$rows | Export-Csv -Path $csv -NoTypeInformation -Encoding utf8

# Summary.
function Get-Median([double[]]$values) {
    if ($values.Count -eq 0) { return $null }
    $s = @($values | Sort-Object)
    $n = $s.Count
    if ($n % 2 -eq 1) { return $s[[int](($n - 1) / 2)] }
    return ($s[[int]($n / 2) - 1] + $s[[int]($n / 2)]) / 2
}

$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$ram = Get-CimInstance Win32_ComputerSystem
$head = (git -C $repo rev-parse HEAD).Trim()
$dirty = @(git -C $repo status --porcelain).Count
$out = New-Object System.Collections.Generic.List[string]
$out.Add('# Living-world performance (W9): table')
$out.Add('')
$out.Add(('Revision: `{0}`, uncommitted entries in git status: {1}' -f $head, $dirty))
$out.Add(('CPU: {0}; cores {1}; logical processors {2}; RAM {3:N1} GB' -f $cpu.Name.Trim(), $cpu.NumberOfCores, $cpu.NumberOfLogicalProcessors, ($ram.TotalPhysicalMemory / 1GB)))
$out.Add(('Bulk headless exe: {0} bytes' -f (Get-Item $exe).Length))
if (Test-Path $releaseExe) { $out.Add(('Release uknown.exe: {0} bytes ({1})' -f (Get-Item $releaseExe).Length, $releaseExe)) } else { $out.Add('Release uknown.exe: not found') }
$out.Add('')
$out.Add('| Config | People | Size | Days | Runs ok | Median ms | Min ms | Median ms per sim day | Median ms per person-day | Tick p50 us | Tick p95 us | Tick max us | Morning p50 us | Peak MB sampled (max) | Median vs A |')
$out.Add('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
$aMedian = @{}
$keys = @($rows | ForEach-Object { '{0}|{1}|{2}|{3}' -f $_.Config, $_.People, $_.Size, $_.Days } | Select-Object -Unique)
$summary = foreach ($key in $keys) {
    $parts = $key -split '\|'
    $cfg = $parts[0]; $people = $parts[1]; $size = [int]$parts[2]; $days = [int]$parts[3]
    $all = @($rows | Where-Object { $_.Config -eq $cfg -and $_.People -eq $people -and $_.Size -eq $size -and $_.Days -eq $days })
    $ok = @($all | Where-Object { $_.Status -eq 'ok' })
    $med = Get-Median @($ok | ForEach-Object { [double]$_.Ms })
    $min = if ($ok.Count) { ($ok | Measure-Object Ms -Minimum).Minimum } else { $null }
    $peakMax = if ($ok.Count) { (($ok | Where-Object { $_.Peak -ne $null } | Measure-Object Peak -Maximum).Maximum) } else { $null }
    $tk = @($ok | Where-Object { $_.P50us -ne $null })
    $p50 = if ($tk.Count) { Get-Median @($tk | ForEach-Object { [double]$_.P50us }) } else { $null }
    $p95 = if ($tk.Count) { Get-Median @($tk | ForEach-Object { [double]$_.P95us }) } else { $null }
    $mx = if ($tk.Count) { ($tk | Measure-Object MaxUs -Maximum).Maximum } else { $null }
    $mo = if ($tk.Count) { Get-Median @($tk | ForEach-Object { [double]$_.MornP50us }) } else { $null }
    $numeric = $people -ne 'n/a'
    [pscustomobject]@{ Config = $cfg; People = $people; Size = $size; Days = $days; Ok = "$($ok.Count)/$($all.Count)"; Median = $med; Min = $min; PerDay = if ($med) { $med / $days } else { $null }; PerPersonDay = if ($med -and $numeric) { $med / ($days * [int]$people) } else { $null }; P50 = $p50; P95 = $p95; Max = $mx; Morn = $mo; PeakMB = if ($peakMax) { $peakMax / 1MB } else { $null } }
}
foreach ($s in $summary) {
    if ($s.Config -like 'A *') { $aMedian[('{0}|{1}' -f $s.People, $s.Size)] = $s.Median }
}
foreach ($s in $summary) {
    $ratio = 'n/a'
    $k = '{0}|{1}' -f $s.People, $s.Size
    if ($s.People -ne 'n/a' -and $aMedian[$k] -and $s.Median) { $ratio = '{0:N2}x' -f ($s.Median / $aMedian[$k]) }
    $f = { param($v, $fmt) if ($v -eq $null) { 'n/a' } else { $fmt -f $v } }
    $out.Add(('| {0} | {1} | {2} | {3} | {4} | {5} | {6} | {7} | {8} | {9} | {10} | {11} | {12} | {13} | {14} |' -f $s.Config, $s.People, $s.Size, $s.Days, $s.Ok, (& $f $s.Median '{0:N1}'), (& $f $s.Min '{0:N1}'), (& $f $s.PerDay '{0:N2}'), (& $f $s.PerPersonDay '{0:N3}'), (& $f $s.P50 '{0:N0}'), (& $f $s.P95 '{0:N0}'), (& $f $s.Max '{0:N0}'), (& $f $s.Morn '{0:N0}'), (& $f $s.PeakMB '{0:N1}'), $ratio))
}
$out.Add('')
$out.Add('Tick = one game minute: the simulation advance to the minute, the happenings it resolved, and the town tick (process, wall clock, Instant). Tick p50/p95 are the median over runs of each run''s percentile; Tick max is the largest of all runs. Peak MB is the sampled working set (every 50 ms), a lower bound.')
Set-Content -Path $table -Value $out -Encoding utf8
$out | ForEach-Object { Write-Output $_ }
Write-Output ("lw-perf: table {0}, raw {1}" -f $table, $csv)
exit 0
