# V4a: long runs of the town tests are shared; the slow tier

- Shared runs (OnceLock, plain data): `minds/inputs/tests.rs` (ten-day contexts, the three-day rule runs of seeds 1 to 3), `motive/message_claim.rs` (ten days of candidates).
- `slow::`: tests that tick a whole town for more than a day or took over 10 processor seconds. Quick siblings `*_short` where the property shows on a short run.
- No quick sibling: `a_shortage_is_felt...`, `affect_off_is_the_code...`, `pin::present_behaviour...`, `hostility_does_not_run_away...`, `the_need_is_the_work_and_its_price...`, `attentive_host_doubts...`.
- Clock-only tests that pass a day without ticking the town that long (flour fixtures, boards, timeline) stay quick: each under 10 s.
- Seconds of all tests, summed (wall, 4 threads, shared machine): quick 2033 (1970 tests) to 873 (1966); slow 5058 (12) to 5753 (49). `pin_said::slow` alone is about 1200.
- Failures are those of the base, same messages; golden tests need `CARGO_MANIFEST_DIR` when the binary is run by hand.
- Left: the two `motive::tests::murmur::slow` tests each repeat a six-day warm-up (a `Fix` is not plain data).
- Moved names (37): `slow::` now stands before the test name. attention::town_tests (2); context::tests (reordering_changes_no_fingerprint); hear::tests::taking_up (a_fact_told...); listening::tests (attentive_host...); minds::inputs::tests (all 8); minds::tests (all 8 runs of two days and more: a_frightened, affect_off, affect_on_is, affect_on_starts, learning_runs, net_changes, rules_config, zero_net).
- Also: motive::tests::organic (a_resident_who_avoids, a_shortage); ...registry (the_registry_gives); ...registry::extension (an_empty_rule, ranking_ties, the_new_entries); pin (present_behaviour); purse::tests (a_wage, the_ledger); reply::said_tests (to_is_the_facing); speech::tests::trade_words (a_resident_knows); ...unknown_thing (a_thing_nobody); player_facts::tests::guards (the_need); tests (hostility, people_form, the_same_seed).
