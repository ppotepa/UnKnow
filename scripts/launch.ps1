<#
.SYNOPSIS
    A small launcher for the game: a text window in the console where the start of the game is
    set row by row, then the game is built or started with those options.

.DESCRIPTION
    Keys: Up and Down choose a row; Left and Right (or Space) change its value; Enter types a
    number or text, or does what an action row says; L launches, B builds, S saves, R resets,
    Q or Esc quits. "(profile)" leaves the option out, so the profile decides it; the value the
    profile gives is shown beside it, read from crates/town/src/profile.rs.

    The settings are kept in %LOCALAPPDATA%\uknown\launcher.json between runs.

    Without a console to read keys (or with -Print or -Run) nothing is drawn: -Print writes the
    command the saved settings make, -Run starts it, -Draw writes the window once as plain text.
    -Keys plays keys into the window without a console, for a check of the window itself:
    "Down,Right,Enter,=42,Space,S" (Up, Down, Left, Right, Space, Enter, Esc, a letter, and
    =TEXT for what is typed after Enter); it builds and starts nothing, and draws the end state. -Set changes settings first, as
    "Seed=3;Profile=dev;Organic=custom;overhear=on" (names as the rows show them, without spaces).

.EXAMPLE
    pwsh -File scripts/launch.ps1
.EXAMPLE
    pwsh -File scripts/launch.ps1 -Print -Set "Profile=dev-talk;Seed=7"
