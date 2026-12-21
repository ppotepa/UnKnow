# S4 cards (Causal proof and replay). Inspect first; edit only for a demonstrated gap.

## S4 investigations (handoff §3)
1. PRIORITY GAP. crates/app-headless/src/dialogs/g7_tests.rs:337 (shipping profile test, in `mod slow`) rejects only Pair::Lost; g7_tests/oracle.rs:96 pair classifier also permits Masked and Eligible{differs:false}. Keep the admission test and add a separate positive effect test beside one_report_changes_one_decision (g7_tests.rs:215). Never force a masked seed to differ.
2. Reuse trial::run (g7_tests/trial.rs:465). Predeclare seeds 1, 2 and 3-20. Freeze eligibility before the intervention. Actual full population, AsBuilt office, identical hashes, time, target, location. Compare NoBread against Silence and positive stock (Bread), then office-off, distant and measured controls. Require at least one matched eligible positive differing decision against both controls. Report every eligible miss and all lost/masked cases. Zero eligible pairs never proves success.
3. Follow admitted claim -> cause::select -> cause::decide -> actual order -> goods moved -> ledger -> receipt -> next-day answer. Observe 05:59 to 06:01 by steps and jump. Partial delivery, retry while underfunded, payment after replenishment, task expiry, leadership change, loading before settlement. Exact deltas by owner; no duplicate move or payment. Ask issuer, worker, successor and outsider individually. Ordinary typed relay through a resident; native editor parity. Injected claims are diagnostic only.

