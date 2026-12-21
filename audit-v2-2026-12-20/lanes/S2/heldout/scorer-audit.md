# Scorer audit (S2b, 2026-12-20)

Scope: the v1 scorer output on the held-out seed 1 run and the known-matched run, a failure taxonomy, a fixed-seed hand read of 40 FAIL rows, and score-v2. The lock (`manifest/heldout-lock.json`), the held-out inputs and the expected files were not changed. No new engine runs were made for this audit.

## Files
- score-v1 (kept, never deleted): `observations-raw/heldout/score-v1/` (`held-out-full-s1/results.jsonl`, `known-matched-full-s1/results.jsonl`, `score_heldout_v1.py` = copy of the scorer used).
- Taxonomy script: `tools/failure_taxonomy.py`. Hand-read sample printout: `observations-raw/heldout/score-v1/audit-sample-40.txt`.
- 40-row sample for S4 to check: `heldout/scorer-audit-sample40.tsv` (id, set, sentence, expected meaning, hand judgement, v1 status, v2 status, v2 rules fired).
- score-v2: `tools/score_heldout_v2.py`, output `observations-raw/heldout/score-v2/results.jsonl`. It imports the v1 scorer and changes only rules E1–E6 below.
- Sample seed: 20261220 (`random.Random(seed)`, `tools/audit_sample.py`): 20 held-out FAIL rows and 20 known-matched FAIL rows drawn from the FAIL lists.

## 1. Headline counts, v1 (unchanged scorer)
- Held-out seed 1 (594 rows): FAIL 432, PASS 138, PASS-NAMED 22, PARTIAL 1, UNVERIFIED 1.
- Known-matched (115 scored rows): FAIL 90, PASS 25.

## 2. Failure taxonomy, v1 (first failing check per FAIL row)
Held-out (432):
| class | rows |
|---|---|
| act (wrong act or wrong event verb name) | 126 |
| no reading / silence (no MCL printed) | 97 |
| tense | 63 |
| clarification (ambiguous row, no question asked) | 60 |
| event (name differs: Ev absent) | 52 |
| role name | 20 |
| role filler | 13 |
| polarity | 1 |

Known-matched (90):
| class | rows |
|---|---|
| act | 43 |
| event (name differs) | 22 |
| no reading / silence | 13 |
| role name | 5 |
| role filler | 4 |
| tense | 3 |

Ten most frequent (class, expected, observed), held-out: no reading (none, no MCL) 97; act (Correct, Assert) 76; clarification (ambiguous, no question) 60; act (AskIf, Assert) 35; tense (past, no t:) 35; tense (now, fut) 24; event (Buy absent) 15; act (Correct, Refuse) 10; event (See absent) 9; event (Store absent) 9.
Ten most frequent, known-matched: act (AskIf, Request) 14; no reading 13; act (AskIf, AskWh) 7; event (Pay absent) 4; event (Be absent) 3; event (Aid absent) 3; act (Assert, Request) 2; role name (time absent) 2; tense (fut, no t:) 2; act (AskWh, AskIf) 2.

Notes on the taxonomy: the "clarification" class (60 ambiguous held-out rows, all Conflict/Handling ambiguity rows) was not hand-read; it is a question of whether the engine asked back, not of equivalence. The 86 failing held-out rows that expect Correct (76 observed Assert, 10 observed Refuse) are the largest engine gap in the act class.

## 3. Tense, with and without the absent-`t:` assumption
The scorer reads an MCL reading with no `t:` attribute as present (stated assumption, README).
- Held-out tense FAIL: **63 with** the assumption. Of these, 39 are rows with no `t:` attribute (past 35, habit 2, fut 2) and 24 are rows with `t:fut` where present was expected.
- Held-out tense FAIL: **24 without** the assumption (absent `t:` becomes unverifiable). Tense FAIL is then the 24 `t:fut` rows only.
- Known-matched tense FAIL: **3 with** the assumption (no `t:`: fut 2, habit 1); **0 without**.
- The 24 `now`-expected / `fut`-observed rows are all sentences beginning "Later," (e.g. G376, G070, G398). The locked expectation says present, while "Later" marks the future. This is a likely expectation error, not an engine error: All 24 rows of this class have the same pattern. This needs S4's decision; the lock was not changed.
- The absent-`t:` rows are a real gap in the engine output for past sentences (e.g. G224 "did not eat": no `t:` in the reading), so the assumption hides true engine tense misses. Both readings are reported.