#>
param(
    [string]$Exe = 'D:\Build\play\release\uknown.exe',
    [string]$Target = 'D:\Build\play',
    [switch]$Print,
    [switch]$Run,
    [switch]$Draw,
    [string]$Keys = '',
    [string]$Set = '',
    [string]$Config = (Join-Path $env:LOCALAPPDATA 'uknown\launcher.json')
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$Repo = Split-Path -Parent $PSScriptRoot

# --- What can be set -------------------------------------------------------------------------

$P = '(profile)'
$Features = 'overhear', 'episodes', 'turns', 'native-vocab', 'idiolect', 'ladder', 'repair', 'deceit', 'presume', 'infer'

# Each row: Key (saved name), Label, Kind (choice | number | text | feature | action | head),
# Flag, Choices (the first is the default), Default for numbers and text, Help.
$Rows = @(
    @{ Kind = 'head'; Label = 'Start' }
    @{ Key = 'Profile'; Label = 'Profile'; Kind = 'choice'; Flag = '--profile'; Choices = @('full', 'dev', 'dev-talk', 'dev-economy', 'dev-leader', 'dev-mind', 'dev-fast'); Help = 'full is the complete game; dev is the behaviour before profiles; dev-* test one thing' }
    @{ Key = 'Seed'; Label = 'Seed'; Kind = 'number'; Flag = '--seed'; Default = '1'; Min = 0; Max = 4294967295; Help = 'the world and everything drawn in it' }
    @{ Key = 'Scenario'; Label = 'Scenario'; Kind = 'choice'; Flag = '--scenario'; Choices = @('town', 'road', 'towns'); Omit = 'town'; Help = 'town, the road between places, or two towns' }
    @{ Key = 'People'; Label = 'People'; Kind = 'number'; Flag = '--people'; Default = ''; Min = 1; Max = 200; Help = 'how many live in the town; empty is the game''s own (16)' }
    @{ Key = 'MapSize'; Label = 'Map size'; Kind = 'number'; Flag = '--size'; Default = ''; Min = 40; Max = 128; Help = 'tiles on a side; empty is the game''s own (44)' }
    @{ Kind = 'head'; Label = 'Talk' }
    @{ Key = 'Speech'; Label = 'Speech'; Kind = 'choice'; Flag = '--speech'; Choices = @($P, 'organic', 'old'); Help = 'organic: residents read, decide and answer; old: the earlier speech' }
    @{ Key = 'Living'; Label = 'Living world'; Kind = 'choice'; Flag = '--living'; Choices = @($P, 'on', 'off'); Help = 'things, stock, food, money' }
    @{ Key = 'Organic'; Label = 'Organic talk'; Kind = 'choice'; Flag = '--organic'; Choices = @($P, 'all', 'none', 'custom'); Help = 'the features of docs/overmind.md#talk-and-answers; custom lets you pick them below' }
    foreach ($f in $Features) { @{ Key = $f; Label = $f; Kind = 'feature'; Help = "organic talk feature: $f (with Organic talk set to custom)" } }
    @{ Kind = 'head'; Label = 'Minds' }
    @{ Key = 'Will'; Label = 'Will'; Kind = 'choice'; Flag = '--will'; Choices = @($P, 'rules', 'net', 'compare'); Help = 'who chooses what a person does' }
    @{ Key = 'Learn'; Label = 'Learn'; Kind = 'choice'; Flag = '--learn'; Choices = @($P, 'off', 'bandit'); Help = 'whether the minds learn as they go' }
    @{ Key = 'Affect'; Label = 'Feelings'; Kind = 'choice'; Flag = '--affect'; Choices = @($P, 'on', 'off'); Help = 'the feelings model' }
    @{ Key = 'Memory'; Label = 'Memory'; Kind = 'choice'; Flag = '--memory'; Choices = @($P, 'on', 'off'); Help = 'recalls and the weight of feeling on memories' }
    @{ Key = 'Nested'; Label = 'Belief of belief'; Kind = 'choice'; Flag = '--nested'; Choices = @($P, 'on', 'off'); Help = 'who believes what another believes' }
    @{ Key = 'Attention'; Label = 'Attention'; Kind = 'choice'; Flag = '--attention'; Choices = @($P, 'on', 'off'); Help = 'far residents think less often' }
    @{ Key = 'Leader'; Label = 'Leader'; Kind = 'choice'; Flag = '--leader'; Choices = @($P, 'off', 'calm', 'neurotic'); Help = 'the town''s office holder and the tasks it gives' }
    @{ Kind = 'head'; Label = 'Window' }
    @{ Key = 'Window'; Label = 'Window'; Kind = 'choice'; Flag = '--windowed'; Choices = @('full screen', 'windowed'); Switch = 'windowed'; Help = 'full screen or a window' }
    @{ Key = 'Scale'; Label = 'Scale'; Kind = 'choice'; Flag = '--scale'; Choices = @('2', '1', '3', '4', '5', '6', '7', '8'); Omit = '2'; Help = 'pixels of the screen for one of the picture' }
    @{ Key = 'Zoom'; Label = 'Zoom'; Kind = 'choice'; Flag = '--zoom'; Choices = @('1', '2', '3'); Omit = '1'; Help = 'how close the camera starts' }
    @{ Key = 'Layout'; Label = 'Layout'; Kind = 'choice'; Flag = '--layout'; Choices = @('split', 'full', 'overlay'); Omit = 'split'; Help = 'the world beside the side panel, the world alone, or the panel over it' }
    @{ Key = 'Palette'; Label = 'Palette'; Kind = 'choice'; Flag = '--palette'; Choices = @('auto', '0', '1', '2', '3', '4', '5'); Omit = 'auto'; Help = 'auto follows the time of day' }
    @{ Key = 'Sound'; Label = 'Sound'; Kind = 'choice'; Flag = '--mute'; Choices = @('on', 'off'); Omit = 'on'; Value = @{ off = '1' }; Help = 'the sound device: off opens none, and the two buttons in the game do nothing' }
    @{ Key = 'Music'; Label = 'Music'; Kind = 'choice'; Flag = '--music'; Choices = @('on', 'off'); Omit = 'on'; Value = @{ off = '0' }; Help = 'start with the music on or off (the music button in the game flips it)' }
    @{ Key = 'MusicVolume'; Label = 'Music volume'; Kind = 'choice'; Flag = '--volume'; Choices = @('100', '75', '50', '25'); Omit = '100'; Help = 'the level of the music in percent; steps and speech keep theirs' }
    @{ Key = 'Effects'; Label = 'Sound effects'; Kind = 'choice'; Flag = '--effects'; Choices = @('on', 'off'); Omit = 'on'; Value = @{ off = '0' }; Help = 'start with steps and speech sounds on or off (the sound button in the game flips it)' }
    @{ Key = 'Research'; Label = 'Research panel'; Kind = 'choice'; Flag = '--research'; Choices = @('off', 'on'); Switch = 'on'; Help = 'the panel of numbers over the side' }
    @{ Key = 'Extra'; Label = 'More options'; Kind = 'text'; Default = ''; Help = 'anything else, as typed on a command line' }
    @{ Kind = 'head'; Label = '' }
    @{ Key = 'launch'; Label = '[ Launch ]  L'; Kind = 'action'; Help = 'start the game with these options' }
    @{ Key = 'build'; Label = '[ Build ]   B'; Kind = 'action'; Help = "build the game into $Target (cargo build --release -p app-game)" }
    @{ Key = 'save'; Label = '[ Save ]    S'; Kind = 'action'; Help = "keep these settings in $Config" }
    @{ Key = 'reset'; Label = '[ Reset ]   R'; Kind = 'action'; Help = 'every row back to its default' }
    @{ Key = 'quit'; Label = '[ Quit ]    Q'; Kind = 'action'; Help = 'leave without starting' }
)

function Get-Defaults {
    $s = @{}
    foreach ($r in $Rows) {
        switch ($r.Kind) {
            'choice' { $s[$r.Key] = $r.Choices[0] }
            'number' { $s[$r.Key] = $r.Default }
            'text' { $s[$r.Key] = $r.Default }
            'feature' { $s[$r.Key] = 'off' }
        }
    }
    $s
}

# --- What each profile gives, read from the one table the game uses --------------------------

function Read-Profiles {
    $out = @{}
    $file = Join-Path $Repo 'crates\town\src\profile.rs'
    if (-not (Test-Path $file)) { return $out }
    $text = Get-Content -Raw $file
    $flagRe = [regex]'(both|game)\("(--[a-z-]+)",\s*"([^"]*)"\)'
    $full = [regex]::Match($text, 'const FULL: &\[Flag\] = &\[(.*?)\];', 'Singleline')
    foreach ($m in [regex]::Matches($text, 'Profile\s*\{\s*name:\s*"([^"]+)"(.*?)flags:\s*(FULL|&\[(.*?)\])\s*,?\s*\}', 'Singleline')) {
        $body = if ($m.Groups[3].Value -eq 'FULL') { $full.Groups[1].Value } else { $m.Groups[4].Value }
        $flags = @{}
        foreach ($f in $flagRe.Matches($body)) { $flags[$f.Groups[2].Value] = $f.Groups[3].Value }
        $out[$m.Groups[1].Value] = $flags
    }
    $out
}

# --- Settings on disk ------------------------------------------------------------------------

function Read-Settings {
    $s = Get-Defaults
    if (Test-Path $Config) {
        try {
            $saved = Get-Content -Raw $Config | ConvertFrom-Json -AsHashtable
            foreach ($k in @($saved.Keys)) { if ($s.ContainsKey($k)) { $s[$k] = [string]$saved[$k] } }
        } catch { }
    }
    $s
}

function Save-Settings($s) {
    $dir = Split-Path -Parent $Config
    if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force $dir | Out-Null }
    $s | ConvertTo-Json | Set-Content -Encoding utf8 $Config
}

