#requires -Version 7
<#
.SYNOPSIS
Builds the chat lab (the engine uknown-headless and the screen uknown-talk, both release) and runs the screen.

.PARAMETER Scene
A scene file for the engine. Passed on unchanged, relative to the current directory.

.PARAMETER Fake
Run the screen with the fake engine: the engine is not built.

.NOTES
The builds go to D:\Temp\talk-run. The current directory is kept for the run, so talk.conf
and the saved talks land where the user is.
#>
param(
    [string]$Scene,
    [switch]$Fake
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = 'D:\Temp\talk-run'
$savedTarget = $env:CARGO_TARGET_DIR
$exitCode = 0

try {
    $env:CARGO_TARGET_DIR = $target

    Push-Location $root
    try {
        if (-not $Fake) {
            cargo build --release -p app-headless
            if ($LASTEXITCODE -ne 0) { throw 'the build of app-headless failed' }
        }
        cargo build --release --manifest-path tools/talk-tui/Cargo.toml
        if ($LASTEXITCODE -ne 0) { throw 'the build of tools/talk-tui failed' }
    }
    finally {
        Pop-Location
    }

    $talk = Join-Path $target 'release\uknown-talk.exe'
    $arguments = @()
    if ($Fake) {
        $arguments += '--fake'
    }
    else {
        $arguments += @('--engine', (Join-Path $target 'release\uknown-headless.exe'))
    }
    if ($Scene) {
        $arguments += @('--scene', $Scene)
    }
    & $talk @arguments
    $exitCode = $LASTEXITCODE
}
catch {
    Write-Host "talk: $($_.Exception.Message)" -ForegroundColor Red
    $exitCode = 1
}
finally {
    if ($null -eq $savedTarget) {
        Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    }
    else {
        $env:CARGO_TARGET_DIR = $savedTarget
    }
}

exit $exitCode
