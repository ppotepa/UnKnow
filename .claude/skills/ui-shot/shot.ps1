<#
 ui-shot: build the game or the interface prototype outside the checkout, take pictures, convert to PNG.
 Without -Target and -Out both go to <drive of the checkout>\Build\unknow\<checkout>\ui-shot; a folder on C: is refused.
 Examples:
   shot.ps1 -Game -Sheet
   shot.ps1 -Proto -Sheet
   shot.ps1 -Game -Shots book,board
   shot.ps1 -Game -Name mine -Keys "Tab,Down" -At store
   shot.ps1 -Game -Name mine -Demo evening -Keys "Z"
   shot.ps1 -Game -Shots street -Layout my-table.txt
   shot.ps1 -Game -Shots street,talk -Size 1280x720
 -Size WxH is the frame's size: for game shots 960x540 when not given; the prototype keeps its own default.
#>
param(
    [switch]$Game,
    [switch]$Proto,
    [string[]]$Shots,
    [string]$Keys,
    [string]$At,
    [ValidateSet('', 'evening', 'week')][string]$Demo = '',
    [string]$Name,
    [int]$Seed = 1,
    # The frame's size, WxH. Game shots default to 960x540.
    [string]$Size,
    [int]$Palette = -1,
    # The game's screen: 'split' (the world and the side, the default) or a layout table file
    # (a pane table with 'world' and 'side').
    [string]$Layout = 'split',
    [string]$Target,
    [string]$Out,
    # Further game options passed on as they are, for example --zoom 2.
    [string[]]$Extra = @(),
    [switch]$Sheet
)
$ErrorActionPreference = 'Continue'
$Repo = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$Base = Join-Path ((Split-Path -Qualifier $Repo) + '\') "Build\unknow\$(Split-Path -Leaf $Repo)\ui-shot"
if (-not $Target) { $Target = Join-Path $Base 'target' }
if (-not $Out) { $Out = Join-Path $Base 'pictures' }

function Fail($step, $msg) { Write-Host "FAILED at step '$step': $msg" -ForegroundColor Red; exit 1 }

if (-not $Game -and -not $Proto) { $Game = $true; $Proto = $true }
foreach ($p in @($Target, $Out)) {
    $full = [System.IO.Path]::GetFullPath($p)
    if ($full.StartsWith('C', [StringComparison]::OrdinalIgnoreCase)) { Fail 'check paths' "'$full' is on C:. Pass -Target and -Out on the build drive." }
    $drive = (Get-PSDrive ($full.Substring(0, 1)) -ErrorAction SilentlyContinue)
    if ($drive -and $drive.Free -lt 3GB) { Fail 'check paths' "'$full' is on a drive with less than 3 GB free. Use a folder on a drive with room." }
    if ($full.StartsWith($Repo, [StringComparison]::OrdinalIgnoreCase)) { Fail 'check paths' "'$full' is inside the repository." }
}
New-Item -ItemType Directory -Force $Out | Out-Null
$tmp = Join-Path $Out '_bmp'
New-Item -ItemType Directory -Force $tmp | Out-Null

$gameShots = [ordered]@{
    'street'        = @{ keys = ''; at = '' }
    # The book's pages in the side, by their letters: I things, C self, R requests, J journal, P people.
    'book'          = @{ keys = 'I'; at = '' }
    'book-self'     = @{ keys = 'C'; at = '' }
    'book-requests' = @{ keys = 'R'; at = '' }
    'book-journal'  = @{ keys = 'J'; at = '' }
    'book-people'   = @{ keys = 'P'; at = '' }
    'game-map'      = @{ keys = 'M'; at = '' }
    'board'         = @{ keys = 'Z,Z'; at = 'board' }
    'shop'          = @{ keys = 'Z,Down,Z'; at = 'store' }
    # The demo evening starts on the winter register. Its menu: Down x7 then Z waits for the bell; Down x8 then Z goes back to town.
    'winter-register' = @{ keys = ''; at = ''; demo = 'evening' }
    'winter-ask'    = @{ keys = 'Down,Down,Down,Down,Z'; at = ''; demo = 'evening' }
    'winter-bell'   = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Z'; at = ''; demo = 'evening' }
    'winter-dawn'   = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Z,Z'; at = ''; demo = 'evening' }
    'winter-end'    = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Z,Z,Z'; at = ''; demo = 'evening' }
    'winter-pack'   = @{ keys = 'Down,Down,Down,Down,Down,Z'; at = ''; demo = 'evening' }
    'town-evening'  = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z'; at = ''; demo = 'evening' }
    'ring-offers'   = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z,Z'; at = ''; demo = 'evening' }
    'talk'          = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z'; at = ''; demo = 'evening' }
    'talk-ask'      = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Z'; at = ''; demo = 'evening' }
    'talk-how'      = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Z,Z'; at = ''; demo = 'evening' }
    'talk-reply'    = @{ keys = 'Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Z,Z,Z'; at = ''; demo = 'evening' }
    # Villagers talking at seed 1 (organic speech; a pair by the inn, the player at four distances). The
    # walk comes after 5000 frames, before their line at about frame 5400, and X holds the frames on.
    # Near: about 4 tiles, the line whole. Middle: about 7, the line blurred. Far: about 9, seen and not
    # heard. Out: 4 tiles south, out of view, nothing. Fade: 16 frames later, the bubbles fading.
    'talk-near'     = @{ keys = 'X:5000,A:64,W:48,X:420'; at = '' }
    'talk-mid'      = @{ keys = 'X:5000,A:16,X:420'; at = '' }
    'talk-far'      = @{ keys = 'X:5000,X:420'; at = '' }
    'talk-out'      = @{ keys = 'X:5000,S:64,X:420'; at = '' }
    'talk-fade'     = @{ keys = 'X:5000,A:16,X:614'; at = '' }
}
$jobs = @()   # each: name, exe, args, bmp
$env:CARGO_TARGET_DIR = $null

function Build($step, $manifest, $dir) {
    Write-Host "== building $step into $dir"
    $log = & cargo build --release --manifest-path $manifest --target-dir $dir @args 2>&1
    if ($LASTEXITCODE -ne 0) {
        $err = ($log | Out-String)
        if ($err.Length -gt 3000) { $err = $err.Substring($err.Length - 3000) }
        Fail "build $step" "cargo build failed (other agents may be editing the tree; do not fix their code). Tail:`n$err"
    }
}

if ($Game) {
    Build 'game' "$Repo\Cargo.toml" "$Target\game" -p app-game
    $exe = "$Target\game\release\uknown.exe"
    if (-not (Test-Path $exe)) { Fail 'build game' "binary not found: $exe" }
    $list = [ordered]@{}
    if ($Name) { $list[$Name] = @{ keys = $Keys; at = $At; demo = $Demo } }
    else {
        $names = if ($Shots) { $Shots | ForEach-Object { $_ -split ',' } } else { $gameShots.Keys }
        foreach ($n in $names) {
            if (-not $gameShots.Contains($n)) { Fail 'shots' "unknown shot '$n'. Known: $($gameShots.Keys -join ', ')" }
            $list[$n] = $gameShots[$n]
        }
    }
    foreach ($n in $list.Keys) {
        $s = $list[$n]
        $bmp = Join-Path $tmp "game-$n.bmp"
        $gameSize = if ($Size) { $Size } else { '960x540' }
        $a = @('--seed', $Seed, '--no-log', '--mute', '1', '--layout', $Layout, '--size', $gameSize)
        if ($s.demo) { $a += @('--demo', $s.demo) }
        if ($s.at) { $a += @('--at', $s.at) }
        if ($s.keys) { $a += @('--keys', $s.keys) }
        if ($Extra) { $a += $Extra }
        $a += @('--shot', $bmp)
        $jobs += @{ name = "game-$n"; exe = $exe; args = $a; bmp = $bmp }
    }
}

if ($Proto) {
    Build 'proto' "$Repo\spikes\ui-pane\Cargo.toml" "$Target\proto"
    $exe = "$Target\proto\release\ui-pane.exe"
    if (-not (Test-Path $exe)) { Fail 'build proto' "binary not found: $exe" }
    # world.bmp is embedded with include_bytes!, so the working folder does not matter.
    foreach ($scr in 'book', 'shop', 'board') {
        $bmp = Join-Path $tmp "proto-$scr.bmp"
        $a = @('--screen', $scr, '--seed', $Seed)
        if ($Size) { $a += @('--size', $Size) }
        if ($Palette -ge 0) { $a += @('--palette', $Palette) }
        $a += @('--shot', $bmp)
        $jobs += @{ name = "proto-$scr"; exe = $exe; args = $a; bmp = $bmp }
    }
    $mockSrc = Get-Content "$Repo\spikes\ui-pane\src\mock.rs" -Raw
    $mockExe = "$Target\proto\release\ui-mock.exe"
    if ($mockSrc -match '--state' -and (Test-Path $mockExe)) {
        foreach ($st in 'walk', 'talk', 'board') {
            $bmp = Join-Path $tmp "mock-$st.bmp"
            $a = @('--state', $st, '--seed', $Seed)
            if ($Size) { $a += @('--size', $Size) }
            if ($Palette -ge 0) { $a += @('--palette', $Palette) }
            $a += @('--shot', $bmp)
            $jobs += @{ name = "mock-$st"; exe = $mockExe; args = $a; bmp = $bmp }
        }
    } else {
        Write-Host 'note: ui-mock is still a stub (no --state support); skipped.'
    }
}

Add-Type -AssemblyName System.Drawing
$pics = @()
foreach ($j in $jobs) {
    if (Test-Path $j.bmp) { Remove-Item $j.bmp -Force }
    Write-Host ("run: " + $j.exe + " " + ($j.args -join ' '))
    # Start-Process -Wait: the game is a GUI-subsystem exe, so a plain call would not wait for it.
    $q = $j.args | ForEach-Object { '"' + $_ + '"' }
    $pr = Start-Process -FilePath $j.exe -ArgumentList $q -Wait -PassThru -WindowStyle Hidden
    $o = ''
    if ($pr.ExitCode -ne 0) { Fail "run $($j.name)" "exit $($pr.ExitCode)" }
    if (-not (Test-Path $j.bmp)) { Fail "run $($j.name)" "no picture written to $($j.bmp). Output: $($o | Out-String)" }
    $png = Join-Path $Out "$($j.name).png"
    $img = [System.Drawing.Image]::FromFile($j.bmp)
    try { $w = $img.Width; $h = $img.Height; $img.Save($png, [System.Drawing.Imaging.ImageFormat]::Png) }
    finally { $img.Dispose() }
    Remove-Item $j.bmp -Force
    $pics += @{ name = $j.name; w = $w; h = $h; path = $png }
    Write-Host ("{0}  {1}x{2}  {3}" -f $j.name, $w, $h, $png)
}
Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue

if ($Sheet -and $pics.Count -gt 0) {
    $cols = [Math]::Min(3, $pics.Count)
    $rows = [Math]::Ceiling($pics.Count / $cols)
    $cw = ($pics | ForEach-Object { $_.w } | Measure-Object -Maximum).Maximum
    $ch = ($pics | ForEach-Object { $_.h } | Measure-Object -Maximum).Maximum
    $pad = 8; $lab = 20
    $sw = [int]($cols * ($cw + $pad) + $pad); $sh = [int]($rows * ($ch + $lab + $pad) + $pad)
    $bm = New-Object System.Drawing.Bitmap -ArgumentList $sw, $sh
    $g = [System.Drawing.Graphics]::FromImage($bm)
    $g.Clear([System.Drawing.Color]::FromArgb(40, 40, 40))
    $font = New-Object System.Drawing.Font('Consolas', 11)
    for ($i = 0; $i -lt $pics.Count; $i++) {
        $x = $pad + ($i % $cols) * ($cw + $pad)
        $y = $pad + [Math]::Floor($i / $cols) * ($ch + $lab + $pad)
        $g.DrawString($pics[$i].name, $font, [System.Drawing.Brushes]::White, $x, $y)
        $im = [System.Drawing.Image]::FromFile($pics[$i].path)
        $g.DrawImage($im, $x, $y + $lab, $im.Width, $im.Height)
        $im.Dispose()
    }
    $g.Dispose()
    $sp = Join-Path $Out 'sheet.png'
    $bm.Save($sp, [System.Drawing.Imaging.ImageFormat]::Png); $bm.Dispose()
    Write-Host ("sheet  {0}x{1}  {2}" -f $sw, $sh, $sp)
}
exit 0
