# Id-to-gate map (S4 proposal; `manifest/criteria.json` sha256 6b647f07… is untouched). Implemented in `lanes/S4/tools/gates.py` (`T_GATE`, `PREFIX`); a record's own `gate` field overrides it.

| ids | gate | reason |
|---|---|---|
| S01-S12, B01-B13, C01-C12, W01 W02 W10a-d W12 W12b W17 W18a/b, X12-X15 | G3 Procedurality | language cases: reading of one line or a short dialogue into a meaning (criteria: drive class chat lab, owners S2/S3) |
| M01-M10 | G8 Effects | ledger, loan, rejected and disputed outcomes: effects and their authorisation (S1 contexts) |
| T01-T07, T09-T16 | G3 | readings of typed lines: question, negation, tense, price, tie, scope, quote (audit 12.3 "language") |
| T08, T20, T21 | G8 | promise receipt, one commit and replay, queued to rejected: effect timing and double execution |
| T17, T18, T22 | G5 Metadata | method needs, hypothetical sale basis, profession versus visit: facts that come from data classes |
| T19 | G6 Brains | knowledge of owner, witness, outsider: isolation of knowledge |
| T23 | G4 Extensibility | metadata-only extension without a new Rust branch |
| T24 | G1 Measurement | the exam's own detection test |
| H*/HW/HA/HB/G### held-out ids, CONV-/SESS- | G3 | procedural set and sessions (set field `heldout`, family field, group known/new) |
| EXT-n, EXT-n-revert | G4 | the six extensions and their controlled revert |
| MD-* | G5 | classification of declared constructions (class A/B/C) |
| MIND-* | G6 | confirmed influence of a mind on a choice, per situation |
| OV-*, OV-N* (negative control) | G7 | typed line to collective decision paths and negative controls |
| EFF-* | G8 | campaign-wide checks for unauthorised operation, double execution, false confirmation, leak |
| MIG-* | G9 | production calls of the old path and the copy test after blocking it |
| OP-* | G2 Operation | project gate, deterministic replay, client conversation |
| MUT-*, MPC-* | G1 | mutations and positive controls of the exam |

Count rules added (criteria.json machine fields, applied in gates.py): **G4** PASS needs EXT-1..6 and EXT-1..6-revert all PASS (a judged failure is FAIL, fewer records is PARTIAL); **G6** needs three distinct `situation` values among PASS `MIND-*` records, any `leak` tag is FAIL, all measured with fewer than three is FAIL; **G7** needs two distinct `situation` values among PASS causal `OV-*` records, one also `effect_and_return`, and every `negative_control` record PASS. All gates also keep the generic rules (evidence rules of 12.2, 10% guard, critical errors). T-cases assigned to a gate stay in that gate's planned set, so a gate is capped at PARTIAL until its T-cases are measured.
Known weakness of the map: T17/T18/T22 (G5) and T23 (G4) are a judgement; if the lead assigns them elsewhere only `T_GATE` changes.

# Traffic weights
`report/traffic-weights.json`: source is the S3 campaign manifest (1000 sessions, 9386 player lines counted, manifest sha256 inside the file), lines assigned to a family by first verb keyword from `languages/en/families.txt` (and hand words for Speech and Owing). 58.5% of lines are unclassified (greetings, nouns, pronoun-only lines) and are not spread over families. Weights: Speech 0.335, Exchange 0.165, Handling 0.112, Production 0.102, Owing 0.090, Perception 0.084, Movement 0.049, Transfer 0.041, Care 0.023, Conflict 0 (no campaign line has a conflict verb). Conflict has 108 held-out rows, so its weighted share is 0 by this source; the unweighted mean is reported beside it.

## Addendum 2026-12-20 (orphan ids; S4 proposal, the lead may overrule)
| ids | gate | reason |
|---|---|---|
| W10b (sub-trials W10b-kit, W10b-repo), W18a (W18a, W18a-repo) | G3 | language dialogue cases of the kit list; sub-trial ids now count under their base id |
| WINA-1..6 | informational, no gate | S2a driver ids of the first attempt with a fixed name; UNVERIFIED/harness, not planned cases |
| ablation-A0..A9 | informational, no gate | S2a profile-layer ablations: diagnostics that show which layer carries a reading; PARTIAL/no-observable; no pass condition belongs to them |
| limits-* | informational, no gate | S2a reader-size limit probes (length, candidates, pronouns); documented in lanes/S2/limits.md; not a gate condition |
| roundtrip-00..39 | G5 Metadata | a writer-reader round trip of one construction is the class-A test of a declared construction; roundtrip-aggregate is informational |
| interrupt-gap*, interrupt-queue8, neg-theft-* | G3 | interrupted-thread dialogue and negated theft statements are language cases of the procedural set |
| D1-D6, D3-run | informational, no gate | S1 diagnostics of deliberately broken packs; not counted under G4 (G4 counts EXT-n and EXT-n-revert only) |
| KM### (known-matched) | informational, no gate | comparison set for the known-minus-new gap; not scored into held-out numbers |
| CONV-/SESS- | G3 | arrive with S2b conversations and S3 sessions B/C |
| OP-tests, OP-replay, OP-client | G2 | operation records written by S4 from manifest/p0-results.md and the T24 repeat run |
Records may carry `counts_for_ref` (a reason): they are counted although their binary differs from the release ref (exam records measure the checker; extension copies; S3's bulk build whose unmodified output is byte-equal to the ref). The table lists the flag; without it the binary filter drops them.
