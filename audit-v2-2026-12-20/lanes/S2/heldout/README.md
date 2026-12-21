# S2 held-out design (Phase 1, rev. 2). NOT run, NOT locked (S4 locks it; no hash is written here).

Files: `gen.py` (run `python -I gen.py`; reads `languages/en/families.txt`, `docs/mcl-legend.tsv`, `crates/lingua/src/english/lexicon.rs` and `../known-set/known.tsv`, read-only; writes only in this folder). `inputs.tsv` (378 rows), `subcat.tsv` (the subcategorisation table with a source for every preposition), `families.tsv`, `handwritten.tsv` (78 rows), `dropped.tsv` (see below), `conversations.tsv` (60 rows).

## Families (10) and their sources (`_sources`: families.tsv, subcat.tsv)
- Eight from `languages/en/families.txt`: Exchange (families.txt:21), Transfer, Conflict, Movement, Perception, Handling, Production, Care. Their `family` lines are at families.txt:21, 41, 62, 99, 122, 149, 183, 207; attach lines are cited per preposition in subcat.tsv.
- **Speech (9) and Owing (10) are NOT in families.txt.** Their roles and prepositions are typed by hand from `docs/mcl-legend.tsv` (Say, Tell, Ask, Owe, Pay) and `crates/lingua/src/english/frames.rs:154` (owe) and `:96` (pay). The prepositions in subcat.tsv for these two say `hand`. **S2 and S4 must confirm these two families before any result is taken from them.**

## Operations (5) and variants (6)
Operations: question, relation (a prepositional complement is required), negation, hypothesis, repair. Variants: person (subject is not I), argument (object is not the first item of its pool), tense (non-default tense), word order or synonym (a synonym from `families.txt` sense lines, or a fronted adverb for negation and relation), context (a pronoun "it" for goods mentioned in the previous sentence), real ambiguity (handwritten only, see shortfalls).

## Naturalness rule R1 (stated; the `natural` column of inputs.tsv)
A generated sentence is natural by rule R1 iff its verb has a frame in `subcat.tsv` whose object pool, second-object pool and each preposition-plus-pool match the sentence, and whose subject is one of the listed persons. Frames are written from the family attach lines where they exist; otherwise by hand (column source). Nothing outside the table is generated. Handwritten rows are marked `author-checked`.

Rejected as unnatural: the item-level cross product of subjects, object pools, second objects and every preposition-pool pair is 720,071,000 combinations; 16,654 pass R1 (the base combinations); the rest, 720,054,346, are rejected as unnatural. Of the 16,654, 300 generated sentences were selected (distinct, one per family-operation cell, variants rotated). At the sentence level no generated sentence was rejected after selection, because only table-accepted bases were drawn from. Pool-level rejections (1,412,052 of the pool-level cross product) are the same rule at a coarser grain.

Selectional rules (hand, D2): fight/attack take tools (the saw) with "with"; buy/sell/borrow take a trading place with "at" (stall pool); owe takes money; talk/quarrel/tell/ask/say take matters.

## Dropped combinations (dropped.tsv)
Structural drops from the rule (combinations of verb, pool and preposition that the table does not license) and per-cell misses, aggregated with a count. The earlier 323-row list is replaced by this rule-based log.

## Counts: distinct sentences per family x operation (generated + handwritten)
Generated (distinct, all 300 unique after normalising case and punctuation; 6 per cell, no cell below 5). Handwritten (distinct, 78 unique).

| family | question | relation | negation | hypothesis | repair | total |
|---|---|---|---|---|---|---|
| Exchange | 6+3 | 6+2 | 6+3 | 6+1 | 6+3 | 30+12 |
| Transfer | 6+2 | 6+2 | 6+1 | 6+1 | 6+1 | 30+7 |
| Conflict | 6+3 | 6+1 | 6+2 | 6+1 | 6+1 | 30+8 |
| Movement | 6+2 | 6+1 | 6+1 | 6+0 | 6+1 | 30+5 |
| Perception | 6+3 | 6+1 | 6+1 | 6+1 | 6+0 | 30+6 |
| Handling | 6+3 | 6+3 | 6+1 | 6+0 | 6+1 | 30+8 |
| Production | 6+2 | 6+2 | 6+1 | 6+2 | 6+0 | 30+7 |
| Care | 6+3 | 6+1 | 6+2 | 6+2 | 6+1 | 30+9 |
| Speech | 6+3 | 6+2 | 6+1 | 6+1 | 6+1 | 30+8 |
| Owing | 6+2 | 6+3 | 6+1 | 6+1 | 6+1 | 30+8 |

