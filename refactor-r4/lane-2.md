## Lane 2 — Conversation: speech, answers, reply, chain (12 cards)

**2.1 A refused long line never comes back — D41**
- Write: `crates/town/src/speech/{engage,route,waiting,planning}.rs`, new `speech/long_line_tests.rs` (mod line in `speech.rs`), `answers/frames_q.rs`, plus new `answers/frames_q_tests.rs` (move the existing tests out first to make room).
- Anchors: `engage.rs:215–258`, `frames_q.rs:121–158,415`, `lingua english/turns/parts.rs:225–232`, `interpret.rs:588–595`.
- Do: when the port refused the turn (over 24 words: `Gap::Unsupported` + `truncated`), `frames_q::from_text` is not tried on the raw text. Use a private enum to tell over-limit from not-understood from search-exhausted. No second tokenizer: use the reading's flag.
- Tests: "Who bakes here?" still answered; "Who bakes here" + 22×"bread" + "?" gives no `Pending.work`, no effect, no learning; the 24-word boundary; a variant without worldgraph.

**2.2 Reach checked the way delivery hears — D42, D44**
- Write: `speech/{reach,waiting,learning}.rs`, `speech/learning_order_tests.rs`, `speech/hearing_tests.rs`, `speech/tests/settlement.rs`, new `speech/tests/partial_path.rs`. Read: `route.rs:53–94,305–335`, `delivery.rs:47–99`, `repair.rs:34–68`, `quote.rs:9–16`, `settle.rs:78–115` (edit only on proof).
- D42: one pure `reaches(speaker, addressee, mode)` in `reach.rs` that uses the same mode and topology as route and delivery. The guess check in `waiting.rs` uses it; route is not run twice.
- Tests (D42): "Fancy some bread?", the guest walks away in the same room, returns and says "yes" → `OutOfRange`, no new hypothesis, no change of commitments. Boundaries 1/2, 6/7, 12/13/14, a wall, the original hearing mode.
- D44: the real path text → Delivery → Pending → settlement with fixed seeds and ids, recording the words each NPC got. "Five bags." with the number or unit lost leaves two open roles, and when complete it gives Which. TakeMeat, Lend and Promise with a lost condition create no order, debt or promise. A control with clean consent reaches the effect. If the planner blocks, the first blocker is recorded and no rule changes.

**2.3 Language refusal reaches the NPC's answer — L41**
- Write: `crates/lingua/src/plan/{mod,listener,contract_tests}.rs`, `crates/lingua/src/english/compat.rs`, `town/src/speech/route.rs`, `speech/interpret/select.rs`, `speech/tests/language.rs`.
- Do: town calls `read_for_listener`. A declined reading carries an explicit refusal that tells "declined" from "pass to another reader", and no English analysis is glued on. The English adapter gives its analysis through `compat`. `dyn LanguagePort` stays. Nothing is read twice. List the remaining `read_listener` callers through CodeGraph. Remove the bridge test in `contract_tests.rs:149–174` only once the last caller has moved. The exact signature change goes under "interface changes" in the report.
- Tests: with the test adapter of `language.rs:335`: decline with a gap → no English effect; English still reacts; a second listener gets no leaked reading; adapter call counts; `read_direct` and `composition::parses`.

**2.4 The inn does not sell a private loaf; denial restated only when plain past — D43, D45**
- Write: `town/src/reply.rs` (only call sites), new `reply/stock_claim.rs` (mod line in `reply.rs`), new `reply/stock_claim_tests.rs`, `reply/reaction.rs`, `reply/denial_reply_tests.rs`.
- D43: a claim about the inn's stock counts only lots that `sale_lots` or visibility allows (a counter, or an open container held for sale). Contents of a closed private chest never count. Pricing still checks the concrete lot. Bystander knowledge does not change (a note for K and the brief).
- D45: `is_plain_theft_denial` also reads the frame: past simple only, with no modal, aspect or future. Cases: "I did not steal it." (restated "earlier"), "I will not steal it.", "I cannot steal it.", "I do not steal it.", a built `Content` with `Time::None` and a future frame. The case without a frame is kept.
- Tests per card filters: `s5_a_statement_of_need`, `a_private_closed_chest`, `a_quote_cannot_follow`, `denial`, `denied_theft`.