function Set-FromText($s, [string]$text) {
    foreach ($pair in ($text -split ';' | Where-Object { $_ -match '=' })) {
        $k, $v = $pair -split '=', 2
        $name = $k.Trim() -replace ' ', ''
        $row = $Rows | Where-Object { $_['Key'] -and ($_.Key -eq $name -or ($_.Label -replace ' ', '') -eq $name) } | Select-Object -First 1
        if (-not $row) { throw "No row called $k; rows are: $(($Rows | Where-Object { $_['Key'] -and $_.Kind -ne 'action' } | ForEach-Object { $_.Key }) -join ', ')" }
        $v = $v.Trim()
        if ($row.Kind -eq 'choice' -and $row.Choices -notcontains $v) { throw "$($row.Label) takes $($row.Choices -join ', '), not $v" }
        if ($row.Kind -eq 'feature' -and $v -notin 'on', 'off') { throw "$($row.Label) takes on or off, not $v" }
        $s[$row.Key] = $v
    }
}

# --- The command the settings make -----------------------------------------------------------

function Get-Arguments($s) {
    $a = [System.Collections.Generic.List[string]]::new()
    foreach ($r in $Rows) {
        if (-not $r['Flag']) { continue }
        $v = $s[$r.Key]
        switch ($r.Kind) {
            'choice' {
                if ($v -eq $P) { continue }
                if ($r['Switch']) { if ($v -eq $r.Switch) { $a.Add($r.Flag) }; continue }
                if ($r['Omit'] -and $v -eq $r.Omit) { continue }
                if ($r.Key -eq 'Organic' -and $v -eq 'custom') {
                    $on = @($Features | Where-Object { $s[$_] -eq 'on' })
                    $a.Add('--organic'); $a.Add($(if ($on.Count) { $on -join ',' } else { 'none' }))
                    continue
                }
                $a.Add($r.Flag)
                $a.Add($(if ($r['Value'] -and $r.Value.ContainsKey($v)) { $r.Value[$v] } else { $v }))
            }
            'number' { if ($v -ne '') { $a.Add($r.Flag); $a.Add($v) } }
        }
    }
    if ($s['Extra']) { foreach ($w in ($s['Extra'] -split '\s+' | Where-Object { $_ })) { $a.Add($w) } }
    , $a.ToArray()
}