Generated per variant: person 132, tense 60, argument 59, word order or synonym 32, context 17, real ambiguity 0. The variant rotation is strict, but a cell falls back to another variant when no base fits, so person absorbs the gap. This is the actual distribution, not the intended one.

## Known-set overlap
Normalised comparison (lower case, letters only) against all 7,086 rows of `known-set/known.tsv`: generated sentences matching known: 0. Handwritten: 1 (HW61, "Whose bread is on the table?"), removed and replaced with a new sentence. Total removed for known overlap: 1.
Matched known sentences: 0 identical to their input; mean token difference 0.46; 93.7% within 2 tokens of the input (same verb stem preferred). Recorded in inputs.tsv column `matched_known`.

## Shortfalls
- **Real ambiguity: 0 generated, in every family.** R1 has no frame that gives a person two legal readings of one preposition, so the generator produces none. The 12 handwritten ambiguous rows (HA01-HA12, `variant = real ambiguity`) cover all 10 families (Exchange 2, Conflict 3, Perception 2, Speech 2, one each in Transfer, Movement, Handling, Production, Care, Owing). Each row states two readings in expected_meaning and two or more allowed alternatives. Several readings rest on roles that the families do not list (marked as "no role in the view"), which is the point of the test.
- Variant "context" (17) and "argument" (59) are thin: context needs goods objects. Not padded.
- Hypothesis for Movement has 0 handwritten rows (generated 6 remain).

## Not checked
- No input was run through the engine. Expected meanings are my reading in the kit's notation, not checked against a reader.
- Naturalness is rule R1 plus my reading; no native-speaker check. Some generated sentences are legal but odd (e.g. "Did you tell Mara?" without a complement).
- Known-set overlap is normalised string equality only, not paraphrase.
- Speech and Owing: see above; not confirmed.

## Phase 2 "S2b now" changes (2026-12-20). Set is NOT locked; S4 locks it.
- **Counts now:** 558 distinct rows = 480 generated + 78 handwritten (case and punctuation normalised; `gen.py` asserts no duplicate). Per family x operation (generated + handwritten): every cell has at least 6 generated. Real ambiguity generated: 60, all in Conflict (the only data-backed construction, below); handwritten ambiguous: 12 across all 10 families.
- **R2 product/material fit (D5):** activity defaults: bake takes bread or the pie, make takes bread, the stew, the soup, the pie or built goods; material for bake and make-food is flour, the eggs or the milk; built goods have no material in the data, so "made from" frames are dropped. Dropped combinations are counted by (verb, reason) in the generator output; "bakes the soup from wool" is now not generated.
- **Thin variants (D6):** context 77, word order or synonym 92, real ambiguity 60, argument 61, tense 55 (all generated). Person 135 (the fallback). Real ambiguity construction: "fight with a person" is not a families.txt attach (Fight lists goods as instrument only). The two readings come from the data: side (alongside, for person side) and opponent (against being opponent). Its alternatives cite those lines. Flagged as intentional by S2.
- **Hypothesis consequents:** four tails: "would you know?", "would you tell me?", "would anyone notice?", "what would you do?", with the consequent recorded in expected_meaning (chosen per base).
- **Author declaration:** `AUTHOR-DECLARATION.md`; each handwritten row has `author_date`.
- **Driver:** `run_heldout.py`. `--smoke-known N` runs known-set sentences only (dev-smoke). `--heldout` refuses to run unless `manifest/heldout-lock.json` exists and its `inputs.tsv` sha256 matches. Each sentence runs as `chat --script` with `/seed 1`, `/profile full`, `/time 10:00`, `/cast keeper`, `/parse`, the sentence and `/why`; raw transcripts and an index.jsonl go under `lanes/S2/observations-raw/heldout/`.
- **Smoke:** 5 known-set sentences (exchange-controls.txt rows) on the debug binary, exit 0 for all. Label dev-smoke; not an audit result.
- **Not checked:** the lock procedure's own figures (Speech and Owing "38 + 38 = 76") do not match this set's counts (Speech 6+ per cell here); S4 should re-count. Expected meanings unverified by a reader.

