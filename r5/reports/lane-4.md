# Lane 4 (W4) · wave 1

## B04A · PATCHED_PENDING_VALIDATION (remember_talk part BLOCKED)
- **files**: `crates/know/src/withdraw.rs` (3 fixes, `owed_correction`, 5 tests), `crates/know/src/recall.rs` (3 tests), new `crates/town/src/speech/tests/testimony.rs` (4 tests; **K adds `mod testimony;` to `speech/tests/mod.rs`**). `remember.rs`, `memory.rs`, `held.rs`, `evidence.rs` unchanged. Nothing compiled or run.
- **fixes** (organic: n/a, know is typed): (1) `withdraw_source` owed a correction for a claim another source still gave; now only when none does. (2) A bare retraction was dropped when a rival account, an earlier withdrawal or corroborating credit existed; new `retracts` withdraws the teller's own told source (changed claims still go through `is_correction`). (3) new read-only `owed_correction`; `deliver_correction` documented as the apply step for a line that reached the listener.
- **tests failing on old code**: `a_bare_retraction_takes_back…` and recall `a_retraction_changes_only…` step 6 (rival blocked the retraction); `a_correction_is_owed_only_for_a_claim_no_other_source_still_gives` (owed unconditionally). Others are guards: independence, replay (`hash` unchanged), paired run without D, "Who told you?" through `sources::who_says` plus typed `claims::stands`, talk record without claim.
- **already fixed**: stock is not a claim (`hear.rs` `Why::Stock`, test `stock_is_not_a_claim`); witness records dedupe by event (`a_witness_and_a_participant…`); `Kind::Talk` exists without topic or claim.
- **BLOCKED**: `remember_talk` stores the reconstructed full message from `bind_fragment` (`repair.rs`) as an `Ev::Heard` record, and `Pending` has no flag for it. Needs `Pending.reconstructed` set in `bind_fragment`, then skip or mark in `remember_talk`. Also open: `withdraw_held` ignores account-scoped memories; `claims::stands` uses `Claim::contradicts` only, so rival-doer accounts read as `Alone` (negations work); three-plus questions in one line keep only the first and last.
- **interface**: none in `lib.rs`; added pub `Minds::owed_correction`.
- **hash/golden**: no new state. `gave` is opt-in and unused by town. `retracts` can change `Minds::hash` only where a player says "that isn't true" after a rival or earlier withdrawal; golden move unlikely.
- **doc for K**: overmind.md: a bare retraction withdraws the teller's own told source; independent sources and rival accounts stay; a correction is owed only if no source still gives the claim.
- **risks**: the Disputed answer text is asserted to name both tellers (realizer wording unchecked).

# Lane 4 (W4) · wave 2 (nothing compiled or run)

Overall: follow-ups 2/2 and B04B, B04C patched; B04C "explicit later reference resumes an earlier question" NOT done. About 85% of the wave-2 scope.

