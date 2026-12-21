# F-B · HEAD aceeee20 (static, nothing compiled)
Files: plan/standing_tests.rs, english/tests/gameplay_sentences.rs, english/turns/partial_tests.rs, english/limit_tests.rs, grammar/src/tests/budget_edges.rs, NEW english/analyze/sum_form_tests.rs.
Mod line needed (lead): in english/analyze.rs add `#[cfg(test)] mod sum_form_tests;`.
| # | Status |
|---|---|
| 1 | done: `only().is_none_or(|t| t.validate().is_err())` (a lone malformed turn stands, and is invalid) |
| 2 | done: 4 ignored tests deleted; loose act matches tightened (Request, Promise x3, Exclaim, Request). Tightened values are read from b2c1/coverage rows, unrun. Open reader gaps (dropped): "Twenty, and we have a deal." (keeper line), "Would you trade a knife for the coat?" (no swap concept), "Three sacks from the mill. I'll pay you twelve coins." (keeper line), "How long will it take?" (no duration question) |
| 3 | done: second question "who zorbs it", len()==1 and Conversion gap asserted unconditionally; unrun, "zorbs" assumed unread |
| 4 | done: sort before dedup; an unfired line must read as at full budget, and "Do you have bread?" must be cut |
| 5 | NOT mine, REAL DEFECT: lexicon.rs:142 alt sunset/dusk makes general/tests.rs `no_word_is_written_twice_or_repeats_the_lexicon` fail ("sunset is in lexicon.rs"; nouns_b.rs:255,257 already own them). Fix: add "sunset","dusk" to EXEMPT in english/general.rs:49 (size 5->7) or drop the alt. counter_p4 unrun. |
| 6 | done: sum_form_tests.rs (bare sum vs goods vs coins) |
| 10 | done: zero-budget counters asserted per cause from Meter::charge (old `peak_items==0` was wrong for EdgeVisits); depth thresholds explained; forward refs and equal items checked in code |
