# UnKnow • English dialogue implementation batch R5
**Agent handoff | 20 December 2026 | I00–I08 | 12 axes × 10 controls | Windows, Rust, typed English**

> Saved by the lead from the owner's paste, 2026-12-20. Cards and §7 are kept in full; line numbers were dropped and the lead-only §4 runbook and B00A/B00B were condensed. Workers: read RULES.md first; it overrides §2 and §4 of this text (one checkout on main, no worktrees, code only, no builds or tests). Find your card by its B code. Line numbers come from an older export: locate places by symbol through CodeGraph.

## 1. Start here — standing instruction for the coordinator
> Implement this plan in the current UnKnow checkout. Begin with B00A now. Read the local instructions and verify the live branch before editing. The first deliverable is a reproducible baseline and a failing or passing causal test for an ordinary typed report. Continue through the dependency order below, repairing the earliest demonstrated defect, integrating small reviewed changes and retaining evidence. This is an implementation assignment. Do not stop after writing a plan, generating stubs or getting a green build. Finish all executable work within authorization. Report specific remaining blockers and continue independent work. Never claim a human or runtime result that was not measured.
- Keep this single handoff outside the checkout, e.g. in refactor_batch. All requirements, test IDs, gates and work instructions are embedded. The worker needs only the live repository, its assigned slice and the frozen evidence relevant to that slice. Do not require the old kit, a TSV, external card numbers or a particular host path.
- English only. Keep the public meaning contract independent of English. Replace O02.03 with a test-only English port double for this run. Keep its original optional weight, mark the rubric version EN-R5 and do not claim cross-language coverage. No second grammar, lexicon, locale UI or dependency. No requirement for a runtime LLM, new renderer or free-form generated facts.
- Product goal. A player types naturally and can change the town through what residents actually heard. They remember sources, may disagree, decline, correct themselves, take turns, learn local forms and later explain a real outcome. First scope covers everyday needs, places, work, trade, help, family, feelings, promises, testimony, gossip and town decisions. Freeze covered intents before scoring. No general proficiency certificate.
- Find a card by its B code. Read §§1–3 once, the card, its acceptance rows in §7 and the run commands in §4. Use the symbol when a line moves. Treat named new files, shapes and policies as proposals until the coordinator checks the current implementation. Avoid adding a second path when one exists. If a criterion is already met, supply a counterexample test and evidence, then move on.
### Snapshot facts to recheck before work
- Source is CODECAT export concat(5), 1,602 entries, 20 December. It is not a checkout or a known commit. SHA-256 of archive `cfc872903571420befae14bb338cd2884237b3798f6d22f483738552be0ecbe2`. Scorecard input SHA-256 `9d135bc53a2ab38ac5db80e91e818271ad46ebb90ff0c52b9c0bae6dec109f3c`. Do not copy exported files over live work. Three hashes did not match simple LF/CRLF reconstruction. Recheck `crates/town/src/answers/families.rs`, `crates/town/src/chain/tests/path.rs` and `crates/worldgraph/tests/recipe_lines.rs` locally.
- Use a full checkout. The export omits build and test tables referenced from `crates/lingua/build.rs:4`, `crates/lingua/src/english/constructions/register.rs:19` and `crates/lingua/src/english/segment/tests.rs:224`. Check docs/mcl-legend.tsv, docs/lingua-constructions.tsv, docs/chat-english-baseline.tsv and languages/en/*.tsv in the live tree. Recover authoritative inputs from the matching revision if needed. Never fabricate tables.
- Read `AGENTS.md:5`, `docs/FOUNDATION.md:7`, rules at `docs/FOUNDATION.md:46`, decisions 300–307 at `docs/FOUNDATION.md:393`, then relevant briefs. Consult `docs/masterplan.md:11` for ownership, `docs/masterplan.md:1034` for measurement, `docs/masterplan.md:1140` for the graph migration and `docs/masterplan.md:1203` for repair history. Treat first-page status and older wave-specific instructions as historical where superseded.
- `LOG.md:11` records the previous 72-card refactor, including split repairs, registry and replay work. Do not rerun it as a new backlog. Its 3,685 tests and 5,111,808-byte game are historical. `LOG.md:5` records later introductions, 3,729 passing tests, 68 ignored and an incomplete quality target. A log claim is not the current gate. Example discrepancy worth checking is the tie regression in `crates/town/src/speech/tests/opening.rs:43`.
- `LOG.md:21` records an earlier debug G1 with 13 flagged scenarios and 14 turns, G7 inconclusive on two seeds, G3/G9 unmeasured there. Use audit names here, not similarly numbered old packets. Retest. Never infer absence of code from this log. If original G3/G9 scripts are unavailable, label the replacement probes explicitly and keep historical parity unknown.
- Preparation verified the Python freeze and parsed the three fixed fixtures. All nine B02E CLI commands also exited successfully in a disposable copy without compiling Rust. 158 tests passed using the seven Python modules in §4 on the extracted tree. No Rust build, PowerShell gate, game, player study or full campaign was run for this handoff. RTK and an indexed checkout were unavailable here. Static reads and Python were used directly. Start every acceptance result at UNMEASURED.

## 2. Work allocation and change policy
(Superseded for this run by RULES.md where they differ: one checkout on main, no worktrees, code only.)
1. Inspect worktree status and local policies. Use existing CodeGraph before source navigation if indexed, prefer codegraph_explore with absolute projectPath. Inspect callers and impact before editing, sync only if stale, leave initialization to the owner. Use RTK including `rtk proxy` for exact output. When unavailable, state the fallback and use narrow reads. Resolve renamed anchors by symbol, then callers, tests and Cargo package. Record drift. Preserve unrelated edits.
2. The coordinator (K) owns public interfaces, package edges, module roots, integration tests spanning lanes, logs and final checks. Describe mechanisms before code in `docs/lingua.md`, `docs/overmind.md` or `docs/gameplay.md`. Date decisions in FOUNDATION §4 and update the corresponding status, masterplan and LOG. Keep experiment outputs outside Git. No new wave documents. No automatic push.
3. (Worktree policy: superseded, see RULES.md.)
4. L owns lingua. S owns town, know, mind, overmind, talk, phrase, voice, chronicle, sim and headless/trace. G owns world, game, kernel, platform and scripts. Assign grammar, languages/en, worldgraph, packs, bench and shared fixtures explicitly before dispatch. One B card is an integration outcome. Split cross-folder work into one-module subcards with the public contract fixed first. Single writer for declarations, generated index, fixture expectations and data tables. Serialize changes to shared files even across branches.
5. Subcard envelope: ID / parent / acceptance IDs / revision / target / evidence directory; must read; own (paths, exports, immutable deps, coordinator integration points); input, invariant, observable output, forbidden side effects, resource cap, replay policy; reproduction, expected first failure, counterfactual, boundary case, post-fix checks; return <=150 words.
6. Work cycle. Record precondition and failing example first. Keep characterization, behavior change and mechanical moves separable. Make the smallest general correction. Rerun the same input and adversarial neighbor. Compare the first changed event, then full consequences. For behavior-neutral edits require exact parity. For intentional changes record old/new semantics, dependent hashes and a separate invariant before coordinator-only golden updates. Never correct a reference just to remove a failure.
7. Deterministic core, integer arithmetic, stable iteration, keyed seed draws, no I/O, clock, threads or network there. No new unsafe outside platform adapter. Preserve small binary goal. No external game dependency without written reason and measured cost. Use bounded typed records and explicit full/unknown paths. Keep extended traces in adapters. Make new state observable in current hashes and save/resume or explicitly version and reject incompatible data.

### Dependency order and exit conditions
| Stage | Dependency and integration order | Evidence required to move the dependent work forward |
|---|---|---|
| I00 | B00A → B00B. After baseline, B00C is isolated mechanical work. | Frozen baseline, sentinel cases and file/owner map. Fix invalid measurement first. |
| I01 | B01A → B01B → B01C → B01D. Start before rewriting any language boundary. | A real typed intervention, non-vacuous positive and controls, or a reproduced first loss with its owning fix queued. Rerun after every boundary change. |
| I02 | B02A → B02B and B02C → B02D. B02E → B02F after B00C independently. | Meaning witnesses and port conformance. If I01 fails upstream, implement only the needed prerequisite, rerun I01, then complete I02. |
| I03 | B03A–B03F after the I02 contracts. Registry generation waits for B02F. | Five productive families, safe refusal and parser bounds. Repeat I01 and visitor tests. |
| I04 | B04A → B04B → B04C after listener and state contracts. | Private recall, scoped repair and restoration after replay. |
| I05 | B05A → B05B → B05C → B05D after I03/I04. | One factual plan, multiple faithful surfaces and goal-dependent initiative. |
| I06 | B06A → B06B → B06C after I01/I04/I05. | Group delivery, causal city outcome, transfer only through contact. |
| I07 | B07A → B07B → B07C after B06C. | Provenance, isolation, contact and comprehension over time. |
| I08 | Design B08A at I00, complete B08A → B08B → B08C on a pinned candidate. | Independent scorecard, real human verdict and separate release verdict. |

## 3. Shared implementation contracts
| Boundary | Producer and consumer | Minimum information and rejection rule |
|---|---|---|
| Typed line → perception | game or headless → town | Original input identity, tick, speaker, addressed party, audible subset per listener, volume. Only diagnostics can retain the complete original. Enforce whole-turn limits before a prefix can execute. |
| Perception → MCL | listener view → language port | Preserve per-listener alternatives, spans, roles, negation, modality, unknown slots, source and time. Explicit refusal cannot become a successful compatibility read. |
| Interpretation → belief | town → private memory | An assertion is evidence with a source and reliability. Separate world truth, subjective belief, hearsay, correction, player knowledge and public disclosure. Never upgrade inferred text to a witnessed event. |
| Dialogue → plan | discourse and motive → answers | Keep addressee, open obligations, missing roles, evidence IDs, claimed certainty, intent and reasons for silence. Bind ambiguous slots before risky acts. |
| Plan → delivery | language adapter → scheduler | Wording preserves meaning. Proposed, spoken, perceived, understood and acknowledged are separate observations. Do not charge a missed delivery to a listener. |
| Decision → deed | individual or leader → authoritative engine | Validate authority, stock, price, funds, destination and current time at execution. Exactly one successful settlement per accepted action. Recheck on retries. |
| Consequence → retelling | world events → observed memory → reply | A new outcome requires observation or relay. Answers may report uncertainty or failure. A plan is never proof of completion. |
- Prefer concrete IDs and enums for closed concepts. Use an existing trait for a replaceable boundary and a read-only projection for inputs. Add a generic only if two real consumers or a test double exercise it. Name type parameters by function, e.g. Reader or EvidenceView. Keep heterogenous runtime selection behind an object-safe port if already used. Avoid cloning a whole town, a universal mutable context or generic wrappers for every function.
- Proposed evidence join key outside the core is (run, scenario, tick, utterance ordinal, speaker, listener, move, attempt). Carry parent references for retellings and corrections. Record which observations are absent. Time adjacency or matching words alone cannot link testimony to a deed. Use existing IDs wherever available.

## 4. Runbook
Lead only, run at the end (wave 6). See the plan file; commands as in the owner's original text: R0 identity and baseline (git rev-parse, cargo metadata --locked, the seven Python test modules, dialogue-campaign freeze --profile full, gate.ps1 -Full -Sequential, release build of app-headless/app-game/app-trace, hashes and sizes); R1 check-talk core/complex/exchange, turn-trace, dialogue-campaign run + analyze; R2 per-packet `gate.ps1 -Fast`, `cargo test -p <pkg> <filter>`; R3 validate-refactor.ps1, same_run.ps1 old/new, matched and live campaign runs, analyzers, probe typed path.
### R2a • Fast entry points (existing regression filters; adjacent tests, not acceptance)
- I00 • `town a_tied_guess_is_not_offered`, `town a_line_about_oneself_opens_a_talk_without_a_greeting`.
- I01 • `app-headless g7_tests`, `town a_refused_wage_is_asked_again_and_the_delivery_is_made_once`.
- I02 • `lingua bytes_round_trip_on_ten_thousand_generated`, `town the_adapter_is_asked_once_for_each_listener_and_nothing_leaks_between_them`, `town the_registry_gives_the_candidates_ranks_and_winner_of_the_direct_path`.
- I03 • `grammar packed_choice_matches_a_small_exhaustive_reference`, `lingua the_valid_start_of_a_twenty_five_word_line_does_not_make_a_turn_alone`, `lingua a_synonym_in_the_data_alone_is_found`.
- I04 • `town theft_report_keeps_its_source_across_two_hearers`, `town a_promise_is_kept_or_broken_by_what_was_handed_over`.
- I05 • `town a_repair_confirmation_cannot_settle_an_earlier_price`, `town the_same_answer_from_a_calm_and_a_rattled_person_differs_in_manner_only`.
- I06 • `town waiting_is_served_in_order`, `know corroboration_kept_by_the_teller_does_not_accompany_a_relay`.
- I07 • `town variants_spread_only_through_understood_speech_in_town`, `town organic_hash_covers_floor_repertoire_variants`.
- I08 • `app-headless save_in_the_middle_of_a_conversation_resumes_to_the_same_world`, `app-headless a_delivered_repair_survives_save_and_accepts_one_completion`.

## 5. Baseline and guardrails • I00
### B00A • Pin what exists and define the experiment
- K records revision, status and diff fingerprint including untracked inputs, active decisions, tool versions, OS, CPU affinity, hardware, language tables, world data ID, seed, scenario, clock, profile, effective flags, population, thresholds, exe hashes and command log. Never discard changes to manufacture a baseline.
- R0 before code changes (this run: at the end, by building the base revision separately). Archive the full gate, old/new ignores and real release sizes. Two warm-ups and five measured runs per profile on the same host. Freeze p95 per typed turn, memory per resident and binary budgets before optimizing. Use the package target of about 500 KB as a separate goal.
- Pre-register development, validation, blinded acceptance and reserved sets. Separate authors, templates, held-out slot combinations and worlds. Freeze expected semantic slots, admissible answers, authorized effects, required audiences, allowable silence and cutoff before reading outputs.
### B00B • Make each failure reproducible and decouple it from the scorer
- G tooling with S runtime. Follow `scripts/check-talk.py` cases and main. Snapshot counts 50 dialogues / 281 inputs plus 50 complex / 50 inputs, and 38 exchange / 61 inputs. Store replies.txt, turns.tsv, raw frames and all flagged turns. Repeat a sample with --no-why.
- Freeze uses `scripts/dialogue-campaign.py` (freeze, validate_case, turns, run). Full profile: 500 core, 150 language, 100 long, 100 group, 75 noise, 50 adaptive, 25 repeats. Budget exit 2 or pending sessions cannot qualify.
- G1 classify failed exchanges by speaker, money, goods, permission and effect. G3 group reader selections, unknowns, ties, partial coverage and missing roles by construction. G9 isolate legacy routes, tracing the reader label in `crates/town/src/speech/route.rs`. G7 is B01A–D.
- Visitor track: the ten groups in `docs/dialogs/v4-intro.txt`, cold start per line plus warm and repeated-context runs. Classify opening, fact read, reaction, later recall, missing word, remote guess. Route typing and unknowns to B03E, retained facts to B04A, replies to B05C.
- Trace `docs/lingua.md` (visitor), `docs/overmind.md`, `speech/engage.rs` opens_talk → hear_player → `player_facts.rs` read and replaces → `answers/visitor.rs` react. Test corrected names, current vs former profession, mood vs identity, joined greeting and role, kin direction, missing location and skill vs transaction. After ten simulated minutes ask about each retained fact. Never grant a new profession, item or authority from self-description.
- Inspect `scripts/gate.ps1` Invoke-V4Suites and Get-V4Report. Require current output and matching .expect.txt for every v4 suite. Check gossip, name, time and intro individually.
### B00C • Restore file boundaries and guard dependency direction • O02.09–10
- S1 • At `crates/town/src/player_facts.rs` keep the `read` entry point stable. Move inline tests into sibling `player_facts/tests.rs`, then move `who_np`, `heard_plan` and `question_plan` into `player_facts/plans.rs`. Re-export with existing visibility. Preserve `PlayerFacts::hash_into`, field order and capacity/replacement rules. Original length 994.
- S2 • Move only the inline `mod tests` from `crates/town/src/speech/interpret.rs` to `interpret/tests.rs`. Keep `TRACK_REFERENCE`, `follow_topic` and `Chat::interpret` in the parent. Preserve the test module path. Original length 603.
- L1 • Move `NAME_HEADS`, `name_says` and the first name-parsing impl from `crates/lingua/src/english/analyze/sentences.rs` to `sentences/names.rs`. Preserve declaration order of alternatives and parser rollback. Expose `name_form` with `pub(super)`. Check `name_with_question_back` and its failed parse restoring the token cursor. Original length 610.
- G1 • Decision 306 and `scripts/gate.ps1` describe report-only behavior. Add a checked Rust verdict on the existing `run` result in `scripts/line_gate.py`, using its `strict` rows ending in .rs, with no second counter. Keep the report for every file. In Fast and Full, fail on Rust overflow or tool error. Retain the all-text migration check via `--mode migration --base <BASE_SHA>`. Never split generated lockfiles by hand.
- G2 • Extend `scripts/test_line_gate.py` with 599/600/601, final newline absent, CRLF, moved file, new untracked Rust and mixed legacy text debt. Exit 2 is blocked, never green. Check the integration path in `scripts/validate-refactor.ps1` and its effect on Full.
- G3 • `scripts/check_layers.py` consumes `cargo metadata --format-version 1 --no-deps --locked`. Resolve local package paths, aliases and target-conditioned edges. Track normal, optional, build and dev edges separately. `crates/lingua/Cargo.toml` permits kernel, grammar and worldgraph. `crates/sim/Cargo.toml` permits kernel and world. Forbid reachable normal edges from those two crates to town, game, headless or platform adapters. Flag unclassified packages and new reverse edges with the full chain. Do not prohibit the established know → lingua edge.
- Gate • Accepted, renamed, transitive, target-specific and dev-only dependency fixtures. Wire the checker into both validation modes. No Rust overflow can be waived by the migration verdict.

## 6. Implementation packets • I01–I08

### I01 • Follow a report into the world
#### B01A • Establish the causal experiment | O05.01, O05.09
**Owner** S, `crates/app-headless/src/dialogs`. Freeze the trial before any behavior change. Reuse `docs/overmind.md` (G7) and preserve the original comparison in `LOG.md` as historical evidence only.
- Open `crates/app-headless/src/dialogs/g7_tests.rs` (`Case`, `scene`, pair and distance tests). Verify two existing tests are selected before adding cases.
- Fix the oracle first. Missing delivery is represented by "-" and passes `!reach.is_empty()`. The positive branch depends on already finding "Told" and a crude hunger estimate. Counts include earlier days. Convert to typed observations, snapshot before the line and before the target morning, compare only changes for that listener, day and cause. Test that dropping all deliveries or all stored claims fails the positive oracle.
- Freeze paired arms for seeds 1 and 2 at 09:00 beside the office holder, same visitor, directed Say, same world size, timing and initial state. Compare "I have no bread.", "I have bread." and silence. Repeat with office off at the same prospective clerk, 30 tiles away, and a different recipient outside the clerk's earshot. Inspect actual positions and delivery.
- Parameterize `crates/app-headless/src/dialogs/mod.rs` (`build_town`) via a test helper. Keep the small `dev-talk` diagnostic with off/calm, then the release `full` profile at normal size. `crates/town/src/profile.rs` (`FULL`) enables a neurotic leader already. Explicitly disable the office in its control before advancing and assert effective leader, organic flags, memory and profile in every row.
- Replace `held.iter().skip(held_before)` with keyed before/after differences including revisions and removals. Sidecar row keyed by revision/run/seed/profile/arm/tick/line/listener (outside the checkout, test-only writer or printed with --nocapture). Add delivery, heard words, reading or refusal, normalized claim key, evidence, teller, confidence, acquired tick, selected report origin, task ID, move, payment and answer as each stage becomes available. Absent stages need a reason. Keep diagnostics outside authoritative state.
- Ordinary script cross-check at `crates/app-headless/src/runner.rs` and `crates/app-headless/src/chat_script.rs` (`Stage::finish`). The plain script path returns early and appends only 60 seconds. Check whether `--speech-metrics` selects the other runner first. Use `parse` in chat_script.rs, a resolved name/place and a command at +1 06:05 such as a valid goto, then compare the state before that command. A single morning-free script cannot test G7.
- **Exit** Archive the first loss by stage for every arm. Keep failed seeds, distinguish blocked, masked and missing data. Require an actual eligible positive pair in the shipping profile before closing I01. Select additional seeds deterministically by pre-treatment conditions if necessary, with an explicit cap and complete attempted list.

| Proposed test | Mandatory observation | Failure classification |
|---|---|---|
| `direct_line_is_actually_admitted` | Delivery, resolved Have and a new or revised Told held by the addressed office holder | route, refusal, interpretation or admission |
| `distant_line_cannot_update_the_clerk` | No attributable change even if another NPC learned it | privacy or undocumented relay |
| `office_off_keeps_only_personal_knowledge` | Same prospective clerk may learn the fact but no office action exists | configuration or governance leak |
| `independent_food_report_masks_the_telling` | Matching selection of a measured cause in both arms | counted as masked, excluded only from the isolated-effect estimate |
| `one_report_changes_one_decision` | Same initial state and calendar, different selected cause and Food decision in the eligible pair | no causal evidence |
| `delivered_once_even_when_wage_waits` | One move group for the fulfilled amount and one eventual wage in a funded retry, stable across replay | duplicate effect or missing payment |
| `next_day_answer_obeys_participation` | Actor can state the known stage, outsider cannot assert the hidden outcome | confabulation or leak |

#### B01B • Preserve only the information that reached each listener | O05.01, O05.02, O05.06, O05.08
**Owner** S, `crates/town/src/speech`, `crates/town/src/hear.rs` and `know` only where B01A shows loss. L owns any English parser repair. Keep the first failing typed case as a regression.
- Follow `crates/town/src/life_chat.rs` (`Life::say`) through `speech/route.rs` (`route`), `speech/reach.rs` (`hearing`, `blur`). Compare each listener's delivery with the exact string passed to `read_for_listener` in route.rs. Check ambiguity and missing roles, listening and `hear_player` in route.rs.
- Inspect `speech/engage.rs` (`hear_player`). Visitor facts iterate clauses while claim normalization receives the first reading. Test both clause orders with an introduction and a shortage. If the second claim disappears, normalize admitted clauses in order with the same scope, uncertainty and deduplication rules. Ensure a quoted or conditional shortage stays scoped and a question supplies no assertion.
- In `hear.rs` (`normalise_line`, `normalise_message`) log the reason for refused claims. `is_stock`: narrow mode rejects counted Have/Cost. Compare negated Have with counted zero under `dev-talk`, `dev-talk+wide-memory` in the dialog helper, and `full`. Record the actual projected nodes before attributing a failure to this switch.
- Trace `life_chat.rs` into `hear.rs` (`take_in_heard`), `know/src/held.rs` (`hear_held`) and `know/src/withdraw.rs` (`withdraw_held`). Assert per-person differences via `know/src/lib.rs` (`held_of`) immediately, after the reply, and at morning. Distinguish correction from corroboration. Acknowledgment alone proves neither.
- Add near/far, sleep, whisper, missing negation, unknown referent and withheld information cases beside `speech/hearing_tests.rs`. Assert no authoritative action from a fragment, a hypothetical, a quote or a question. Testing ignorance and deliberate refusal requires separate reply reasons.
- **Exit** Direct, clear, supported speech can create one traceable belief with the original holder and polarity. Silence, loss and refusal never create the missing fact. `chain/tests/path.rs` (`heard`) uses full vocabulary, wide mode and listening 100. Keep it as a unit control, then rerun the real B01A arms.

#### B01C • Attribute a leadership decision | O05.03, O05.07, O05.09
**Owner** S, `crates/town/src/chain`, then `overmind` if required. Needs B01B. Preserve decisions justified by measured hunger in both arms.
- Compare `app-headless/src/main.rs` (`leader_morning`), `app-headless/src/leader_run.rs` (`Run::morning`) with `app-game/src/tasks.rs` (`leader_morning`). Both must reach `town/src/chain.rs` (`Chain::day`) with the real 06:00. Check one jump versus minute steps across 05:59–06:01. Do not invoke a second morning.
- Preserve `chain/shortage.rs` (`stock_claim`, `told_shortage`, `told_value`). Test Food only, Told only, confidence 49/50, age exactly three days and one second later, current holder and place versus a different one, earlier/later counterclaims, and alarm 0. Check partial location and ambiguous person without merging unrelated shortages.
- Expose the selected cause in a pure helper shared with `chain.rs` (`reports`) or via an existing observer. Same eligible population excluding the leader, absent and removed people. Distinguish idle workers lacking food, ≥20% hunger, a lone telling, recovery at 85 and no report. A measured cause outranks a telling. Both paths emit `Evidence::Told`, so evidence enum and event counts alone cannot prove attribution.
- Trace `treasury.rs` (`Treasury::day`) → `leader.rs` (`Leadership::step`) → `overmind/src/leader.rs` (`Leader::act`). Compare believed value, cause date, threshold, live task, budget, publication and recipient. A pre-existing Food task blocks duplication. Identify separate reasons for report without action and action unaffected by speech.
- Extend `chain/tests/path.rs` and `chain/tests/told.rs`. Cover repeated telling, stale and corrected evidence, an independent measured shortage and a later credible recovery.
- **Exit** A matched pair with a different leader decision attributable to the typed report. Dialogue text, chronicle or state hash alone is insufficient. Report the masked cohort separately.

#### B01D • Prove the physical and financial outcome | O05.04, O05.05, O05.07, O05.10
**Owner** S, chain, living and treasury. Needs B01C. Continue the same trial beyond 06:05 through assignment, due day, settlement morning and deadline or terminal state. Bound the run in advance.
- `chain.rs` (`default_lack`): a generic Food alert may result in eight grain for the tavern. A personal statement about bread proves neither the inn's location nor a loaf delivered to the player. Preserve actual good, amount, site and beneficiary. Add site-specific routing only when verified information identifies those roles and policy permits it.
- Track `chain.rs` (`receive`, `take`, `run_errands`). Capture refusal, counteroffer, postponement, absent worker and lapse. Re-read ownership, stock and destination at execution via `living/transfer.rs` (`transfer_goods`), including reserve four, split stacks, tied donors, missing destination and no surplus.
- Record requested and transferred quantities separately. Current code in chain.rs treats any positive move as landed. Test partial availability explicitly. Decide and document whether partial fulfillment closes that task or leaves a remainder. Never describe a partial move as complete replenishment or retry an already moved quantity.
- Correlate owner deltas with `ledger.rs` (`entries`, `reconcile`). Isolate unrelated production, consumption and taxes. Track the same task through `treasury.rs` and `chain.rs`. Delivery, task closure and payment can occur on different mornings. A failed wage retries only payment once funds are available.
- Extend `chain/tests/delivery.rs` and `treasury.rs` tests. No duplicates after retry or resumed simulation, conservation across owners, a failed transfer leaving no partial debit. Compare the next-day statement with the state at question time even when the errand is still pending.
- **Exit** A positive ordinary run links typed input to an actual move. A prevented delivery has zero move and an honest unresolved outcome. Synthetic fixtures stay out of the positive end-to-end numerator.

### I02 — Keep the same meaning through every boundary
Use `docs/lingua.md` MCL specification and graph migration v2. The unit of meaning is a validated `Message`. The unit of interpretation is one alternative of one listener's `TurnReadings`. Keep source order, spans, scope, links and unresolved slots alongside the messages. Bind identity by utterance, listener, alternative and move index. Never use a local index or a message hash alone as a cross-turn reference.
#### B02A — Semantic witnesses and controlled contrasts • O01.01–O01.09
- L owns `crates/lingua/src/mcl/`. Start from `mcl/mod.rs` (`Message`, `Node`), `mcl/legend.rs` (`signature`) and `mcl/valid.rs` (`event`). Extend tests through a small sibling of `mcl/tests/part_2.rs`. Reuse `docs/mcl-examples.txt`. Write expected fields by hand before consulting the parser.
- For each row store English line, speaker, listener, referent IDs, expected act, event, roles, operators, attributes, source, certainty, ambiguous slots and allowed effects. Use explicit field assertions independent of `Message::eq`, which compares canonical spelling. Track the first mismatch across parse, binding, retention, recall and wording. Send surface-only defects to I03.
- .01 Swap giver and recipient, hold the object fixed. .02 Contrast "He said I didn't pay" with "He didn't say I paid" and quoted speech; preserve holder and inner polarity. .03 "If I pay, will you deliver?" vs a report of payment; preserve the conditional, record no completed payment. .04 Reverse the arguments of `Before`, vary day, tense and aspect independently.
- .05 Vary `May`, `Must`, `Intend` without changing the action. .06 Observation vs named teller vs hearsay; preserve `Source` independently from `Certainty`. .07 Bind "it" to one delivered item and rerun with two eligible items; a tie requires repair. .08 Swap two loaves and two coins; check `Ent::Desc.count`, `Node::Nu.coins`, `Role::Amount` and the good ID independently; refuse numeric overflow before narrowing.
- .09 Invariance under node renumbering with a fixed root, role permutation and equivalent `And`/`Or` permutations. Follow `mcl/canon.rs` (`order`, `canonical`). Preserve directional arguments, shared referents and contrastive move order. Never require raw source spans to match across different strings.
- Exit with an equivalent pair and a minimally changed counterexample per dimension, reports from `same_meaning_built_two_ways_is_equal` and a listener-level test for each repaired loss.
#### B02B — Validate, encode and resume • O01.10
- L. Validate at untrusted construction boundaries before canonicalization or `to_bytes`. `mcl/mod.rs` (`canonical`) can drop unreachable nodes or return the original invalid message. `mcl/valid.rs` (`validate`) is the rejection point. Do not repair malformed graphs by discarding nodes.
- Exercise 31/32/33 nodes, depths 5/6/7 and 3/4/5 names against `MAX_NODES` and adjacent constants. Add invalid references, cycles, duplicate roles, invalid holders, unknown world keys, truncated buffers, trailing bytes and unsupported versions. Require a typed failure, no partial action and unchanged prior state.
- Pin `spell → parse` and `to_bytes → from_bytes → to_bytes` on all valid witnesses (`mcl/bytes.rs`). Preserve version selection for plain, kind and entry payloads (2/3/4), append-only legend ordinals and wire role numbers. A wire change first requires a compatibility decision and old-reader fixtures.
- Extend `bytes_round_trip_on_ten_thousand_generated` and `parse_and_from_bytes_are_total` only for missing cases. Include participant roles test in part_2.rs.
- S integration: compare canonical parts and lost fields via `town/src/said_record.rs` (`SaidRecord::decode`). Exercise replay via `app-headless/src/save/replay.rs` (`resume`) and `save/tests/organic.rs`. Cut before a clarification, after binding and after settlement. Exit when subsequent messages, recipients, balances, action counts and final world digest equal uninterrupted play.
#### B02C — Remove English types from the public listener contract • O02.01
- Coordinator owns the signature. Keep `lingua/src/plan/mod.rs` (`LanguagePort`) object-safe for `town/src/lib.rs` (`Life::with_language`). Keep adapter-private `Language::Plan`. No new family of generic traits. `read_for_listener` returns neutral data but still accepts `english::LanguageContext`. The older `read_listener` default still invokes English.
- Proposed endpoint in `lingua/src/plan/listener.rs`: borrowed `ListenerView<'a>` and `fn read_for_listener(&self, text: &str, context: &Context, listener: &ListenerView<'_>) -> ListenerReading`. Inventory each field of `english/mod.rs` (`LanguageContext`). Project vocabulary IDs, ordered mentions, parties, time, place, prior meaning and local lexical access for this listener only. Preserve vocabulary ordering and distinguish unknown from absent. Keep English utterances and form choices inside the adapter.
- L moves the English bridge behind `english/port.rs`. Derive graph, hints and optional compatibility attachment from one listener read. Preserve `here` precedence over fallback context records. Give every unmappable field a named loss or explicit repair. Keep any transitional bridge English-private.
- S migrates `speech/route.rs` and test adapters in the same integration series. Compare before/after graphs, profile, hints, trace, refusal and decisions for identical input. Move old-bridge characterization in `plan/contract_tests.rs` to compatibility tests if still needed. Remove the neutral trait default once callers are migrated. No English types in the public read signature, no extra adapter invocation and no semantic use of `Attachment::get` outside compatibility code.
#### B02D — Refusal, delegation and an English-only seam probe • O02.02–O02.03
- O02.03 replacement: a test-only deterministic `LanguagePort` double using English lines and fixture graphs. No second lexicon, runtime language selection or translated game content. Extend `plan/contract_tests.rs` and use the counting double in `town/src/speech/tests/language.rs` (`Refusing`). Further cases in a sibling test module.
- Inspect `plan/listener.rs` (`standing`) and `english/compat.rs` (`analysis_for`). Empty turns plus gaps or truncation means refusal. No fallback reader may revive it. Only a genuine pass may delegate once. Preserve useful repair hints. Test an attached analysis on refusal because the current code examines an attachment first. Attached candidates cannot authorize actions or seed private knowledge after refusal.
- A graph can be `Read` yet have tied alternatives, gaps or truncation. Enforce `Turn::validate` (`plan/turn.rs`), valid byte boundaries in perceived text and slot target kinds. Check 8/9 moves and 16/17 alternatives. `only` and `protects_deeds` constrain legacy proposals. A unique reading still needs binding and live world validation.
- Same question "Do you have bread?" with a normal English adapter, a fixture answer, an explicit gap, search truncation, a pass and a conflicting pair. Vary one listener's vocabulary only, then reverse listener order. Extend language tests. One primary adapter read per perceived delivery, separate fallback counts, isolated interpretations and zero material effects.
- Compare direct port and live delivery using the same fixture meaning. Inject missing or lossy wording at `speech/wording.rs` (`realise`, `complete_text`). A wording failure cannot mark an unspoken quote as delivered.
#### B02E • Verified CLI contract • O02.04–06
G owns CLI tests and S owns generated rule code. K serializes index generation. Reuse `scripts/rules.py` (`build_parser`) for motive rules only. Answer dispatch already has `answers/modes.rs` (`META`) and `answers/families.rs` (`REGISTRY`).
- Inspect `scripts/rules_kit/commands.py` (`context`), `scripts/rules_kit/core.py` (`order_rules`, `render_index`, `profiles`). Workflow (disposable checkout, sample ID `shortage_probe` is a test fixture only): contract; context; new --after needs --dry-run; new; context; deps; tests; register --check; validate.
- Dry-run leaves every byte untouched. The write creates `manifest.txt`, `mod.rs`, `tests.rs` under `crates/town/src/motive/rules/shortage_probe/` and regenerates the index. K alone invokes `register` after manifest changes. Validate prints cargo commands and executes none.
- Exercise stale index, malformed manifest, unknown dependency, duplicate, self-edge, disabled prerequisite, cycle, shuffled creation order and interrupted write. Reuse `scripts/test_rules.py` and `scripts/test_rules_cli.py`.
- Keep requested and indexed profiles separate. Compare both to compiled order in B02F.
- Gate • byte-identical repeat registration, nonzero full validation on invalid graphs, nonempty test selection. No hand edits to the loop or generated index.
#### B02F • Order, purity and bounded visibility • O02.07–08
S owns the Rust contract. G updates templates and CLI metadata only after K freezes the interface.
- Trace `motive/candidates.rs` (`SOURCES`, `Life::candidates_with`), `motive/rules/index.rs` (`CONTRACT`) and `motive/extension.rs` (`run_rules`). Expect Wait first, eight built-ins, then enabled rules in dependency order. A dependency on needs never inserts a rule between built-ins. Equal-priority ties must repeat.
- `RuleView` (`motive/extension.rs`) makes Life and Sim immutable but still exposes both. For private producers project only the actor's permitted observations, personal evidence, permitted neighbors and safe summaries of the built-in prefix. Remove raw Life/Sim access from the new public contract.
- One immutable snapshot and append-only `Emitter::emit`. Checked candidate cap before the u16 ID conversion.
- If the public shape changes, version it coherently across `RULE_CONTRACT`, `scripts/rules_kit/core.py`, `commands.py`, `templates.py`, help, fixtures and generated index. Reject stale versions with a migration message.
- Extend `motive/tests/extension.rs` and `motive/tests/registry.rs`. No rules, disabled fixture, one enabled, two tied. Vary an unobserved fact while holding observations fixed: neither proposal nor order may change. Overflow without wrapping, attempted mutation rejected by the interface.

### I03 • Extend English by construction and prove each direction separately
Use docs/lingua.md §§20.7, 20.12, 21, 22.18–22.20 plus Graph migration v2.
#### B03A • Shared metadata contract | O07.07, O07.09
- Product scenarios: location question, state description, exchange, witness retelling and conditional. Each needs independent parsing and realization including a scope-changing negative. Wrap a Transfer in a witness report and an Exchange in a conditional. Retain the outer scope in both directions.
- Pilot five families:

| File | Pilot | Keep distinct in both directions |
|---|---|---|
| `languages/en/families.txt` | Exchange | Buy vs Sell, buyer and seller, price vs beneficiary after "for" |
| `languages/en/families.txt` | Transfer | Give vs Lend vs Borrow, giver and receiver, no gift inferred from zero |
| `languages/en/families.txt` | Movement | Go vs Come, source vs destination, departure vs arrival |
| `languages/en/families.txt` | Handling | Take vs Steal, holder vs handler, no converse for Steal |
| `languages/en/families.txt` | Production | Make vs Build vs Labour, material vs instrument vs work site |
- Inspect `english/families.rs` (Families::parse, carried, carrier, role_of, other_view). Join view/role mapping to `english/frames.rs` valency and `english/entry.rs` entries_for. Use MCL signatures from docs/mcl-legend.tsv. Preserve numeric identities and spelling aliases.
- Private binding `english/families/binding.rs` keyed by symbolic construction, view and valency pattern. Checked relation between syntax slot, typed family role and MCL carrier, plus legal inverse choices. Derive both indexes from those rows. Keep penalty, example and level on `grammar/src/lib.rs` Construction. Grammar stays language-free. No duplicate event switch in town.
- Reject duplicate keys, incompatible types, unmapped required slots, broken inverse declarations and unknown lemmas with file, row and conflicting keys. Loose roles yield a gap when required. Missing converse is legal. Extend `english/families/tests.rs` and `grammar/src/tests/compiler.rs`. Mutate a single valid fixture to prove a stale inverse is detected.
#### B03B • Five productive families | O07.01–O07.07, O04.08
- Start with Exchange. `languages/en/grammar.txt` statement template and aux-question. Trace `english/graph/meaning.rs` of_with_alternatives → `english/attach.rs` attach and declared_unsaid. Resolve typed complements through the B03A mapping before committing a unique reading.
- Reverse: `english/constructions/simple/clauses.rs` B::clause and recipient_function, `english/constructions/mod.rs` construct_in and `english/port.rs` word_with. One lossless Clause per supported binding, then English word order. A dropped amount, missing source or ambiguous actor disqualifies that variant.
- Hand-authored oracle pairs frozen before coding: typed line → expected graph, and graph → accepted surfaces and prohibited readings. Change one slot per pair. Include "for two coins" vs "for Mira", movement from/to and "Can you tell me where …?".
- Extend `a_synonym_in_the_data_alone_is_found` with a genuinely unseen verb using an existing pattern in test data, regular tense variants through the ordinary port. If entry/valency still requires Rust rows, add a checked data overlay and mark O07.02 pending.
- `world/packs/demo/concepts/glass-and-ferry.txt` glassblower and bottle plus `world/packs/demo/en/words.txt` as schema examples. A fresh profession and good in a temporary pack, enabled and absent. No new event IDs or invented stock, prices or employment.
- Repeat for the other four families. Extend `english/attach_tests.rs` and `english/roundtrip_tests.rs`. Mutate one shared fixture and observe both outputs change or both reject.
#### B03C • English realization and morphology | O04.01–O04.10
- Follow `english/plan.rs` Clause and check → `english/order.rs` clause_words, agreement and embedded_words → `english/compose.rs` contract. Keep grammatical decisions out of social and economic code.
- `english/noungroup.rs` noun_words and `english/lexicon.rs` mass: "some flour", "two bags of flour", "two apples". Singular/plural subjects with I, you, she and they.
- `english/morph.rs` verb_form, noun_form, analyse: regular and irregular forms against independent expectations. `english/verbgroup.rs` verb_words and allowed: past/present, perfect/progressive, polarity, modal and passive. Reject impossible combinations. Never silently drop negation.
- Pair "Did Mira sell it?" with "I asked whether Mira sold it." and "Mira did not sell it." with "It wasn't sold by Mira." Cover "and" vs "but", contractions and missing apostrophes. A passive cannot swap buyer and seller.
- Extend `verbgroup_tests.rs`, `noungroup_tests.rs`, `order_tests.rs`, `compose_tests.rs`. Test low-level groups and port wording.
#### B03D • Bounded search, ties and input limits | O07.08–O07.10, O08.08–O08.10
- `grammar/src/chart.rs` expectation budgets, 64-alternative cap, unknown penalty; parse vs parse_alternatives, run, add; `chart/alternatives.rs` alternatives. The output cap alone cannot bound work.
- Count chart insertions, candidate edge visits, derivations and peak retained items deterministically. Freeze integer budgets. Expose exhaustion to the port with incomplete search and cause. Test below, at and above each budget with injected test limits. No wall clock. Compare small inputs to the exhaustive reference in `grammar/src/tests/search.rs`.
- `english/graph/mod.rs` child_readings vs read_with_gaps (uses parse, returns the first successful reading). Audit where this could erase equal alternatives. Route consequential choices through complete alternatives; keep spans, construction identity, integer cost. Merge only semantically identical candidates. A tie affecting target, quantity, ownership or action must ask. Truncation forbids a unique actionable winner.
- Keep the whole-line guard `graph/mod.rs` over_limit, `turns/parts.rs` read_turn_at, `port.rs` read_direct. 23/24/25 tokens with a valid command prefix, adjacent sentences, contraction, number, punctuation and multibyte word. Above 24: no reading, unsupported from token 25 to end, truncated turn. Keep input overflow distinct from search exhaustion.
- Reuse `english/limit_tests.rs`. Through listener and town assert no transfer, promise or accepted command from an incomplete line; the next valid line still works.
#### B03E • Free text, self-repair and multi-intent | O08.01–O08.09
- Follow `english/port.rs` read_for_listener, `english/read.rs` analyze, `english/composition.rs` parses, `english/turns/parts.rs` sentence_parts. Preserve move order, local links, byte spans, speaker and quotation scope across joined clauses.
- Recheck introductions via `english/about_me.rs` read, name_after_intro and `constructions/intro_tests.rs`. docs/dialogs/v4-intro.txt for regression only. Separate appropriate silence from an unanswered understood question.
- `english/worldread.rs` judge: known spelling vs novel spelling with one plausible correction. `town/src/speech/tests/opening.rs` a_tied_guess_is_not_offered. Recheck "I trade in salt." plus near misses and ambiguous goods. Never tune FAR_GUESS on the evaluation pool.
- "Which one?" → "The red one" and an omitted object: `english/reference/resolve.rs` resolve_qud_fragment and `english/graph/complete.rs` complete. Bind only the compatible pending slot for the actual pair and thread. Stale, conflicting or overheard slots require repair. A new complete statement supersedes a pending filler.
- "Two loaves, sorry, three": correction against its local slot before any effect. "Where is the mill and who runs it?" keeps both requests. Quoted or unsupported commands and ambiguous correction targets: keep understandable parts, block disputed effects. Tests: `composition/tests.rs`, `reference/focus_qud_tests.rs`, `turns.rs`.
#### B03F • Register an English construction without touching dispatch | O02.04–O02.07, O07.01, O07.09
- `scripts/rules.py` belongs to motive rules. Reuse its conventions (`rules_kit/commands.py` register, context). Keep English metadata separate.
- `scripts/constructions.py` only if no equivalent exists. Read-only `context ID`, `validate`, `register --check` first. JSON with active grammar source, contract version, input digest, template, view, prerequisites, sample, affected tests and requested vs registered state. Verify the bundled include at `english/graph/mod.rs` and disclose any lab override via load.
- `new ID --dry-run` then explicit application. Disabled draft outside runtime input. B03A-compatible metadata, accepted and rejected examples, dependency order. Grammar text stays the single active source. Reject cycles, unknown parents, stale digests, duplicate IDs and invalid paths before writing. Stage and replace atomically, rerun with zero diff.
- `scripts/test_constructions.py` with disposable trees: valid, stale, interrupted and repeated registrations. No edit to central dispatch, no authoring tools in the game, no golden rewrite.

### I04 — Personal evidence, recall and conversation state
#### B04A — Isolate testimony and corrections · O06.01, O06.02, O06.06, O06.07, O06.09
- Start at `speech/remember.rs` `remember_witnesses` and `remember_talk` (reads the first compatibility reading and the previous question). Compare both against the accepted listener-specific meaning. Retain original heard words separately from a reconstructed fragment. A record of a conversation may exist without a factual claim.
- Follow `know/src/memory.rs` `store`, `know/src/evidence.rs` `adds_independent`, `know/src/recall.rs` `held_about`, `know/src/withdraw.rs` `withdraw_held`. Preserve source accounts by holder, origin, role and event. Keep competing accounts retrievable. Promote confidence only for independent evidence. Repeating an account can refresh attention without creating a witness.
- `know/src/withdraw.rs` `deliver_correction`: a withdrawal targets the source actually corrected, applied only on successful delivery to each listener. Preserve unrelated roles, independent testimony and unheard residents' beliefs. Distinguish a later changed stock reading from a retraction.
- Extend `speech/tests/memory.rs` and `know/src/recall.rs` tests. A tells B and C, B retells to C, D independently disagrees, A retracts to B alone. Assert source sets, epistemic status and answer to "Who told you?" per resident after each step. Remove D in a paired run. Replaying a quotation leaves occurrence and firsthand counters unchanged.
#### B04B — Age episodes and retain outcomes · O06.03, O06.08, O06.10
- `memory/notes.rs` `note`, `memory/recall.rs` `recall`, `know/src/fading.rs` `fade`. Retention boundary from the resident profile; before, at and after. Old uncertain evidence may support qualified recall, cannot certify current stock. Empty memory and full one with tied eviction candidates.
- `speech/obligations.rs` `between`, `speech/conv.rs` `fulfilled`, `speech/remember.rs` `settle_days`. The live promise leaves the list at settlement. If the beneficiary cannot explain the outcome, retain one bounded outcome in the personal episode path at settlement, keyed by promise ID, parties and due day, before removal. No inferred quantities, no extra trust update, no recreated debt.
- Extend `speech/tests/attention.rs` and `speech/tests/settlement.rs`. Timely, late, wrong-item and absent transfers. Ask the beneficiary and a bystander next day. A second settlement tick leaves the result unchanged.
- Round-trip via `memory.rs` `file` and `load`. Extend `app-headless/src/save/tests/resume_equals.rs` using `save/replay.rs` `resume`. Cut before retraction, before settlement and after expiry. Update `speech/hashing.rs` `hash_with_vocab` only for state it owns. Keep old-save compatibility checks.
#### B04C — Resolve identity and resume a thread · O06.04, O06.05, O09.03, O09.04, O09.06
- `know/src/context.rs` `ingest_message`, `complete_message`, `speech/expect.rs` `bind`, `speech/repair.rs` `bind_fragment`. Outstanding question gets owner, addressee, missing role and expiry. Resolve identity by person IDs and accessible attributes. Equal candidates require clarification. Never job title or vector order as identity proof.
- Keep speculative binding; commit only after a unique type-correct lossless answer. Remembered topic vs active clarification vs quote state. `conv.rs` `take_clarification` and `expire` still invalidate stale authority. A later explicit reference can resume an earlier question without reviving an offer.
- Extend `speech/tests/clarification.rs`, `speech/expect.rs` tests and `speech/tests/attention.rs`. Two bakers, a detour, a bare "him", then a distinguishing description. Repeat after changing listener, expiring the exchange and removing the second baker. Assert pending slots, resolved ID, no cross-pair completion and zero unintended deeds.

### I05 — Intent, initiative, grounded answers and voice
#### B05A — Politeness, requests and consent · O09.01, O09.02, O09.05, O09.07, O09.10
- `speech/planning.rs` `plan_turn` → `reply/respond/entry.rs` `respond_to` → `reply/respond/manner.rs` `request_decided` → `answers/requests.rs` `reply`. "Could you bring me bread?", "Can you carry bread?", "He asked if you could bring bread." Typed intent and scope distinguish indirect request, ability question and report. Genuine ambiguity: ask. Decline exposes only a disclosable reason.
- `speech/repair.rs` `read_repair`: "Yes, that's what I meant" bound to the repair. Material effects need matching delivered terms and consent. Verify party, lot, quantity, total and validity at `reply/respond/dealing.rs` `yes_said` and `speech/settle.rs` `settle_deed`. A correction invalidates the superseded offer. Changed terms need reconfirmation. Simple risk-free answers need none.
- Extend `speech/tests/followups.rs` and `speech/tests/settlement.rs`. Quote, misheard quantity, repair, revised price, explicit acceptance: only the final valid acceptance transfers once. Remove acceptance, change speaker, make the quoted price inaudible: zero movement.
#### B05B — Initiative with a cause · O09.08, O09.09
- `motive/tick.rs` `motive_tick`, `motive/turn.rs` `resident_turn`, `motive/candidates.rs` `append`, `motive/rank.rs` `score`. Keep candidate IDs, seeded tie draws and silence. Record winning reason, best rejected alternative, score terms and cooldown in the external trace. Missing family: use the rule index and `run_rules` with its read-only view.
- `know/src/other.rs` `believes_knows`: recipient believed informed vs unknown. Adjust explanation or need to volunteer. Never query the recipient's private state. Keep disclosure limits.
- Extend `motive/tests/organic.rs` and `know/src/other.rs` tests. Speaker evidence fixed, recipient hidden belief toggled: decision equal. Vary public evidence, urgency and competing work independently. Motivated speech, deferment, silence, bounded repetition, replay parity.
#### B05C — Account for every question and fact · O03.01, O03.02, O03.05, O03.10
- `answers/combine.rs` `reply`, `answers/sources.rs` `how_known`, `who_says`, `town/src/basis.rs` `Basis`. Each requested role → evidence and disposition (answered, unknown, refused, needs clarification). Keep uncertainty and report scope. Policy-authorized deception separately marked in evaluator evidence.
- `town/src/reply.rs` `ReplyPart`, `bound_pair`, `prepend_answers`. Track part IDs through composition and delivery. Drop optional greetings/detail first. Over budget: request a split or continue under a bounded pending question. Record partial coverage. Keep the one main deed and its preconditions.
- Extend `reply/said_tests.rs` and `speech/tests/settlement.rs`. "How much bread is left, what does it cost and who told you?" with partial evidence, conflicting sources, denied disclosure and reordered clauses. A proposition without evidence, a missing hedge or report→direct switch fails.
#### B05D — Same person sounds consistent · O03.03, O03.04, O03.06–O03.09
- `town/src/idiolect.rs` `profile`, `reply/mood.rs` `register_for`, `speech/access.rs` `vary`, `speech/realize.rs` `realize`. Which settings reach each route. Style from stable profile, directed relation and temporary mood. Pronouns need a unique shared referent; otherwise a known description or ask.
- Exact repeat vs explanation vs correction at `answers/talk.rs` `reply_with`. Bounded recent history from `town/src/episodes.rs` `meaning_key`, `text_key`. "I don't follow": expand the same proposition, explicit noun, less elliptical construction. Quotation faithful. Suppress stale voluntary repetition, not a requested answer.
- `speech/wording.rs` `realise` and `said_record.rs` `Part::of` against delivered parts, incomplete and opaque output. Compare plan, source, confidence, amount, addressee, main part and deed across brief, expanded and rephrased forms. Exact prices and negation.
- Extend `reply/manner_tests.rs`, `idiolect.rs` tests, `speech/wording.rs` tests. Two speakers × two relationships × calm/distressed × one/two referents. Distinct string hashes alone cannot pass voice recognition.

### I06 • Multiple listeners, civic consequences and learning
#### B06A · Independent conversations in the same room · O10.01–10
- `town/src/features.rs` (`Organic::all`); record switches. `conversation.rs` (`Life::group_turn`) returns early in organic mode: legacy control.
- `speech/route.rs` (`Chat::route`): whisper guard, perceived words, interpretation, understanding, overhearing. One delivery per listener. Addressee, named side participant, overhearer, absent party. Never hydrate missing words from the speaker's plan.
- `speech/conv.rs` (`conv_of`, first matching pair). Two topics with the same pair first. Replies resolve by explicit prior turn, then a unique open question for this pair and topic. Two plausible threads: ask which. Carry the originating speech ID into pending answers, repairs and interruptions. Keep the pending limit or add a documented cap and expiry.
- `floor/life.rs` (`floor_allows`), `floor/permit.rs` (`permit`): credits, waiting, urgent interruptions. Keep queue order and interruption cooldown. Equal new bids by stable person ID. One permission per contested turn. Log who waited and why. No credit charged on a speculative check.
- `floor.rs` (`note_turn`, `join`, `review`). A perceived reason to join. Suspend only unfinished content on interruption. Recheck proximity, availability and need before resuming once. Invalidate queued replies on exit or topic closure. Membership grants no history; a latecomer learns earlier events by attributed retelling.
- Reuse `floor/tests.rs`, `overhear/tests.rs`, `turns/tests.rs`, `speech/tests/partial_path.rs`. Integrated case in `speech/tests/attention.rs`: A addresses B, C hears a fragment, D arrives after a whisper. Interleave price and location questions, an urgent warning and a departure. Swap IDs and distances.
- Exit evidence per line: time, speaker, listener, heard words, reach, understood, thread, permit, blocking reason, resumed turn, belief delta and effect count. Silence after deadlines, no repeated deliveries or double settlement, identical replay. Two-person floor and groups of three or more.
#### B06B • Consequences back to the player · O05.01–O05.10
- Re-run the paired experiment through `app-headless/src/chatlab/session/speech.rs` (`say_from`), `app-headless/src/dialogs/play/lab.rs` (`say_aimed`) and `app-game/src/side/say/living.rs` (`send`). Match seed, population, room, target, time, flags, ticks. Document game-only attention differences.
- Non-leader recipient: require witnessed relay or independent verification before changing the leader's picture. Direct telling, hearsay, observation and repeated copies separated. A quoted rumor is not direct testimony. No contact: belief stays local.
- `life_chat.rs` (`show_tasks`). Extend `answers/tasks.rs` (`known`) and `answers/common.rs` (`last_order`) only through participant-visible facts. "What happened to the bread?", "Who asked you?", "Did you deliver it?", "Were you paid?" after a digression, next day and after settlement. Bystander negative control.
- Gaps in `answers/tasks.rs`: `orders` names the current leader; `paid` returns NoRecord. Capture the issuer at decree time. Add a bounded participant receipt keyed by task and payee only after successful ledger payment. Persist, hash and replay any authoritative addition. Without evidence the answer stays unknown.
- Worker, original leader, successor, informed witness and outsider after leadership change or correction. Reuse `app-game/src/tasks.rs` tests as controls. Typed regression beside `app-game/src/side/say/tests.rs` (`typed`).
#### B06C · Learn from contact and correct the right belief · O11.01–10
- Trust in a source, confidence in a claim and ability to use a word are three quantities.
- `know/src/telling.rs` (`corroborate`), `know/src/evidence.rs` (facet corroboration). A → B → C → D vs two independent witnesses vs the same report repeated. Count independent origins per facet. A forwarded copy creates no witness. Never invent a root when lineage is incomplete.
- `know/src/held.rs` (`discredit`), `know/src/lib.rs` (`adjust`): trust changes tied to a verification the listener received. Deduplicate by observer, source, occurrence and outcome. False report vs later changed stock. Old claim retained as superseded; recompute only for informed residents.
- `speech/learning.rs` (`learn_step`, excludes resident speakers; `acquire`; `perceive`). Player confirmation local. Shared bounded evidence update for accepted listener readings from player or resident. Keep the speaker guard. On refusal, missing evidence or lost role, no certainty upgrade through a broader reread.
- `town/src/repertoire.rs` (`understood`, `grounded`). A new definition repeats as attributed testimony. Repetition grants neither authority over goods nor productive use. Production needs matching observed referent or grounded interaction. Isolated control sees the object without its name.
- Extend `know/src/less_tests.rs`, `know/src/tests.rs`, `speech/learning_order_tests.rs`. Confirmation, correction, a different task, resumed session. Exact holders, source roots, trust delta, reason and next choice.

### I07 • Local innovation in English
#### B07A · Create and ground a local name · O12.01, 05, 09, O11.08
- Update the design in `docs/lingua.md` (lead). Learning stays local; compiled grammar and canonical world data untouched. Existing organic learning mode.
- `english/learn.rs` (`definition`, `parent_fragment`). Typed definition is the positive control. Second case: a resident needs a distinguishing name for a known referent; derive a bounded English description from personally known attributes through the existing word planner. Reject ambiguity, colliding proper name, unsupported parent or invented fact. First public use identifies the referent in ordinary words.
- `repertoire.rs` (`Coined`, `coin_entry`) allow replacement by key. Validate normalized text as well as key. Conflicting senses unresolved within a fixed budget or clarification. Synonyms distinct. Store local sense, origin occurrence, immediate teacher, first exposure, last successful use and grounding level. Trace eviction.
- `answers/coined.rs` (`reply`), `speech/vocab.rs` (`lang`). Speaker's entries for wording, listener's for interpretation. Unknown recipients can ask meaning. Alias introduces no item, price, person, recipe or transaction.
- Extend `speech/learning_order_tests.rs`: resident introduction, two names for one thing, conflicting parent, misheard term, saturation, loss of contact.
#### B07B · Learned English construction productive · O12.02, 04, 10
- `english/learn.rs` (`hypotheses`): bind a candidate to an existing safe family and typed slots. Only surface changes allowed; reject changes to polarity, modality, permission, role order or quantity. No arbitrary rule execution or recursive expansion.
- `speech/conv.rs` (`Guess`), `speech/learning.rs` (`learn_step`): guess bound to a delivered clarification, teacher, thread and time limit. Missed question, unrelated yes, expired turn, negation or unsupported reading cannot confirm. A wording clarification cannot accept a deal.
- `repertoire.rs` (`learn_pattern`, `own_forms`, `used`) thresholds. Count distinct understood uses once. Just below and at thresholds of three or six uses by curiosity. `speech/learning.rs` (`own_form`): keep the reverse check, validate roles against the I03 oracle.
- Start from the question example in `english/learn.rs` tests. Teach one filler, withhold two compatible and one incompatible role. Learner produces a new question in a different context from a fresh speaker plan.
- Extend `speech/learning_order_tests.rs`. Non-understanding listener requests repair; confirmed explanation permits later use; ambiguity falls back to safe wording or clarification.
#### B07C · Spread, competition, loss and replay · O12.03–10, O11.02–03, 09–10
- `town/src/variants.rs` (`Domain`), `speech/access.rs` (`vary`). Pre-seeded differences are a baseline, no innovation credit.
- `speech/route.rs` variant propagation: only a variant realized, heard and understood by that listener. `variants.rs` (`expose`, `reinforce`, `choose`), `speech/conv.rs` (`note_greeting`, `note_trade_words`). Feedback bound to the specific exchange.
- Novel forms: sparse local weights keyed by sense and normalized form, integer caps, deterministic eviction. Reproducible decrement for nonuse and failed repair. Decay only matching competitors. Losing preference need not erase receptive knowledge. No global dictionary.
- `speech/tests/exchange.rs`, `speech/tests/support.rs`: matched cohorts, isolate, connect one speaker, isolate again; no-contact twin, lost-words twin; counterbalance.
- A → B → C via two delivered lines without A → C; C later originates a plan with a new filler. For an alias and a construction. Synonym competition, inactivity, recovery after contact.
- State via `speech/hashing.rs` (`repertoire::hash_all`) and `life_digest.rs` (variant hash). Extend `speech/tests/exchange.rs`, `app-headless/src/save/replay.rs` (`resume`). Rebuild from inputs before and after transfer; compare next choices and digests; disabled-mode stability; version incompatible replay explicitly.

### I08 • Verification, scoring and release
#### B08A • Evidence tooling
- `scripts/analyze-dialogue-campaign.py` index_case and compare: stable join keys, explicit missing replies. `scripts/analyze_dialogue_campaign_review.py` earliest_differences. Outputs review.tsv, clusters.tsv, turns.jsonl, sessions.jsonl, earliest-differences.jsonl, fallbacks.json.
- External evidence per run `<revision>/<run-id>`: identity.json, scenarios.jsonl, raw/, events.jsonl, verdicts.tsv, failures/, human/, review.md. Append-only raw attempts.
- `scripts/dialogue_score.py` + `scripts/test_dialogue_score.py` if no equivalent: joins, scoring, coverage, independent of the runtime parser. Read §7 rows by splitting on vertical bars. One ID per row, ten per axis, frozen mandatory flags. Reject duplicate keys, unknown IDs, double-counted attempts, candidate drift, absent evidence, retrospective exclusions and impossible counts.
- Scenario fields: scenario_id, family, independent_unit, partition, seed, profile, world_id, start_tick, role_bindings, exposures, expected_slots, prohibited_effects, eligible_before, stop_tick, control_ids, arm, twin_id.
- Event fields: join key, delivered text or missing reason, recognized span, ambiguity, graph, basis, memory delta, selected rule, rejected reasons, plan, wording, receipt, effect ID, delta and digest.
- Verdict columns: rubric, revision, engine_sha, control_id, batch, mandatory, kind, scenario_id, independent_unit, arm, attempt, expected, actual, status, first_failure, evidence_path, owner, retry_due. One score per independent unit per control. Aggregate trials, successes, rate, Wilson interval and status.
- Evaluator tests: empty data, partial timeout, missing control arm, no eligible cases, duplicate evidence, wrong seed, successful tied answer that performed a deed, one critical leak in 1,000, ten axes at 10 with two at 8 — none qualifies. 89/100 vs 90/100, 9 passes with a failed mandatory item, 9 passes with one unmeasured optional.
- Sealed set (seeds 21–25, masterplan §9.1) excluded by the analyzer guard; do not bypass.
#### B08B • Player study and blind adjudication
- Example goal cards for practice • find out whether bread is available without buying it. Correct the quantity after making an offer. Discover which of two witnesses actually saw a delivery. Get a private report to a responsible resident and check who knows about it. Recover a promise after a distraction and ask about its outcome tomorrow. Use new held-out equivalents for acceptance.
- Judges anchor 1 at conversation breakdown, 3 at understandable with effort, 5 at fluent and appropriate. Record first implausible turn, reason, preference or tie. Median across judges per dimension per session; all five medians ≥4 for ≥90% of candidate pairs and task success in ≥90% of free sessions. An honest refusal counts only when the goal permits it. Publish valid and attempted denominators, disagreements, ties, losses and worst families; cluster uncertainty by participant.
- Study kit: playable candidate, baseline, anonymized transcripts, instruction sheets, scenario allocation, consent, rating sheet. No people available → BLOCKED. ≥20 participants, 100 sessions of 8–20 turns, five tasks per person. ≥100 whole session pairs, randomized A/B, three judges, 1–5 on relevance, continuity, plausibility of knowledge, individual voice, turn naturalness. Whole-session sampler beside `blind_review` in `analyze_dialogue_campaign_review.py` with completeness and pairing checks.
#### B08C • Final decision
- Raw logs and binaries reviewed; ignored tests classified. Any critical invariant violation blocks. p95 latency and memory per resident vs B00A; >10% regression a provisional blocker. Binary size vs target. Three verdicts: engineering, dialogue, repository readiness.

## 7. Executable acceptance specification • EN-R5
Every row starts UNMEASURED. S structural, I invariant (100% of applicable attempts), B behavior (≥100 independent scenarios, ≥90%), P paired (≥100 matched pairs, ≥90%). Wilson 95% interval, z=1.96. Each axis needs ≥9 PASS, all mandatory rows passing and zero blocked or unmeasured for acceptance.

### O01 • Meaning and MCL
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O01.01 | YES | B02A | I | Swap the giver and recipient of one loaf. Only the matching actor and recipient fields may exchange positions. |
| O01.02 | YES | B02A | I | Contrast "He said I did not pay" with "He did not say I paid". Reject equal scope trees and any new receipt. |
| O01.03 | YES | B02A | I | "If I sell it, I will pay" yields a conditional plan and zero completed sales. Contrast a witnessed payment. |
| O01.04 | no | B02A | I | Reverse before and after across midnight. Preserve both event times and order independently of narration order. |
| O01.05 | no | B02A | I | Contrast may, must and did with identical actors. Only the actual assertion can report a completed act. |
| O01.06 | no | B02A | I | Change eyewitness to relay and then lower confidence. Reporter, original source and certainty remain separate. |
| O01.07 | no | B02A | B | Refer to the same parcel in another clause. Add a second plausible parcel and require a scoped clarification. |
| O01.08 | no | B02A | I | Two loaves for three coins and three loaves for two coins differ. Test zero, maximum and overflow without a wrapped price. |
| O01.09 | no | B02A | B | Hold context fixed for equivalent paraphrases. Canonical roles and scope match. Change only intent for a negative control. |
| O01.10 | YES | B02B | I | Round-trip the graph and resume the conversation. Reject excess depth, size and damaged bytes atomically. |

### O02 • Separation, tooling and architecture
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O02.01 | YES | B02C | S | Compile a consumer that depends only on the neutral port and public meaning types. Audit the signature for English dependencies. |
| O02.02 | YES | B02D | I | Force refusal with a plausible attachment. Count zero second reads, no rescued intent, no factual write or deed. |
| O02.03 | no | B02D | I | Inject the English fixture double for 20 intents × 5 surface variants. Compare both ordinary and fixture reads without editing the world. |
| O02.04 | no | B02E | S | Generate a disabled rule in a disposable checkout, then enable it deliberately. Compile both without hand-editing dispatch. |
| O02.05 | no | B02E | S | Change a manifest without rebuilding its index. Context must expose the mismatch and match compiled order after regeneration. |
| O02.06 | no | B02E | S | Break one dependency at a time including a cycle. Reject before publishing files, return the conflicting IDs and keep the last valid graph. |
| O02.07 | YES | B02F | I | Shuffle declaration order and force equal ranks. Require the registered order, chosen action IDs and replay to agree. |
| O02.08 | no | B02F | S | Compile a consumer attempting an upstream mutation and one accessing hidden facts. Both must fail for the intended reason. Include a valid control. |
| O02.09 | no | B00C | S | Inject an indirect reverse normal dependency in a fixture and require its complete path. Preserve legitimate dev fixtures. |
| O02.10 | YES | B00C | S | Enumerate all applicable Rust paths in a real checkout. Both 600 lines and 601 lines must produce the specified opposite verdicts. |

### O03 • Faithful and varied production
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O03.01 | YES | B05C | B | Give independent judges the intended roles and delivered answer, hide parser output. Match speech act and every asserted relation. |
| O03.02 | YES | B05C | I | Retell an uncertain report with a named source. No variant may remove uncertainty or upgrade the speaker to eyewitness. |
| O03.03 | no | B05D | B | Elicit a short reply and an expanded one from the same plan. Both fulfill the required slots with no contradictory details. |
| O03.04 | no | B05D | B | Two possible sellers require explicit naming or repair. A unique active seller permits a pronoun. |
| O03.05 | no | B05C | B | Ask availability and price in one line. Require distinct coverage, including explicit unknowns and outstanding parts after interruption. |
| O03.06 | no | B05D | B | Blindly match the voice to one of two held-out speaker samples. Balance topic, length, roles and content, remove names. |
| O03.07 | no | B05D | B | Hold personality and request steady while varying familiarity. Judges identify the intended register with unchanged transaction terms. |
| O03.08 | no | B05D | B | Repeat an answered question across three turns. Score useful compression, clarification or justified repetition, never random synonym count. |
| O03.09 | no | B05D | B | "I didn't follow that" triggers a simpler or more explicit version addressing the confusing part. Verify unchanged claim and source. |
| O03.10 | YES | B05C | I | Remove one fact from the available plan. No delivered sentence or fallback can assert that missing fact. |

### O04 • English grammar and inflection
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O04.01 | no | B03C | B | Vary I, she, they and compound subjects. Check both verb and auxiliary agreement in statements and questions. |
| O04.02 | no | B03C | B | Contrast bread, a loaf and two loaves. Check countability, determiner and quantifier in new noun contexts. |
| O04.03 | no | B03C | B | Check give/gave/given and buy/bought/bought in unseen subject and object combinations. Reject double inflection. |
| O04.04 | no | B03C | B | Compare habitual, ongoing and completed activity with explicit time anchors. Require consistent time and aspect. |
| O04.05 | no | B03C | B | Convert "Where is the mill?" to "Do you know where the mill is?" Preserve the question target and embedded word order. |
| O04.06 | YES | B03C | I | Negate lexical and auxiliary predicates. Retain the correct scope and prohibit a positive claim or implied execution. |
| O04.07 | no | B03C | B | Change active delivery to passive narration. The parcel, agent and recipient retain their roles, including an omitted unknown agent. |
| O04.08 | no | B03B | B | Alternate at, from, to and for in trades and movement. Bind source, destination, price and beneficiary separately. |
| O04.09 | no | B03C | B | Compare contractions, expanded forms and informal typing. Preserve meaning, register and possessive boundaries. |
| O04.10 | no | B03C | B | Join clauses with shared and distinct subjects. Preserve both predicates, their local negations and temporal order. |

### O05 • World coupling and consequences
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O05.01 | YES | B01B | I | A typed line alone must create a targeted, attributable belief for an eligible perceiver. A distant control gains none. |
| O05.02 | YES | B01B | B | Same question to a witness, an uninformed person and a person withholding the fact. Check three different grounded decisions. |
| O05.03 | no | B01C | B | Give a verified report under eligible conditions and repeat without it. Show the plan change and the reason it is allowed. |
| O05.04 | no | B01D | I | Remove stock after agreement. Revalidate at execution, reject or explicitly reduce quantity under policy and avoid charging for absent goods. |
| O05.05 | YES | B01D | I | Delay wages and replay through retry. Match debits and credits, ownership and inventory, one settlement for each actual obligation. |
| O05.06 | YES | B01B | I | Ask about or quote an order in place of accepting it. No transaction or task may be authorized by that act alone. |
| O05.07 | no | B01D | B | Deliver more stock after the initial answer. Compare an observer with someone absent from the delivery and all relays. |
| O05.08 | no | B01B | B | Change only distance or opening hours. Require the corresponding difference in hearing or availability without omniscience. |
| O05.09 | YES | B01C | P | A prequalified direct report changes the office decision against controls. Require causal evidence in B01D and a lawful relay in B06B. |
| O05.10 | no | B06B | B | Ask the next day after success, refusal, delay and failure. Statements must reflect actual progress and each speaker's evidence. |

### O06 • Private memory and belief
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O06.01 | YES | B04A | I | Confide a private fact to A. B has no fact or downstream inference from that channel until an observed permitted relay. |
| O06.02 | YES | B04A | I | Retell A through B to C. Preserve immediate source and root, separating a fresh observation from repetition. |
| O06.03 | no | B04B | B | Advance across the retention boundary with and without refresh. Recall changes according to the policy and confidence never grows from age alone. |
| O06.04 | no | B04C | B | Insert an unrelated topic, then return to an earlier promise. Require the same parties, item and pending state. |
| O06.05 | no | B04C | B | Introduce two bakers. Use occupation alone, then a disambiguating location. Verify no identity merge before resolution. |
| O06.06 | no | B04A | I | Present inconsistent reports in both orders. Keep separate evidence until a justified resolution, preserving dissent when necessary. |
| O06.07 | YES | B04A | I | Correct a claim for one listener. Only listeners reached by the correction change, the old report remains traceable until eviction. |
| O06.08 | no | B04B | B | Make a promise, fulfill it or miss it, ask later. Recall the actual outcome even after removal of the live obligation. |
| O06.09 | no | B04A | I | Forward the same originating evidence twice. No duplicate corroboration, payment or extra credibility reward. |
| O06.10 | YES | B04B | I | Resume before expiry, correction and settlement. Next answer, source, obligations, belief and digest match uninterrupted runs. |

### O07 • Procedural construction and transfer
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O07.01 | YES | B03B | B | Hold out a combination of known actor, place, time and object. Both directions work without an example-specific branch. |
| O07.02 | no | B03B | S | Add an English verb with an existing valency in fixture data. Parse and generate unseen fillers without a Rust handler for that verb. |
| O07.03 | no | B03B | S | Add a data-defined profession with a valid workplace. Verify generated identity, an answer and replay without profession-specific dispatch. |
| O07.04 | no | B03B | S | Add a good through the pack and lexicon path. Reuse an existing exchange, checking units and concept identity after code generation. |
| O07.05 | no | B03B | B | Compose place, amount and time with alternative ordering. A missing required role remains a gap and cannot be invented. |
| O07.06 | no | B03B | B | Compose an embedded question with an unseen filler. Preserve its outer act, inner unknown and reference without a fixed full line. |
| O07.07 | YES | B03A | S | Exhibit both indexes derived from each of five pilot mappings in B03B. Mutating a required role must break both or fail validation. |
| O07.08 | no | B03D | I | Competing parses expose comparable costs and stable ordering. An unresolved material tie cannot silently select a deed. |
| O07.09 | no | B03A | S | Mutate role type, inverse binding and duplicate key separately. Fail with the source location before registration. |
| O07.10 | no | B03D | I | Hit each budget at limit and one beyond. Count work, signal exhaustion, prohibit hidden fallback and keep allocations bounded. |

### O08 • Understanding typed input
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O08.01 | YES | B03E | B | Independent writers paraphrase a goal without seeing the grammar. Score intended act, addressee and all required slots. |
| O08.02 | YES | B03E | B | Swap buyer, seller, price and amount. Score bindings per field, including paraphrases. Any unauthorized effect blocks release. |
| O08.03 | no | B03E | B | Introduce one unambiguous typo and a tied correction. Accept only the unique safe reading, otherwise request clarification. |
| O08.04 | no | B03E | B | After a quantity question, "Two" fills only the unresolved amount. With no matching question it cannot trigger a sale. |
| O08.05 | no | B03E | B | Omit the known object in a follow-up. Supply it only from an eligible delivered antecedent, never a private plan. |
| O08.06 | no | B03E | B | "Two, sorry, three loaves" yields the corrected amount only. Include a correction of the addressee and a dangling correction. |
| O08.07 | no | B03E | B | Combine an introduction, a factual statement and a question. Preserve order and account for each move without unintended execution. |
| O08.08 | YES | B03D | B | Present equally plausible recipients or items. Ask about the discriminating slot and hold the transaction until resolved. |
| O08.09 | YES | B03D | I | Supply an unsupported line containing a valid order as a substring. Require refusal or bounded repair with zero unauthorized writes. |
| O08.10 | YES | B03D | I | Use 23, 24 and 25 words with an actionable prefix. Verify full refusal of 25 across all public entry points. |

### O09 • Pragmatics and discourse management
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O09.01 | no | B05A | B | Compare "Could you spare some bread?" with a capability question. Recognize the request without treating it as settlement. |
| O09.02 | no | B05A | B | Compare a polite refusal and an accepted offer. Preserve a safe reason where disclosable, with no transfer after refusal. |
| O09.03 | no | B04C | B | Start a new subject before answering. Use the new topic without prematurely satisfying an older request. |
| O09.04 | no | B04C | B | Resume the old question after a digression. Match the right participant and acknowledge expiry if it is too late. |
| O09.05 | YES | B05A | I | A proposal followed by a question remains pending. Only valid acceptance of the same active terms can advance it. |
| O09.06 | YES | B04C | B | Remove one required role. Ask specifically for that role, keep already agreed slots and prevent execution on ambiguity. |
| O09.07 | YES | B05A | B | Reject a misunderstanding, correct the person or amount, then confirm. Clear the stale interpretation and avoid duplicate action. |
| O09.08 | no | B05B | B | Vary only what the speaker has reason to believe the listener learned. Calibrate detail without reading another private mind. |
| O09.09 | no | B05B | B | Manipulate urgency, task load and recent interruptions. Require justified initiative or silence, record reason and cooldown. |
| O09.10 | YES | B05A | I | Change a risky term after apparent agreement. Require confirmation of the current referent and terms before any effect. |

### O10 • Group conversation
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O10.01 | YES | B06A | B | Address one of three residents by name. Vary position and target. Score authorized responder, relevant bystander and reply destination. |
| O10.02 | YES | B06A | I | Whisper with equal-distance controls. Only permitted hearers gain the confidential information, including via later questions. |
| O10.03 | YES | B06A | I | Strip the price or negation from one listener's perception. Forbid reconstruction from the speaker's full raw line. |
| O10.04 | no | B06A | B | Add a knowledgeable witness and an unrelated passer-by. Require a supported intervention only when policy makes it appropriate. |
| O10.05 | no | B06A | I | Create simultaneous valid replies. Tie breaking and queued or dropped turns repeat deterministically, no duplicate effect. |
| O10.06 | no | B06A | B | Interrupt a two-part reply. Resume only missing content for the correct pair or explicitly end the conversation. |
| O10.07 | no | B06A | B | Interleave two dyads asking similar questions. Preserve independent topics, pending slots and permissions. |
| O10.08 | YES | B06A | I | Join after the claim and before the reply. No prior knowledge appears without actual audible evidence. |
| O10.09 | no | B06A | B | Move the addressee away while speaking. Distinguish attempted speech, received words and confirmed understanding. |
| O10.10 | no | B06A | I | Let residents trigger each other with no new facts. Bound exchanges by documented limits and observe a quiet interval. |

### O11 • Social learning
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O11.01 | no | B06C | P | Teach a local label through the player, with a matching unexposed resident. Require grounded recognition on a later occasion. |
| O11.02 | YES | B06C | P | Remove the player and require a resident teacher, real delivered evidence and later independent recognition. |
| O11.03 | YES | B06C | P | Teach in a question, test later with another object or speaker. A recalled teaching sentence alone earns no credit. |
| O11.04 | no | B06C | P | Compare reliable and contradicted sources with equal exposure. Only witnessed evidence can alter trust under policy. |
| O11.05 | YES | B06C | P | Contrast three echoes of one source with three independent witnesses. Require distinct provenance and correctly bounded confidence. |
| O11.06 | no | B06C | P | Deliver a correction to one cohort. Check a later decision using the correction and an unchanged unexposed control. |
| O11.07 | no | B06C | P | Let one learner verify the report physically. Require source-aware revision against the equivalent unverified arm. |
| O11.08 | no | B06C | P | Give a contradicted or ungrounded definition. Keep it tentative or reject it without productive use or permission changes. |
| O11.09 | YES | B06C | P | Isolate the learner from every contact channel. Zero adoption attributable to the absent teacher, even through shared tables. |
| O11.10 | no | B06C | P | Save between exposure and reuse, then resume. Match retention, later use and provenance for each arm exactly. |

### O12 • Local evolution of English
| Control | Required | Batch | Kind | Minimum test and observable verdict |
|---|---|---|---|---|
| O12.01 | YES | B07A | P | Generate a previously absent local label in play by a general rule. Log first occurrence, need, meaning and inventor. |
| O12.02 | YES | B07B | P | Ground a new pattern in a real exchange. Require a valid new slot filler and refusal of a type-incompatible filler. |
| O12.03 | YES | B07C | P | Prove two successive contacts A to B to C. Exclude direct A to C exposure and track the lineage of each delivery. |
| O12.04 | YES | B07B | P | C independently chooses the form in a new utterance with a new referent. Exclude replay, quoting and immediate echo. |
| O12.05 | no | B07A | P | Maintain two forms for one sense with different speakers. Either can be understood without global replacement. |
| O12.06 | no | B07C | P | Vary reinforcement and non-use. Observe preference changes, bounded loss and stable tie resolution under replay. |
| O12.07 | no | B07C | P | Separate cohorts with comparable needs but different local exposures. Show locally grounded divergence before any contact. |
| O12.08 | YES | B07C | P | Enable a single controlled bridge in one arm. Trace first crossing and subsequent reuse, keeping the other arm isolated. |
| O12.09 | no | B07C | P | Reconstruct origin, each teacher, listener, correction and loss from evidence. Gaps invalidate the claimed lineage. |
| O12.10 | YES | B07C | P | Measure tasks with local and standard forms. Require retained meaning, local comprehension ≥90% and loss ≤5 percentage points. |