## 4. Hand read of 40 FAIL rows (seed 20261220)
Judgements: scorer-too-strict (the engine reading is acceptable, the scorer rejects it), engine-wrong, expectation-wrong. Full table: `heldout/scorer-audit-sample40.tsv`.

Held-out (20): engine-wrong 14, expectation-wrong 3 (G376, G070, G398: "Later" tense), scorer-too-strict 3 (G067 "a wolf" as an unknown node rejected by the filler check; G272 "ten coins" in theme rather than amount; G390 "the tax" as an unknown node; the roles JSON is correct, see section 8).
Known-matched (20): engine-wrong 10, expectation-wrong 5 (KM045 "Why don't we" read as Propose is defensible; KM091 "Who needs help?" expected Aid, whereas Need is what the sentence says; KM009 and KM013 "lend" expected Give, but Lend is its own legend event; KM128 "Can I have" expected Give from you), scorer-too-strict 5 (KM032, KM014 polite request for AskIf; KM049 Greet for Assert in Meet; KM007 After operator for the time role; KM092 "Do you know where" read as AskWh).

Summary (corrected in section 8): of the 40, 8 are scorer-too-strict, 8 expectation-wrong, 24 engine-wrong. The v1 scorer fails all 40, so v1 agrees with the hand reading on 32/40 (the 8 scorer-too-strict rows are the only rows the scorer should not fail).

## 5. score-v2 (rules written before the agreement count; applied mechanically to all rows)
- E1 act: observed Request accepted for expected AskIf when the sentence matches `^(could|can|may|would) (you|I)\b.*\?$`. Fires on 11 rows: HW46, KM004, KM013, KM019, KM032, KM082, KM083, KM086, KM096, KM106, KM128. Changes status to PASS on KM004, KM019, KM086, KM096, KM106.
- E2 act: observed Greet accepted for expected Assert when the event is Meet. Fires on KM049 (now PASS).
- E3 act: observed AskWh accepted for expected AskIf when the sentence starts "Do you know" + wh-word. Fires on KM092 (now PASS).
- E4 role: expected theme accepted as observed patient when the reading has no theme. Fires on KM114 (still FAIL, other check).
- E5 role: expected amount accepted when the reading has a theme that is a number node or a concept. Fires on G272, G278, G284 (now PASS).
- E6 role: expected time accepted when the reading has an Op After. Fires on KM007 (now PASS).
Rules not written (by design): unknown node accepted for an indefinite noun (G067); "Hi, may I" openers (KM014); a missing side role (KM032 also lacks side=me, so its judgement is mixed).

Totals, v1 to v2: held-out FAIL 432 to 429, PASS 138 to 141 (PASS-NAMED 22 unchanged); changed rows G272, G278, G284. Known-matched FAIL 90 to 82, PASS 25 to 33; changed rows KM004, KM007, KM019, KM049, KM086, KM092, KM096, KM106. 11 changed rows in total.

Agreement on the 40 (hand judgement "scorer-too-strict" against "v not FAIL"): v1 33/40, v2 37/40. **This is in-sample**: the rules were chosen after reading these 40 rows, so 37/40 is not an independent test. The three misses are G067, KM014 and KM032, as described above.

## 6. What this means for the reported rates
- The v1 headline (432/594 FAIL) is mostly engine-wrong (repair rows, silence, lost tense or events) according to the 40-row sample. The scorer is stricter than it should be on about 1 row in 6 of the sample (7/40), and v2 reduces this on the rules it covers.
- The "Later," tense class (24 rows) and the Tell and lend-type expectations are expectation problems for S4 to review; they are not engine failures.
- Known-matched figures remain indicative: same author, expectations written after the runs started, 16 unscored rows.
- Not checked: the other 554 rows of v2 were not hand-read; the 60 clarification rows were not hand-read; the rules were not tested on an independent sample.

