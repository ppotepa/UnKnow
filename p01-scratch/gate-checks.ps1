# Exit paths of gate.ps1 -Base: bad use exits before any build; the HEAD and default checks run no cargo
# because the worktree changes are outside crates/.
$gate = 'E:\Git\uknown-lingua-wt\p01\scripts\gate.ps1'
$target = 'E:\Build\ul\H1'
foreach ($case in @(
        @('unknown ref', @('-Fast', '-Base', 'no-such-ref')),
        @('empty ref', @('-Fast', '-Base', '')),
        @('-Base with -Full', @('-Full', '-Base', 'main')),
        @('-Base HEAD', @('-Fast', '-Base', 'HEAD')),
        @('default base', @('-Fast')))) {
    $out = & pwsh -NoProfile -File $gate @($case[1]) -Target $target 2>&1
    "== $($case[0]): exit $LASTEXITCODE"
    $out | Select-Object -Last 2 | ForEach-Object { "   $_" }
}
