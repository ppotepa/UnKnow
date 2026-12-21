# Checks Get-ChangedPaths of gate.ps1 for several -Base refs, without any build.
$Repo = 'E:\Git\uknown-lingua-wt\p01'
$ast = [System.Management.Automation.Language.Parser]::ParseFile((Join-Path $Repo 'scripts\gate.ps1'), [ref]$null, [ref]$null)
$fn = $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Get-ChangedPaths' }, $true) | Select-Object -First 1
Invoke-Expression $fn.Extent.Text
foreach ($base in 'main', 'main~1', 'HEAD~1') {
    $Base = $base
    "== -Base $base"
    $got = Get-ChangedPaths
    $want = @(git -C $Repo diff --name-only "$base...HEAD")
    $prefix = @($got | Select-Object -First $want.Count)
    "committed part matches git: $(($prefix -join "|") -eq ($want -join "|"))"
    "function (committed then worktree): $(($got | Select-Object -First 3) -join " | ") ... total $($got.Count)"
    "git diff: $($want -join ' | ')"
}
$Base = 'no-such-ref'
try { Get-ChangedPaths; 'no-such-ref: no error (unexpected)' } catch { "no-such-ref: throws '$($_.Exception.Message)'" }
