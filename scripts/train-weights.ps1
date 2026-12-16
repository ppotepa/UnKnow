# Packet 7S8: write the trained weights for world seeds 1 to 5 (deterministic: the same checkout gives the same bytes).
#   pwsh scripts/train-weights.ps1 -Out D:\Temp\w-7S8\weights [-Target D:\Temp\w-7S8]
# Builds in release in -Target (never on C:), makes the 7S4 training data (seeds 1 to 100, 10 days,
# --will compare --train-log, rules' choices stand), then `mind-train train` once per seed: <Out>\weights-s1.txt ... s5.txt.
# Use one with:  uknown-headless --seed 3 --will net --weights <Out>\weights-s3.txt
param([Parameter(Mandatory)][string]$Out, [string]$Target = 'D:\Temp\w-7S8', [int]$Epochs = 10, [int]$Rate = 4096)
$ErrorActionPreference = 'Stop'
$env:CARGO_TARGET_DIR = $Target
cargo build --release -p app-headless -p mind
$bin = Join-Path $Target 'release'
$logs = Join-Path $Out 'logs'
New-Item -ItemType Directory -Force $logs | Out-Null
$files = @()
foreach ($s in 1..100) {
    $f = Join-Path $logs "train-s$s.txt"
    if (Test-Path $f) { Remove-Item $f }
    & "$bin\uknown-headless.exe" --seed $s --days 10 --living on --state --will compare --train-log $f | Out-Null
    $files += $f
}
$data = Join-Path $Out 'data.txt'
if (Test-Path $data) { Remove-Item $data }
& "$bin\mind-train.exe" extract-log $data @files
foreach ($s in 1..5) {
    $w = Join-Path $Out "weights-s$s.txt"
    & "$bin\mind-train.exe" train $data $w --seed $s --epochs $Epochs --rate $Rate
    "seed $s " + (& "$bin\mind-train.exe" hash $w)
}
