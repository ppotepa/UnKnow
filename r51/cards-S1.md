# S1 cards (Meaning and grammar). Format: ID path:line symbol — action. Inspect first; edit only for a demonstrated gap.

## S1 investigations (handoff §3)
1. crates/lingua/src/plan/turn.rs:259 keep TurnReadings::standing separate from protects_deeds (~305/312). Test empty/no gap and conversion-only as PassedOn; empty with unknown, mixed hard gaps or cut as Refused. A valid candidate may be Read despite a tie or truncation. No deed when evidence is incomplete. validate_in on the actual heard string incl. bad UTF-8 boundaries. Action authorization independent of classification.
2. english/compat.rs analysis_for: attached refusal exposes repair hints only. Pass with attachment reuses it; pass without attachment gets at most one fallback. Read must not trigger another parse. Reproduce "See you later!" vs a true unknown vs an actionable clipped order. One listener with two adapters (fixture double), two listeners with different vocabulary. Give S2 the resulting matrix and first divergence.
3. Stress 25-word input ending in negation after valid prefix, 24-word legal input, tied interpretations, unknown idioms, quotes, conditions. Explicit budget stops, bounded work. For Exchange, Transfer, Movement, Handling, Production compare hand-specified roles with read and generated surfaces separately. Add a held-out lemma and an incompatible role. Never prove correctness solely by round-trip.
4. The older export had crates/lingua/src/english/roundtrip_tests.rs, the current one does not. Inspect git history and module declarations. Map old test functions to replacements or restore uncovered assertions in the right active module. Never resurrect an obsolete reader just to recover a test.

