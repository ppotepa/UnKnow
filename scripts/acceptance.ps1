<#
 acceptance: checks each line of the "when it is done" list of docs/gameplay.md#done-when) through the
 development probe (scripts/probe.ps1, protocol in docs/tools.md#probe). Packet 8G3.

 The list is one paragraph; it is split here into twelve lines, in the order of its clauses.
 Each line prints one status:
   PASS   every probe check of the line holds (a line may still carry a note: what the owner's play judges)
   FAIL   a probe check does not hold; the detail names it
   OWNER  no probe check can see the line; the reason is printed with it

 Every game runs headless (-NoWindow) on its own seed, built into -Target (outside the repository, on D:).
 Run:  pwsh -NoProfile -File scripts/acceptance.ps1
       pwsh -NoProfile -File scripts/acceptance.ps1 -Target D:\Temp\w-8G3 -Work D:\Temp\w-8G3\acc
 Exit code: 0 when no line FAILs, 1 otherwise.
#>
param(
    [string]$Target = 'D:\Temp\w-8G3',
    [string]$Work = 'D:\Temp\w-8G3\acc'
)
$ErrorActionPreference = 'Continue'
$Probe = Join-Path $PSScriptRoot 'probe.ps1'
New-Item -ItemType Directory -Force -Path $Work | Out-Null
$Utf8 = New-Object System.Text.UTF8Encoding $false

# One game per session: write the commands, start the game on the seed, run them, stop the game.
# Returns the response lines (stdout of probe.ps1); the diagnostics go to <Name>.err.
function Invoke-Session([string]$Name, [int]$Seed, [string[]]$Commands) {
    $file = Join-Path $Work "$Name.txt"
    [System.IO.File]::WriteAllLines($file, [string[]]$Commands, $Utf8)
    $errFile = Join-Path $Work "$Name.err"
    $out = & $Probe -Start -NoWindow -Target $Target -GameArgs "--seed $Seed --living on" -File $file -TimeoutSec 300 -Stop 2> $errFile
    return , @($out | ForEach-Object { "$_" })
}

function Count-Match($Lines, [string]$Pattern) { @($Lines | Where-Object { $_ -match $Pattern }).Count }

# ---- sessions ------------------------------------------------------------------------------------
$S = @{}
Write-Host 'acceptance: running the probe sessions (each starts and stops its own game)'
$S.walk = Invoke-Session 'walk' 1 @(
    'goto square', 'walk e tiles=2', 'walk n tiles=1', 'goto inn', 'state', 'goto well')
$S.mouse = Invoke-Session 'mouse' 1 @(
    'goto square', 'hover tile=23,24', 'rclick tile=23,24', 'choose 1', 'click tile=22,22')
$S.name = Invoke-Session 'name' 1 @(
    'goto inn', 'say What is your name?', 'wait reply secs=10', 'say /to Lemon Hello.', 'wait reply secs=10', 'state')
$S.inv = Invoke-Session 'inv' 1 @(
    'goto square', 'inv', 'key I', 'key Z', 'inv')
$S.well = Invoke-Session 'well' 1 @(
    'goto well', 'act drink', 'state')
$townKinds = 'square', 'inn', 'workshop', 'store', 'farm', 'well', 'shrine'
$S.seed1 = Invoke-Session 'seed1' 1 (@('look') + ($townKinds | ForEach-Object { "goto $_" }))
$S.seed1again = Invoke-Session 'seed1-again' 1 (@('look') + ($townKinds | ForEach-Object { "goto $_" }))
$S.seed2 = Invoke-Session 'seed2' 2 (@('look') + ($townKinds | ForEach-Object { "goto $_" }))
$S.seed3 = Invoke-Session 'seed3' 3 (@('look') + ($townKinds | ForEach-Object { "goto $_" }))

# Distinct person descriptions and actions, for the evidence on the owner lines.
$allPeople = @(@($S.seed1, $S.seed2, $S.seed3) | ForEach-Object { $_ } | Where-Object { $_ -match '^person ' })
$descs = @($allPeople | ForEach-Object { if ($_ -match 'desc="([^"]*)"') { $Matches[1] } } | Sort-Object -Unique)
$actions = @($allPeople | ForEach-Object { if ($_ -match 'action=(\S+)') { $Matches[1] } } | Sort-Object -Unique)

# ---- the lines, with their checks -------------------------------------------------------------
# A check is a name, a test that returns $true or $false, and the detail printed with it.
$Lines = @(
    @{
        Id = 1; Text = 'The player moves through the world without thinking about it'
        Checks = @(
            @{ Name = 'three goto arrive and no err (walk session)'; Test = { (Count-Match $S.walk '^arrived ') -ge 3 -and (Count-Match $S.walk '^err( |$)') -eq 0 }; Detail = { "arrived=$(Count-Match $S.walk '^arrived ') err=$(Count-Match $S.walk '^err( |$)')" } }
            @{ Name = 'walk answers with moved or blocked'; Test = { (Count-Match $S.walk '^(moved|blocked)') -ge 2 }; Detail = { "walk answers=$(Count-Match $S.walk '^(moved|blocked)')" } }
        )
        Note = 'The probe proves the walking; "without thinking about it" is the owner''s play.'
    }
    @{
        Id = 2; Text = 'The player works the interface with the mouse'
        Checks = @(
            @{ Name = 'hover names the person under the pointer'; Test = { (Count-Match $S.mouse '^hover person ') -ge 1 }; Detail = { "hover person lines=$(Count-Match $S.mouse '^hover person ')" } }
            @{ Name = 'right click opens a person menu with rows'; Test = { (Count-Match $S.mouse '^menu person ') -ge 1 -and (Count-Match $S.mouse '^row ') -ge 1 }; Detail = { "menu=$(Count-Match $S.mouse '^menu person ') rows=$(Count-Match $S.mouse '^row ')" } }
            @{ Name = 'choose and left click answer an action or a walk'; Test = { (Count-Match $S.mouse '^act ') -ge 1 -and (Count-Match $S.mouse '^(walk to |act )') -ge 2 }; Detail = { "act=$(Count-Match $S.mouse '^act ') walk-or-act=$(Count-Match $S.mouse '^(walk to |act )')" } }
            @{ Name = 'no err in the mouse session'; Test = { (Count-Match $S.mouse '^err( |$)') -eq 0 }; Detail = { "err=$(Count-Match $S.mouse '^err( |$)')" } }
        )
        Note = 'The probe calls the window''s own mouse code. The real window is the owner''s check (docs/gameplay.md#owner-checks, item 7).'
    }
    @{
        Id = 3; Text = 'The player gets to know people'
        Checks = @(
            @{ Name = 'the stranger says his name in reply to the question'; Test = { (Count-Match $S.name '^line .*My name is ') -ge 1 }; Detail = { "name lines=$(Count-Match $S.name '^line .*My name is ')" } }
            @{ Name = 'the player learns the name (hint line)'; Test = { (Count-Match $S.name 'You learnt a name') -ge 1 }; Detail = { "hint lines=$(Count-Match $S.name 'You learnt a name')" } }
            @{ Name = 'no err in the talk'; Test = { (Count-Match $S.name '^err( |$)') -eq 0 }; Detail = { "err=$(Count-Match $S.name '^err( |$)')" } }
        )
        Note = 'The probe checks the learning; whether the person feels known is the owner''s play.'
    }
    @{
        Id = 4; Text = 'The player uses the inventory'
        Checks = @(
            @{ Name = 'the inventory lists what the player carries'; Test = { (Count-Match $S.inv '^(item|held) ') -ge 1 }; Detail = { "item/held lines=$(Count-Match $S.inv '^(item|held) ')" } }
            @{ Name = 'using the item from the book gives a word (toast)'; Test = { (Count-Match $S.inv '^toast text=') -ge 1 }; Detail = { "toast lines=$(Count-Match $S.inv '^toast text=')" } }
        )
        Note = 'The probe checks that a use answers in words; the book''s look is the owner''s play.'
    }
    @{
        Id = 5; Text = 'The player changes equipment and sees it'
        Checks = @()
        Owner = 'The probe cannot put gear in the player''s hands on seed 1: the start kit has none, the probe grants only the axe (a thing, not gear), the chat does not buy a jerkin, and the trade window of the store is out of reach from its door. "Sees it" is the figure in the world, a picture. docs/gameplay.md row 11 says the figure in the world does not show what is worn yet.'
    }
    @{
        Id = 6; Text = 'The player enters buildings'
        Checks = @(
            @{ Name = 'goto the inn arrives at the inn'; Test = { (Count-Match $S.walk '^arrived .*place="The Ember Plow"') -ge 1 }; Detail = { "arrived at the inn=$(Count-Match $S.walk '^arrived .*place="The Ember Plow"')" } }
            @{ Name = 'the state puts the player inside'; Test = { (Count-Match $S.walk '^player .*inside=1') -ge 1 }; Detail = { "inside=1 lines=$(Count-Match $S.walk '^player .*inside=1')" } }
        )
        Note = ''
    }
    @{
        Id = 7; Text = 'The player acts on the environment'
        Checks = @(
            @{ Name = 'act drink at the well is done'; Test = { (Count-Match $S.well '^acted done well drink') -ge 1 }; Detail = { "acted done=$(Count-Match $S.well '^acted done well drink')" } }
        )
        Note = 'Felling a tree and the door are in the probe (docs/tools.md#probe, session 5), but seed 1 has no tree near the town to test them on. The well is the one object checked here.'
    }
    @{
        Id = 8; Text = 'The player sees the result of each action'
        Checks = @(
            @{ Name = 'the act answers with a toast naming the result'; Test = { (Count-Match $S.well '^toast text=".*drink') -ge 1 }; Detail = { "toast lines=$(Count-Match $S.well '^toast text=".*drink')" } }
            @{ Name = 'the time it took is in the toast'; Test = { (Count-Match $S.well '^toast text=".*It is \d\d:\d\d') -ge 1 }; Detail = { "toast with time=$(Count-Match $S.well '^toast text=".*It is \d\d:\d\d')" } }
        )
        Note = 'The probe reads the toast. That the player sees it on the screen is the owner''s play.'
    }
    @{
        Id = 9; Text = 'The world is varied'
        Checks = @()
        Owner = "Variety is a judgement. Evidence from the probe: $($descs.Count) distinct person descriptions over seeds 1 to 3 (look lines); the owner judges whether that is varied."
    }
    @{
        Id = 10; Text = 'The world is animated'
        Checks = @()
        Owner = "Frames are pictures. Evidence from the probe: people's action values seen on seeds 1 to 3: $($actions -join ', ')."
    }
    @{
        Id = 11; Text = 'The world is lit'
        Checks = @()
        Owner = 'The probe prints the clock, not the light: no line of the probe gives the colour of the world or a window glow. The owner judges the light in play; the palette and window tests are in present and app-game, not in this script.'
    }
    @{
        Id = 12; Text = 'The world is generated by consistent rules'
        Checks = @(
            @{ Name = 'seeds 1 to 3: every town place is reached'; Test = { (Count-Match $S.seed1 '^arrived ') -eq 7 -and (Count-Match $S.seed2 '^arrived ') -eq 7 -and (Count-Match $S.seed3 '^arrived ') -eq 7 }; Detail = { "arrived per seed: $(Count-Match $S.seed1 '^arrived ') / $(Count-Match $S.seed2 '^arrived ') / $(Count-Match $S.seed3 '^arrived ') of 7" } }
            @{ Name = 'the same seed and commands give the same answers'; Test = { ($S.seed1 -join "`n") -eq ($S.seed1again -join "`n") }; Detail = { "seed 1 twice: $(if (($S.seed1 -join "`n") -eq ($S.seed1again -join "`n")) { 'identical' } else { 'differ' }) ($($S.seed1.Count) and $($S.seed1again.Count) lines)" } }
        )
        Note = 'The probe checks reachability and determinism; the generator''s rules are the seed suite (genesis/tests/seed_suite.rs), not run here.'
    }
)

# ---- report ---------------------------------------------------------------------------------------
$fails = 0
foreach ($line in $Lines) {
    if ($line.Checks.Count -eq 0) {
        Write-Output ("OWNER {0,2}  {1}" -f $line.Id, $line.Text)
        Write-Output ("          why: {0}" -f $line.Owner)
        continue
    }
    $results = @()
    foreach ($c in $line.Checks) {
        $ok = [bool](& $c.Test)
        $results += [pscustomobject]@{ Name = $c.Name; Ok = $ok; Detail = (& $c.Detail) }
    }
    $status = if (@($results | Where-Object { -not $_.Ok }).Count -eq 0) { 'PASS' } else { 'FAIL' }
    if ($status -eq 'FAIL') { $fails++ }
    Write-Output ("{0} {1,2}  {2}" -f $status, $line.Id, $line.Text)
    foreach ($r in $results) {
        Write-Output ("          [{0}] {1}: {2}" -f $(if ($r.Ok) { 'ok' } else { 'NO' }), $r.Name, $r.Detail)
    }
    if ($line.Note) { Write-Output ("          note: {0}" -f $line.Note) }
}
Write-Output ("acceptance: {0} lines, {1} FAIL, {2} OWNER" -f $Lines.Count, $fails, @($Lines | Where-Object { $_.Checks.Count -eq 0 }).Count)
exit $(if ($fails -eq 0) { 0 } else { 1 })
