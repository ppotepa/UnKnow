# H3 static check of R5.1 guessed expectations (HEAD d884b684)

Read-only. No cargo, no tests, nothing committed, no repo file edited. Sources: the five test files; `crates/lingua/src/plan/turn.rs`, `english/turns/links.rs`, `english/analyze/{clauses,noun_phrases,social,sentences}.rs`, `english/b2c1.rs`, `english/coverage.rs`, `english/general/nouns_b.rs`, `english/mod.rs`, `grammar/src/chart/meter.rs`, `chart.rs`, `chart/alternatives.rs`. Not read: `grammar/src/chart/expect.rs`, `grammar/src/lib.rs` (SearchBudget::DEFAULT), the composition parser, `Engine.analyze` internals beyond the paths cited.

## (1) `crates/lingua/src/english/tests/gameplay_sentences.rs`

| Line | Sentence | Expected in test | Verdict | Evidence |
|---|---|---|---|---|
| 41-46 | Hi, do you have any spears? | AskIf; Have; agent Addressee; thing Spear | UNDECIDABLE | No row traced. |
| 50-56 | Can I see them? (topic Spear) | Request; See; agent Speaker | UNDECIDABLE | Comment cites a "knife" row; not found in b2c1.rs. Thing assert is a disjunction, so weak. |
| 60-65 | What if I buy two? | AskWh(HowMuch); Cost; qty 2; thing Spear | CONFIRMED (code path) | clauses.rs:307-328 `what_if_buy`: qty from `np.qty`, bare NP resolves to topic via `resolve_it`. Needs `np()` to give qty 2 for bare "two". |
| 69-75 | I'll give you eighteen. | Promise; Give; Speaker→Addressee; coins 18 | UNDECIDABLE | Coins 18 and "I'll" → Promise agree with sentences.rs:76 and coverage.rs:311; roles not traced. |
| 79-81 | Fine. | Accept | CONFIRMED | social.rs:246 maps "fine" to `bare(Act::Accept)`. |
| 85-90 | How much for the bread? | AskWh(HowMuch); Cost; Bread | CONFIRMED | b2c1.rs:177 row "ask-price": AskWh(HowMuch), Cost. |
| 94-99 | I'll take three loaves. | Promise; Take; Speaker; qty 3; Bread | UNDECIDABLE | Promise agrees with coverage.rs:311 ("I'll take it" reads Promise, a known gap). But b2c1.rs:183 expects Accept for "I'll take it.", so the two sources conflict. qty/roles not traced. |
| 103-108 | Can you do fifteen? (topic Spear) | Propose; Pay; Speaker→Addressee; coins 15; Spear | CONFIRMED | clauses.rs:289-304 `sum_form` ("can you do" → counter_number); clauses.rs:269-275 sets Pay, agent Speaker, patient Addressee, coins n. |
| 112-124 | I would like to sell this hide. | no unknown; Assert/Request/Offer; Want/Sell; Hide | UNDECIDABLE | Lenient disjunctions. `unknown.is_empty()` not traced. |
| 127-131 | Too dear. (topic Spear) | Refuse; Buy | CONFIRMED | clauses.rs:355-369 `too_dear`: "too" + "dear" as the whole line → `say(Act::Refuse)`, pred Buy, agent Speaker. |
| 134-137 | Never mind. | Exclaim | CONFIRMED | part_3.rs:346 asserts ("Never mind.", Exclaim); social.rs:76 agrees. Assumes part_3 uses the same Engine path. |
| 142-150 | Do you have any jobs for me? | no unknown; AskIf; Job/Work in thing/agent/place | UNDECIDABLE | Not traced. |
| 153-158 | Is anyone looking for help? | no unknown; AskIf; Look/Need/Want/Find | UNDECIDABLE | Not traced. |
| 161-166 | What do you need? | AskWh(What); Need; Addressee; Asked | UNDECIDABLE | Asked role is plausible (mcl Ent::Asked) but not traced. |
| 169-175 | I'll pay you twelve coins. | Promise; Pay; Speaker→Addressee; coins 12 | UNDECIDABLE | sentences.rs:76 gives the numeral-after-pay sum; act and roles not traced. |
| 178-183 | Make it fifteen. (topic Flour) | Propose; Pay; Speaker; coins 15 | CONFIRMED | clauses.rs:289-304 ("make it" → counter_number). takeup.rs:346 test agrees on Propose. |
| 186-189 | Deal. | Accept | CONFIRMED | social.rs:245 maps "deal" to Accept. |
| 192-197 | Where can I find him? | AskWh(Where); Find; Speaker; Third(0) | UNDECIDABLE | Third(0) index not traced. |
| 200-205 | How much does he pay? | AskWh(HowMuch); Pay; Third(0) | UNDECIDABLE | Not traced. |
| 208-215 | I heard Edwin needs someone at the mill. | no unknown; Heard; Need; Name("Edwin"); Mill place | UNDECIDABLE | Not traced. |
| 218-223 | I can do it. (topic Flour) | Offer; Do; Speaker | UNDECIDABLE | Not traced. |
| 226-234 | I will bring the flour before sunset. | no unknown; Promise; Bring; Speaker; Flour; Until(Today) | UNDECIDABLE (time part CONFIRMED) | noun_phrases.rs:342-347: "before" + Evening concept gives Until(Today); "sunset" is Evening (nouns_b.rs:257). Act, roles and unknown not traced. |
| 239-245 | Can you make me a spear? | Request or AskIf; Make; patient Speaker; Spear | UNDECIDABLE | Lenient act; not traced. |
| 248-254 | Come back tomorrow afternoon. | no unknown; Request; Come; Time::Tomorrow | UNDECIDABLE | noun_phrases.rs:326-334 drops only Morning/Evening/Night after Tomorrow. "afternoon" is a Day noun (nouns_b.rs:251), so it is not absorbed. Time is probably Tomorrow; unknown-empty and Request need a run. |

