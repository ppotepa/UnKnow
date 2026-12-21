# Fix flow of the intro wave (2026-12-20)

Base: `main` at f1f9c15. The workspace compiles (`cargo check --workspace --all-targets` = 0).
`cargo test --workspace` gave 3702 passed and 27 failed. The worldgraph failures are fixed (7 of the 27).
The full failure log is `E:\uknown-lingua-evidence\intro-2026-12-20\final\test1.log`.

```mermaid
flowchart TD
  S[f1f9c15: compiles] --> H1 & H2 & H3 & H4 & H5 & H6 & H7 & H8 & H9 & H10
  H1[H1 name forms - lingua sentences.rs]
  H2[H2 joined clause expectation - lingua joined]
  H3[H3 visitor reactions - town answers/visitor.rs]
  H4[H4 player_facts reader Purpose]
  H5[H5 reply: Named arm, origin answer, s6]
  H6[H6 reply: order of visitor::react vs infer, s5]
  H7[H7 far guess - worldread FAR_GUESS]
  H8[H8 dialogs repair-question test]
  H9[H9 save compat checkpoint]
  H10[H10 review pin_said diffs - read only]
  H1 & H2 & H3 & H4 & H5 & H6 & H7 & H8 & H9 & H10 --> R[Lead: review each diff, cargo test --workspace]
  R --> G[Lead: UPDATE_GOLDEN=1 - profile-full, pin_heard, pin_said, said_run, examples.tsv, chart.tsv, docs/bench]
  G --> M[Lead: 300-line re-measure vs baseline, tune FAR_GUESS]
  M --> P[Lead: commit, log, push]
```

## Rules for every worker (also in RULES.md)
- Edit only the files in your card. **No git commands that change anything.**
- Build in your own target directory with few jobs:
  `CARGO_TARGET_DIR=F:\Build\uknown-lingua\h<N>`, `TEMP=TMP=F:\Build\uknown-lingua\tmp\h<N>` (create it), `CARGO_BUILD_JOBS=2`.
  Run only `cargo test -p <crate> --lib <filter>` (or `--test <name>`) for your crate.
- Others are editing other files at the same time. If the build fails in a file that is not yours, wait 60 s and retry (at most 5 times), then report.
- Do not change recorded goldens or `UPDATE_GOLDEN` files. Do not weaken a test so that it passes. Change a test's expectation only when it is the expectation that is wrong (for example, a word that now exists). Name every such change in your report.
- Use CodeGraph (`codegraph_explore`, projectPath `E:\Git\uknown-lingua`) before you read code. Run shell commands through `rtk proxy`.
- Report in at most 150 words: the files, the cause, the fix, the tests run with their totals, and any deviation.

## Cards

**H1 — the name forms** (`crates/lingua/src/english/analyze/sentences.rs`, `crates/lingua/src/english/constructions/intro_tests.rs`)
Test: `cargo test -p lingua --lib name_forms_read_as_my_name_is`. 4 of 23 differ: "They call me Red.", "The name is Ilka.", "Anna is my name.", "It's me, Mira.".
Lead's trace:
- `name_form_at` is reached and matches the first three. The final reading is still an empty `Be` at confidence 70, so the name reading is lost after `content_sentence` returns. Find where.
- `P::sentence` runs a second pass where `name` is false for "Red". "Red" is also an adjective word.
- For "It's me, Mira." the trailing vocative rule in `sentence()` (a name after a comma is dropped) removes "Mira" before `name_form` runs. Keep the name when the rest is "it is me".
Done when all 23 pass and `cargo test -p lingua --lib` shows no new failures. The known golden failures are `the_inventory_is_what_the_reader_gives`, `the_chart_is_pinned` and `joined_tests`.

**H2 — joined clauses** (`crates/lingua/src/english/constructions/joined.rs`, `joined_tests.rs`)
Test: `lines_about_oneself_read_one_reading_per_clause`. "I am Tomas, a carpenter from Varn." is now read, because carpenter has been a trade concept since the world files were updated. Check the readings: Name, Be with a carpenter, and Come with a source. If they are right, change the expectation to `Some(&[("Assert","Name"),("Assert","Be"),("Assert","Come")])` and fix the comment. If they are wrong, fix `joined.rs`.

**H3 — visitor reactions** (`crates/town/src/answers/visitor.rs`, `visitor_tests.rs`)
Tests: `answers::visitor::tests::*`.
- `a_trade_names_a_resident_with_it_or_says_the_town_has_none` prints "We don't have bakers." The town of the test has a baker (check). Find why `react` does not find the resident with that trade. Compare how `world::Person.work` or `trades_of_mcl` names the trade.
- `an_arrival_welcomes_and_says_where_the_inn_is` gives only "Hello.". The inn clause is missing (see `inn()`).
Run: `cargo test -p town --lib answers::visitor`.

