# P3 · wave 7 · all PATCHED_PENDING_VALIDATION · nothing compiled or run · diff diffs/P3-wave7.patch (+3 new files) · organic: yes for all

1. B05D · answers/talk.rs `mend`/`unsure` (+3 tests); speech/planning.rs `mend_of` + arm in `plan_turn`; waiting.rs; realize.rs (plain var/no mood manner on Reword); aftermath.rs `Conv.last_parts` (conv.rs:50). Repeat = all delivered parts, Reword = same message, Plain register. Doubted last line keeps the old ladder. Chat tests: new speech/tests/mend_flow.rs (2; assume "I don't follow." reads as repair request).
2. Expired · `Dialogue::Lapsed` (reply/types.rs), `lapsed_plan` (conversing.rs), repair.rs:73. New speech/tests/resume_expired.rs (3, typed; no Chat-level test).
3. O10.06 · floor/threads.rs `rest`, `keep_rest/take_rest/rests_due/rest_said/end_thread`, clock-based `suspend_in` (permit.rs); turn_talk.rs `resumed_lines` (called in waiting.rs tick, `due`), `drop_replies_*` (topic closure, floor/life.rs exit). 4 tests in group_threads.rs. Limit: delivery is atomic, the cut part is said again.
4. outcome.rs `task_outcome` (further.rs:79, 1 test).
5. B07C · learning.rs `pattern_form`, `hear_form` on accepted way of asking, `own_form_rule` (choose_form); waiting.rs say_form; conv.rs `FormWait`/`settle_forms` (via `note_trade_words`; failure on repair). NOT wired: coined words (lingua realiser has no form hook, needs `LanguageContext` support) — variants.rs unchanged.
Extra: route.rs:247 → `overhear::keep_wide(.., self.organic.wide_memory)` done.
Mod lines (speech/tests/mod.rs): `mod resume_expired;` `mod mend_flow;`. interpret.rs line added by me.
Hash: counters.cancelled (dropped replies); variants forms hash; Lapsed/Reword/Repeat text.
