# C0 done (S4)

Frozen: `manifest/criteria.json`
sha256: 6b647f07e1426233051753eb70e4f717c536d692e4aaa681c1ec838572eff31f
Notes: `manifest/criteria-notes.md`. Conflicts: `lanes/S4/kit-conflicts.md` (17 rows).
Base: HEAD 39e1cff. Nothing was measured. Priors only.

Counts: 60 kit cases + 24 T cases = 84 classified. Drive: chat lab 72, client probe 2, Rust test 8, checker only 1, not drivable 1. Adapter fields 40 (37 extra): MISSING 6 plus 1 by design. Mutation ids 49.

Run before BUILD OK, because they only read documents and write under lanes/S4 and manifest/criteria.json: `tools/gen_criteria.py` (reads kit/cases.json and kit/anchors.tsv) and `tools/make_inventory_head.py` (reads kit/inventory.py as text, nothing imported). Also read-only: `git show b27b5ba^:scripts/check-talk.py`.
Not run: mclread.py, inventory_head.py, mutate_skeleton.py, any kit script, any engine.

Tool hashes:
    8feb38bff2d0e9dd877be488532375d502fd2d370e9255afc405bba4358f5db3  gen_criteria.py
    c3997122aa4e87ad837ff16adb2fab04fcb4455fbab67d8b96aa79e5e55f671d  gen_criteria_part1.py
    9bad50767ca4ee71b89b96235b94acad65f1c610eeb82740269aecb2991cd357  gen_criteria_part2.py
    852b137e8d6a80528279249b05f62803524d060c4e0bb6c551f195ea18b6bcba  gen_criteria_part3.py
    aaf64842e93c9260d44f1d71c438c434cbab5f609853bfafba18cfffad9a8ee9  mclread.py
    7ae036d582b1b3ef652d2779da2867c64543f96bf5070a6c236d1899f94a69dd  inventory_head.py
    57de191a0e058b68da72860fd3835595db1deec1f644974f04453301a33efd60  check-talk.prefix.py
    a8f0de8d884f02f3c9a1114159ccc6817cd049ea3d110028c44e3ef4cc54e4e9  mutate_skeleton.py