function Format-Command($s) {
    $quoted = (Get-Arguments $s) | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }
    "$Exe $($quoted -join ' ')"
}

# --- Doing it --------------------------------------------------------------------------------

function Invoke-Build {
    if ($Target -match '^[Cc]:') { throw "Refusing to build on C: ($Target): use a drive with room." }
    $root = (Resolve-Path $Repo).Path
    if ([IO.Path]::GetFullPath($Target).StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw "Refusing to build inside the repository ($Target)." }
    $env:CARGO_TARGET_DIR = $Target
    Push-Location $Repo
    try { cargo build --release -p app-game; if ($LASTEXITCODE -ne 0) { throw "The build failed (exit $LASTEXITCODE)." } }
    finally { Pop-Location }
}

function Start-Game($s) {
    if (-not (Test-Path $Exe)) { throw "No game at ${Exe}: build it first (B)." }
    $a = Get-Arguments $s
    $p = Start-Process -FilePath $Exe -ArgumentList $a -WorkingDirectory (Split-Path -Parent $Exe) -PassThru
    "Started the game (process $($p.Id)): $(Format-Command $s)"
}

# --- The text window -------------------------------------------------------------------------

function Get-Shown($s) {
    # The feature rows show only while Organic talk is custom.
    @(0..($Rows.Count - 1) | Where-Object { $Rows[$_].Kind -ne 'feature' -or $s['Organic'] -eq 'custom' })
}

function Get-Note($r, $s, $profiles) {
    if ($r.Kind -ne 'choice' -or $s[$r.Key] -ne $P) { return '' }
    $flags = $profiles[$s['Profile']]
    if ($flags -and $flags.ContainsKey($r.Flag)) { return "= $($flags[$r.Flag])" }
    '= the game''s own'
}

function Get-WindowParts($s, [int]$at, [string]$status, $profiles) {
    $e = [char]27
    $head = @("$e[1m UnKnow launcher$e[0m   $e[2mUp/Down row, Left/Right change, Enter edit, L launch, B build, S save, R reset, Q quit$e[0m", '')
    $lines = [System.Collections.Generic.List[string]]::new()
    $sel = 0
    foreach ($i in (Get-Shown $s)) {
        $r = $Rows[$i]
        if ($r.Kind -eq 'head') { $lines.Add($(if ($r.Label) { " $e[36m$($r.Label)$e[0m" } else { '' })); continue }
        if ($i -eq $at) { $sel = $lines.Count }
        $mark = if ($i -eq $at) { "$e[7m>" } else { ' ' }
        $label = if ($r.Kind -eq 'feature') { "   $($r.Label)" } else { $r.Label }
        $value = switch ($r.Kind) {
            'action' { '' }
            'feature' { if ($s[$r.Key] -eq 'on') { '[x]' } else { '[ ]' } }
            'number' { if ($s[$r.Key] -eq '') { '(default)' } else { $s[$r.Key] } }
            'text' { if ($s[$r.Key] -eq '') { '(none)' } else { $s[$r.Key] } }
            default { "< $($s[$r.Key]) >" }
        }
        $note = Get-Note $r $s $profiles
        $row = ' {0,-20} {1,-18} {2}' -f $label, $value, $note
        $lines.Add("$mark$row$e[0m")
    }
    $foot = [System.Collections.Generic.List[string]]::new()
    $foot.Add('')
    $foot.Add(" $e[2m$($Rows[$at]['Help'])$e[0m")
    $foot.Add(" $e[33m$(Format-Command $s)$e[0m")
    if (-not (Test-Path $Exe)) { $foot.Add(" $e[31mNo game built at $Exe yet: press B.$e[0m") }
    $foot.Add(" $status")
    @{ Head = $head; Body = $lines.ToArray(); Sel = $sel; Foot = $foot.ToArray() }
}

