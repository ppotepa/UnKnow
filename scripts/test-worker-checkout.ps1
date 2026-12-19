$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'worker-checkout.ps1')

function Assert-Refused([scriptblock]$Operation, [string]$Message) {
    try { & $Operation }
    catch {
        if ($_.Exception.Message -like "*$Message*") { return }
        throw
    }
    throw "Expected a refusal containing '$Message'"
}

$ref = 'refs/heads/worker-one'
$expected = 'D:/Fixture/worker with spaces'
$record = @("worktree $expected", 'HEAD 123', "branch $ref")
$other = @('worktree D:/Fixture/worker-old', 'HEAD 123', "branch $ref-old")
$listed = $other + '' + $record
if ((Find-WorkerCheckout $listed $ref) -cne $expected) { throw 'The exact branch did not match' }
Assert-Refused { Find-WorkerCheckout $other $ref } 'one active'
Assert-Refused { Find-WorkerCheckout ($record + '' + $record) $ref } 'one active'
Assert-Refused { Find-WorkerCheckout ($record + 'locked retained for review') $ref } 'unlocked'
Assert-Refused { Find-WorkerCheckout ($record + 'prunable file missing') $ref } 'unlocked'
Assert-Refused { Find-WorkerCheckout ($record + 'worktree D:/Fixture/another') $ref } 'ambiguous'
Assert-WorkerCheckout $expected $expected 'D:/Fixture/coordinator'
Assert-Refused { Assert-WorkerCheckout $expected 'D:/Fixture/worker-old' 'D:/Fixture/coordinator' } 'does not match'
Assert-Refused { Assert-WorkerCheckout $expected $expected $expected } 'does not match'
Assert-CleanWorker 0 @()
Assert-Refused { Assert-CleanWorker 0 @('?? local.txt') } 'not clean'
Assert-Refused { Assert-CleanWorker 0 @('!! ignored.txt') } 'not clean'
Assert-Refused { Assert-CleanWorker 128 @() } 'not clean'
Write-Host 'Worker checkout fixture passed'