## A4 drivers and the ambiguity addition (2026-12-20, later)
- **Ambiguity in every family:** `handwritten.tsv` now has HB01-HB36 (real ambiguity, 4 per family in Exchange, Transfer, Movement, Perception, Handling, Production, Care, Speech (5), Owing). Each has readings in expected_meaning and alternatives (author_date column). Conflict has the 60 generated rows plus HW14, HA03, HA11. Real-ambiguity total: 111 (60 generated + 51 handwritten).
- **Counts:** `COUNTS.md` (written by `counts.py`). Inputs 594 = 480 generated + 114 handwritten, all distinct. Speech 45 and Owing 44 (S4 quotes 38+38; not reconciled here, see COUNTS.md).
- **Lock:** the input set changed; any earlier lock (none exists yet) must be redone.
- **round_trip.py:** realises with the lingua `say` example (crates/lingua/examples/say.rs; built in the S2b target, debug, `say.exe`), reads back with `everything()`. Records act, speaker, addressee, certainty, source, operators, events. Second listener NA (needs a copy patch). Smoke: 5 known MCL messages from languages/en/examples.tsv, all 5 fields kept.
- **limits_probe.py / limits.md:** constants with file:line; probe inputs in `lanes/S2/limits-probe-inputs.tsv`; timing smoke on 5 known sentences p50 4.36 s, p95/p99 8.88 s (dev-smoke, wall time incl. process start).
- **ablations.md:** runtime switches first (R1-R7), copy patches P1-P6 only where no switch exists. Nothing run.

## Lock rejects R1 and R2 (S4 dry run lock-dry-4), fixed by S2b, 2026-12-20

- **R1, pronoun number.** G005, G011, G017, G023, G029 said "it" for "the eggs" (plural). Now "them"; expected meaning and expected roles say "(them = the eggs)". The generator gained an output-time rule (`r1()` in gen.py), so the selection of rows did not change. Only those five rows differ from the previous inputs.tsv (checked: sentence columns identical for the other 589 rows).
- **R2, author declaration.** AUTHOR-DECLARATION.md now declares all 114 handwritten rows (HW01-HW66, HA01-HA12, HB01-HB36) and states the rule that makes each one non-templated.

## Ambiguity coverage per family (stated honestly)

| family | generated (`fight with X`, Conflict only) | handwritten | total |
|---|---|---|---|
| Exchange | 0 | 6 | 6 |
| Transfer | 0 | 4 | 4 |
| Conflict | 60 | 3 | 63 |
| Movement | 0 | 5 | 5 |
| Perception | 0 | 6 | 6 |
| Handling | 0 | 5 | 5 |
| Production | 0 | 5 | 5 |
| Care | 0 | 5 | 5 |
| Speech | 0 | 7 | 7 |
| Owing | 0 | 5 | 5 |
| **total** | **60** | **51** | **111** |

The generated ambiguity has **no variety**: it is one construction ("fight with X": side or opponent) in one family. The 51 handwritten rows are the only ambiguity that covers the other nine families, and they are few (4-7 per family). Any rate over the 111 is dominated by the generated pattern; report the handwritten part separately.

## Expected roles (ROLES DONE)

