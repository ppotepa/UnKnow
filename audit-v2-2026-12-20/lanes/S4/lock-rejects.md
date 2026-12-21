# Lock rejects (S4, dry run `lock-dry-4`, 2026-12-20). NOT LOCKED: `manifest/heldout-lock.json` was not written.

Set examined: `lanes/S2/heldout/` as of the lead's message: inputs.tsv 594 rows (480 generated, 114 handwritten), conversations.tsv 60, COUNTS.md taken as the truth (Speech 45, Owing 44). `lock_check.py` result: 2 error classes, nothing else (no duplicate ids, no duplicate or known-set sentence, every family x operation cell >= 6, all variants >= 67, 60 conversations = 10 families x 6 scenarios).

## R1. Pronoun number: 5 generated rows (S2b to fix)
`it` refers to plural "the eggs": G005, G011, G017, G023, G029 ("I have the eggs. The miller purchases it for two coins."). The expected meanings say "(it = the eggs)". Fix: "them", or a singular goods noun (the expected meaning follows).

## R2. Author declaration does not cover the file (S2b to fix)
`AUTHOR-DECLARATION.md` declares **78** handwritten rows (HW01-HW66, HA01-HA12); inputs.tsv and handwritten.tsv now hold **114** (36 more: HB01-HB36). The rows carry an `author_date` ("S2b agent, 2026-12-20, typed by hand"), but the declaration that the 36 were not produced by a template, loop or generator is missing. Fix: update the declaration to 114 rows and name HB01-HB36. (Rule: step 4 of `manifest/heldout-lock-procedure.md`.)

