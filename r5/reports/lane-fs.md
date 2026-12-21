# F-S wave 6 (town/know). No cargo run after the owner's stop; one full town run before it (logs/fs-1.log) showed the same 31 failing. All edits PATCHED_PENDING_VALIDATION. Diff: diffs/FS-wave6.patch

## Fixed
- speech::tests::language::a_port_refusal_with_a_gap_leaves_no_english_reading_but_a_pass_and_english_still_read, language_refusal ×2 (each_answer_keeps_its_standing…, an_analysis_attached_to_a_refusal…): fixed-code (organic: yes). interpret/one.rs: `dialogue::candidates` and `personal_ask` (English chart readings of the text) ran behind a port refusal; now skipped when `refused`.
- s2_an_open_question_goes_to_the_last_partner…: fixed-code. route.rs `!c.closed` (I2) reverted; docs/masterplan 1S4 says "last partner of ten minutes", a farewell closes the talk.
- d5_a_resident_that_needs_a_name…: fixed-test. `names_of` reads `chat.mode`; the test never said a line, so it now calls `chat.set_mode(Organic)`.
- the_one_promised_keeps_how_it_ended_once…: fixed-test. `amounts` counts a described thing without count as 1; the test now asserts no Desc has a count and no coins.
- a_loan_a_promise_or_a_gift_of_meat…: fixed-test. `reply::lending::borrow` asks a borrower over 1 tile away to come; the borrower steps up after the line is heard (loss of words still drawn at 5 tiles).
- said_record::…order_of_the_parts_survive_the_row: fixed-test (`second.to = Some(3)`).

## Not fixable in town (needs F-L / grammar)
- asked_tests::family_is_the_household…: lingua `rows_b.rs` has "sister" on Concept(321), realised before "sibling".
- reply::denial_reply_tests…another_tense: "I do not steal it." reads time None (lingua).
- overhear ×5, motive::flour ×2: "I have no bread." gives no claim, "Pardon?" for told stock lines: reading (families.txt duplicate key, F-L fix in binding.rs).
- speech attention ×3, clarification, delivery ×3, language ×3 (hours), quotes ×2, settlement a_yes…, testimony: lines read as Clarify; same cause. Not confirmed without a run.
- settlement_flow how_much_bread_is_left: needs a construction for "How much bread is left?" (turns.txt has only "How many are left?").
- pin_said ×3, pin_heard: GOLDEN-MOVE (reading changes).

## repair_request check
`repair_request` accepts only the six not-heard/not-followed constructions; "Yes.", "Are you sure?", "You're right.", "See you later!" are none, so it does not capture them. No change.
