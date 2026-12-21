# S2 cards (Town conversation). Inspect first; edit only for a demonstrated gap.

## S2 investigations (handoff §3)
1. Follow route -> interpret -> engage -> reply accounting -> wording -> waiting. Capture utterance, listener, perceived words, chosen reading, blocked reasons, requested parts, offered plan and delivered parts. Compare the same input with the price removed and with explicitly refused analysis. The trace must not alter a draw, score or digest.
2. Cold and greeted visitor cases separately. Use docs/dialogs/v4-intro.txt, introductions followed by a question ten minutes later, changed name, busy listener, former trade, unknown adjective. Require grounded reaction, precise repair or justified silence. Do not reward a generic acknowledgment for a known answer. Pair with S3's testimony privacy tests.
3. "Do you have bread and how much is it?" then interrupt after one part. Resume only outstanding content. Repeat after departure, after ten minutes, with a different buyer, after a changed offer. "I didn't follow" requests a rewording, not a second payment. Compare speaker voices with names removed; keep terms, certainty and sources intact.

## Cards
F139 crates/town/src/answers/coined.rs:23 reply — Answer a local label only from the speaker's own grounded sense. Ask about disputed meanings.
F140 crates/town/src/answers/common.rs:144 last_order — Resolve original task issuer across leadership changes. No current-office substitution.
F141 crates/town/src/answers/families.rs:535 task_outcome — Compare family precedence before and after registration. Specific task questions survive generic answers.
F142 crates/town/src/answers/frames_q.rs:293 resident — Resolve frame questions against the correct participant and topic. Detect incomplete coverage.
F143 crates/town/src/answers/requests.rs:185 refusal — Separate possibility, request, refusal and consent with changed price and actor.
F144 crates/town/src/answers/sources.rs:65 withhold — Keep teller and original source distinct. Withhold undisclosable information without fabricating ignorance.
F145 crates/town/src/answers/talk.rs:62 unsure — Follow-up wording references the active partner, not another speaker's private question.
F147 crates/town/src/basis.rs:33 is_report — Carry explicit evidence basis for each claimed answer. No plan is evidence of completion.
F163 crates/town/src/features.rs:66 NAMES — Verify full and dev-talk switches separately. No enabling a feature secretly in the acceptance fixture.
F171 crates/town/src/idiolect.rs:141 toward — Same speaker under emotion changes; two different speakers under matched conditions.
F180 crates/town/src/motive.rs:395 trace — Motive selection deterministic after registering new producers. No side effects on proposal.
F181 crates/town/src/motive/candidates.rs:101 extension — Compare Wait, fixed built-ins and enabled extensions, scoring identical observations in stable order.
F182 crates/town/src/motive/extension.rs:181 run_rules — Candidate cap before ID narrowing. Producers restricted to permitted observations; append-only output.
F183 crates/town/src/motive/rank.rs:109 terms — Deterministic tie resolution; preserve existing rank order on unchanged proposals.
F185 crates/town/src/motive/say.rs:39 say_candidate — Rejected proposals cannot consume a speaking turn or mark a guess as said.
F186 crates/town/src/motive/tests/extension.rs:94 tied — Inject disabled, enabled and tied rules in a disposable checkout. Compare prefix and winner.
F187 crates/town/src/motive/tests/organic.rs:190 cand — Initiation with hunger, prior reply, task load and cooldown controls.
F188 crates/town/src/motive/trace.rs:13 TRACE_KEEP — Explain first losing reason and winner without changing random draws or state hash.
F189 crates/town/src/motive/turn.rs:182 proposable — Justified silence and bounded repeated initiative when no new facts arrive.
F192 crates/town/src/pin_said.rs:124 run_seed — Inspect the first changed pinned speech line against a semantic oracle before updating references.
F193 crates/town/src/player_facts.rs:213 read — Identity replacement versus durable facts. Preserve kin direction, age and previous profession.
F194 crates/town/src/player_facts/plans.rs:7 who_np — Recall plans use the correct person and tense. Unknown facts cannot become asserted.
F195 crates/town/src/player_facts/tests.rs:11 Town — Recheck cold, greeted and renamed visitor inputs followed by ten-minute recall.
F199 crates/town/src/reply.rs:298 bound_pair — Keep selected reply and coverage attached through realization and interruption.
F200 crates/town/src/reply/accounting.rs:29 PartId — Map each question part to answer, refusal, repair or pending state. No double credit.
F201 crates/town/src/reply/accounting_tests.rs:11 one — Ask about stock and price. Interrupt after the first answer and resume only the missing part.
F202 crates/town/src/reply/conversing.rs:92 lapsed_plan — Vary politeness and familiarity with unchanged factual content. Reject repetition loops.
F203 crates/town/src/reply/respond/dealing.rs:111 yes_said — Fresh consent after any changed term. A clarification is never payment.
F204 crates/town/src/reply/respond/entry.rs:235 join_sentence_answers_of — Branch precedence for introduction, ongoing question, task outcome and generic greeting.
F205 crates/town/src/reply/respond/rest.rs:99 ability_asked — Trace the last fallback. Count empty acknowledgments when a specific answer was available.
F206 crates/town/src/reply/types.rs:43 answer_family — Retain part IDs and uncertainty moving a reply through shared types.
F207 crates/town/src/said_record.rs:205 what_wording_left_out_and_the_order_of_the_parts_survive_the_row — Record only the actual utterance and delivered parts, separate from the intended message.
F208 crates/town/src/speech/access.rs:32 vary — Which domains are eligible for variation. Do not equate seeded preferences with innovation.
F209 crates/town/src/speech/aftermath.rs:38 complete_parts — Update memory only for delivered, eligible content. Repeating settlement cannot reward twice.
F210 crates/town/src/speech/conv.rs:302 note_trade_words — Ten-minute partner boundary at minus one, exact and plus one second.
F211 crates/town/src/speech/engage.rs:131 engage — Process all admitted clauses in order, never restoring a quantity lost in perception.
F212 crates/town/src/speech/expect.rs:44 of — Track unresolved slots per listener. Close only obligations actually fulfilled.
F213 crates/town/src/speech/interpret.rs:11 outcome — Compare read path, confidence, repair and authorization under mixed gaps. Never promote a partial act.
F214 crates/town/src/speech/interpret/further.rs:6 further_form — Restore the active question after a digression. Reject stale implicit references.
F215 crates/town/src/speech/interpret/one.rs:42 interpret_one — One utterance once per recipient. Compare selected graph to the observed string.
F216 crates/town/src/speech/interpret/outcome.rs:10 task_outcome — Resolve task outcome against a visible matching task. Ask for clarification if multiple remain.
F217 crates/town/src/speech/interpret/select.rs:6 select_turn — Equal-confidence alternatives, incl. no compatible role and one supported role.
F218 crates/town/src/speech/interpret/tests.rs:3 choice — Selection independent of the parser. Preserve explicit refusal with attached hints.
F221 crates/town/src/speech/long_line_tests.rs:90 read_of — All 25-word turns fail as a whole even with an actionable start.
F222 crates/town/src/speech/planning.rs:17 mend_of — Planned act consumes only acknowledged slots and has a reason for unsolicited speech.
F223 crates/town/src/speech/realize.rs:34 realize — Compare actual rendering with original amount, person, negation, modality and certainty.
F224 crates/town/src/speech/records.rs:131 refused_by — Preserve order and bounds for conversation records. Confirm resumed ownership and timestamps.
F226 crates/town/src/speech/repair.rs:49 bind_fragment — Choose repeat or reword per request. Suppress stale commitments and infinite repair.
F227 crates/town/src/speech/route.rs:7 route — Compare heard text and port input per listener, then inspect clear, understood and trace before writes.
F228 crates/town/src/speech/settle.rs:78 settle_deed — Success, late delivery and refusal cause exactly one matching commitment update.
F229 crates/town/src/speech/tests/attention.rs:303 ME — Cross attention with opening, distance and busy state. A cold statement can still deserve a response.
F230 crates/town/src/speech/tests/clarification.rs:241 put_open — Clarification preserves existing terms without completing a pending trade.
F232 crates/town/src/speech/tests/hearing_listener.rs:12 wide — Full, partial and masked recipients. No re-read of the original line for erased content.
F233 crates/town/src/speech/tests/inn_stock.rs:10 Loaf — Ask before and after delivery. Distinguish stale personal knowledge from actual inventory.
F234 crates/town/src/speech/tests/language_refusal.rs:20 LINE — Mix attached English analysis with explicit refusal. Permit repair hints only.
F236 crates/town/src/speech/tests/mend_flow.rs:7 counter — Change the object mid-turn. Bind the correction to the same speaker and drop superseded intent.
F237 crates/town/src/speech/tests/mod.rs:18 hearing_listener — Confirm all newly split tests are discovered. (Lead serializes module declarations here; report needed mod lines.)
F238 crates/town/src/speech/tests/opening.rs:31 a_statement_about_someone_else_does_not_open_a_talk — Active tied-guess regression and cold introductions in the full profile.
F239 crates/town/src/speech/tests/partial_path.rs:131 lend_scene — Remove the quantity before perception. Neither buyer nor seller can act on the original amount.
F240 crates/town/src/speech/tests/repair_flow.rs:13 counter — Request repeat and rephrase after a partial answer. No second action.
F241 crates/town/src/speech/tests/requests_stance.rs:11 bring — Polite question, indirect request and agreement under refusal and trust conditions.
F242 crates/town/src/speech/tests/resume_expired.rs:12 ME — Rejoin just after timeout. A queued reply cannot reopen a closed topic automatically.
F243 crates/town/src/speech/tests/settlement.rs:321 outcomes — Combined price answer and execution after stock or funds changed.
F244 crates/town/src/speech/tests/settlement_flow.rs:6 HOW_MUCH_LEFT_WHAT_COST_WHO_TOLD — Duplicate an acknowledgment and replay across the handover. One outcome and payment.
F247 crates/town/src/speech/turn_talk.rs:122 drop_replies_between — Stop mutual initiative loops; prevent unfair speaker starvation at equal priority.
F248 crates/town/src/speech/view.rs:322 the_caps_hold_at_the_limit_and_one_over — Expose only participant-visible task facts. Record why a fact is missing.
F249 crates/town/src/speech/vocab.rs:160 names_of — Vocabulary from resident-specific entries. Reverse listener order to catch shared mutable state.
F250 crates/town/src/speech/waiting.rs:42 due — Drop queued remainder on departure or topic close. Preserve already heard parts.
F251 crates/town/src/speech/wording.rs:117 names_two_of_a_kind — Reject lossy rendering of essential roles; test a faithful alternate at the same confidence.
F252 crates/town/src/tests/more.rs:200 the_needs_are_deterministic_on_seeds_1_to_3_for_10_days — Map older town integration failures to first behavior change. Keep pre-existing controls.
F255 crates/town/src/weigh/tests.rs:114 threat_claim_is_threat_and_the_twins_are_the_old_frame_forms — Preserve decision weights and equal-input repeatability when diagnostics are toggled.
