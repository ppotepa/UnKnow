# S3 A3 reconciliation (all 114 records re-judged by one standard; old file kept as A3.jsonl.bak-1)

Standard: COMMON 6 and criteria cause_codes. FAIL only with cause engine or data-gap; kit-stale, no-observable and harness give UNVERIFIED or PARTIAL; a setup that is not reached is UNVERIFIED/harness; a word absent from the lexicon is data-gap; PASS needs critical_errors 0 after reading the trace (the 9 PASS records now carry the field; W18a dev-talk was downgraded because sleep is not shown there).

## Changes
| id | profile/seed | old | new | reason | trace |
|---|---|---|---|---|---|
| B12 | dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/engine | FAIL/data-gap | unknown word = data-gap (S4 item 4; criteria: data-gap = word absent from the data, stays in judged_on_engine) | runs/A3-2/B12-dev-talk-s1.txt (first of 3) |
| T03 | dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/engine | FAIL/data-gap | unknown word = data-gap (S4 item 4; criteria: data-gap = word absent from the data, stays in judged_on_engine) | runs/A3-2/T03-dev-talk-s1.txt (first of 3) |
| T04 | full/s1, full/s2, full/s3, dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/engine | FAIL/data-gap | unknown word = data-gap (S4 item 4; criteria: data-gap = word absent from the data, stays in judged_on_engine) | runs/A3-2/T04-full-s1.txt (first of 6) |
| W10b-kit | full/s1, full/s2, full/s3, dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/kit-stale | UNVERIFIED/harness | setup not reached = UNVERIFIED/harness (S4 item 1); FAIL with kit-stale is not allowed (item 2) | runs/A3-2/W10b-kit-full-s1.txt (first of 6) |
| W10d | dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/engine | PARTIAL/no-observable | reason quoted a reply not in the trace (S4 item 3): fixed from the trace; allowed alternative Clarify with no binding offer | runs/A3-2/W10d-dev-talk-s1.txt (first of 3) |
| T10 | full/s1, full/s2, full/s3, dev-talk/s1, dev-talk/s2, dev-talk/s3 | UNVERIFIED/no-observable | UNVERIFIED/harness | setup not reached = UNVERIFIED/harness (S4 item 1) | runs/A3-2/T10-full-s1.txt (first of 6) |
| T12b | full/s1, full/s2, full/s3, dev-talk/s1, dev-talk/s2, dev-talk/s3 | UNVERIFIED/no-observable | PARTIAL/no-observable | trace shows the stored due day; accepted S4 reading | runs/A3-2/T12b-full-s1.txt (first of 6) |
| W18b | dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/no-observable | PARTIAL/no-observable | disallowed combination FAIL/no-observable (S4 item 2) | runs/A3-2/W18b-dev-talk-s1.txt (first of 3) |
| T19 | full/s1, full/s2, full/s3, dev-talk/s1, dev-talk/s2, dev-talk/s3 | FAIL/engine | FAIL/data-gap | unknown word = data-gap (S4 item 4; criteria: data-gap = word absent from the data, stays in judged_on_engine) | runs/A3-3/T19-full-s1.txt (first of 6) |
| W12b | full/s3, dev-talk/s3 | UNVERIFIED/data-gap | UNVERIFIED/harness | scene not reached = harness (own driver chose a role absent in this seed) | runs/A3-3/W12b-full-s3.txt (first of 2) |
| W17-repo | full/s1 | (none) | FAIL/engine | added: the repository's own scenario run by check-talk (kit meaning and repo scenario both, as the lead asked) | runs/A3-repo/w17.txt (first of 1) |
| W18a-repo | full/s1 | (none) | FAIL/engine | added: the repository's own scenario run by check-talk (kit meaning and repo scenario both, as the lead asked) | runs/A3-repo/w18a.txt (first of 1) |
| W18b-repo | full/s1 | (none) | PASS/- | added: the repository's own scenario run by check-talk (kit meaning and repo scenario both, as the lead asked) | runs/A3-repo/w18b.txt (first of 1) |

## Kept views (with evidence)
- W10b-repo FAIL/engine (S4: UNVERIFIED/harness): the repository's own scenario w10b run by check-talk (runs/A3-repo/replies.txt, w10b.txt) flags turn 1 "I would like to buy something." -> "I don't have things." as [wrong decision MCL] (it must ask which product) and turn 3 "Five bags." -> "Do you mean a gloves?" [wrong chosen relation]. That scenario supplies its own state, so the missing question is the engine's output, not a missed setup.
- W12b FAIL/data-gap seeds 1-2 (S4: UNVERIFIED/kit-stale): the criteria entry says expected_cause_if_unmet = data-gap; the line "Can you bake six loaves before noon?" is not read at all ("Sorry, what do you mean?"/"What?"), so no AskAbility node exists to map.
- B12/T03 full PARTIAL/no-observable (S4: UNVERIFIED/kit-stale): the trace shows the reading kept as AskIf(Wants...), no Refuse, no overwrite, the answer repeated; the criteria entry for B12 allows "the earlier field holds the prior message" and states no cause; the missing Repair node limits observation, not the case.
- W17 PARTIAL/no-observable (S4: UNVERIFIED/kit-stale): the criteria entry has expected_cause_if_unmet null; the observable part (reply about bread, no apples) is judged PARTIAL; the repo's own w17 fails (record W17-repo).
- W10c/T11 dev-talk FAIL/engine (S4: data-gap, "bags" unknown): the trace of W10c dev-talk s1 line 95 shows /parse classing "bags" as a noun ("bags: N") and the final verdict is "unread", not "broken: unexpected word"; no unknown word is shown, so I do not call it a lexicon gap.
- W10c/W10d/T11 full FAIL/engine: "Five bags." -> "Do you mean a gloves?" is exactly the mutation the criteria list as to be rejected (Gloves).

## Totals after: 117 records; status {'PASS': 7, 'PARTIAL': 33, 'FAIL': 63, 'UNVERIFIED': 14}; cause {'': 7, 'no-observable': 30, 'data-gap': 40, 'harness': 14, 'engine': 23, 'kit-stale': 3}