## FU-a (B04A BLOCKED part) · PATCHED_PENDING_VALIDATION
- files: `speech/conv.rs` (`Pending.reconstructed`, transient, in no hash), `speech/repair.rs` (`bind_fragment` sets it), `speech/remember.rs` (`remember_talk` drops the reconstructed message from the heard slot; the Talk record and its topic stay), `speech/engage.rs` (**outside allowlist**: one line `reconstructed: false` at the only `Pending {}` literal; needed to compile), `speech/tests/memory.rs:186` (K's request: `Kept::Refused(crate::hear::Why::Name)`).
- test (testimony.rs): `a_fragment_completed_from_the_residents_own_question_is_not_kept_as_a_heard_line` fails on old code: a Heard `Have` Move record appeared. Needs the reader to give "Bread." a fragment reading; if the open stays, the test fails loudly, not vacuously.
- organic: yes (typed flag, no strings).

## FU-b · PATCHED_PENDING_VALIDATION
- `memory.rs` `parse_line`: message and reason are validated; an invalid one is refused (`invalid message: <Invalid:?>`), `load` stays atomic. To keep every saved file loadable, `records.rs` `heard`/`bound` and `notes.rs` `note_deed` now refuse a message that does not validate (golden/hash move possible only if the reader produced an invalid message; unlikely).
- test (memory/tests.rs): `a_saved_line_that_reads_but_means_nothing_is_refused_and_the_old_records_stay` (old code loaded it). Error type stays `String` (typed by prefix), no signature change.

## B04B · PATCHED_PENDING_VALIDATION
- Retained outcome: new `memory::outcome` (records.rs) + `Memory::note_outcome` (notes.rs, insert-if-absent) + `Chat::retain_outcome` (remember.rs, called in `settle_days` before removal, only with `organic.memory`). Kept = Deed `Give` as `got`; broken = Deed `BreakPromise` of a `Give` as `saw`. Keyed by promise id, both people, due day; dated at end of the due day; no quantity; no trust, no debt. Skipped when the beneficiary already holds a Got record from that speaker for an accepted item (any earlier day: conservative). Not bounded globally (one per promise; `consolidate` already folds old deeds).
- tests: settlement.rs `the_one_promised_keeps_how_it_ended_once_and_a_bystander_keeps_nothing` (timely, wrong item, absent; beneficiary vs bystander via `recall`; second tick leaves memory and counters). "Late" delivery NOT tested. memory/tests.rs: recall never grows with age and is Nothing at/after `DECAY_END` per profile (dull vs sharp); full arrival memory evicts the lowest tied fingerprint in any order, empty memory. know/fading.rs `mod boundary`: before/at/after 12 days, weak 3 days, witnessed never aged, idempotent, empty. resume_equals.rs: `a_save_cut_before_and_after_a_promise_settles_...` (cuts after promise, due day, eve, settled; hash, events, counters, memory size).
- Not done: "old uncertain evidence cannot certify current stock" (no code change; stock path is hear.rs, not W4). `hashing.rs` unchanged (outcome lives in `memory.hash_into`). "Cut before retraction" not run (retraction needs the testimony fixture).
- golden: none expected except through FU-b.

## B04C · PATCHED_PENDING_VALIDATION (partial)
- `expect::Open` has `owner`, `addressee`, `live()` expiry; `bind(.., owner, addressee)` considers only that pair, two equal fits stay unbound; `push` is bounded per pair and drops expired; `bind_fragment` prunes expired opens. `turn_talk.rs` (**outside allowlist**, 2 call sites pass `p.me, p.speaker` / `u.speaker, to`).
- `know/context.rs` `complete_message`: a follow-up fragment now needs exactly one candidate entity; two equal ones (either role order) or a job-title fragment return None instead of taking the first role. New `know/src/context/followup_tests.rs` (**new file outside the named files**; `mod followup_tests;` added to context.rs): two bakers, detour, bare "him", distinguishing mention, both mention orders.
- tests: expect.rs (pair, other addressee, expiry, per-pair cap, ambiguity), clarification.rs (3: own pair completes with zero deeds; other addressee untouched; expired dropped).
- Not done: explicit later reference resuming an earlier question; "changing listener" only as other-addressee; removing the second baker as an open question (unit-level only). No Context `Question.addressee` (digest would move).
- organic: yes.

## For K
- New files: `crates/know/src/context/followup_tests.rs`; `speech/tests/testimony.rs` (mod line already added).
- Outside-allowlist edits: engage.rs (1 line), turn_talk.rs (2 args), followup_tests.rs.
- Doc wording (overmind.md): a settled promise leaves one outcome episode in the beneficiary's memory; an open question belongs to its asker and addressee and expires; equal candidates are asked about.
- Diffs: `diffs/W4-w2-followups.patch`, `W4-w2-B04B.patch`, `W4-w2-B04C.patch` (shared files memory/tests.rs and repair.rs appear in one patch each; the untracked followup_tests.rs is in the B04C patch).

# Lane 4 (W4) · wave 3 (nothing compiled or run)

Overall: B05A patched (stance, disclosure, consent guards, tests); B04C explicit-reference rule patched at unit level (no reader producer yet); B04B: stock test added, late delivery BLOCKED, cut-before-retraction not done (outside allowlist). About 70% of the wave-3 W4 scope.

## B05A · PATCHED_PENDING_VALIDATION
- files: `answers/requests.rs` (typed `Stance {Ask, Open, Ability, Report}` + `stance()`; `disclosable()`; `want` ignores a Report; `refusal`/`generic_refusal` tell a body or purse cause only to one who is known, else the true reason "I don't know you"), `reply/respond/rest.rs` (arms: Report → no answer; Ability → `ability_asked` from stock, never a deed; Open → `beneficiary_asked`, a clarification), `reply/respond/dealing.rs` (`yes_said`: a bare "yes" after the listener's own Clarify no longer calls `buy`), `speech/settle.rs` (Gift needs `c.source == None`; Sell needs a standing quote of this pair and lot in the conversation, `open` or `quote`), tests: new `speech/tests/requests_stance.rs` (**K adds `mod requests_stance;` to `speech/tests/mod.rs`**), `speech/tests/settlement.rs` (3 flow tests).
- tests failing on old code: `a_reason_of_the_body…` (`disclosable` is new; old code told hunger to strangers), `what_another_asked_is_a_report…` (`want` took a reported Give as a request), `a_yes_that_answers_a_repair_question…` (only if the old path reached `yes_said` → `buy`; if it passes on old code the hole was already closed by the Correction anchor, then the guard is redundant). Guards, not red on old code: `only_the_final_valid_acceptance…`, `a_third_person_cannot_accept…` (party was already checked by `open_quote`; the settle guard is a second layer).
- Not done: `read_repair` itself unchanged. The reader reads "Can you carry bread?" as an unknown word (no `Carry` concept), so the ability arm is reached only for Bring/Give with a Can/May frame under AskIf; the reader does not yet emit that for "Can you …?" (it gives Request). Need from lingua: ability reading under AskIf.
- Deviations: none. Hash/golden: none expected. organic: yes (typed act, roles, source, link, frame modality).
- Doc wording: a request asks the listener only when the reading says so; an ability question and a report settle nothing; a refusal tells a private cause (hunger, coins) only to one who is known.

## B04B · PARTIAL
- Test `a_remembered_sale_does_not_certify_the_stock_that_is_left` (settlement.rs): memory keeps the Trade record, shelves emptied, "How much is bread?" quotes no price. A guard: recall is never read for current stock (stock comes from the ground), so the rule already holds; no code change.
- BLOCKED late delivery: `Promised::fulfilled` reads the ledger with no time; `Entry::Moved` has no day, and `settle_days` (remember.rs, not in my list) runs on the first tick after the due day, so a delivery between the due day and that tick counts. Needs a day on `Entry::Moved` (ledger.rs) or a per-tick freeze of `delivered` in `settle_days`; the second breaks tests that hand over and call `later(3)` with no tick between.
- Not done: cut before retraction (needs `app-headless/save/tests/resume_equals.rs` and the testimony fixture).

## B04C · PATCHED_PENDING_VALIDATION (unit level)
- `speech/expect.rs`: `bind_referred(.., referred: Option<&Message>)` (`bind` delegates with None), `lapsed()`. A reference picks the one open question of the pair asking exactly that, so two equal fits no longer tie; an unasked, other-pair or expired reference binds nothing and revives nothing; no price is held in `Open`. 3 tests (reference, never asked/other pair, expired). `lapsed` is `allow(dead_code)`: the reader emits no explicit reference to an earlier question yet (needs lingua).
- `speech/tests/attention.rs`: `a_digression_leaves_an_open_promise_as_it_was_and_adds_no_deed` (same id, parties, item, due day; no deed; the later handover settles that promise once).
- `conv.rs` unchanged: `take_clarification`/`expire` already invalidate stale authority.

## For K
- Diffs: `diffs/W4-w3-B05A.patch` (includes settlement.rs, with the B04B stock test, and the new requests_stance.rs), `diffs/W4-w3-B04C.patch`.
- New file: `crates/town/src/speech/tests/requests_stance.rs`; mod line above.
- No file outside the allowlist edited.

# Lane 4 (W4) · wave 4 (nothing compiled or run)

Overall about 65% of the wave-4 W4 scope (B05C ~75%, B05D ~55%). Diffs: `diffs/W4-w4-B05C.patch` (includes the two new files), `diffs/W4-w4-B05D.patch`.

## B05C · PATCHED_PENDING_VALIDATION
- files: new `reply/accounting.rs` (`PartId`, `Disposition`, `Omitted`, `Settled`, `Coverage`, `Turn::trim_all/accounts/pending/complete/ungrounded`, `breach`), new `reply/accounting_tests.rs` (**mod line already in `reply.rs`**), `reply.rs` (part id, `Turn.coverage`, `bound_pair`/`prepend_answers` use `trim_all`), `reply/respond/entry.rs` (`respond_inner` records sentences over `PARTS`, unanswered and second-deed; `join_sentence_answers_of`), `answers/sources.rs` (`Telling` {Saw, Told, Uninformed, Withheld}; `withhold` is an `Act::Refuse`), `basis.rs` (`is_report`, `grounds_a_statement`), `speech/tests/settlement.rs` (2 tests).
- tests (old code lacks the types, so they cannot compile there): greeting cut before detail and recorded by part id; a doubt-carrying part kept over plain detail; required parts never cut; unanswered/pending accounts; ids distinct after `prepend_answers`; breach cases (no ground, dropped hedge, report→direct); witness / uninformed / withholder = Answered / Unknown / Refused for one question and one claim; conflicting sources stay two reports.
- deviations: optional parts now go in weight order (greeting last in line to keep), not in order of arrival. `combine.rs` unchanged: a role it cannot answer returns `None`, now recorded as `Omitted::NoAnswer`. Part ids reach delivery on `ReplyPart.id`; `waiting.rs` (not mine) does not read them yet, and nothing words the pending question.
- Not done: the full line "How much bread is left, what does it cost and who told you?" as a flow test (reader output unknown, not guessable blind); reordered clauses.
- hash/golden: none expected; a wary asker (`suspicion >= 60`) or a claim of a home/farm now gets a refusal from `sources` (behaviour change). organic: yes (typed act, clause, evidence, place kind).

## B05D · PATCHED_PENDING_VALIDATION
- files: `idiolect.rs` (`toward`, `style`, `voice`; `in_mood` keeps the person's yes/no), `speech/access.rs` (`vary` applies `toward(plan.register)`), `speech/realize.rs` (manner on every part; the manner text goes to the main part in any route; the lab record keeps only parts delivered whole), `speech/wording.rs` (`realise` takes `Option<(usize, String)>`; `names_two_of_a_kind` stops a joined turn when two lots share a kind; 3 tests).
- tests: voice survives 2 speakers × Warm/Curt × calm/upset; curt shortens courtesies, a short mood decides over the relation; exact price quote and negation survive the wording; two lots are not pronoun-joined.
- ALREADY_FIXED: `episodes.rs` `Ask {key, answer, answered}` and `corrected` already separate exact repeat, repeat of another day and correction; a requested repeat never reaches it (`realize.rs` `word_episode` skips `talk::asks`).
- BLOCKED: "I don't follow" expansion. The reader gives one `Clarify` for "Pardon?" and "I do not understand."; `asked_tests.rs` pins the shorter reword. Needs a lingua reading of confusion (W1) and an `Ask` field.
- Not done: pronoun-or-ask in `lingua` pronouns (only the town guard exists); idiom per listener in `vocab_of` (not mine).
- hash/golden: `in_mood` change moves the hashed `idioms` of upset residents; the lab record rows lose undelivered parts. organic: yes.

# Lane 4 (W4) · wave 5 (nothing compiled or run)

Overall about 80% of the wave-5 W4 scope: code and tests written for all three items (validation 0%). Not done: the town call sites that use the new APIs (`repair.rs`, `realize.rs`, `motive/stock.rs`), named below. Diffs: `diffs/W4-w5-B06C.patch`, `W4-w5-B04C.patch`, `W4-w5-B05C.patch` (includes the new untracked `speech/tests/settlement_flow.rs`, which `settlement.rs` pulls in with `#[path]`, so no mod line for K).

## B06C · PATCHED_PENDING_VALIDATION (know part; `learning.rs`/`repertoire.rs` bullets are W2's)
- files: know `evidence.rs` (`Origins::count`, `Source.discredited`, hashed only when set), `telling.rs` (`Minds::witnesses` → `Witnesses{independent,unknown,capped}`; `found_out` is one finding per listener, liar, day and place), `held.rs` (`discredit` skips a source already discredited), `other.rs` (`verify_reports` → `Verdict{reporter,domain,key,reported,seen,outcome}`, `Outcome::{Confirmed,Contradicted,Superseded}`; `resolve_reports` calls it), `lib.rs` (+`pub struct Witnesses`; **public signature**).
- behaviour: a mutable state seen later than the report held is `Superseded`: no trust moves (was a failure within the 1-day window). A false lie repeated the same day no longer costs trust each time.
- tests: less_tests 3 (three echoes vs three witnesses, forwarded copy, unknown lineage), tests.rs 2 (lie once; discredit once), other.rs 4 (false once, later change, stable, true). Old code: no API; repeated lie cost -40 each time.
- organic: yes (typed origins/outcomes). golden: none expected (hash only when set).
- not done: resumed session, "a different task" (save/town side); town should call `verify_reports` in `motive/stock.rs:16`.

## B04C · PATCHED_PENDING_VALIDATION
`expect::resume(opens, &BackReference, fragment, now, owner, addressee) -> Resumed{Unasked,Expired,Ambiguous,Waiting,Answered(Message)}`: only the pair's own questions, by `points_to`; two equal fits choose by the answer's class, else Ambiguous; expired → `Expired`, dropped, never revived; "I asked" → Unasked; no price held. Tests (attention.rs, 4). **Needs K/W2**: in `repair.rs bind_fragment` call `lingua::english::reference::back_reference(&p.line, &cx)`, read `rest` as the fragment, call `resume`; on `Expired` word the expiry acknowledgement. organic: yes. Risk: W1 is rewriting `back.rs`; the API is assumed unchanged.

## B05C rest · PATCHED_PENDING_VALIDATION
`reply::arrival(parts, worded) -> Arrival{whole,partial,unsaid,pending}` reads delivery by `PartId`. For K: in `speech/realize.rs` after wording call `reply::arrival(parts, wording.parts.iter().map(|w| (w.id, w.complete)))` (the worded id is the index into `parts`), and continue under `pending`. Tests: accounting_tests 2; `settlement_flow.rs` 1: the three questions in two orders, per-sentence Disposition, coverage, no sight claim, arrival. The reader's own cut of the one line is unverified (sentences are read one by one). organic: yes.
