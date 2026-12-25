<#
Merges a worker's branch into the current branch and cleans up only after a clean merge.

  pwsh -NoProfile -File scripts/merge-worker.ps1 -Branch worktree-agent-XXXX -Message "Merge 3S4d: ..." [-Test town,app-game | -Test full] [-Target D:/Temp/lead]

- Merges with --no-ff and the message given.
- On a conflict it stops, lists the conflicted files and keeps the worktree and the branch:
  resolve, `git add`, `git commit --no-edit`, then run this again with -CleanOnly.
- Retains the worker branch and worktree after a merge. Use -CleanOnly with
  -WorkerPath to remove that exact clean worker checkout after verification.
Exit code: 0 merged and tested, 1 conflict, 2 tests failed.
#>
param(
    [Parameter(Mandatory)][string]$Branch,
    [string]$Message,
    [string[]]$Test = @(),
    [string]$Target = 'D:/Temp/lead',
    [switch]$CleanOnly,
    [string]$WorkerPath
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'worker-checkout.ps1')
$Repo = Split-Path -Parent $PSScriptRoot
Set-Location $Repo
$ref = "refs/heads/$Branch"
git show-ref --verify --quiet $ref
if ($LASTEXITCODE -ne 0) { throw "Local branch not found: $Branch" }

function Remove-Worker {
    if (-not $WorkerPath) { throw '-CleanOnly requires the exact -WorkerPath' }
    $resolved = (Resolve-Path -LiteralPath $WorkerPath).ProviderPath
    $records = @(git -c core.quotePath=false worktree list --porcelain)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot list worktrees' }
    $candidate = Find-WorkerCheckout $records $ref
    $worktree = (Resolve-Path -LiteralPath $candidate).ProviderPath
    Assert-WorkerCheckout $worktree $resolved (Resolve-Path -LiteralPath $Repo).ProviderPath
    $status = @(git -C $worktree status --porcelain --untracked-files=all --ignored)
    Assert-CleanWorker $LASTEXITCODE $status
    git worktree remove -- $worktree
    if ($LASTEXITCODE -ne 0) { throw "Could not remove $worktree" }
    git branch -d -- $Branch
    if ($LASTEXITCODE -ne 0) { throw "Worktree removed, branch retained: $Branch" }
}

if (-not $CleanOnly) {
    if (-not $Message) { throw '-Message is required for a merge' }
    $guard = Join-Path $env:USERPROFILE '.codex\scripts\repo-check.ps1'
    $identity = @(pwsh -NoProfile -File $guard 2>&1 | ForEach-Object { $_.ToString() })
    $identityStatus = $LASTEXITCODE
    $identity | ForEach-Object { Write-Host $_ }
    if ($identityStatus -ne 0 -or $identity -cmatch '\b(?:MISMATCH|REVIEW)\b') {
        throw 'Repository identity check did not approve the merge commit'
    }
    git log -1 '--format=worker %h %an <%ae>' $ref
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read worker authorship' }
    git merge --no-ff -q -m $Message -- $ref
    $mergeStatus = $LASTEXITCODE
    $conflicts = git diff --name-only --diff-filter=U
    if ($conflicts) {
        Write-Host "CONFLICT in:"; $conflicts | ForEach-Object { Write-Host "  $_" }
        Write-Host "The worktree and the branch are kept. Resolve, git add, git commit --no-edit, then -CleanOnly."
        exit 1
    }
    if ($mergeStatus -ne 0) { throw "git merge returned $mergeStatus" }
}
# A branch whose commits are not in HEAD is never removed (2026-12-15: -CleanOnly given before the
# merge deleted a worker's branch; its commits were found again by id).
git merge-base --is-ancestor $ref HEAD 2>$null
if ($LASTEXITCODE -ne 0) {
    Write-Host "refused: $Branch is not merged into HEAD; merge it first (without -CleanOnly)"
    exit 3
}
if ($CleanOnly) {
    Remove-Worker
    exit 0
}

$Test = @($Test | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
# A change of lingua changes what villagers read and say: town's tests go with it (2026-12-15: two
# town tests broke after 5L3d was merged with -Test lingua alone).
if ($Test -contains 'lingua' -and $Test -notcontains 'town') { $Test += 'town' }
# -Test full: the gate of a merge (decision 496: the workspace's tests, clippy, the bench, the talks, one town), for a merge that changes an
# API other branches use (2026-12-15: 4L1b removed `claim_of` and `world::Belief` from tests that
# two parallel branches had just written; only a workspace build showed it).
if ($Test -contains 'full') {
    $gateOut = pwsh -NoProfile -File (Join-Path $PSScriptRoot 'gate.ps1') -Merge -Target $Target
    $gateCode = $LASTEXITCODE
    $gateOut | Select-String -CaseSensitive -Pattern 'test result:|gate:|FAILED|^error' | ForEach-Object { Write-Host $_ }
    git log -1 '--format=integrated %h %an <%ae>'
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read integrated authorship' }
    if ($gateCode -ne 0) { exit 2 } else { exit 0 }
}
$failed = $false
if ($Test.Count -gt 0) {
    $env:CARGO_TARGET_DIR = $Target
    foreach ($c in $Test) {
        $cargoArgs = @('test', '-q', '-p', $c)
        if ($c -eq 'app-game') { $cargoArgs += @('--features', 'probe') }
        $out = & cargo @cargoArgs 2>&1 | Out-String
        $testExit = $LASTEXITCODE
        $bad = $out -split "`n" | Where-Object { $_ -cmatch 'FAILED|panicked|^error' }
        $tot = $out -split "`n" | Where-Object { $_ -match '^test result:' } | ForEach-Object { if ($_ -match '(\d+) passed; (\d+) failed') { [int]$Matches[1] } } | Measure-Object -Sum
        if ($testExit -ne 0) { $failed = $true; Write-Host "$c FAILED:"; $bad | Select-Object -First 10 | ForEach-Object { Write-Host "  $_" } }
        else { Write-Host "$c ok ($($tot.Sum) passed)" }
    }
}
git log -1 '--format=integrated %h %an <%ae>'
if ($LASTEXITCODE -ne 0) { throw 'Cannot read integrated authorship' }
if ($failed) { exit 2 } else { exit 0 }
