# Human-study package v2 (S2a, repair of lanes/S4/human-study after review)

**Status: HUMAN = UNVERIFIED. No human data exist. Nothing in this folder is a result.** The sample size below is fixed before any data and rests on stated assumptions; it is not evidence of anything.

Written against audit §12.7 (`UnKnow_AUDIT_MASTER_v2_PL.md`, section 12.7) and S4's check `lanes/S4/review/human-study-check.md`. S4's files were not edited.

## What changed (S4 item -> where it is fixed)

| S4 finding | fix in this folder |
|---|---|
| live-player design missing | `protocol.md` section "Designs": a live player plays two sessions (human actor and machine) and names the human one; end point P4 |
| counterbalancing missing | `counterbalance-summary.md`, `tools/counterbalance.py` (seed 20261220): sides 5 A / 5 B per rater, scenario cards balanced |
| separate answer key missing | `answer-key/` (restricted); raters get only `rater-packets/Rnn.csv` with anonymised ids |
| "moment of greatest inconsistency" missing | `data-sheet.md` field `inconsistency_turn_index_or_none` |
| independent assessor missing | `assessor.md` (confirms goal completion from the world log, not from transcripts) |
| control pair missing | `control-pair.md` (one simplified bot pair per rater, reported apart) |
| confidence 1-5 (wrong) | 0-100 in `data-sheet.md` and `blind-template.csv` |
| 300 pairs fixed by habit | N = 390 pairs (39 raters x 10): `sample_size.out.txt`, `tools/sample_size.py` |
| "both at once" and NIEROZSTRZYGNIĘTE missing | `protocol.md` section "Pass rule" |

## Files

- `protocol.md` — questions, designs, pass rule, freeze rules, sample size.
- `moderator-instructions.md` — the two scripts (player, actor) and the moderator's rules.
- `rater-instructions.md` — for raters (blind).
- `data-sheet.md` and `blind-template.csv` — the form and its header; the analysis table after unblinding.
- `assessor.md` — the independent assessor and how independence is kept.
- `control-pair.md` — the control design and what a bad control means.
- `answer-key/README.md` and `answer-key/assignment.csv` — RESTRICTED; never given to raters, the assessor or the actor.
- `rater-packets/R01.csv`…`R39.csv` — what each rater receives (anonymised ids, order only).
- `counterbalance-summary.md` — generated table (seed 20261220).
- `sample_size.out.txt` — the computation; `tools/sample_size.py` reproduces it.

## Not done

- No live session, no rater, no actor, no assessor has been recruited or run.
- The scenario list (ids S01–S60) is a placeholder; the real list comes from the held-out lock (`manifest/heldout-lock-procedure.md`), which is not locked. Nothing in this folder uses held-out text.
- The transcripts (`transcripts/`) are not generated here; they require a run of the build under test with the scenario list.