function Get-WindowLines($s, [int]$at, [string]$status, $profiles) {
    $w = Get-WindowParts $s $at $status $profiles
    , @($w.Head + $w.Body + $w.Foot)
}

$script:Shape = ''

function Show-Window($s, [int]$at, [string]$status, $profiles) {
    $e = [char]27
    $w = [Math]::Max(40, [Console]::WindowWidth - 1)
    $h = [Math]::Max(12, [Console]::WindowHeight)
    # A console that changed its size is cleared once, so that nothing is left where lines stood.
    if ($script:Shape -ne "$w x $h") { Clear-Host; $script:Shape = "$w x $h" }
    $parts = Get-WindowParts $s $at $status $profiles
    # The rows that fit between the head and the foot, kept around the chosen row.
    $room = [Math]::Max(3, $h - 1 - $parts.Head.Count - $parts.Foot.Count)
    $body = $parts.Body
    if ($body.Count -gt $room) {
        $from = [Math]::Min([Math]::Max(0, $parts.Sel - [int]($room / 2)), $body.Count - $room)
        $body = $body[$from..($from + $room - 1)]
        if ($from -gt 0) { $body[0] = " $e[2m  ... more above$e[0m" }
        if ($from + $room -lt $parts.Body.Count) { $body[-1] = " $e[2m  ... more below$e[0m" }
    }
    $lines = @($parts.Head + $body + $parts.Foot)
    [Console]::SetCursorPosition(0, 0)
    for ($k = 0; $k -lt $h - 1; $k++) {
        $l = if ($k -lt $lines.Count) { $lines[$k] } else { '' }
        # Cut to the width by the visible text, and pad so that a shorter line wipes what stood there.
        $plain = $l -replace "$e\[[0-9;]*m", ''
        if ($plain.Length -gt $w) { $l = $plain.Substring(0, $w) }
        [Console]::Write($l + (' ' * [Math]::Max(0, $w - [Math]::Min($w, $plain.Length))) + "`n")
    }
}

# Keys played by -Keys instead of read from the console (a check of the window); null when real.
$script:Fake = $null

function Set-Cursor([bool]$on) { if ($null -eq $script:Fake) { [Console]::CursorVisible = $on } }
function Clear-Window { if ($null -eq $script:Fake) { Clear-Host } }

function Read-Key {
    if ($null -eq $script:Fake) { return [Console]::ReadKey($true) }
    if ($script:Fake.Count -eq 0) { return [ConsoleKeyInfo]::new([char]27, [ConsoleKey]::Escape, $false, $false, $false) }
    $t = $script:Fake.Dequeue()
    $named = @{ Up = 'UpArrow'; Down = 'DownArrow'; Left = 'LeftArrow'; Right = 'RightArrow'; Space = 'Spacebar'; Enter = 'Enter'; Esc = 'Escape' }
    if ($named.ContainsKey($t)) {
        $ch = switch ($t) { 'Space' { ' ' } 'Enter' { "`r" } 'Esc' { [char]27 } default { [char]0 } }
        return [ConsoleKeyInfo]::new([char]$ch, [ConsoleKey]$named[$t], $false, $false, $false)
    }
    if ($t.Length -eq 1) { return [ConsoleKeyInfo]::new([char]$t, [ConsoleKey]::NoName, $false, $false, $false) }
    throw "Unknown key in -Keys: $t"
}

function Read-Value([string]$prompt) {
    if ($null -ne $script:Fake) {
        if ($script:Fake.Count -gt 0 -and $script:Fake.Peek().StartsWith('=')) { return $script:Fake.Dequeue().Substring(1) }
        throw "-Keys: Enter on a row that takes typing must be followed by =TEXT"
    }
    [Console]::CursorVisible = $true
    [Console]::Write("`n $prompt ")
    $v = [Console]::ReadLine()
    [Console]::CursorVisible = $false
    $v
}

function Step-Choice($r, $s, [int]$by) {
    switch ($r.Kind) {
        'choice' {
            $i = [Array]::IndexOf($r.Choices, $s[$r.Key])
            $s[$r.Key] = $r.Choices[(($i + $by) % $r.Choices.Count + $r.Choices.Count) % $r.Choices.Count]
        }
        'feature' { $s[$r.Key] = if ($s[$r.Key] -eq 'on') { 'off' } else { 'on' } }
    }
}