## 7. Limits of this audit
- One run per set (seed 1) and one binary (`0a05dc6c…`).
- The judgement is one reader's (S2b); no second reader. S4 is asked to check the sample file.
- The absent-`t:` assumption stands in both figures above.

## 8. Out-of-sample check (new seed 20261221, judged before running v2)
- Draw: 30 rows from the 550 held-out rows with v1 FAIL or PASS that are not among the first 40 (`random.Random(20261221)`), judgements saved in `heldout/scorer-audit-oos30.tsv` before v2 was run on them.
- Judgements: engine-correct 4, engine-wrong 24, expectation-wrong 0 (G247 corrected to scorer-too-strict, see below), scorer-too-strict 2 (G212; G247 after correction).
- No v2 rule (E1–E6) fired on any of the 30 rows; v2 and v1 give the same status on all 30.
- Agreement (v2 PASS iff the reading is acceptable): 26/30 for v2 and 26/30 for v1. Misses: G212 and G247 (definite or unknown filler, rejected by the filler check; no rule covers it), HB10 and G442 (ambiguous rows that PASS on a '?' reply even though the reading is wrong: the scorer does not check event or roles for ambiguous rows).
- Correction: in the 40-row read, G390 was judged expectation-wrong on the Tell role names. The roles JSON is correct (agent, recipient, topic). Only the expected-meaning text writes `theme=`. The real failing check is the filler `the tax` (unknown node). G390 is therefore scorer-too-strict. Corrected 40-row counts: scorer-too-strict 8, expectation-wrong 8, engine-wrong 24.
- Ambiguous rows: 108 held-out rows; 42 PASS under v1 on the '?' rule alone. The sample shows that rule can pass a wrong reading, so the ambiguous PASS count is an upper bound on correct ambiguity handling.

## 9. Expectation defects
`heldout/expectation-defects.tsv`. Primary figure: all 594 rows as locked. Secondary, post-hoc: excluding the listed held-out defective rows (24).
- R-LATER (mechanical): every held-out sentence starting "Later," has a locked present tense; 24/24 rows, and all 24 FAIL. No other future-time opener occurs in the set.
- Hand-found, known-matched only: KM045, KM091, KM009, KM013, KM128 (not in the 594).
- Held-out hand-found beyond R-LATER: none after the G390 correction.

## 10. Rules withdrawn after S4's blind review (2026-12-20)
- S4 re-judged 20 of the 40 rows blind: agreement 17/20. Its objections to rules E1–E6 are accepted: each can turn a FAIL on a wrong act, role or filler into a PASS, and no counter-examples were shown.
- Decision: **all equivalence rules E1–E6 are withdrawn.** `tools/score_heldout_v2.py` has `ENABLED = set()`, so v2 equals v1 on every row. The rule code stays in the file for the record only.
- Consequence: the v2 results on the 40 rows, the out-of-sample 30 rows and the held-out runs are identical to v1. The earlier v2 numbers (432→429 held-out, 90→82 known-matched; 37/40 in-sample) are withdrawn. The earlier run is kept in `observations-raw/heldout/score-v2-withdrawn/`.
- Agreement on the 40 with the corrected judgements (section 4) and no rules: 32/40 for v1 and v2 alike. Out-of-sample on the 30: 26/30 for both.
- Scorer gaps still open, not fixed: (a) definite or unknown fillers ("the soup", "the tax", "a wolf") are rejected by the filler check when the engine gives an `unknown` node (G212, G390, G247, G067); (b) ambiguous rows PASS on a '?' reply without checking event or roles (HB10, G442; 42 of 108 ambiguous rows PASS in v1).
- Secondary exclusion (post-hoc): 24 "Later," rows (`heldout/expectation-defects.tsv`). Primary figures use all 594 rows as locked.
- The PASS side was barely sampled: 6 of the 30 out-of-sample rows were PASS, and the other 138 held-out PASS rows have not been hand-read.
