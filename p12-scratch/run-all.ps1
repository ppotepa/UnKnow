# H2 (P12a) engine runs, held under one slot: old suite before, exchange suite, old suite after.
$eng = 'D:\Temp\talk-run\release\uknown-headless.exe'
$wt = 'E:\Git\uknown-lingua-wt\p12'
$scratch = 'E:\uknown-lingua-evidence\p12-scratch'
Write-Host "== before: base script, d01 d02"
python -I -B "$scratch\base\scripts\check-talk.py" --engine $eng --out "$scratch\d0102-before" --cases d01 d02 --jobs 1
Write-Host "== exchange suite, base engine"
python -I -B "$wt\scripts\check-talk.py" --suite exchange --engine $eng --out 'E:\uknown-lingua-evidence\inventory\p12-base-run' --jobs 1
Write-Host "== after: changed script, d01 d02"
python -I -B "$wt\scripts\check-talk.py" --engine $eng --out "$scratch\d0102-after" --cases d01 d02 --jobs 1
Write-Host "== done"
