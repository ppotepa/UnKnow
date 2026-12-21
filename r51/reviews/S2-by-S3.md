# S2 review by S3 (R5.1, HEAD aceeee20, lane S2: answers, reply, speech/**, motive, idiolect, player_facts, pin_said, basis, features, weigh)

Static only; nothing compiled. I read the whole S2 diff (47a7e172..HEAD) and checked each referenced symbol, signature, field and visibility in the source. I found 1 wrong test (it will fail) and no compile errors. The rest is weak tests and unwired code. There are no new `#[ignore]`s, no file over 600 lines, no float, clock or hash-map use, no changed goldens, and no docs edited by workers. `pin_said` is untouched.

## Findings

1. `crates/town/src/speech/tests/variant_domains.rs:48` — **WRONG** (the test will fail). `price` is `Cost` + `Np::Bare(Concept::Bread)`, and `lingua::english::Variation::item_varies` is true only for `Concept::Wood` (lingua/english/realize.rs:72-77). So `Chat::vary` leaves `lv.item` `None` and `assert!(lv.item.is_some_and(...))` fails. Fix: use `Concept::Wood` (the second test already uses "timber").
2. `variant_domains.rs:55` — WEAK. `chosen += 1; assert_eq!(chosen, 2)` always passes and checks nothing. Fix: drop it, or count the `is_some()` results.
3. `reply/accounting.rs:283` `Arrival::outstanding` — WEAK. Only `accounting_tests.rs` calls it, and `turn_talk::resumed_lines` and `aftermath` do not. S2.3 reports F200/F201 as "PATCHED: resume only unarrived required parts", but nothing in production resumes through it, so the O03.05 control is not served. Fix: call it where the rest of a turn is resumed, or report it as unwired.
4. `speech/learning_order_tests.rs:225-241` (F220) — WEAK. The 11-minute arm may pass because the talk or guess lapsed first, not because of `GUESS_WINDOW`: the conv/guess expiry is not shown to outlast 10 min, and `guesses==0` is asserted after the wait. Fix: pin 599, 600 and 601 seconds with the talk kept alive, and assert the guess still stands before the late "Yes.".
5. `speech/long_line_tests.rs:215-231` (F221) — WEAK. The `for p in pending…` loop is vacuous if no pending is kept. `sales == 0` and "no Applied deed" have no control showing that the unpadded `Sell me bread.` does sell or apply a deed. As written, the test could pass on a clipping reader. Fix: add the control (`padded_order(0)` gives `sales >= 1` or an applied deed) before the padded arm.
6. `long_line_tests.rs:280` (`the_lab_keeps_why…`) — WEAK. `(why == Bound) == opens.is_empty()` holds whatever the verdict, so it never pins that "Bread." binds. Fix: assert `why == BindWhy::Bound` (or name the expected guard).
7. `speech/tests/memory.rs:1233` (`ended`) — STYLE/WEAK. `m.msg.spell().contains("Ev BreakPromise")` is a string match on a typed message. Fix: match `m.msg.nodes` for `Node::Ev { concept == Concept::BreakPromise.mcl() }`. Also unverified statically: that the memory record for a broken promise is `Kind::Deed` for the promisee (records.rs:252 is plausible).
8. `speech/tests/partial_path.rs:1233` (Lend arm) — WEAK. The test now says the line a second time from hand to hand before asserting `made`, so the case was changed to match the code. This is defensible (S2.6 explains it), but the original expectation that the whole line makes the loan is dropped. Fix: S1/lead should confirm that `borrow` asking the borrower to come is the intended contract. Otherwise make the loan on the first line.
9. `player_facts/recall_tests.rs:581` (`a_former_trade_leaves…`) — WEAK. The `for said in former` loop runs zero times, so the "held smith stays" half is trivially true. The only real check is `former.is_empty()`, which does fail on the old code. Fix: drop the dead loop, or assert on the state after keeping both facts with the baker as an explicit `Said`.
10. `idiolect.rs:241-243` (F171) — WEAK. `in_mood(sa,&CALM)==sa` and `in_mood(a,&CALM)==a` are identities of the `brevity==0` early return. "Calm restores" is not tested: `sa` is already short. Also `voice(sa)!=voice(sb)` follows from the line above it. Fix: keep the shortening assertions and drop the other two, or compare `in_mood(a,&CALM)` to a stored base.
11. `weigh/tests.rs:1455` (F255) — WEAK. The test calls pure functions twice and compares, so it cannot fail unless there is interior state, and no diagnostics switch exists to compare. Accepted as the author's own admission. Fix: none, or drop it.
12. `basis.rs:166-187` and `features.rs:199-211` — WEAK. These restate the implementation. In `features.rs`, the last loop (`parse(name)` sets exactly one switch) duplicates the existing test at features.rs:186. The Debug-string `contains("true")` is also fragile if a field name ever contains "true" or "false". Fix: none required, or compare `Organic` values instead of Debug text.
13. `speech/interpret/exchange.rs:20-27` (aceeee20) — WEAK. This is a behaviour change with no test of its own. Any `Anchor::Words`, not only a clarification, now keeps the open quote alive, so "I'll take it." after unrelated small talk can sell. It is bounded only by `c.open.contains(&q)`. Fix: add a test for the clarification arm plus a control where a non-clarification `Words` anchor does not revive the quote. Check the quote's own expiry.
14. `speech/turn_talk.rs:177-179` — STYLE/risk. This changes the production resume path (a kept price or count of stock the resident no longer holds is dropped) and may move recorded hashes in a running scenario. The lead should run `-Full` before merging.
15. `answers/tasks/paid_tests.rs:63` — risk. `Chain::new` returns `None` if the town has no leader. The test relies on `expect("a town with a leader")` for seed 1, size 44, 16 people. That is plausible but unproven statically.

