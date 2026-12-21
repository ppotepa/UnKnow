# F-W (wave 6): owner rule applied: no cargo after the first chain run; fixes read from logs, all PATCHED_PENDING_VALIDATION

**Fixed**
- chain delivery x8 + participants x5 (refused-wage precondition; failed since R4 final too): fixed-test. `refused_wage` empties the stores, but the leader's tax (raised while Food stood low) is collected first on the morning and refills them, so the wage was paid. `chain/tests/delivery.rs` lifts `leader.tax` for that morning. Hypothesis from reading, not run.
- `a_partial_move_is_recorded…`: fixed-code. `chain.rs run_errands` made a new errand for a task already in `done` and still Taken (3 tries instead of 1). Now skipped. No change to full runs (`day` drains `done` first). organic: yes.
- `chain::path` x2: fixed-test. `Sim` starts on day 60; the tests used day 1 to 4 (u32 underflow). Times now `at(day, hours)` from `sim::START_DAY`.
- g7_tests x7: fixed-test. Default arm profile `dev-talk` has narrow hearing, so "I have no bread." is refused as `concept` (predicted `stock`). Default is now `dev-talk+wide-memory` (`trial.rs` ADMITTING); the plain profile stays in the profile test.

**GOLDEN-MOVE (not re-recorded)**
- the_committed_reports_match: S020 now has a `source` Town role (movement roles); 3 lexicon entries (surname, mother, sister concepts).
- pin_heard reading table: same source node (4 to 5). Intended.
- pin_said corpus/run, full_is_pinned (lines 987 to 1177), live x2, qa digests, speeds, pre_steal fixture (events 78 to 92): mostly intended (silence becomes clarify, variants, idioms hashed). Lines "See you later!", "Are you sure?", "Yes.", "You're right." fell from Farewell/Accept to Clarify: reading regression, F-L.

**needs-other-lane**
- said_record test (`said_record.rs:225`, F-S): `second` equals `part` (both `to: Some(2)`), so reversing changes nothing. Make `second` `to: Some(3)`.
- a_favour_is_not_refused (lost "What is a favour?"), talk_tests, organic_tests, side::say, of_tests, cuts x2 (no reply), line "Hello 🙂": speech; passed at R4 final; F-L/F-S.
