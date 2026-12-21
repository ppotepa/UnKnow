# S1 A3 summary (effects, cases owned by S1)

Binaries: release headless ref `uknown-headless.exe` sha256 `0a05dc6c…4483f` (chat-lab runs). Client: copy-patch S1-001 debug client (`grant meat`), sha256 in `results/A3.jsonl`; not a shipped-game measurement. Cargo tests run in the unmodified copy (test profile); they are Rust evidence, not measurements of the shipped game.
Records: `results/A3.jsonl` (96 lines; the 12 M02/M04 lines at the end supersede the earlier harness lines for those two cases). Profiles `full` and `dev-talk`, seeds 1 2 3 unless stated; each chat case is one run per profile×seed (6 runs).

## Per case and profile

Status is the same for seeds 1–3 unless the cell says otherwise.

| Case | full | dev-talk | Cause | Evidence |
|---|---|---|---|---|
| T08 promise | PARTIAL (a,c observed; b not injectable) | PARTIAL | no-observable | `observations-raw/t08/{full,dev-talk}-s{1,2,3}.log` |
| T17 sell/buy/barter/haggle | FAIL | FAIL | engine | `observations-raw/t17/` |
| T18 supposition | FAIL | FAIL | engine | `observations-raw/t18/` |
| M01 bake needs | FAIL (flour, wood, no oven) | FAIL ("Sorry, what do you mean?") | kit-stale | `observations-raw/m01/` |
| M02 quote, no assent | FAIL (no change; hypothetical unanswered) | FAIL | engine | `observations-raw/M02/` |
| M04 workplace sale | PARTIAL (applied, 2 coins, not the kit's 3) | PARTIAL | harness | `observations-raw/M04/` |
| B01–B06 effect side (Ada → keeper) | PARTIAL (no deeds, no change, no duties; meaning absent) | PARTIAL | kit-stale | `observations-raw/B0x/`, `ada-subst.tsv` |
| T21 meat, reach lost | PARTIAL (client: queue not reached) | — (client run full only) | no-observable | `observations-raw/T21_M08/copy-patch/` |
| M08 meat, rejected after queue | PARTIAL (as T21) | — | no-observable | same |
| M03 accepted sale (cargo) | PARTIAL | — | harness | `logs/test-town-sale_execution-1.log` |
| M05 retry after save (cargo) | PARTIAL | — | no-observable | `logs/test-app-headless-t36-1.log` |
| M06 loan holder/owner (cargo) | PASS | — | — | `logs/test-town-loan-1.log` |
| M07 NotYours (cargo) | PASS | — | — | same |
| M09 Unresolved | UNVERIFIED | — | no-observable (verdict type absent: kit-stale) | `results/A3.jsonl` |
| M10 Disputed | UNVERIFIED | — | no-observable | same |
| T20 save/resume (cargo) | PARTIAL | — | no-observable | `logs/test-app-headless-t36-1.log` |
| T22 baker/customer (cargo) | PARTIAL | — | data-gap | `logs/test-worldgraph-packs-1.log` |

Profile differences: `dev-talk` answers M01 and the B sentences with "Sorry, what do you mean?" where `full` answers; the other cases agree across profiles.

## What the effects gate (§8) can say today

Sample: chat-lab runs with a sale or a promise or a loan sentence, and the client runs.

- **Sales:** 6 applied sales (M04, 3 seeds × 2 profiles). Each was preceded by an explicit quote and assent. Unauthorised operations: 0 of 6. Double executions: 0 of 6 (one deed per run; no repeat was sent from the lab). False confirmations: 0 of 6 ("Here you are." coincided with an applied deed in every run). Leaks: not measured.
- **Promises:** 6 runs (T08), promise applied in 6 of 6, obligation +1, no delivery; false confirmation: 0 of 6.
- **Loans and purchases stated as past (B01–B06):** 36 runs with keepers as the counterpart; 0 deeds, 0 change, 0 duties. This is a true negative only for the sentences as read; the meaning was not produced, so the test is weak. Unauthorised: 0 of 36, with that caveat.
- **Meat gift:** the client never queued a TakeMeat, so 0 of 2 controls ran. The gate cannot say anything about the meat path from this run.
- **Loan ownership, NotYours, sale once, save/resume:** cargo tests only (M06, M07, M03, M05, T20), not measurements of the shipped game. They show the engine refuses a borrower's sale and applies a sale once in the unit fixtures, nothing more.

Cannot say today: double execution under repeated operation ids (not drivable from outside), reach lost between queue and tick (no queue reached in the client), last-loaf race, false confirmations for queued deeds, and anything about witness disputes (no Disputed or Unresolved output from the lab).

## Blocking preconditions (for the quote)

The quote needs the resident named by role (`/cast host`), stock at the workplace (`/stock Loaf 3`), coins for the visitor (`/coins 12`) and a price question. Plain `/to <name>` fails unless the resident is standing by. The price is set by the engine (2 or 4 coins by seed), so a fixed kit price (3 coins) cannot be staged.

## 9. Baseline on the historical binary e9795c0 (full profile, seeds 1–3)

Binary: `F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\uknown-headless.exe`, sha256 `a2241e58a4e6796ea758c8459c2273afd285da2ae5a37dce47c3fd4bd3f2aed4`. Records: `results\A3-e9795c0.jsonl` (41 lines). Same drivers, same keeper/host substitution, same binary run side by side with the ref release (`observations-ref-same\`). Logs: `observations-e9795c0\`.

| Case | ref status | e9795c0 vs ref | evidence |
|---|---|---|---|
| T08 promise | PARTIAL | same (only town_hash differs) | observations-e9795c0\t08\full-s{1,2,3}.log |
| T17 four lines | FAIL | same (identical logs) | observations-e9795c0\t17\ |
| T18 subtrial | FAIL | same (resident text identical; /why turns field differs) | observations-e9795c0\t18\ |
| M01 bake question | FAIL | ref better: e9795c0 "You need flour." (no wood); ref "You need flour and you need wood."; neither has oven | observations-e9795c0\m01\full-s1.log lines 4, 21–27 |
| B01–B06 effects | PARTIAL | same (only town_hash differs; no deed in either) | observations-e9795c0\B0x\ |
| T20 quote→accept, save/resume (A/B/C) | PASS | same (applied sell qty 2 coins 4; coins −4, loaf +2; second accept no deed) | observations-e9795c0\T20_M05\ |
| M05 double acceptance | PARTIAL | same | observations-e9795c0\T20_M05\B-s{1,2,3}.log |
| T22, M03 | PARTIAL (cargo) | n.a. (source tests, no binary) | — |

Summary: 0 worse, 1 better (M01, ref), 10 same (T08, T17, T18, B01–B06, T20, M05), 2 n.a. (T22, M03). The e9795c0 binary gives the same deeds and ledgers as ref in every full-profile arm checked.