## Cards
F003 crates/app-game/src/side/say/tests.rs:469 beside_the_one_the_leader_told — Typed T, X and Z, Enter once, cancellation and repeated keys in the live editor. Compare delivery with headless.
F004 crates/app-headless/src/chatlab/session/tests/mod.rs:9 parity — Register parity coverage exactly once. Confirm test discovery in the application binary.
F005 crates/app-headless/src/chatlab/session/tests/parity.rs:13 a_line_said_in_a_session_and_in_the_scripted_lab_reaches_the_resident_and_is_answered_the_same_way — Replay the same utterance, profile, target, ticks through chat and dialogs. Explain the first divergence.
F006 crates/app-headless/src/dialogs/g7_tests.rs:337 the_shipping_profile_reads — Full-profile positive causal pair, positive-stock control, office-off and distance controls. See S4 #1.
F007 crates/app-headless/src/dialogs/g7_tests/delta.rs:12 Delta — Compare old and new claims by key, incl. replacement, removal and unchanged known claims. Never infer admission from length.
F008 crates/app-headless/src/dialogs/g7_tests/oracle.rs:96 pair — Check actual cause and task delta, incl. an eligible pair with no effect. Measured and recovered arms stay masked.
F009 crates/app-headless/src/dialogs/g7_tests/row.rs:29 absent — Log first lost transition per listener. Absent receipt is absent, never a successful string marker.
F010 crates/app-headless/src/dialogs/g7_tests/trial.rs:465 run — Freeze positions, time, world size, office and flags before each intervention. Exclude prior-day tasks from morning counts.
F011 crates/app-headless/src/dialogs/organic.rs:438 three_intents_generate_and_play_the_same_twice — Normal player speech reaches the same route as test speech. Distinguish scripted state setup from player acts.
F012 crates/app-headless/src/pairs.rs:400 the_same_seed_gives_the_same_file — Two arms with identical opportunity windows. Separate diagnosis from earned positive evidence.
F013 crates/app-headless/src/save/tests/cuts.rs:19 Play — Resume before and after the targeted discontinuity. Compare next input, effects and digest to uninterrupted play.
F014 crates/app-headless/src/save/tests/mod.rs:12 cuts — Verify both cuts and spread test modules are collected in the real target.
F015 crates/app-headless/src/save/tests/resume_equals.rs:211 a_save_cut_before_and_after_a_promise_settles_resumes_to_the_uninterrupted_run — Identical command tails after resume, incl. timer boundaries and outstanding debt.
F016 crates/app-headless/src/save/tests/spread.rs:14 organic_options — Save after learning but before reuse. Provenance, active preference and unseen residents on recovery.
F017 crates/app-headless/src/verify/tests.rs:235 a_recorded_run_with_speech_verifies — Reject wrong data and damaged saves without a partial restore. Preserve supported historical layouts.
F018 crates/app-headless/tests/profile.rs:50 full_is_pinned_deterministic_and_the_books_balance — Assert effective flags per profile before comparing behavior. Separate profile changes from parser regressions.
F146 crates/town/src/answers/tasks.rs:214 paid — Query issued, pending, partial, unpaid and paid statuses from participant evidence only.
F148 crates/town/src/chain.rs:346 day — Trace day boundaries once at 06:00, stepwise and jump advances with the same claim.
F149 crates/town/src/chain/cause.rs:123 select — Selected cause and decision asserted separately. Measured evidence outranks hearsay; existing tasks prevent duplicate orders.
F150 crates/town/src/chain/delivery.rs:33 Delivery — Decrement actual moved units, respect reserve per site. Partial delivery closes only the moved quantity.
F151 crates/town/src/chain/receipt.rs:20 Issue — Participant receipt only after ledger success. Preserve issuer and payee under retry.
F152 crates/town/src/chain/shortage.rs:40 same_ent — Credibility 49 vs 50, exactly three days vs one second older, mismatched retractions.
F153 crates/town/src/chain/tests.rs:1 bounds — Register all chain regressions exactly once. Direct fixtures separate from typed evidence.
F154 crates/town/src/chain/tests/bounds.rs:7 the_oldest_records_go_first_and_the_newest_keep_their_order — Alarm zero, no surplus, expired evidence and exact confidence thresholds.
F155 crates/town/src/chain/tests/causes.rs:9 pop — Measured, told, no-report and recovery branches. Assert the reason before counting tasks.
F156 crates/town/src/chain/tests/delivery.rs:25 put_grain — Replay delayed wages twice, compare net goods and money, one completed transfer.
F157 crates/town/src/chain/tests/located.rs:18 stock — Two locations and unrelated stock. A correction at site B cannot erase site A.
F158 crates/town/src/chain/tests/participants.rs:17 DAY0 — Ask worker, issuer, successor and outsider about the same task after a leadership change.
F159 crates/town/src/chain/tests/path.rs:191 at — Follow the stage of first loss from normal reading to task. Injected evidence not counted as typed.
F160 crates/town/src/chain/tests/told.rs:129 chain_day — Positive and negative reports with identical teller, profile, time and position.
F172 crates/town/src/ledger.rs:448 reconcile — Reconcile actual item and coin changes against receipt and account IDs after retries.
F173 crates/town/src/living/transfer.rs:17 transfer_goods — Reserve, split stacks and empty target. No half-debit on failed transfer.
F253 crates/town/src/treasury.rs:79 day — Retry unpaid wages only while valid. Do not replay an already closed delivery.
F256 crates/worldgraph/src/data.rs:138 lines — Stable pack IDs; rebuild data identity after an intentional data change.
F257 crates/worldgraph/tests/fresh_pack.rs:11 CONCEPTS — Temporary valid and invalid profession and goods packs. Independent wording; no invented ownership.
F301 world/packs/core/en/hints-1.txt:1 — New hint mappings vs exact concept IDs and ambiguous names.
F302 world/packs/core/en/hints-2.txt:1 porridge — Cross-check hints spanning both files for duplicate or incompatible concept keys.
F303 world/packs/core/en/meanings-1.txt:1 — New lexical meanings vs legend and actual data digest. Preserve existing ordinals.
F304 world/packs/core/en/meanings-2.txt:1 # --- item — Secondary senses for collisions and listener knowledge. Verify the disabled pack control.