**H4 — reading of a purpose** (`crates/town/src/player_facts.rs`)
Test: `player_facts::tests::the_reader_reads_the_new_kinds`. "I am looking for work." gives `Kind::Need` with the concept Work, but the test wants a Purpose. The Need arm in `read` catches Look/Find first. Make Look/Find with an aim read as `Kind::Purpose`, and make sure no older test that expects Need breaks (`cargo test -p town --lib player_facts`).

**H5 — the reply to a name and to "Where am I from?"** (`crates/town/src/reply.rs`: only the `Named` arm, `told_origin` and their routing; `crates/town/src/reply/intro_tests.rs`)
Tests:
- `reply::intro_tests::a_second_name_is_remarked` gets ["Nice to meet you.", "I am Bedre Harlley."]. `tr.prev_name` is None there. `superseded_name(listener, subject, at)` is compared with the time of the fact. Check the test setup and the `at` argument (`speech/waiting.rs` and `speech/engage.rs` pass `p.heard_at` / `now`). You may edit the `prev_name:` argument in those two files.
- `where_am_i_from_answers_the_origin` gets "Sorry, what do you mean?". Find which `Wh` "Where am I from?" reads as and route it to `told_origin`.
- `speech::tests::exchange::s6_a_name_given_is_kept_and_used_in_the_next_greeting` wants the act Greet, but the reply is now ["Nice to meet you." (Greet), "I am Bedre." (Assert)]. Check which part the test reads as main. Set `main` to the Greet part or keep the greeting first.
H6 edits the same file `reply.rs` in other functions. Re-read the file before every edit.

**H6 — what goes first: a fact reaction or the older answers** (`crates/town/src/reply.rs`: only the block that calls `answers::visitor::react` near line 1354; `crates/town/src/answers/visitor.rs` is H3's file and must not be edited)
Tests:
- `infer::tests::a_resident_who_knows_offers_and_one_who_does_not_sympathises` wants "You can eat at The Ember Plow." and gets "The inn is The Ember Plow and bread costs 2 coins.".
- `infer::tests::with_the_switch_off_the_line_is_only_acknowledged` gets "You can sleep at The Ember Plow." with the switch off.
- `speech::tests::exchange::s5_a_statement_of_need_gets_a_reaction_with_a_next_step` wants the act Exclaim and gets an Assert "Just so you know, we don't…".

The likely cause is that `visitor::react` (State, Purpose, Arrival) runs before `react()`/`meet_wish`/`infer::meet`. Make it a fallback that runs only where the older path gives a bare acknowledgement, or call it after `meet_wish`/`infer`, and only for facts that the older path has no answer for. Any change H3 would have to make goes in your report.

**H7 — a far guess** (`crates/lingua/src/english/worldread.rs`, `crates/town/src/speech/tests/opening.rs`)
Test: `speech::tests::opening::a_far_guess_is_asked_about_not_offered`. "I trade in salt." still offers "Do you mean ham?". Print the score of the guess (a temporary eprintln, removed afterwards). Set `FAR_GUESS` so that this guess is below the threshold while the near guesses in `cargo test -p lingua --lib worldread` and in the tests named `*did_you_mean*` / `*slip*` stay offered. Report the scores you saw.

**H8 — the repair question in the dialogs** (`crates/app-headless/src/dialogs/mod.rs`, only the test `a_repair_question_about_an_unknown_word_is_not_an_e_crack`)
The test wants "I see." and gets "Lemon Marler is a cook.". Find the script line (around mod.rs:314) and decide:
- a new fact reaction now answers ("Lemon Marler is a cook." is the trade reaction to "I am a cook"?); the expectation is old, so change it and say so, or
- the reply is wrong for that line, so report the cause and the file without changing it.
Run: `cargo test -p app-headless --lib dialogs::tests`.

**H9 — the pre-steal checkpoint** (`crates/app-headless/src/save/tests/compat.rs` and its fixture only)
`pre_steal_checkpoint_replays_and_upgrades_without_relaxing_current_checks`: state hash mismatch, because the engine changed. Find out how the fixture was recorded: look for a recorder or `UPDATE_GOLDEN` in `save/tests` and the LOG.md entries on "pre-steal". Report the exact command that re-records it and whether this test is expected to move when replies change. Do not re-record it; the lead does that.

**H10 — review of the said corpus** (read only: run `cargo test -p town --test pin_said` or the test named `said_corpus_is_pinned`, and write `E:\uknown-lingua-evidence\intro-2026-12-20\final\pin_said_review.md`)
List every line from "baseline differs" in a table: line, before, now, and a verdict. The verdict is "better", "same" or "regression". Watch these in particular:
- "Hello there, how are you doing today?" now gives 4 replies, from several residents;
- "Nice to meet you." now gives "What do you mean?";
- "It's been a long day." now gives "Which one do you mean?".
For each regression, name the likely cause among: opening a talk (`speech/engage.rs` `opens_talk`, `route.rs`), the `FAR_GUESS` threshold, and `visitor::react`. Do not edit code.