- Column `expected_roles` (last column of inputs.tsv): JSON per row with act, event (legend name), polarity, tense (past/now/fut, habit, perfect), scope (plain/hypothetical/reported), roles (named as in docs/mcl-legend.tsv signatures; amount is an object with filler, unit and number), shared_referents, and for hypothetical rows a `condition`. Ambiguous rows carry `readings`, one entry per reading, each with its roles.
- **Generated rows (480):** emitted by gen.py from the slots the generator filled (`roles_of`, `make`). Tense is the one the generator used.
- **Handwritten rows (114):** written by hand in `write_handwritten_roles.py`, which also writes `handwritten_roles.tsv` (provenance). Checked against docs/mcl-legend.tsv signatures. **Not checked against world/packs/core/frames.txt**: I did not read that file for this pass (frames there name buyer/seller roles, not MCL names); this is a limit.
- **Counts: rows with expected_roles 594 / 594** (480 generated, 114 handwritten). Ambiguous rows: 111 (readings listed, see above).
- Two rows whose variant says "real ambiguity" have one reading in the expected meaning: HW24, HW46 (roles follow the expected meaning, flagged in their notes).
- **Flagged for S4:** HW66 expected meaning says AskIf but the sentence is an assertion; roles say Assert. Not changed (inputs locked only after your decision).

## Scorer (tools/score_heldout.py), role-wise, 2026-12-20