## (2) `crates/lingua/src/english/turns/partial_tests.rs` line 8, "Where is the mill and who zorbs it?"

UNDECIDABLE, leaning CONFIRMED on the gap path.

- Code path: links.rs:235-249. The second question has no reading (no verb "zorbs"), so `composed_part` takes the `unread` branch: the first move is non-actionable (`AskWh`/`AskIf` are not in `proposes()`, plan/turn.rs:116-120), so it keeps move 1 and records `Gap::Conversion(source)` over the second question's span. That span should start at "who" (line 8, byte `who`).
- Expected in the test: `moves.len() == 1`, kept source starts with "Where", ends at or before `who`, and a Conversion gap covers `who`. The code path supports all four.
- Risks: if Engine gives any reading for "who zorbs it?" there is no Conversion gap and the test fails; if the composition parser does not split the line into two questions, the expected gap is wrong. Not run, so UNDECIDABLE.

## (3) `crates/lingua/src/english/analyze/sum_form_tests.rs`

- "Take five loaves" with a coin sum: CONFIRMED that coins is None. `sum_form` (clauses.rs:289-304) calls `counter_number`, which returns None because "loaves" is left and `!self.end()` (clauses.rs:264-266); the cursor is restored. So "Could/Will you take five loaves?" does not become Propose.
- `qty == Some(5)` and thing Bread for those lines: UNDECIDABLE. They come from the ordinary clause path, not traced. The same construction for "I'll take three loaves" (gameplay_sentences.rs:98) is also unverified.
- Lines 21-28 ("Will you take five?", "Would you accept five?", "Can you do five?"): CONFIRMED. Propose, Pay, coins 5, agent Speaker, patient Addressee, thing Bread via `resolve_it`.
- Lines 43-45 ("Would you take five coins?"): CONFIRMED. clauses.rs:258-260 consumes "coins" and sets coins 5.

## (4) `crates/lingua/src/plan/standing_tests.rs` table (lines 44-61)

`standing()` (turn.rs:259-267) and `protects_deeds()` (turn.rs:312-317, via `only()` at turn.rs:305-309 and `Move::can_act` at turn.rs:111-113, `proposes()` at turn.rs:116-120).