## Read and accepted, not rejected
- Material fit (my own heuristic, independent of S2b's table): 27 flags in the first pass, all read: 23 were my heuristic taking the place "the mill" for the verb "mill" (fixed in the check, now 4 flags); the 4 left (HW33 "a wall of stone", HW34, HW47, HA10, HB21, HB33 owe/build rows) are fitting. No row like "bakes the soup from wool" was found.
- Concept names of the expected meanings against `docs/mcl-legend.tsv` (all 594): every `Ev X` name is in the legend except in 12 handwritten rows (Return, Contrast, Finish, Forbid, Maybe, Before, May, Keep, More, Money, Can: HW08, HW22, HW34, HW39, HW58, HW59, HW60, HW62, HW66, HB36): these are the author's reading in the kit notation, as the kit's own Contrast; accepted, but a data-gap or kit-stale cause is expected for them.
- Read by hand: all 27 flagged rows, a seeded sample of 12 generated rows, every third of the 111 ambiguity rows (37) and the first 40 handwritten ambiguity rows. NOT read: the other roughly 190 of the 255 rows on the manual list; the claim "read the rows it lists" is therefore only partly met (roughly 110 of 255).

## Observation for the lead (not a reject)
All **60 generated** real-ambiguity rows are one construction (`fight with X`: side or opponent) in Conflict; the other 51 ambiguity rows are handwritten and spread over all families (4-7 per family). The headline "111 across all families" is true only with the handwritten rows; the generated part adds 60 of the same case. A rate over the 111 is dominated by one pattern. Report ambiguity per family and for Conflict generated separately.
Scenario name: S2's file says "change of state during negotiation"; the audit text and my first procedure say "state change during negotiation". Same scenario; `lock_check.py` now accepts both (alias) and the procedure uses S2's wording.
Procedure numbers corrected: 594 rows (480 + 114); variants person 149, argument 80, tense 67, word order or synonym 97, context 90, real ambiguity 111 (none below 63 now); Speech 45 and Owing 44 rows (not 38 + 38).

## Final lock attempt (after READY FOR LOCK, 2026-12-20): NOT LOCKED, two defects (log lock-final-2-1, lock-final-out/lock-check.json, logs/handreview-255.txt)
lock_check.py now: 0 errors on structure, 594 rows, 114 handwritten (declaration 114), expected_roles valid JSON with act and roles on all 594 (readings for ambiguous rows). Hand review: all 255 rows read.

**R3 (blocking): expected_roles.event contradicts expected_meaning in 89 rows** (list with names: logs/event-conflict-ids.txt). Pairs: Make vs Build 27, Help vs Aid 15, Give vs Lend 12, Speak vs Talk 8, Watch vs See 8, Work vs Labour 7, Argue vs Quarrel 6, Go vs Come 3, Put vs Store 3. In 47 rows the roles event (Help, Speak, Watch, Work, Argue, Put, Return) is not a legend event at all; in the other 42 it is a legend event of another meaning (Make, Give, Go). Scorer rule: wrong event = FAIL (act); non-legend = UNVERIFIED. So an engine that reads "build" correctly as Build fails 27 rows, and 47 rows can never PASS. Fix: set expected_roles.event to the event named in expected_meaning (legend name). Role names then follow that event's signature (Aid takes theme, not patient or recipient; HW38/HW40/HW66 and others use recipient/topic).
**R4 (blocking): consequent question type swapped in 9 rows** — sentence and expected meaning disagree: G022, G142, G396, G403, G415 (sentence "what would you do", meaning AskIf(Tell/Know)); G364, G371, G383, G410 (sentence "would anyone notice / would you tell me", meaning AskWh(Do)). Fix the meaning or the sentence.
Not blocking, noted: G160/G166/G381-style rows write "Later, You find..." with a capital You inside the sentence; G410 "If Tom watches flour" and G371 "If John argues in the forest" are odd, and flagged by the author's natural column only if set; all 60+ real-ambiguity Conflict rows are one "fight with X" pattern (A=side, B=opponent); 144 rows name fewer roles than the event signature requires (the sentence gives no recipient, source, goal or patient) — accepted, the scorer checks only listed roles; HW34/HW47/HA10/HB33 flagged by the material heuristic and read: fine.

### Decisions on lanes/S2/roles-objections.md (S4, owner of mclread.py)
1 Roles without MCL name (manner, companion, origin, addressee, modality, condition): ACCEPT. Rows stay in the set; the scorer's UNVERIFIED (data-gap) is the correct outcome and they count in the judged denominator as data-gap. mclread.py is not extended (interface stable).
2 Repair is not an act; use Correct; Contrast as Assert plus a second event; Says and If are operators: ACCEPT; the engine's Act names are the reference (mclread.ACTS).
3 Anaphora identity not checked: ACCEPT as UNVERIFIED for shared_referents; report it as "identity not checked", never PASS for identity.
4 Fillers checked by type only: ACCEPT, state it in the final report as a weaker check.
5 Absent tense read as present: ACCEPT as an assumption, named in the report; engine default not confirmed by S4.
6 HW66: fixed by S2b (now a question), ACCEPT.
7 HW24/HW46 variant "real ambiguity" with one reading: they were changed to one-reading questions; they stay in the real-ambiguity count only if S2b relabels the variant; S4 asks that the variant be "word order or synonym" or "context" (counts per variant stay above 63? real ambiguity currently 111).
8 opponent->patient mapping through the legend: ACCEPT.

## READY FOR LOCK 2 (S4 re-run, lock-final-3-1): R3 and R4 FIXED, R5 FOUND, NOT LOCKED
lock_check.py (own event rule and consequent rule now inside the tool): 0 errors, 594 rows, 114 handwritten. Drift read against lanes/S2/inputs-before-r3r4.bak: sentences unchanged (0), expected_meaning changed in 10 rows (9 consequent type fixes, HW08 Return -> Give: "Return" is no legend event, Give is the nearest; weaker check, accepted), expected_roles changed in 259 rows: event 256, act 5, consequent 5; role fillers changed in 0 rows.
**R5 (blocking, 35 rows): role names outside the legend signature of the row's event** (list: logs/role-name-conflicts.txt): Aid with "patient" (15; legend Aid = agent recipient [topic]), See with "patient" (3; legend See = agent theme|topic), Go with "recipient" (5; Go has goal), Come with "recipient" (4), plus one each HW43 Come topic, HW65 Ask theme, HW21 Hear source, HW55/HW57 Be topic, HW03/HW49 Pay theme, HW66 Sell topic. The scorer checks a role by name in the observed event, so an engine that reads Aid(recipient=Tom) correctly FAILs "role missing" on 15 rows. Fix: rename to the signature role (Aid patient->recipient; See patient->theme; Go/Come recipient->goal), or drop the role from expected_roles for HW rows where the legend has none.
Not blocking: Fight "opponent" (60 rows, ambiguity rows: readings not compared).