## Compile-risk checks that passed

I verified these symbols exist with the right signatures, visibility and import paths:
- **talk.rs and Say:** `unsure`, the `Say` builders, `Certainty::Think/Guess` and `Quality::Sure`.
- **player_facts:** `Content::new`, the `Frame` fields, `Reading`, `Utterance`, `Tense`, `Modality::None`, `is_none_or` (rustc 1.99), `PlayerFacts::keep/of/held_at/superseded_name`, and the `Kind` variants including `Age`, `Kin` and `Like`.
- **motive tests:** `scores_order`, `cand`, `ranked(&[..],&[..])` (a local helper), `turn_of`, `Turn`, `Decision`, `Pick`, `Passed`, `Fate`, `TRACE_KEEP`, `AGE_STEP`, `AGE_MAX`, `cooldown_of`, the private `Motives` fields (`last_said`, `by_motive`, `last_answer`, `trace`), `Motives::blocked/said/asked`, `Tally.refused/lines`, `Pending::Voice`, `take_pending`, `resident_stands`, `Life::hash`, and `Fix::run`.
- **speech tests:** `Lab: Default` with the new `binds` field, `BindTrace: Copy`, the `Pending` fields `line/because/heard/dialogue/understood/work`, `Open::of`, `Resumed::Answered`, `Form::Nominal(Concept)`, and `legend::name_of` (the `Concept` type matches).
- **exchange.rs:** `Anchor::Price` has exactly 3 fields, so the new pattern without `..` compiles, and `Anchor::Words` exists.
- **Floor and variants:** the Floor API (`THREADS_MAX` re-exported through `pub use threads::*`, `Thread.rest`, `Resumed` fields, `tend_threads`), `Variants`/`Chat` calls (`note_trade_words` is `pub(super)`, `set_next_line_var`, `fresh_id`, `Chat::say`, `LineVar` fields), and the spread_cohorts `Variants` API (arithmetic checked by hand: it is consistent).
- **after_the_change.rs:** `DeedOutcome::Applied`, `Deed::Sell{..}`, `Ledger::entries/coins`, and `Fix::things/stock_of`.
- **Remaining:** the `mod` lines (`variant_domains` and `after_the_change` are in `tests/mod.rs` once each; `partial_path` and `settlement_flow` are declared via `#[path]` in `settlement.rs`) and the `accounting_tests` helpers (`part_at`, `arrival`, `id`).

## Control honesty

- **O09.05 (exchange offer survives clarification):** the claim is not served, because there is no test (finding 13).
- **O03.05 (outstanding):** the claim is not served, because the function is unwired (finding 3).
- **O08.09/10 (F221):** only half-served until finding 5's control is added.
- **O05.04 / O09.07 / O09.10 (after_the_change):** served, because the stock-kept arm is the control.
- **O10.06 / O10.09 (offer lapse):** the `offer_lapsed` unit test discriminates (price vs count, Some(0)/other/None). There is no integration test through `resumed_lines`.
- **F193 (held trade):** served, because the old code would give a non-empty `former`.
- **Group-thread full-list test:** served, because the old `push_bounded` would evict thread 1.