## Cards
F020 crates/grammar/src/chart.rs:78 parse — Carry all budget exits through the public parse result. Preserve ordinary successful ordering.
F021 crates/grammar/src/chart/alternatives.rs:75 alternatives — Bound expansion of alternatives and retain a reproducible tie. No candidate beyond the cut may authorize an effect.
F022 crates/grammar/src/chart/expect.rs:85 expectations — Count expectation work on failure paths too. Test deep incomplete prefixes and high ambiguity.
F023 crates/grammar/src/chart/meter.rs:13 Charge — Check each counter at capacity and capacity plus one. No wrap or reset in nested work.
F024 crates/grammar/src/lib.rs:182 default — Keep grammar neutral. Expose termination cause and work counts without assuming English token classes.
F025 crates/grammar/src/tests.rs:6 budget — Confirm budget and search tests are included, without duplicate modules.
F026 crates/grammar/src/tests/budget.rs:12 counters — Zero, exact and exceeded limits for every counter. Deterministic stop reason and bounded work.
F027 crates/grammar/src/tests/compiler.rs:170 fields_that_bind_a_construction_to_a_family_are_carried_and_the_template_instances_them — Compile one valid declaration then mutate a single key. Require the exact offending row.
F028 crates/grammar/src/tests/search.rs:19 reference_grammar — Compare small packed charts with exhaustive reference; check capped alternatives separately.
F041 crates/lingua-bench/src/lib.rs:82 gate — Break down benchmark regressions by family and failure type. Keep pinned input selection stable.
F042 crates/lingua-bench/src/main.rs:86 usage — Preserve nonzero benchmark failure status and counts. No accepting changed thresholds to pass.
F043 crates/lingua/src/english/about_me.rs:40 joined — Test identity, condition and profession separately in a joined introduction.
F044 crates/lingua/src/english/analyze/clauses.rs:429 read — Contrast a coordinated clause with two separate acts. Preserve the actor of each.
F045 crates/lingua/src/english/analyze/noun_phrases.rs:557 origin_or_goal — Distinguish plural heads, quantified items and descriptive modifiers. Keep price outside the item role.
F046 crates/lingua/src/english/analyze/sentences.rs:3 names — Name split restores the cursor on failure and does not steal statements of condition.
F047 crates/lingua/src/english/analyze/sentences/names.rs:7 NAME_HEADS — Contrast an unknown proper name and a known adjective after "I am". Check all name heads and punctuation.
F048 crates/lingua/src/english/attach.rs:35 table — Bind a preposition only to a declared representable role. Refuse mismatched beneficiary or price.
F049 crates/lingua/src/english/attach_tests.rs:292 kind_in — Minimal pair "for Mira" vs "for two coins"; assert distinct roles.
F050 crates/lingua/src/english/chunk.rs:328 read_head — Chunk boundaries at a comma and conjunction. Retain original byte offsets across normalization.
F051 crates/lingua/src/english/chunk/tests.rs:102 every_noun_group_reads_back — Multibyte input and incomplete final chunk. No partial commercial act.
F052 crates/lingua/src/english/compat.rs:42 analysis_for — Dispatch by standing before compatibility attachment use. Characterize every branch.
F053 crates/lingua/src/english/compose.rs:123 head_words_sharing — Reject semantic loss in a candidate and try only faithful alternatives. Preserve uncertainty.
F054 crates/lingua/src/english/compose_tests.rs:8 ON — Compare generated and intended roles using independent field assertions, including negation.
F055 crates/lingua/src/english/composition.rs:16 repair — Compose only supported parts in original move order. Keep explicit missing spans.
F056 crates/lingua/src/english/composition/repair.rs:20 MARKERS — Differentiate repeat from rephrase requests; neither may repeat a deed.
F057 crates/lingua/src/english/constructions/intro_tests.rs:105 an_introduction_that_joins_two_facts_keeps_both_in_the_order_said — Greeting plus identity and origin, incl. partial hearing where only the greeting arrives.
F058 crates/lingua/src/english/constructions/joined.rs:175 word_noun — Preserve scope across coordinated clauses; never attach one subject to two distinct actors.
F059 crates/lingua/src/english/constructions/joined/clauses.rs:75 wonders — Test inversion, clause joining and a quoted condition with distinct subjects.
F060 crates/lingua/src/english/constructions/simple.rs:148 named_arg — Propagate unsupported clause results rather than silently dropping a required role.
F061 crates/lingua/src/english/constructions/simple/acts.rs:370 indirect_question — Keep question, request, assertion and acceptance distinct across wording.
F062 crates/lingua/src/english/constructions/simple/clauses.rs:533 said_slot — Buyer and seller perspectives produce faithful complementary roles with explicit quantity.
F063 crates/lingua/src/english/constructions/simple/nodes.rs:206 time — Reject invalid references and missing entities without inventing a person or good.
F064 crates/lingua/src/english/dialogue.rs:284 candidates_of — Keep dialogue forms separate from execution authority. Trace each new form to its consumer.
F065 crates/lingua/src/english/dialogue/meaning.rs:5 meaning — Task-outcome questions identify the correct prior event and never issue an order.
F066 crates/lingua/src/english/dialogue/tests.rs:137 a_keeper_of_a_named_site_is_the_owner_whatever_the_verb — Add unknown prior task and same-good competing tasks as negative cases.
F067 crates/lingua/src/english/engine_impl.rs:13 repair — Compare the engine adapter to direct port calls on the same context. Record losses explicitly.
F068 crates/lingua/src/english/entry.rs:69 entries_for — Fixture verb lookup follows declared valency and does not shadow a built-in accidentally.
F069 crates/lingua/src/english/entry/overlay.rs:19 DATA — Validate duplicate, malformed and unknown entries with deterministic precedence and source diagnostics.
F070 crates/lingua/src/english/entry/overlay/tests.rs:9 read — Accepted regular forms and rejected incompatible frames under shuffled overlay order.
F071 crates/lingua/src/english/entry/rows_b.rs:5 ROWS — Existing rows vs new overlay aliases. No duplicated lemma with inconsistent role sets.
F072 crates/lingua/src/english/families.rs:499 converse — Coherent role mappings for five pilot families. Preserve absent converse as explicit case.
F073 crates/lingua/src/english/families/binding.rs:33 FILE — Derive read and write bindings from the same checked roles. Mutate one endpoint to expose stale inverses.
F074 crates/lingua/src/english/families/binding_tests.rs:8 TEXT — Malformed mapping rejection names both conflicting bindings.
F075 crates/lingua/src/english/families/oracle_tests.rs:18 parity — Independent role oracles for Exchange, Transfer, Movement, Handling, Production.
F076 crates/lingua/src/english/families/tests.rs:265 an_unseen_verb_with_an_existing_pattern_takes_the_rows_of_its_view_from_the_data_alone — Add unseen filler and alternate surface form to an existing family. Check semantic transfer.
F077 crates/lingua/src/english/formula.rs:116 Formula — Distinguish a conversational formula from an action request containing a greeting.
F078 crates/lingua/src/english/frame/direct.rs:34 own_verb_lines — Match direct frames only when all action-bearing arguments are supported.
F079 crates/lingua/src/english/frame/heads.rs:10 count_of — Head selection for introductions versus an actual question in a joined input.
F080 crates/lingua/src/english/frame/improve.rs:14 improve — A lower-quality fallback cannot override a resolved role or explicit refusal.
F081 crates/lingua/src/english/graph/complete.rs:111 fits — Preserve unresolved slots; show missing coverage when a partial graph is returned.
F082 crates/lingua/src/english/graph/meaning.rs:281 told_lack — Trace each alternate mapping to its source span. Never silently flatten a negated child.
F083 crates/lingua/src/english/graph/mod.rs:316 standing — Public graph paths share the port standing decision and search cutoff.
F084 crates/lingua/src/english/graph/search.rs:14 BUDGET — Precise budget stop and incomplete diagnostic. Block execution after a cut.
F085 crates/lingua/src/english/learn.rs:16 form — Gate learned forms on actual listener understanding. Preserve the standard safe phrasing as fallback.
F086 crates/lingua/src/english/learn/describe.rs:20 Attr — Ground new names only in observable characteristics, rejecting collisions and unneeded coinages.
F087 crates/lingua/src/english/learn/describe/tests.rs:4 cx — Add a disjoint resident and ambiguous two-object case. Assert no shared global label.
F088 crates/lingua/src/english/learn/form.rs:26 Reject — Taught pattern permits only typed filler substitution, never a new act or inverted polarity.
F089 crates/lingua/src/english/learn/form/tests.rs:6 cx — Teach once, withhold two legal fillers and one illegal type. Verify novel production and safe decline.
F090 crates/lingua/src/english/limit_tests.rs:189 with — Run 23, 24 and 25 words with an actionable prefix and contradictory tail.
F091 crates/lingua/src/english/manner.rs:167 cut_at — Style may affect brevity and register only. Check spoken source, numbers and stance after rewriting.
F092 crates/lingua/src/english/manner_tests.rs:188 bare_adjective_after_feel — Two styles on the same semantic plan with an exact price and uncertainty.
F093 crates/lingua/src/english/mod.rs:110 worldread — Inventory public English-only types reaching the neutral port. Retain necessary private adapter conversions.
F094 crates/lingua/src/english/morph.rs:368 tests — Irregular verb and plural selection without a second inflection pass.
F095 crates/lingua/src/english/morph/tests.rs:6 read — Regular, irregular, missing and contracted forms with independent spelling oracles.
F096 crates/lingua/src/english/noungroup.rs:20 noun_words — Preserve both coordinated heads and correct person precedence. Check red one versus another identical kind.
F097 crates/lingua/src/english/noungroup_tests.rs:10 name — Coordinated "I plus third person" vs an uncoordinated double subject.
F098 crates/lingua/src/english/number_tests.rs:30 spoken_of — Separate count, money and reference ordinal. Reject overflow before narrowing.
F099 crates/lingua/src/english/order.rs:306 agreement — Direct and embedded question ordering; preserve agreement after coordination.
F100 crates/lingua/src/english/order_tests.rs:413 and — Add a dependent clause with an auxiliary and two possible antecedents.
F101 crates/lingua/src/english/plan.rs:203 Clause — Validate clause roles and agreement before generation, with an explicit unsupported outcome.
F102 crates/lingua/src/english/plan_tests.rs:170 joined — Pin invalid double subjects separately from valid coordinated subjects.
F103 crates/lingua/src/english/port.rs:410 read_for_listener — Trace exactly one primary read per listener through both adapter and compatibility paths.
F104 crates/lingua/src/english/port/listener.rs:19 tests — Project vocabulary, people, mentions and location in stable order. No shared mutable listener state.
F105 crates/lingua/src/english/port/listener/tests.rs:11 rich — Change one listener's vocabulary and reverse listener order. The other reading remains unchanged.
F106 crates/lingua/src/english/questions.rs:309 read — Factual yes/no questions and indirect requests. Equate neither with completed trade.
F107 crates/lingua/src/english/read.rs:36 noun_concept — Byte-safe normalized spans and whole-line rejection on overflow in every public entry point.
F108 crates/lingua/src/english/read/reading.rs:156 from_facts — Keep confidence, tie and unknown diagnostics when converting candidates to readings.
F109 crates/lingua/src/english/reference.rs:65 mention — Select references using only delivered context, including a prior explicit correction.
F110 crates/lingua/src/english/reference/back.rs:15 Asker — Resume the earlier topic only for the right asker. Expired and ambiguous links require repair.
F111 crates/lingua/src/english/reference/back/back_tests.rs:3 cx — Two active price threads, one stale and one current, with a topic switch.
F112 crates/lingua/src/english/reference/chart.rs:10 picked — Chart reference resolution against the same visible antecedents as direct reading.
F113 crates/lingua/src/english/reference/focus_qud_tests.rs:186 which_one_context — Unresolved and answered questions with a competing recent mention.
F114 crates/lingua/src/english/reference/repair.rs:15 RepairRequest — Preserve requested repair type, target and scope. No side effect from clarification.
F115 crates/lingua/src/english/reference/repair/repair_tests.rs:3 cx — Compare "Pardon" with "I do not follow" and a request naming a different subject.
F116 crates/lingua/src/english/reference/resolve.rs:116 resolve_which_one — Reject a tied referent before any action. Require a distinguishing follow-up.
F117 crates/lingua/src/english/say.rs:130 new — Pass complete meaning through generation. Compare all clauses to the approved plan.
F118 crates/lingua/src/english/say/builder.rs:283 clause — Agreement and source attribution after adding a coordinated argument.
F119 crates/lingua/src/english/segment/tests.rs:256 pron — Recount original corpus coverage. Identify any missing test table before interpreting failures.
F120 crates/lingua/src/english/tests.rs:379 parse_table — Keep the full English regression suite discoverable; classify each changed expectation by cause.
F121 crates/lingua/src/english/tests/part_2.rs:190 without_mirrored_ends — Preserve older accepted phrases around newly supported forms. Minimal contrast for regressions.
F122 crates/lingua/src/english/turns.rs:249 a_self_repair_in_a_line_keeps_the_mended_clause_and_its_span_before_the_comma — Validate whole-turn limits before dividing the turn into moves.
F123 crates/lingua/src/english/turns/parts.rs:234 read_turn_noted — Retain source order and offsets for ellipsis, corrections and multiple moves.
F124 crates/lingua/src/english/turns/quotes.rs:145 shift_gap — Protect quoted commands and denials against execution, incl. a quote after an actionable clause.
F125 crates/lingua/src/english/verbgroup.rs:91 allowed — Tense, aspect, agreement and negation across auxiliary selection.
F126 crates/lingua/src/english/verbgroup_tests.rs:193 subjects — Pin do-support, negative contractions and embedded questions with irregular verbs.
F127 crates/lingua/src/english/worldread.rs:243 entry_group — Exclude tied concept guesses. Compare the salt versus ham case to a unique near spelling.
F128 crates/lingua/src/mcl/canon.rs:140 canonical — Preserve directed arguments and shared referents. Validate before discarding unreachable nodes.
F129 crates/lingua/src/mcl/tests.rs:556 bounds — Canonical equality independent of wire identity; exact round trip of valid bytes.
F130 crates/lingua/src/mcl/tests/bounds.rs:11 grown — 31/32/33 nodes, depth and name limits, invalid indices and trailing bytes.
F131 crates/lingua/src/mcl/tests/witness.rs:8 concept — Hand-check giver, receiver, tense, modality and scope. Compare one-role mutations.
F132 crates/lingua/src/mcl/tests/witness_b.rs:12 delivered — Source, certainty, quantities and shared identity across alternative witnesses.
F133 crates/lingua/src/plan/contract_tests.rs:62 listeners — True pass, conversion-only, explicit refusal and supplied attachment. Count fallback calls.
F134 crates/lingua/src/plan/fixture_tests.rs:19 Intent — Keep the English-only port double isolated from world implementation. 20 intents x 5 variants.
F135 crates/lingua/src/plan/listener.rs:50 of — Keep refusal, gaps and semantic hints independent of English structures.
F136 crates/lingua/src/plan/mod.rs:132 read — Inspect trait defaults and remaining legacy readers. No public method can restore a refused transaction.
F137 crates/lingua/src/plan/turn.rs:259 standing — Preserve standing versus actionability distinction. Mixed conversion gaps, cuts, ties and invalid spans.
F138 crates/lingua/src/plan/validate_tests.rs:12 offer — validate_in on UTF-8 boundaries, dangling links and wrong slot targets with a valid control.
F262 languages/en/grammar.txt:32 — Recompile the English table. Test new templates in both directions and reject duplicate keys.
F263 languages/en/turns-2.txt:137 rule Owns — Task questions and repair patterns against ambiguous references and negative controls.
F264 languages/en/turns.txt:119 construction remaining-ware — Cross-check first-table ordering against the extension table. Eliminate accidental shadowing.
F265 languages/en/verbs.txt:1 — Check an unseen verb with existing valency and a bad row. No handler per verb.
