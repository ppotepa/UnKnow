# Culture long runs (exp-culture-long). Builds app-headless with the bulk profile and runs
# the matched culture probe for seeds 1 to 8 at 30, 60 and 90 days in three conditions:
#   on    --culture on
#   swap  --culture on --swap-starts
#   off   --culture off (control)
# Every run is `--seed N --scenario road --living on <condition> --probe --days D`.
# Each run is killed after 10 minutes. Outputs stay under D:\Temp\lw-culture:
#   runs\<cond>-d<days>-s<seed>.out and .err, runs.csv, norms.csv, answers.csv, summary.md.
# The runs write no files; new untracked files in the repository are listed, never deleted.
# Exits 1 if the build fails; a timed-out or failed run is recorded in runs.csv.
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$base = 'D:\Temp\lw-culture'
$full = [System.IO.Path]::GetFullPath($base)
if (-not $full.StartsWith('D:\', [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'lw-culture: refuses any output path outside D:'; exit 1 }
if ($full.StartsWith([System.IO.Path]::GetFullPath($repo), [StringComparison]::OrdinalIgnoreCase)) { Write-Output 'lw-culture: refuses an output path inside the repository'; exit 1 }

$env:CARGO_TARGET_DIR = Join-Path $base 'target'
$exe = Join-Path $base 'target\bulk\uknown-headless.exe'
$runs = Join-Path $base 'runs'
$normsCsv = Join-Path $base 'norms.csv'
$answersCsv = Join-Path $base 'answers.csv'
$runsCsv = Join-Path $base 'runs.csv'
$summary = Join-Path $base 'summary.md'
$norms = @('help-strangers', 'reciprocity', 'politeness', 'trust', 'cooperation')
$lines = @('Hello.', 'Can you help me carry wood tomorrow?', 'Can I borrow your TOOL until tomorrow?', 'We should build a road.')
$conds = @(
    @{ name = 'on'; args = @('--culture', 'on') },
    @{ name = 'swap'; args = @('--culture', 'on', '--swap-starts') },
    @{ name = 'off'; args = @('--culture', 'off') }
)
$seeds = 1..8
$days = @(30, 60, 90)
$timeoutMs = 600000

New-Item -ItemType Directory -Force -Path $runs | Out-Null
Set-Location $repo
function Get-Untracked { git -C $repo status --porcelain --untracked-files=all | Where-Object { $_ -like '?? *' } | ForEach-Object { $_.Substring(3) } }
$before = @(Get-Untracked)

cargo build --profile bulk -p app-headless
if ($LASTEXITCODE -ne 0) { Write-Output 'lw-culture: build failed'; exit 1 }

$runRows = New-Object System.Collections.Generic.List[object]
$normRows = New-Object System.Collections.Generic.List[object]
$answerRows = New-Object System.Collections.Generic.List[object]
foreach ($c in $conds) {
    foreach ($seed in $seeds) {
        foreach ($d in $days) {
            $out = Join-Path $runs ('{0}-d{1}-s{2}.out' -f $c.name, $d, $seed)
            $err = Join-Path $runs ('{0}-d{1}-s{2}.err' -f $c.name, $d, $seed)
            $argList = @('--seed', "$seed", '--scenario', 'road', '--living', 'on') + $c.args + @('--probe', '--days', "$d")
            $p = Start-Process -FilePath $exe -ArgumentList $argList -RedirectStandardOutput $out -RedirectStandardError $err -NoNewWindow -PassThru
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            if (-not $p.WaitForExit($timeoutMs)) { $p.Kill(); $state = 'timeout' }
            elseif ($p.ExitCode -ne 0) { $state = "exit $($p.ExitCode)" }
            else { $state = 'ok' }
            $sw.Stop()

            $lived = ''
            $loc = -1
            $text = if (Test-Path $out) { Get-Content -Raw -Path $out } else { '' }
            foreach ($line in ($text -split "`r?`n")) {
                if ($line -match '^lived events taken in by the run: (\d+)') { $lived = [int]$Matches[1]; continue }
                if ($line -match '^locality (\d+): ') { $loc = [int]$Matches[1]; continue }
                if ($line -match '^\s+(help-strangers|reciprocity|politeness|trust|cooperation)\s+now min .*? med\s+(-?\d+) .*start min .*? med\s+(-?\d+)') {
                    $normRows.Add([pscustomobject]@{ cond = $c.name; seed = $seed; days = $d; loc = $loc; norm = $Matches[1]; now_med = [int]$Matches[2]; start_med = [int]$Matches[3] })
                    continue
                }
                if ($line -match '^\s+(.+?)\s+asked\s+(\d+): yes (\d+) \([^)]*\), no (\d+) \([^)]*\), other (\d+) \([^)]*\), silent (\d+)') {
                    $k = [array]::IndexOf($lines, $Matches[1].Trim())
                    if ($k -lt 0) { $k = $lines.Count }
                    $answerRows.Add([pscustomobject]@{ cond = $c.name; seed = $seed; days = $d; loc = $loc; line = $Matches[1].Trim(); asked = [int]$Matches[2]; yes = [int]$Matches[3]; no = [int]$Matches[4]; other = [int]$Matches[5]; silent = [int]$Matches[6] })
                }
            }
            $runRows.Add([pscustomobject]@{ cond = $c.name; seed = $seed; days = $d; state = $state; seconds = [math]::Round($sw.Elapsed.TotalSeconds, 1); lived = $lived })
            Write-Output ('{0,-5} seed {1} day {2,2}: {3} in {4} s, lived {5}' -f $c.name, $seed, $d, $state, [math]::Round($sw.Elapsed.TotalSeconds, 1), $lived)
        }
    }
}

$runRows | Export-Csv -NoTypeInformation -Path $runsCsv -Encoding utf8
$normRows | Export-Csv -NoTypeInformation -Path $normsCsv -Encoding utf8
$answerRows | Export-Csv -NoTypeInformation -Path $answersCsv -Encoding utf8

# The preregistered comparison. Gap = median of locality 0 minus median of locality 1.
# Day 0 is the start value (identical in every run of a condition for a seed). Day 90 is the
# end value. Growth = |gap at 90| minus |gap at 0|. A norm meets the test in a seed when its
# gap changes sign (both nonzero) or the growth exceeds 10 points.
function Gap($cond, $seed, $day, $norm, $field) {
    $a = $normRows | Where-Object { $_.cond -eq $cond -and $_.seed -eq $seed -and $_.days -eq $day -and $_.norm -eq $norm -and $_.loc -eq 0 }
    $b = $normRows | Where-Object { $_.cond -eq $cond -and $_.seed -eq $seed -and $_.days -eq $day -and $_.norm -eq $norm -and $_.loc -eq 1 }
    if (-not $a -or -not $b) { return $null }
    return [int]$a.$field - [int]$b.$field
}
$md = New-Object System.Collections.Generic.List[string]
$md.Add('# Culture long runs: summary (generated by scripts/lw-culture.ps1)')
$md.Add('')
$md.Add('Gap = median(locality 0) minus median(locality 1). Cells: day 0 / 30 / 60 / 90.')
$md.Add('')
$verdicts = New-Object System.Collections.Generic.List[string]
$counts = @{}
foreach ($c in @('on', 'swap', 'off')) {
    $md.Add("## $c")
    $md.Add('')
    $md.Add('| Seed | ' + ($norms -join ' | ') + ' |')
    $md.Add('|---:|' + ('---|' * $norms.Count))
    foreach ($seed in $seeds) {
        $cells = foreach ($n in $norms) {
            $g = @(0, 30, 60, 90) | ForEach-Object { if ($_ -eq 0) { Gap $c $seed 90 $n 'start_med' } else { Gap $c $seed $_ $n 'now_med' } }
            ($g -join ' / ')
        }
        $md.Add("| $seed | " + ($cells -join ' | ') + ' |')
    }
    $md.Add('')
    foreach ($n in $norms) {
        $hits = 0; $flips = 0; $grow = 0; $alt = 0
        foreach ($seed in $seeds) {
            $g0 = Gap $c $seed 90 $n 'start_med'
            $g90 = Gap $c $seed 90 $n 'now_med'
            if ($null -eq $g0 -or $null -eq $g90) { continue }
            $flip = ($g0 -ne 0) -and ($g90 -ne 0) -and ((($g0 -gt 0) -and ($g90 -lt 0)) -or (($g0 -lt 0) -and ($g90 -gt 0)))
            $widen = ([math]::Abs($g90) - [math]::Abs($g0)) -gt 10
            if ($flip) { $flips++ }
            if ($widen) { $grow++ }
            if ($flip -or $widen) { $hits++ }
            if ([math]::Abs($g90 - $g0) -gt 10) { $alt++ }
        }
        $counts["$c|$n"] = $hits
        $md.Add("- $n ($c): test met in $hits of 8 seeds (sign change in $flips; growth over 10 points in $grow; alternative |change| over 10 in $alt)")
    }
    $md.Add('')
}
$md.Add('## Verdicts (test met in at least 6 of 8 seeds, both unswapped and swapped)')
$md.Add('')
foreach ($n in $norms) {
    $on = $counts["on|$n"]; $sw = $counts["swap|$n"]
    $yes = ($on -ge 6) -and ($sw -ge 6)
    $md.Add("- ${n}: unswapped $on of 8, swapped $sw of 8: " + $(if ($yes) { 'YES' } else { 'NO' }))
}
$md.Add('')
$md.Add('Run states:')
$badRuns = @($runRows | Where-Object { $_.state -ne 'ok' })
$md.Add("- runs not ok: $($badRuns.Count) of $($runRows.Count)")
$md | Set-Content -Path $summary -Encoding utf8
Get-Content -Path $summary | Write-Output

$new = @(Get-Untracked | Where-Object { $before -notcontains $_ })
foreach ($f in $new) { Write-Output "new untracked file appeared during the script (not deleted, check it by hand): $f" }
Write-Output "lw-culture: done, outputs in $base"
