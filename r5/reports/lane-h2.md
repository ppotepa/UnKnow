
## B01B-overhear

ID: B01B-overhear · STATUS: PATCHED_PENDING_VALIDATION (hypothesis holds: `keep` read only `readings.first()`, overhear.rs:272 before, normalised once with `hear::normalise` at :276; sole caller speech/route.rs:223).
Files: crates/town/src/overhear.rs (keep; new private `clause_claim`; import `Reading`), crates/town/src/overhear/tests.rs (4 tests appended). No new files. Diff: diffs/H2-B01B-overhear.patch.
Tests (not run; no cargo):
- a_shortage_said_in_the_second_sentence_of_an_overheard_line_is_kept: fails old (first reading "I am well" only).
- the_shortage_is_kept_whichever_sentence_of_the_line_it_is_in: fails old on the "I am well. I have no bread." order.
- a_question_as_a_clause_asserts_nothing_...: fails old on "Do you have bread? I have no bread." (question first is refused, whole line lost). The other order passes old (guard).
- the_same_claim_said_twice_...: passes old (guard).
Deviations: `keep` keeps its signature and returns the first kept claim; other clauses' claims go to `Log::hold` (drained by `take_waiting`, used in life_chat.rs). Interface change needed for full return: route.rs should take a multi-claim function (outside allowlist).
Golden/hash: single-clause unchanged; multi-clause lines with overhear on will move hashes.
Organic: yes (typed sentences, no string tests).
Risks: uncompiled; tests assume "I am well" reads clear; dedup assumes Claim equality.
