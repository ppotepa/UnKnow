#Requires -Version 7.0
# The check of the world drawn as solids (crates/solid, crates/scenery) against the mock-up spikes/world-2d5:
# writes a small set of fixtures with node, runs every comparison of both crates on it in release and prints one line
# for each.
#
#   pwsh -NoProfile -File scripts/solid_check.ps1 [-Out DIR] [-Target DIR] [-NoSlot]
#
# -Out: where the fixtures go (default: fixtures under the build root of the job solid-check). -Target: the folder of
# cargo's build (default: the one of that job). -NoSlot: build and run without scripts/slot.ps1, for a caller that
# already holds a slot or runs cargo itself (scripts/gate.ps1). Neither folder may lie in the checkout.
# Exit code: 0 all equal; 1 a comparison differs or could not be run; 2 bad use. Needs node and about 300 MB.
param([string]$Out = '', [string]$Target = '', [switch]$NoSlot)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
$clock = [Diagnostics.Stopwatch]::StartNew()

if (-not $Out -or -not $Target) {
    $found = & pwsh -NoProfile -File (Join-Path $HOME '.agents/bin/build-env.ps1') -Toolchain cargo -Project unknow -Job solid-check -Format json
    if ($LASTEXITCODE -ne 0) { Write-Host 'solid check: no drive to build on; pass -Out and -Target'; exit 2 }
    $build = $found | ConvertFrom-Json
    if (-not $Out) { $Out = Join-Path $build.BUILD_ROOT 'fixtures' }
    if (-not $Target) { $Target = $build.TOOLCHAIN_DIR }
}
$Out = [IO.Path]::GetFullPath($Out)
$Target = [IO.Path]::GetFullPath($Target)
foreach ($dir in $Out, $Target) {
    if ("$dir\".StartsWith("$Repo\", [StringComparison]::OrdinalIgnoreCase)) { Write-Host "solid check: '$dir' is inside the repository"; exit 2 }
}
New-Item -ItemType Directory -Force -Path $Out, $Target | Out-Null

function Invoke-Built([string[]]$Words) {
    if ($NoSlot) {
        $env:CARGO_TARGET_DIR = $Target
        $program, $rest = $Words
        & $program @rest 2>&1 | ForEach-Object { "$_" }
    } else {
        & pwsh -NoProfile -File (Join-Path $Repo 'scripts/slot.ps1') $Target @Words 2>&1 | ForEach-Object { "$_" }
    }
}

Push-Location -LiteralPath $Repo
try {
    $built = @(Invoke-Built @('cargo', 'build', '--release', '-p', 'solid', '-p', 'scenery', '--examples', '--features', 'scenery/mockup'))
    if ($LASTEXITCODE -ne 0) {
        $built | Where-Object { $_ -match '^(error|warning)|^\s*-->' } | Write-Host
        Write-Host 'solid check: FAILED (the examples do not build)'
        exit 1
    }

    # two node processes at a time; each script writes into a folder of its own, emptied first
    $scripts = 'fixtures', 'fixtures-ground', 'fixtures-use', 'fixtures-finish', 'fixtures-scene', 'fixtures-paint', 'fixtures-scenes', 'fixtures-frames'
    $failed = @($scripts | ForEach-Object -ThrottleLimit 2 -Parallel {
        $dir = Join-Path $using:Out $_
        if (Test-Path -LiteralPath $dir) { Remove-Item -LiteralPath $dir -Recurse -Force }
        $said = & node (Join-Path $using:Repo "spikes/world-2d5/$_.mjs") $dir --small 2>&1
        if ($LASTEXITCODE -ne 0) { "$_`: $(@($said) | Select-Object -Last 3)" }
    })
    if ($failed.Count -gt 0) {
        $failed | Write-Host
        Write-Host 'solid check: FAILED (the mock-up did not write its fixtures)'
        exit 1
    }

    # compare_paint compares the painter from the buffers of a scene's cases too, in a file for each that
    # fixtures-scene.mjs no longer writes (compare_scene covers them): it is given a folder with no such case
    $none = Join-Path $Out 'no-scene'
    New-Item -ItemType Directory -Force -Path (Join-Path $none 'scene') | Out-Null
    Set-Content -LiteralPath (Join-Path $none 'scene/index.json') -Value '[]'

    Write-Host "fixtures written after $([int]$clock.Elapsed.TotalSeconds) s"
    $examples = Join-Path $Target 'release/examples'
    $comparisons = @(
        @('compare_yard', 'fixtures'), @('compare', 'fixtures'), @('ground', 'fixtures-ground'), @('compare_use', 'fixtures-use'),
        @('compare_finish', 'fixtures-finish'), @('compare_scene', 'fixtures-scene'), @('compare_paint', 'no-scene', 'fixtures-paint'),
        @('compare_scenes', 'fixtures-scenes'), @('compare_frames', 'fixtures-frames'))
    $differ = 0
    foreach ($c in $comparisons) {
        $name, $dirs = $c
        $words = @((Join-Path $examples "$name.exe")) + @($dirs | ForEach-Object { Join-Path $Out $_ })
        $began = $clock.Elapsed.TotalSeconds
        $said = @(Invoke-Built $words)
        $good = $LASTEXITCODE -eq 0
        if (-not $good) { $differ++ }
        $last = $said | Where-Object { $_.Trim() -and $_ -notmatch '^(slot:|time )' } | Select-Object -Last 1
        Write-Host "$(if ($good) { 'equal  ' } else { 'DIFFERS' }) $name ($([math]::Round($clock.Elapsed.TotalSeconds - $began, 1)) s): $("$last".Trim())"
        if (-not $good) { $said | Set-Content -LiteralPath (Join-Path $Out "$name.log") -Encoding utf8; Write-Host "        whole output: $(Join-Path $Out "$name.log")" }
    }
    $size = [math]::Round((Get-ChildItem -LiteralPath $Out -Recurse -File | Measure-Object -Sum Length).Sum / 1MB)
    Write-Host "solid check: $(if ($differ) { "FAILED ($differ differ)" } else { 'ok' }), $([int]$clock.Elapsed.TotalSeconds) s, $size MB in $Out"
    exit ([int]($differ -gt 0))
}
finally { Pop-Location }