| # | Row | Test standing | Computed standing | Test protects | Computed protects | Verdict |
|---|---|---|---|---|---|---|
| 1 | nothing at all | PassedOn | PassedOn | true | true (no turn) | CONFIRMED |
| 2 | declined | PassedOn | PassedOn (declined flag only) | true | true | CONFIRMED (turn.rs:247 `declined()`) |
| 3 | conversion gap alone | PassedOn | PassedOn | true | true | CONFIRMED |
| 4 | unknown word alone | Refused | Refused | true | true | CONFIRMED |
| 5 | conversion + unknown | Refused | Refused | true | true | CONFIRMED |
| 6 | conversion + cut search | Refused | Refused (truncated) | true | true | CONFIRMED |
| 7 | search limit gap alone | Refused | Refused | true | true | CONFIRMED |
| 8 | a turn that is no turn | Refused | Refused (6+ moves fail validate) | true | true (multi-move, so not `[source]` actionable) | CONFIRMED |
| 9 | one complete order (Offer, Direct, no slots) | Read | Read | false | false (`can_act` true) | CONFIRMED |
| 10 | one complete question (AskIf) | Read | Read | true | true (`can_act` false) | CONFIRMED |
| 11 | order + tie, same confidence | Read | Read | true | true (tie, `only` None) | CONFIRMED |
| 12 | order + worse (60 < 80) | Read | Read | false | false | CONFIRMED |
| 13 | order from cut search | Read | Read | true | true (truncated) | CONFIRMED |
| 14 | order + unknown word | Read | Read | true | true (gaps non-empty) | CONFIRMED |
| 15 | order + conversion gap | Read | Read | true | true | CONFIRMED |
| 16 | broken (99) beside order (80) | Read | Read | true | true (`only` = broken, multi-move) | CONFIRMED |

Row count is 16, refusal count is 5, and two rows allow a deed to be checked (rows 9 and 12): all match the asserts at lines 62, 77 and 78.

## (5) `crates/grammar/src/tests/budget_edges.rs` against `chart/meter.rs`

Meter rule (meter.rs:79-83): a budget of n allows exactly n units. The (n+1)th attempt sets the cause and halts. `Edge` is charged in `add()` (chart.rs:207-210) before `Insertion` (chart.rs:218).

- **Line 39, insertions budget 0: WRONG.** The first `add()` (chart.rs:158) charges Edge, which is allowed (count 0 → 1). Then the Insertion charge is refused (chart.rs:218). The correct work is `(insertions, edge_visits, peak_items) = (0, 1, 0)`, not `(0, 0, 0)`. The comment at lines 36-37 and "nothing was done" at line 39 are also wrong. The loop's other asserts (line 35, `edge_visits <= 1`) still hold.
- Line 40, edge-visits budget 0: CONFIRMED. The first Edge charge is refused, so edge_visits 0 and peak 0.
- Line 41, peak-items budget 0: CONFIRMED for `peak_items == 0`. The first insertion is counted (insertions becomes 1, meter.rs:83-85), then `peak()` refuses it (meter.rs:111-115). The test does not assert insertions here.
- Line 44, expectation search gives the same cause and work: UNDECIDABLE (`chart/expect.rs` not read).
- Lines 46-52, derivations budget 0: CONFIRMED. `parse_alternatives_within` only halts on chart budgets (chart.rs:99-103), so the chart is whole. The first Derivation charge is refused at alternatives.rs:159, giving cause Derivations, incomplete true, no parses, derivations 0. Insertions and edge_visits equal the chart-only run.
- Lines 57-62, enumeration continues from chart counters: CONFIRMED. Derivation charges do not touch insertions or edges. Live derivations raise peak above chart peak + 1.
- Lines 64-70, budget = chart count − 1 (limit+1 attempt): CONFIRMED. The chart's last charge is the one refused (meter.rs:79-81), so the chart halts before any enumeration and derivations is 0. Both the insertions and edge cases match.
- Lines 85-103, `allowed` from 0 to limit: CONFIRMED. At allowed == limit, all charges the enumeration makes are allowed (alternatives.rs:159 is the only charge and it fires once per path), so incomplete is false. At allowed < limit, one charge is refused, so incomplete is true with cause Derivations. Subset and determinism asserts follow from the same order.
- Line 88, tied(3) gives 9 parses and complete: CONFIRMED (3×3 distinct derivations; the 64 cap is not reached).
- Lines 108-110, tied(9) gives 64 parses with cause Alternatives: UNDECIDABLE. The 64 cap is reached (alternatives.rs:154-158, 89-92) only if `SearchBudget::DEFAULT.derivations` is above 65 units. lib.rs:165 not read.

Not checked: lines 120-152 (depth-limit expectations, 64 rules and 66 tokens) and 171-186 (packing), which are outside the stop-reason question.

## Summary

- (1) 24 sentence rows: 8 CONFIRMED (What if I buy two, Fine, How much for the bread, Can you do fifteen, Too dear, Never mind, Make it fifteen, Deal), none WRONG, 16 UNDECIDABLE (the time part of "before sunset" is CONFIRMED inside its row).
- (2) UNDECIDABLE, leaning CONFIRMED.
- (3) coins None CONFIRMED; qty/Bread UNDECIDABLE.
- (4) 16/16 CONFIRMED.
- (5) 1 WRONG (line 39); 2 UNDECIDABLE (line 44, line 110).
