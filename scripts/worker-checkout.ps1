# Pure checks shared by the merge helper and its fixture.

function Find-WorkerCheckout([string[]]$Lines, [string]$Ref) {
    $matched = @()
    $record = @()
    foreach ($line in ($Lines + '')) {
        if ($line) {
            $record += $line
        } else {
            if ($record -ccontains "branch $Ref") { $matched += ,$record }
            $record = @()
        }
    }
    if ($matched.Count -ne 1 -or $matched[0] -cmatch '^(locked|prunable)( |$)') {
        throw "Expected one active, unlocked worktree for $Ref"
    }
    $entry = @($matched[0] -cmatch '^worktree ')
    if ($entry.Count -ne 1) { throw 'Missing or ambiguous worktree path' }
    return $entry[0].Substring(9)
}

function Assert-WorkerCheckout([string]$Recorded, [string]$Requested, [string]$Repo) {
    $comparison = if ([OperatingSystem]::IsWindows()) { [StringComparison]::OrdinalIgnoreCase } else { [StringComparison]::Ordinal }
    if (-not [string]::Equals($Recorded, $Requested, $comparison) -or [string]::Equals($Recorded, $Repo, $comparison)) {
        throw 'Worker path does not match the specified checkout'
    }
}

function Assert-CleanWorker([int]$ExitCode, [string[]]$Status) {
    if ($ExitCode -ne 0 -or $Status.Count -ne 0) { throw 'Worker checkout is not clean' }
}
