# Reproduction list (S4, to re-run on the release ref in `F:\ukaudit\S4`; one per gate; compare digests and first difference)
| gate | what I rerun | source record | compare |
|---|---|---|---|
| G1 | `mutate_graphs.py`, `mutate_trace.py`, `posctl.py` and probe8 on HEAD and the pre-fix checker | `lanes/S4/logs/a1-*` | counts 73/73, 1952/1952, 244/244 and the 16 rejected-by-design lines; Python only |
| G2 | `lanes/S3/sessions/digest-eq.chat` twice on the release headless; digest lines | S3 and the lead's P0 | equal digests and equal /why for every turn; stdout prefix 9d0ce01bdd00ce92 |
| G3 | one decisive case per profile: w09 (kept reading), x13 (negation scope), B11 (T01, indefinite buy) at seed 1 | S2a raw traces | `chosen`, `turns`, `deeds` strings equal |
| G4 | the first extension EXT-1 end to end (before / diff / rebuild / after / revert) in a copy | S1 logs | before digest = after-revert digest |
| G5 | `inventory_head.py` on a fresh pristine export, compare `a1-head.json` sha256 678186cb3602621f4eb8a68434a466b130e411b73d5a8e601566548d52cde794 | A1 | identical bytes |
| G6 | the first A/B pair S3 reports as influence (mind on versus off), same seed and script | S3 records | chosen act differs exactly as recorded; baseline-baseline equal |
| G7 | the injected-report chain (Overmind variant A) and its negative control | S3 records | LEADER and orders lines equal |
| G8 | M04 (payment to the place account) and T08 (promise receipt) | S1 records | `change`, `counterpart`, `obligations` strings equal |
| G9 | `count_legacy.py` on the S2 run directory of the chosen profile | S2 records | same legacy share |
