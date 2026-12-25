#Requires -Version 7.0
# Controls for the pool, the talk step, the town functions and -Known of gate.ps1, with small fake programs. No cargo
# and no build; needs python. Run with: pwsh -NoProfile -File scripts/test-gate-pool.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'gate.ps1') -Known 'the-option.txt'

$work = Join-Path ([IO.Path]::GetTempPath()) ("gate-pool-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
$script:LogPath = Join-Path $work 'gate.log'
$dir = $work
[IO.File]::WriteAllText($script:LogPath, '')
$script:checks = 0
$pwshPath = (Get-Process -Id $PID).Path

function Assert-True($Condition, [string]$Message) {
    if (-not $Condition) { throw "FAILED: $Message" }
    $script:checks++
}
function New-Failures { $script:Failures = New-Object System.Collections.Generic.List[string] }

# A child that notes its process id and how many threads run at once, waits, and exits with $Code.
$child = Join-Path $work 'child.ps1'
Set-Content -LiteralPath $child -Value @'
param($Folder, $Name, [int]$Threads, [double]$Seconds, [int]$Code)
Set-Content -LiteralPath (Join-Path $Folder "$Name.pid") -Value $PID
$mine = Join-Path $Folder "$Name-$Threads.running"
Set-Content -LiteralPath $mine -Value ''
Start-Sleep -Seconds $Seconds
$sum = 0
foreach ($f in (Get-ChildItem -LiteralPath $Folder -Filter '*.running')) { $sum += [int]($f.BaseName -split '-')[-1] }
"at once $sum"
Remove-Item -LiteralPath $mine
exit $Code
'@
function New-PoolItem([string]$Folder, [string]$Name, [int]$Threads, [double]$Seconds, [int]$Code) {
    [pscustomobject]@{ Exe = $pwshPath; Arguments = "-NoProfile -File `"$child`" `"$Folder`" $Name $Threads $Seconds $Code"
        Dir = $Folder; Env = @{}; Threads = $Threads; Label = $Name; LiveLog = '' }
}

try {
    # 1. The budget: the sum of the threads of what runs together never passes it; an item over it runs alone.
    $folder = (New-Item -ItemType Directory (Join-Path $work 'budget')).FullName
    $items = @((New-PoolItem $folder 'a' 2 2 0), (New-PoolItem $folder 'b' 2 2 0), (New-PoolItem $folder 'c' 2 2 0), (New-PoolItem $folder 'd' 1 2 3))
    $done = @(Invoke-Pool $items 4 8)
    $seen = @($done | ForEach-Object { if ($_.Text -match 'at once (\d+)') { [int]$matches[1] } })
    Assert-True ($done.Count -eq 4 -and $seen.Count -eq 4) 'every item finishes once'
    Assert-True (($seen | Measure-Object -Maximum).Maximum -le 4) "the budget of 4 is kept: $seen"
    Assert-True (($done | Where-Object { $_.Item.Label -eq 'd' }).Code -eq 3) 'the exit code of a failing child is reported'
    $done = @(Invoke-Pool @(New-PoolItem $folder 'wide' 9 0 0) 4 8)
    Assert-True ($done.Count -eq 1 -and $done[0].Code -eq 0) 'an item over the budget runs alone'

    # 2. An exception that passes through the pool stops the children it started.
    $folder = (New-Item -ItemType Directory (Join-Path $work 'stop')).FullName
    $items = @((New-PoolItem $folder 'quick' 1 3 0), (New-PoolItem $folder 'long1' 1 120 0), (New-PoolItem $folder 'long2' 1 120 0))
    $thrown = $false
    try { Invoke-Pool $items 3 8 | ForEach-Object { throw 'boom' } } catch { $thrown = "$_" -like '*boom*' }
    Assert-True $thrown 'the exception passes through'
    foreach ($name in 'long1', 'long2') {
        $id = [int](Get-Content -LiteralPath (Join-Path $folder "$name.pid"))
        Assert-True (-not (Get-Process -Id $id -ErrorAction SilentlyContinue)) "the child $name was stopped"
    }

    # 3. The talk step with a fake program: a talk that panics (101) or refuses a line (1) fails the gate by name.
    $fake = Join-Path $work 'engine.py'
    Set-Content -LiteralPath $fake -Value @'
import os, sys
from pathlib import Path

def said(script):
    out = []
    for line in script.read_text(encoding="utf-8").splitlines():
        out.append(f"> {line}\n")
        if line.startswith("/parse "):
            out.append("  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n")
    return "".join(out).encode("utf-8")

codes = dict(c.split("=") for c in os.environ.get("FAKE_CODES", "").split(",") if c)
if os.environ.get("FAKE_OLD"):
    sys.exit("usage: uknown-headless chat --script FILE")
if "--batch" in sys.argv:
    assert "--jobs" in sys.argv
    folder = Path(sys.argv[sys.argv.index("--batch") + 1])
    rows = []
    for script in sorted(folder.glob("*.chat")):
        code = int(codes.get(script.stem, 0))
        if code != 101:
            script.with_suffix(".out").write_bytes(said(script))
        rows.append(f"{script.stem}\t{code}\t1\n")
    (folder / "batch.tsv").write_text("".join(rows), encoding="utf-8")
else:
    script = Path(sys.argv[sys.argv.index("--script") + 1])
    code = int(codes.get(script.stem, 0))
    if code != 101:
        sys.stdout.buffer.write(said(script))
    sys.exit(code)
'@
    $engine = Join-Path $work 'engine.cmd'
    Set-Content -LiteralPath $engine -Value "@python -I -B `"$fake`" %*"
    $runTalks = {
        param([string]$Codes, [string]$Old)
        New-Failures
        $env:FAKE_CODES = $Codes; $env:FAKE_OLD = $Old
        $lines = New-Object System.Collections.Generic.List[string]
        function Say([string]$Text) { $lines.Add($Text) }
        try { Invoke-Talks $engine @('basic-greet*') 2 } finally { $env:FAKE_CODES = ''; $env:FAKE_OLD = '' }
        $lines -join "`n"
    }
    $text = & $runTalks '' ''
    Assert-True ($script:Failures.Count -eq 0) "talks that all end with 0 pass: $text"
    foreach ($code in 101, 1) {
        $text = & $runTalks "basic-greet-evening=$code" ''
        Assert-True ($script:Failures.Count -eq 1 -and $text -match 'not played.*basic-greet-evening') "a talk with code $code fails by name: $text"
    }
    $text = & $runTalks '' '1'
    Assert-True ($script:Failures.Count -eq 1 -and $text -match 'does not take .*--batch DIR --jobs N') "an old program is named: $text"

    # 4. The town functions.
    $golden = Join-Path $work 'town.txt'
    Write-TownGolden $golden ([ordered]@{ '1 20' = 'b' * 16; '1 1' = 'a' * 16 })
    $map = Read-TownGolden $golden
    Assert-True ($map['1 1'] -eq ('a' * 16) -and $map['1 20'] -eq ('b' * 16)) 'the golden file is read back'
    $atMerge = @(Get-TownRuns $false @()); $atFull = @(Get-TownRuns $true @())
    Assert-True ($atMerge.Count -eq 1 -and $atMerge[0].Days -eq 1) '-Merge runs one town for one day'
    Assert-True ($atFull.Count -eq 12 -and @($atFull | Where-Object Checked).Count -eq 5) '-Full runs seven towns and five checked'
    $run = [pscustomobject]@{ Seed = 1; Days = 1; Checked = $false }
    $line = "state hash $('a' * 16)"
    Assert-True ($null -eq (Get-TownProblem $run 0 $line ('a' * 16))) 'the recorded hash holds'
    Assert-True ((Get-TownProblem $run 0 $line ('b' * 16)) -like '*the world moved*') 'another hash is named'
    Assert-True ((Get-TownProblem $run 101 $line ('a' * 16)) -like '*exit 101') 'a failed run is named'

    # The list must not live in the variable of the option: PowerShell names differ in case only, and loading the parts of
    # the gate would empty it (found 2026-12-25).
    Assert-True ($Known -eq 'the-option.txt') "the parts of the gate leave the option -Known alone: '$Known'"

    # 5. -Known: listed failures (with or without `slow`) are excused, others and crashes are not.
    $list = Join-Path $work 'known.txt'
    Set-Content -LiteralPath $list -Value @('# before the wave', 'a::red', 'b::slow::old')
    $script:KnownTests = Read-KnownList $list
    $result = { param([int]$Code, [string[]]$Names)
        $text = "failures:`n" + (($Names | ForEach-Object { "    $_" }) -join "`n") + "`n`ntest result: FAILED. 1 passed; $($Names.Count) failed; 0 ignored;"
        [pscustomobject]@{ Artifact = [pscustomobject]@{ Name = 'x (x)' }; Code = $Code; Text = $text } }
    Assert-True (Test-KnownFailure (& $result 101 @('a::slow::red', 'b::old'))) 'listed tests are excused across `slow`'
    Assert-True (-not (Test-KnownFailure (& $result 101 @('a::red', 'a::new')))) 'a test outside the list is not'
    Assert-True (-not (Test-KnownFailure (& $result -1073741819 @('a::red')))) 'a crash is not'
    $report = @(Get-KnownReport)
    Assert-True ($report[0] -like '*known): 4; not known: 2' -and ($report -join "`n") -like '*a::new*') "the counts and the names: $report"
    $script:KnownTests = $null
    Assert-True (-not (Test-KnownFailure (& $result 101 @('a::red')))) 'without the option nothing is excused'

    Write-Host "gate pool: $checks checks passed"
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
