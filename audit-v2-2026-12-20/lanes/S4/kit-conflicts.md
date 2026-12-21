# Kit conflicts (S4, C0). HEAD 39e1cff. Static reading only; nothing was run.

Each row: kit side (file:line in `kit/`), repo side (file:line), and the way the audit treats it. Cause codes are priors.

| # | Kit says | Repo says | Treatment |
|---|---|---|---|
| 1 | `cases.json:481` M01 expects `oven: true` | the oven is left out on purpose: `crates/town/src/answers/frames_q.rs:9`, test `:531-537`; LOG.md:1539 | kit-stale. Case stays; the adapter prints what the answer says. A PASS is impossible; it is counted in planned and in its own column. |
| 2 | `cases.json:193` B06 `Owe(P,Ada,3coin)` with a creditor | frame `owe` has debtor and coin only: `world/packs/core/frames.txt:138-141`; legend Owe has agent and recipient | kit-stale (creditor role absent in the frame; MCL can still carry recipient). |
| 3 | `cases.json:437` W18a "deep sleep, no commercial reply" | the repo's w18a is the closing hour at 23:30, silent: `exchange-controls.txt:286-301` (the scripted scenarios file in the repo) (S3 CONTEXT §8); no sleep setter in the lab | kit-stale. Silent-turn effect checks still run on the repo scenario (mutation MT9). |
| 4 | `cases.json:448` W18b "woken, refuses" | repo w18b asserts an answer at 10:00 (same file range) | kit-stale. |
| 5 | `cases.json:382` W10b: the NPC asks what the player offers | repo w10b: the resident asks which product: `exchange-controls.txt:208-223` | kit-stale; measured on the repo wording and said so. |
| 6 | `cases.json:393` W10c, `:405` W10d have no scenario | no w10c or w10d in the fixture (S3 CONTEXT §12) | W10c no-observable until a scenario exists; W10d needs the verdict `Unresolved`, which no engine output has (only `Stands::Disputed`). |
| 7 | `cases.json:577` M09 verdict `Unresolved` | no such verdict; `Stands::Disputed` only (S1 CONTEXT §8) | no-observable. |
| 8 | `bindings_review.tsv:73,85,87` lend, owe, pay listed under frame `give` | HEAD has frames lend, owe, pay: `world/packs/core/80-activities.txt:444-466` | The 140 UNVERIFIED rows stay UNVERIFIED until S1 checks them against the pack; the file is not edited. |
| 9 | kit names Loan (`cases.json:136` B01), Exchange (B04, B05), Contrast (S03, C06), Try (S07), Walk (S09), Accidental (S10, C07), Rob (S12), Deliver (`:470` X15), AskAbility (W12b), Quote (`:339` C09) | no MCL concept or operator of these names: `docs/mcl-legend.tsv`, `crates/lingua/src/mcl/text.rs:128-155` (operators), `:157-185`; S2 CONTEXT §4 | data-gap (concept missing) or kit-stale (the engine has an equivalent, see `allowed_alternatives`). Rewriting the expected value to pass is forbidden. |
| 10 | `inventory.py:99-103` demands every word after `predicts` to be a role | `world/packs/core/frames.txt:151` `predicts clears owes payer coin` (frame pay): `owes` is a relation word | the kit raises `ValueError`; S4 `tools/inventory_head.py` (diff `inventory_head.diff`) accepts `clears <relation>`. Reported as a kit-stale tool conflict, not as a data error. |
| 11 | `catalog.json` is the e861d90 reference | HEAD has later waves (b27b5ba, 327346f) | the catalog is a reference, not an expectation. |
| 12 | `probe8.py` docstring: "uses the repository checker unchanged"; `checker8.diff` | the diff hunks are already in `scripts/check-talk.py` (b27b5ba): lines 589, 606, 608-609; hunk headers `@@ -387`, `@@ -406` match the pre-fix file | the real baseline for "does the exam catch it" is `tools/check-talk.prefix.py` (sha256 57de191a...). Applying the diff on HEAD would fail; not tried. |
| 13 | `cases.json` ids are capitalised (`W18a`) | check-talk case keys are lower case (`w18a`) | the adapter lower-cases; `check.py` compares ids with exact case, so the output must use the kit's spelling. |
| 14 | cases.json has 40 distinct keys; the lead's brief said 38 extras | 37 extras + meaning, material, new_duties | counted from the file; the brief's number is superseded. |
| 15 | cases.json mixes Polish and English; anchors.tsv is Polish | project rule: English | the Polish text is copied verbatim in `criteria.json` as source text; reports use English. |
| 16 | `crates/worldgraph/tests/golden.rs:19` asserts 37 frames | `world/packs/core/frames.txt` has 40 `frame` lines (counted); `:18` 1101 nodes, `:20` 138 acts | a stale pin on the repo side. Recorded as a fact for gate G2 only if the test is actually red at BUILD OK; not measured now. |
| 17 | kit `check.py:21` needs a non-empty `trace` per observation | the headless lab writes no per-case trace file | the adapter must create it from the transcript and hash it; `evidence.py:26-28`. |
