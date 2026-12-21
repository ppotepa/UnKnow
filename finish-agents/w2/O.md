# Worker O: the answers and the measure

## Wave 1, in this order
**O1 the measure.**
1. A scene option `town small` = `Params { size: 44, people: 16 }`, the size of the game (the default lab world, 96 and 30, has no boar's lair, so no request is ever posted). Places: `dialogs/scenario.rs` match on the verb (~167, beside `"seed"`),
   `dialogs/mod.rs` `build_town` (params ~58), `chatlab/session.rs` `genesis_world` (~1030) and `describe`/`/why` text, a lab command `/town small` beside `/seed` in `chatlab/command.rs`. Default unchanged: no existing transcript moves. Test: in a small town of
   seed 1 somebody backs an open request by 08:00 of the second day.
2. `docs/dialogs/owner-2026-12-19.txt`, the format of `docs/dialogs/gaps.txt`, `profile full` (the game's own). Scenarios (one talk each, no `wait` inside):
   - `name-refusal`: "Hi, what is your name?", "I am Tom.", "What is your name?"
   - `just-asked`: "What do you do?", "What did I just ask?", "What did I ask you just now?", "What did I ask you a moment ago?"
   - `nothing-asked`: "Hello.", "What did I ask you?"
   - `calendar`: "What day is today?", "What day of the week is it?", "What season is it?", "What year is it?"
   - `tomorrow`: "What do you do tomorrow?", "What will you do tomorrow?", "Where will you be tomorrow morning?", "Do you work tomorrow?"
   - with `town small` and a resident who backs a request: `jobs-author`: "Do you have any jobs?", "Did you post a notice?", "What is the reward?"; `take-up`: "Do you have any jobs?", "I will kill the boar."; `take-up-price`: "I can kill the boar for 15 coins.", "Yes.";
     `boar-told`: "I will kill the boar.", "I killed the boar.", "Do you want the meat?"
3. `scripts/gen-matrix.py` (model `scripts/generate-cases.py`; Python 3 standard library only): cells act x event family (the eight of `languages/en/families.txt` plus identity, state, time, request) x tense (past, now, future, habit) x person (me, you, a named third,
   someone), one line per cell from a small table of verbs, `--out` a scenario file and `--score TRANSCRIPT` a table. A cell passes when the reply is not empty, is no "What?" or "Sorry, what do you mean?", and reads back (`/parse`). Keep it under 400 cells.
4. Run the suite and the matrix on the baseline `I:\UnKnow-Lingua\target-integ\release\uknown-headless.exe` if it exists, else on your own build BEFORE your O2 and O3 changes. Save `docs/measures/matrix-2026-12-19.txt` (table, command, commit).

**O2 the last question said back.** `answers/recall.rs` `topic_plan` returns `None` for a question that names no thing or topic, so `single` (~870, `Wants::What`) gives up and the resident says "I do not know." although the memory has the record.
Make it say the question back: "You asked me what I do." (`asked_about_listener_age` ~176 shows the one case solved today by a fixed line; `lead.rs` `asked_before`/`Asked::of` and `report_plan` word a past question, reuse them). With no question of this asker in this talk: "You have not asked me anything yet."
Test: "What do you do?" then "What did I ask you?" in the pattern of the tests of that file; the line must not be a bare "I do not know.".

**O3 the future.** New `answers/plans.rs` with `Ask { me, asker, now, reg, g, tr }`, `asks(&Message) -> bool`, `reply(..) -> Option<SpeechPlan>`. It is asked in `respond_one` BEFORE the families of events (`families::answer_traced` ~1551; they take these lines today), `player && tr.intent` only, and its plan
goes out the way `family`'s does. Readings that already exist (check with `/parse`): "What do you do tomorrow?" and "What will you do tomorrow?" `Ev Do agent:addressee theme:asked time:Tomorrow`; "Where will you be tomorrow morning?" `Ev Be .. place:asked time:Morning quality:Tomorrow`; "Do you work tomorrow?" `Ev Labour .. time:Tomorrow`.
Sources in this order, the first that has something for that day: (1) terms in `g.requests` with `taker == me` and `Answer::Agree` -> "I will kill the boar."; (2) the tasks of the chain, `answers/tasks.rs` `known(me, chain, now)`; (3) a loan to give back, if `tr.debts` holds it; (4) the routine: `world.people[me].routine` by `slot_at(minute)` (`world/src/lib.rs` ~280): the longest
waking slot of the day, or of the part of the day asked for -> "I will work at Woldley Farm tomorrow." The routine is the same every day. A resident's own spoken promises are not recorded anywhere (`speech/obligations.rs`, module note): do not invent them. Future: `.verb_group(Some(Tense::Future), None, Modality::None)` as `answers/common.rs:86`.
Nothing at all: "I don't know yet." only if it reads back, else "I don't know.". The sleeper's, the traveller's and the empty routine are tests.

End of wave: `cargo test -p town --lib answers` and `cargo test -p app-headless` once.

## Wave 2 (only when told)
**O4 refusals with a reason.** The `Concept::Name` arm (`reply.rs` ~1728): instead of "I won't say.": a stranger "I do not know you. Who are you?", one who dislikes the asker "I do not trust you.", the reserved "I would rather not say."; the wording by `draw_below` of (me, asker, day) and your salt. The `Assert` + `Name` arm (~1879): after "I am Tom."
the resident gives its own name back, once, if it was refused or not yet told, and `chat.note_bond(me, asker, 10, 0, 0)` (made by Z). The same reasons in `own.rs` `refuse_kin` (~248) and `withhold` (~260).

**O5 the calendar's answers.** `answers/time.rs` `Target` (~33) gains `Weekday` and `Year`: "It is Friday.", "It is year 1."; `Day` becomes "It is Friday, the 5th day of autumn." (or two sentences if one does not read back). Uses `GameTime::weekday()` from R. `when.rs` `span` (~131) takes a weekday. Status bar `side/status.rs`
`day_number` (~35): weekday, day of the season, season; `qa_tests.rs:936` expects "day 61": the probe's `day` field keeps its number.