**2.5 An ambiguous product is resolved before choosing an activity — W44**
- Write: `answers/frames_q.rs`, `answers/frames_q_tests.rs`.
- Do: `act_making` (`frames_q.rs:75–109`) does not pick the first activity when the product has more than one producer. It gives a safe general answer. Explicit activities and the Who and Origin rules are kept. `bread_act` (`:378–380`) is ambiguity-aware.
- Tests: two activities with the same output and different needs, plus a third with no recipe; swapping the producers gives the same Message, SpeechPlan and words; the old test at `:554–575` no longer demands a single producer across all packs; no fixed count or requirement that comes only from order.

**2.6 The morning measures a report's age from 06:00 — S43**
- Write: `town/src/timeline.rs`, `town/src/chain.rs`, `chain/shortage.rs`, `chain/tests/path.rs`, `crates/app-game/src/tasks.rs` (call site only), `crates/app-headless/src/main.rs` (call site only). Read `kernel/src/time.rs:125–126`.
- Do: the morning entry receives the real `GameTime`. Deadlines and taxes keep `now.day()`. A future-dated claim keeps today's behaviour, with a test that documents it.
- Tests through the morning entry, not `told_shortage`: 72 h, 72 h + 1 s, the 76 h example; the logged report is told apart from the earlier task and the correction report; both time-step modes.

**2.7 G7 trial through real talk and the leader's morning — S44**
- Write: new `crates/app-headless/src/dialogs/g7_tests.rs`, plus one `#[cfg(test)] mod g7_tests;` line in `dialogs/mod.rs`. Read: `dialogs/mod.rs:48–78`, `play/lab.rs:175–197,284`, `leader_run.rs:101–116`, `town/src/chain.rs:208–229`.
- Do: find the actual clerk for seeds 1 and 2. Compare "I have no bread." with "I have bread." with the leader off and calm, plus a scene out of hearing. Record the utterance id, receiver, words heard, reading status, new Held, evidence, trust, report, decision and board. Add a scene where no hunger measure masks the effect. No thresholds changed, no claims inserted by hand.

**2.8 A delivery is paid once — S45**
- Write: `town/src/chain.rs`, `chain/tests.rs` (helper), `chain/tests/delivery.rs`, `town/src/treasury.rs` and its tests.
- Do: the finished transport is kept apart from the pending payment, and only the payment is retried. If the chain state is saved or hashed, the new field goes into the current layout only (as in decision 307); this is flagged for K.
- Tests through real `Chain::day`: one refused payout, then paid → one `Event::Done`, one source decrement, one target increment, one `WHY_WAGE` payout, nothing in progress afterwards; expiry before payment; a partial delivery; unpaid errands unchanged.

**2.9 The cook's answer at a full counter — W45, answers half (after SP1)**
- Write: `answers/making.rs`.
- Do: use `Living::room_for_outputs` per recipe instead of the whole-list `NoPlace`. Today's report keeps priority. "Could" stays apart from "did". No re-simulation, no ownership change.
- Tests (pattern `living/tests.rs:305–316`): a matching stack, a foreign owner, a consumed product, only the second recipe having room; also `making.rs:239–276`.

**2.10 Finish splitting reply.rs — D46 (pure move)**
- Write: `town/src/reply.rs` and new `reply/*.rs`.
- Order: `reply/mood.rs` (mood and pace), `reply/stock.rs` (stocks and sale execution, next to 2.4's `stock_claim.rs`), `reply/work_needs.rs`, `reply/buy_from_player.rs`. Then whole neighbouring arm groups of `respond_one` go into `reply/respond/*.rs`, each arm as a function returning `Option<…>`, called in the same order. Find places by symbol (`FLOUR_NEIGHBOUR`, `sell_from_place`, `seen_of`, `posted_hands`, `respond_one`), since the line numbers have drifted. Keep the facade and exports, the difference between no answer and a chosen refusal, the priority blocks, and `StockView`/`QuoteView`. Check whether `families.rs` `verdict` has non-test users and report it.
- Done when: every file is ≤600 lines and there is no logic change. The report holds a moved-symbol map (old → new file) for review.
