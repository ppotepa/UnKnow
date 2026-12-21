# S3 + S5 review by S4 (R5.1, HEAD aceeee20) - static, nothing compiled or run

Read-only. Scope: crates/know (chain_tests), town floor/hear/episodes/memory/overhear/repertoire/variants/minds/idiolect, speech tests (group_threads, memory, variant_domains, spread_cohorts, testimony, learning_order), scripts/*.py|ps1.
Result: no COMPILE finding. I read each referenced symbol against its definition (signatures, field types, visibility, derives, mod lines). 6 WEAK, 1 STYLE, 0 WRONG. Rule checks: no file over 600 lines, no new `#[ignore]`, no deleted tests, no golden or doc edits by workers, no floats, hash maps or clock in core. Scripts: `compile()` on every scripts/**/*.py is clean (no bytecode written); the PowerShell parser is clean on scripts/*.ps1; an AST check found no missing `from X import Y` or `module.attr` among local script modules. Not run: any test or gate.

## Findings
- speech/tests/spread_cohorts.rs:398 `arms` (WEAK, control honesty O12.03/07/08/10): `opportunities` is `hear_form`'s return, which is true only when the line was understood. The "lost-word twin" is therefore Unmeasured, not "reached but not understood". Opportunity and understanding are the same number, so the report's "opportunities vs understanding" claim is not discriminated. Fix: count a reached listener as an opportunity apart from `understood`.
- repertoire/dispute_tests.rs:23 and :35 (WEAK): `told_hash` is taken on the empty repertoire before any teaching. `assert_ne!(hash_of(1,&told), told_hash)` passes for any non-empty state and does not show the dispute is hashed. Fix: take the hash after the first `teach` and compare it after the dispute.
- episodes/tests.rs:103 (WEAK): per-pair recall and the day edge were already true on the old code (the report says so). Variables `ends_you` and `ends_other` are misleading, since `settle` ends a talk at its last turn (100 and day/2+100), not at that argument (STYLE).
- overhear/tests.rs:454 (WEAK, old-code passes): `d` is never in `near` on the first line, and the second line is a question that keeps nothing for anyone. It passes with no late-joiner mechanism. Fix: make `d` hear the first line from a position where it could, then check it holds nothing.
- speech/learning_order_tests.rs:229 (WEAK): at 11 minutes the talk or guess may lapse for another reason, so `(0,0)` can hold without the window (the report admits the risk). Fix: assert the guess still stands just before the window ends, or that the talk is open at the late yes.
- speech/tests/memory.rs:536 (`ended`) and memory/layout_tests.rs:~88 (WEAK): `msg.spell().contains("Ev BreakPromise")` and `contains("En P..")` match on text where typed `Node::Ev` or `concept` fields exist. layout_tests also asserts typed roles, so only the memory.rs one is the sole check. Fix: match `Node::Ev { concept, .. }` against the legend concept.
- floor/permit.rs:~92 (WEAK): `Member.last` is also set for the addressee of a line (floor.rs:480), so a line addressed to a waiter ends its wait and logs a fresh deferral. The comment says "a line said since". Behaviour is defensible but is not what the comment or test states. Fix: say "spoken or spoken to" in the comment, or use a speaker-only stamp.

## Unverified by reading (risk, not defects)
- know/chain_tests.rs: the exact `Heard::Doubted` vs `Refuted` outcome in test 4 (teller D never holds y), and `Refuted{liar:A}` in test 3, rest on the telling rules; I did not trace them.
- overhear/loss_tests.rs: "I have ... bread." may expose the real `variants()` "something" fill-in (the worker says so); it can fail for a true reason.
- hidden_tests and layout_tests need the world to give people[0] and 16 people; same set-up as existing tests.

## Controls
Served and discriminating: O10.05/06/07 (floor deferral, thread eviction, dyads - fail on old code), O06.02/06/07/09 chain tests (typed, run only by reading), O02.10 matrix by S5.4 (not run). Not discriminating: O12 opportunity vs understanding (above), O11.09 dispute hash (above).