- The MCL text (from /parse or /why) is read with S4's `lanes/S4/tools/mclread.py`, imported read-only (stdlib only).
- Compared: act, event (Ev name in the legend), polarity (neg attribute or Not operator), tense (t:past/now/fut; habit = a:hab; perfect = a:done; **no t: attribute reads as present, an assumption**), scope (If operator for hypothetical, Says for reported), each expected role (role present in the event and its filler of the right kind), amounts (number and coin unit).
- **Not checked, stated:** identity of fillers (only kind: speaker, addressee, pronoun, entity, number); shared referents (no antecedent table in the MCL text: recorded as "identity not checked", so a row with referents is never PASS); roles with no MCL name (manner, companion, origin, modality, condition) give UNVERIFIED (data-gap).
- Status: PASS only when every checked field matches and nothing is unverified; FAIL when a checked field is wrong (first cause act, tense, scope, number, role); UNVERIFIED otherwise. PARTIAL is no longer used.
- Ambiguous rows: unchanged rule (PASS only with a clarifying question in the reply and both events kept); their readings' roles are not compared.
- Gaps for S4 are in `lanes/S2/roles-objections.md` (not in S2a's objections.md).

### Test on the five smoke traces (K01-K05), expected roles written by hand from the sentences

- `tools/test_smoke_inputs.tsv` now has an `expected_roles` column (written from the sentences, not from the traces).
- Result: **5 PASS** (K01-K05: AskWh/AskIf, event Do/Sell/Have, agent you, theme what/any bread; tense now as assumed). Output: `observations-raw/heldout/smoke-dev-roles-test/`.
- Negative checks on K02 (not written to inputs): wrong event Buy: FAIL act; wrong act AskIf: FAIL act; a number on a person: FAIL number; a role outside mclread's names: UNVERIFIED data-gap. So the scorer does fail wrong readings.
- Held-out inputs with no traces: 594 UNVERIFIED no-trace (`observations-raw/heldout/smoke-dev-roles-none/`).

## Status for S4

- **Nothing is locked yet.** No manifest/heldout-lock.json was written by S2b. No held-out sentence has been run on the engine.
- inputs.tsv changed in this pass: the five R1 rows (sentence and expected meaning) and the new expected_roles column on all 594 rows. The other sentences and IDs are unchanged.
- S4 may read the 255 hand-review rows from this version (inputs.tsv as of 2026-12-20, ROLES DONE).

## READY FOR LOCK (2026-12-20)

- Consistency pass (consistency_check.py; list of every change in CHANGES.md): **594 rows**, 594 distinct sentences, 0 overlaps with known-set/known.tsv, 594 valid expected_roles. **31 rows changed** (15 repair tense-variant rows changed by the generator fix, 8 handwritten rows changed by hand, the rest the same generator fix).
- Checker result: 0 problems after the rule readings recorded in CHANGES.md (repair marker mid-text is accepted; "would" in a hypothesis consequent is mood, not tense). The surface check of tense uses a list of irregular past forms (not complete); a row whose past verb is not in the list would not be caught.
- After this, nothing in heldout/ changes unless S4 lists rejects.
- Release-ref smoke (5 known sentences, dev-smoke, release headless sha256 0a05dc6c...): exit 0 for all 5; K01-K05 PASS with the hand-written roles (observations-raw/heldout/smoke-release/).
- Lock file manifest/heldout-lock.json did not exist at the time of this note; the 6 real runs wait for it.

## READY FOR LOCK 2 (2026-12-20): S4 rejects R3 and R4

- **R3 (event):** expected_roles.event now equals the first event named in expected_meaning, and it is a legend event (docs/mcl-legend.tsv, kind=event). Checked on all 594 rows (consistency_check.py: 0 problems; fix_r3_r4.py: verify failures 0).
- **Activity mapping (my own table, fix_r3_r4.py ACTIVITY_MAP):** the only meaning event with no legend event is `Return` (HW08, "Suppose I returned the saw"). It maps to **Give** (returning the saw to its owner). The meaning was rewritten to Give. Every other meaning event is a legend event already (Help, Speak, Watch, Work, Argue, Put were roles-only names and are now replaced by the meaning's events: Aid, Talk, See, Labour, Quarrel, Store).
- **Event key:** rows whose expected_roles had no event (the handwritten rows and the `Be` rows) now carry the meaning's event.
- **R4 (consequent):** the consequent type follows the sentence for G022, G142, G396, G403, G415 (what would you do: AskWh(Do)), G364 (would anyone notice: AskIf(Notice)), G371, G383, G410 (would you tell me: AskIf(Tell)). The roles act is AskWh for the five "what would you do" rows.
- **Row count: 594.** Rows changed in this pass: 263 (listed in CHANGES.md, with old and new values and the reason).
- **Not changed (noted by S4, not blocking):** "Later, You find ..." capitalisation in G160/G166/G381-style rows; odd G410/G371 sentences (now consistent with their meaning); 144 rows naming fewer roles than the event signature needs.
- The post-pass order for any rebuild: gen.py, then the handwritten fixes (write_handwritten_roles.py is superseded for the rows edited in CHANGES.md), then fix_r3_r4.py, then consistency_check.py.

## READY FOR LOCK 3 (2026-12-20): S4 reject R5

- R5 fixed by fix_r5.py (post-pass, idempotent; run after fix_r3_r4.py). Renames: Aid patient->recipient, Aid side->topic, See patient->theme, Go/Come recipient->goal. Dropped with a note where the legend has no role: HW21, HW55, HW57, HW66. Consequent roles of HW03, HW43, HW49, HW65 moved into their consequent. Sentences changed: 0. Rows changed: see CHANGES.md.
- S4's checker (lanes/S4/tools/lock_check.py, copied to lanes/S2/tools/lock_check_copy.py, run read-only with --out lanes/S2/heldout/check): errors 0. Summary: 594 rows, 114 handwritten, roles_bad 0, event_rule_violations 0, min cell 6, 1 warning.
- Warning (not an error, not changed, would need a sentence change): 94 rows whose sentence names no filler for a role the event signature requires (Quarrel 21 patient, Pay 18 recipient, Lend 12 recipient, Leave 12 goal/source, Arrive 9, Borrow 8, Give 6, Come 4, Ask 3, Be 1). The meaning is underspecified for these rows; S4 to decide whether to keep them.
- Consistency pass (consistency_check.py): 0 problems. Row count 594.

## Known-matched expectations (written after the held-out runs were started, before any scoring; the gap is indicative only)

- `known-matched-expected.tsv`: expected meaning and expected roles for the 131 distinct known-set sentences matched to held-out rows (KM001-KM131). Written by S2b (the same author as the held-out rows) from the sentence wording and the legend frame. **Not** taken from any run output; the run output for these sentences was not read when they were written. Written after the held-out runs were executed and before any scoring.
- 115 are scored; 16 are NOT-SCORED with a reason (nonsense or abstract text, or a verb with no legend event). The 16 are excluded from the accuracy figures.
- The gap uses the scorer (`tools/score_heldout.py`) on the matched pairs only. Because the expectations were written by the same author and after the runs started, the known-vs-new gap is **indicative**, not a clean comparison.
- Scoring input (115 rows, family and operation copied from the held-out row each known sentence matched): `observations-raw/heldout/known-matched-score-input.tsv`.
