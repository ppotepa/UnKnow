<#
 Compares the game against the baseline in this folder.
   check.ps1 -Target D:\Temp\base-check-target -Out D:\Temp\base-check-out
 It builds the game into -Target, takes every picture of the baseline into -Out and runs every
 digest row of digests.csv, then prints "same" or "DIFFERENT" for each row.
 The pictures are compared with the folders split-960x540 and split-640x480: the game with the
 world and the side, at those frame sizes. The folder before holds the first pictures (the old
 full-screen layout at 640x480) and is not compared any more.
 -Record writes digests.csv from the current build instead of comparing (used once, by BASE).
 Both folders must be on D: and outside the repository. Exit code 0 only if every row is "same".
#>
param(
    [Parameter(Mandatory)][string]$Target,
    [Parameter(Mandatory)][string]$Out,
    [switch]$Record
)
$ErrorActionPreference = 'Continue'
$Repo = (Resolve-Path "$PSScriptRoot\..\..").Path
$Here = $PSScriptRoot
$ShotScript = Join-Path $Repo '.claude\skills\ui-shot\shot.ps1'
$Csv = Join-Path $Here 'digests.csv'

function Fail($msg) { Write-Host "FAILED: $msg" -ForegroundColor Red; exit 1 }

foreach ($p in @($Target, $Out)) {
    $full = [System.IO.Path]::GetFullPath($p)
    $drive = (Get-PSDrive ($full.Substring(0, 1)) -ErrorAction SilentlyContinue)
    if ($drive -and $drive.Free -lt 3GB) { Fail "'$full' is on a drive with less than 3 GB free. Use a folder on a drive with room." }
    if ($full.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { Fail "'$full' is inside the repository." }
}
New-Item -ItemType Directory -Force $Out | Out-Null

# The player's default is organic speech with the living world on. The baseline was taken with the old
# speech and the living world off, so every row passes both flags explicitly.
$OldFlags = @('--speech', 'old', '--living', 'off')

# Pictures: shot.ps1 builds the game and takes every named game shot, at each size. It takes no game
# arguments, so a copy of it in $Out adds the old flags to its game shots; shot.ps1 itself is not changed.
$ShotOld = Join-Path $Out 'shot-old-flags.ps1'
$shotText = [System.IO.File]::ReadAllText($ShotScript)
$shotPatched = $shotText.Replace("'--no-log', '--mute', '1',", "'--no-log', '--mute', '1', '--speech', 'old', '--living', 'off',")
$shotPatched = $shotPatched.Replace('(Resolve-Path "$PSScriptRoot\..\..\..").Path', "'$Repo'")
if ($shotPatched -eq $shotText) { Fail 'shot.ps1 changed: its game arguments line was not found, so the pictures cannot keep the old flags' }
[System.IO.File]::WriteAllText($ShotOld, $shotPatched, (New-Object System.Text.UTF8Encoding $false))
$Sizes = @('960x540', '640x480')
foreach ($size in $Sizes) {
    $pics = Join-Path $Out "split-$size"
    & pwsh -NoProfile -File $ShotOld -Game -Size $size -Target $Target -Out $pics | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail 'shot.ps1 failed (build or run); run it by hand to see the text.' }
}
$exe = Join-Path $Target 'game\release\uknown.exe'
if (-not (Test-Path $exe)) { Fail "binary not found: $exe" }

# Digests: seeds x scripts, in a fixed order.
$evening = @(
    'choose:Wait,choose:Dawn,choose:Finish',
    'choose:Bread,choose:Wait,choose:Dawn,choose:Finish',
    'choose:Rent,choose:Wait,choose:Dawn,choose:Finish',
    'choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish',
    'choose:Promise,choose:Wait,choose:Dawn,choose:Finish'
)
$walk = 'Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish'
$rows = @()
foreach ($seed in 1, 2, 127) {
    foreach ($sc in $evening) { $rows += @{ seed = $seed; mode = 'evening'; script = $sc } }
    $rows += @{ seed = $seed; mode = 'week'; script = $evening[0] }
    $rows += @{ seed = $seed; mode = 'evening'; script = $walk }
}

function Run-Row($r) {
    $o = Join-Path $Out 'digest-out.txt'; $e = Join-Path $Out 'digest-err.txt'
    Remove-Item $o, $e -Force -ErrorAction SilentlyContinue
    # The digest does not depend on the layout or the frame: the default split is used.
    $a = @('--seed', $r.seed, '--demo', $r.mode, '--scenario', $r.script) + $OldFlags | ForEach-Object { '"' + $_ + '"' }
    # GUI-subsystem exe: Start-Process -Wait, output redirected to files.
    $pr = Start-Process -FilePath $exe -ArgumentList $a -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput $o -RedirectStandardError $e
    $out = (Get-Content $o -Raw -ErrorAction SilentlyContinue)
    $err = (Get-Content $e -Raw -ErrorAction SilentlyContinue)
    if ($pr.ExitCode -eq 0 -and $out) { return $out.Trim() }
    return ('ERROR exit {0}: {1}' -f $pr.ExitCode, ("$err $out").Trim())
}

$results = foreach ($r in $rows) {
    [pscustomobject]@{ seed = $r.seed; mode = $r.mode; script = $r.script; line = (Run-Row $r) }
}

if ($Record) {
    $results | Export-Csv -NoTypeInformation -Encoding UTF8 $Csv
    Write-Host "recorded $($results.Count) rows into $Csv"
    exit 0
}

$bad = 0
if (-not (Test-Path $Csv)) { Fail "no $Csv to compare with" }
$base = @(Import-Csv $Csv)
foreach ($res in $results) {
    $b = $base | Where-Object { $_.seed -eq "$($res.seed)" -and $_.mode -eq $res.mode -and $_.script -eq $res.script } | Select-Object -First 1
    $same = $b -and ($b.line -eq $res.line)
    if (-not $same) { $bad++ }
    Write-Host ("{0,-9} seed {1,-3} {2,-7} {3}" -f $(if ($same) { 'same' } else { 'DIFFERENT' }), $res.seed, $res.mode, $res.script)
}
foreach ($size in $Sizes) {
    $want = Join-Path $Here "split-$size"
    $pics = Join-Path $Out "split-$size"
    foreach ($f in Get-ChildItem $want -Filter '*.png') {
        $n = Join-Path $pics $f.Name
        $same = (Test-Path $n) -and ((Get-FileHash $n).Hash -eq (Get-FileHash $f.FullName).Hash)
        if (-not $same) { $bad++ }
        Write-Host ("{0,-9} picture split-{1}\{2}" -f $(if ($same) { 'same' } else { 'DIFFERENT' }), $size, $f.Name)
    }
}
if ($bad -gt 0) { Write-Host "$bad row(s) DIFFERENT" -ForegroundColor Red; exit 1 }
Write-Host 'all rows same'
exit 0