function Edit-Row($r, $s) {
    switch ($r.Kind) {
        'number' {
            $v = Read-Value "$($r.Label) ($($r.Min) to $($r.Max), empty for the default):"
            if ($null -eq $v) { return '' }
            $v = $v.Trim()
            if ($v -eq '') { $s[$r.Key] = $r.Default; return '' }
            $n = 0L
            if (-not [long]::TryParse($v, [ref]$n) -or $n -lt $r.Min -or $n -gt $r.Max) { return "$($r.Label) must be a whole number from $($r.Min) to $($r.Max)." }
            $s[$r.Key] = "$n"
        }
        'text' { $v = Read-Value "$($r.Label):"; if ($null -ne $v) { $s[$r.Key] = $v.Trim() } }
        default { Step-Choice $r $s 1 }
    }
    ''
}

function Start-Window($s) {
    $profiles = Read-Profiles
    $at = 0..($Rows.Count - 1) | Where-Object { $Rows[$_]['Key'] -eq 'Profile' } | Select-Object -First 1
    $status = ''
    Set-Cursor $false
    Clear-Window
    try {
        while ($true) {
            $shown = Get-Shown $s
            $pick = @($shown | Where-Object { $Rows[$_].Kind -ne 'head' })
            if ($pick -notcontains $at) { $at = $pick[0] }
            if ($null -eq $script:Fake) { Show-Window $s $at $status $profiles } elseif ($status) { Write-Output "status: $status" }
            $status = ''
            $k = Read-Key
            $r = $Rows[$at]
            $pos = [Array]::IndexOf($pick, $at)
            $action = $null
            switch ($k.Key) {
                'UpArrow' { $at = $pick[($pos - 1 + $pick.Count) % $pick.Count] }
                'DownArrow' { $at = $pick[($pos + 1) % $pick.Count] }
                'LeftArrow' { Step-Choice $r $s -1 }
                'RightArrow' { Step-Choice $r $s 1 }
                'Spacebar' { Step-Choice $r $s 1 }
                'Enter' { if ($r.Kind -eq 'action') { $action = $r.Key } else { $status = Edit-Row $r $s; Clear-Window } }
                'Escape' { $action = 'quit' }
                default {
                    switch ("$($k.KeyChar)".ToLower()) {
                        'l' { $action = 'launch' } 'b' { $action = 'build' } 's' { $action = 'save' }
                        'r' { $action = 'reset' } 'q' { $action = 'quit' }
                    }
                }
            }
            switch ($action) {
                'quit' {
                    if ($null -ne $script:Fake) { (Get-WindowLines $s $at $status $profiles) -replace "$([char]27)\[[0-9;]*m", '' }
                    return
                }
                'save' { Save-Settings $s; $status = "Saved to $Config." }
                'reset' { $d = Get-Defaults; foreach ($key in @($d.Keys)) { $s[$key] = $d[$key] }; $status = 'Every row is back to its default.' }
                'build' {
                    if ($null -ne $script:Fake) { $status = "would build into $Target"; continue }
                    Clear-Host; [Console]::CursorVisible = $true
                    try { Invoke-Build; $status = "Built $Exe." } catch { $status = "$($_.Exception.Message)" }
                    [Console]::CursorVisible = $false; Clear-Host
                }
                'launch' {
                    Save-Settings $s
                    if ($null -ne $script:Fake) { $status = "would start: $(Format-Command $s)"; continue }
                    try { $status = Start-Game $s } catch { $status = "$($_.Exception.Message)" }
                }
            }
        }
    } finally {
        Set-Cursor $true
        Clear-Window
    }
}

# --- Start -----------------------------------------------------------------------------------

$settings = Read-Settings
if ($Set) { Set-FromText $settings $Set }
if ($Print) { Format-Command $settings; return }
if ($Draw) {
    $first = 0..($Rows.Count - 1) | Where-Object { $Rows[$_]['Key'] -eq 'Profile' } | Select-Object -First 1
    (Get-WindowLines $settings $first '' (Read-Profiles)) -replace "$([char]27)\[[0-9;]*m", ''
    return
}
if ($Run) { Start-Game $settings; return }
if ($Keys) {
    $script:Fake = [System.Collections.Generic.Queue[string]]::new()
    foreach ($t in ($Keys -split ',')) { $script:Fake.Enqueue($t.Trim()) }
    Start-Window $settings
    return
}
if ([Console]::IsInputRedirected) {
    Write-Output 'No console to read keys from: use -Print or -Run (with -Set to change settings).'
    Format-Command $settings
    return
}
Start-Window $settings
