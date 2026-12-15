<#
Merges a worker's branch into the current branch and cleans up only after a clean merge.

  pwsh -NoProfile -File scripts/merge-worker.ps1 -Branch worktree-agent-XXXX -Message "Merge 3S4d: ..." [-Test town,app-game | -Test full] [-Target D:/Temp/lead]

- Merges with --no-ff and the message given (the Co-Authored-By line is added).
- On a conflict it stops, lists the conflicted files and keeps the worktree and the branch:
  resolve, `git add`, `git commit --no-edit`, then run this again with -CleanOnly.
- After a clean merge it removes the worktree (a locked one, whose agent still runs, is left and
  reported) and deletes the branch, then runs `cargo test -q -p <crate>` for each -Test crate
  (app-game with --features probe) in -Target, printing only failures and the totals.
Exit code: 0 merged and tested, 1 conflict, 2 tests failed.
#>
param(
    [Parameter(Mandatory)][string]$Branch,
    [string]$Message,
    [string[]]$Test = @(),
    [string]$Target = 'D:/Temp/lead',
    [switch]$CleanOnly
)
$ErrorActionPreference = 'Stop'
$Repo = Split-Path -Parent $PSScriptRoot
Set-Location $Repo
$Trailer = 'Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>'

function Remove-Worker {
    $wt = (git worktree list --porcelain | Select-String -Pattern "^worktree (.*)$" | ForEach-Object { $_.Matches[0].Groups[1].Value }) |
        Where-Object { $_ -match [regex]::Escape(($Branch -replace '^worktree-', '')) }
    foreach ($w in $wt) {
        git worktree remove --force $w 2>$null
        if ($LASTEXITCODE -ne 0) { Write-Host "left: $w is locked (its agent still runs); remove it later"; return }
    }
    git branch -D -q $Branch 2>$null
    if ($LASTEXITCODE -eq 0) { Write-Host "cleaned: $Branch" }
}

if (-not $CleanOnly) {
    if (-not $Message) { throw '-Message is required for a merge' }
    git merge --no-ff -q $Branch -m "$Message`n`n$Trailer" 2>&1 | Where-Object { $_ -notmatch 'commit-graph' } | Write-Host
    $conflicts = git diff --name-only --diff-filter=U
    if ($conflicts) {
        Write-Host "CONFLICT in:"; $conflicts | ForEach-Object { Write-Host "  $_" }
        Write-Host "The worktree and the branch are kept. Resolve, git add, git commit --no-edit, then -CleanOnly."
        exit 1
    }
}
# A branch whose commits are not in HEAD is never removed (2026-12-15: -CleanOnly given before the
# merge deleted a worker's branch; its commits were found again by id).
git merge-base --is-ancestor $Branch HEAD 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Host "refused: $Branch is not merged into HEAD; merge it first (without -CleanOnly)"
    exit 3
}
Remove-Worker

$Test = @($Test | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
# A change of lingua changes what villagers read and say: town's tests go with it (2026-12-15: two
# town tests broke after 5L3d was merged with -Test lingua alone).
if ($Test -contains 'lingua' -and $Test -notcontains 'town') { $Test += 'town' }
# -Test full: the whole gate (the workspace's tests, clippy, the bench), for a merge that changes an
# API other branches use (2026-12-15: 4L1b removed `claim_of` and `world::Belief` from tests that
# two parallel branches had just written; only a workspace build showed it).
if ($Test -contains 'full') {
    $gateOut = pwsh -NoProfile -File (Join-Path $PSScriptRoot 'gate.ps1') -Full -Target $Target
    $gateCode = $LASTEXITCODE
    $gateOut | Select-String -CaseSensitive -Pattern 'test result:|gate:|FAILED|^error' | ForEach-Object { Write-Host $_ }
    git log --oneline -1
    if ($gateCode -ne 0) { exit 2 } else { exit 0 }
}
$failed = $false
if ($Test.Count -gt 0) {
    $env:CARGO_TARGET_DIR = $Target
    foreach ($c in $Test) {
        $cargoArgs = @('test', '-q', '-p', $c)
        if ($c -eq 'app-game') { $cargoArgs += @('--features', 'probe') }
        $out = & cargo @cargoArgs 2>&1 | Out-String
        $bad = $out -split "`n" | Where-Object { $_ -cmatch 'FAILED|panicked|^error' }
        $tot = $out -split "`n" | Where-Object { $_ -match '^test result:' } | ForEach-Object { if ($_ -match '(\d+) passed; (\d+) failed') { [int]$Matches[1] } } | Measure-Object -Sum
        if ($bad) { $failed = $true; Write-Host "$c FAILED:"; $bad | Select-Object -First 10 | ForEach-Object { Write-Host "  $_" } }
        else { Write-Host "$c ok ($($tot.Sum) passed)" }
    }
}
git log --oneline -1
if ($failed) { exit 2 } else { exit 0 }
