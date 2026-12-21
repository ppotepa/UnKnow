# Worker R: the reader

Contract of the readings (the other two match on exactly these; check with the test helper, not by eye):
| Line | Reading |
|---|---|
| What year is it? | `AskWh(What) Be agent:Year thing:Asked` (as `Season` today) |
| What day of the week is it? | `AskWh(What) Be agent:Week thing:Asked` |
| What day is it? / What day is it today? / What day is today? | `AskWh(What) Be agent:Day thing:Asked` (as today) |
| Did you post a notice? / Is the notice yours? | `AskIf Post agent:Addressee thing:Notice` |
| What is the reward? / How much does it pay? / What does it pay? | `AskWh(What) Be agent:Reward thing:Asked` |
| Do you have any jobs? / Any jobs? / Is there any work? | canonical "Is there work?" = `AskIf Be agent:Work` (`answers::news::Want::Work`) |

## Wave 1
**R1 recall reader.** `english/recall.rs` `clause_of` (~909), branch `wh` + `did`: today it skips only `last` after the subject
(`if at(v) == "last"`). Skip any run of `last|just|already|ever|first`. The endings "just now", "a moment ago", "a minute ago",
"earlier" are taken off in `rest_of` (~284) without setting a day. Test in `recall_tests.rs`: "What did I just ask?", "What did I
just ask you?", "What did I ask you just now?", "What did I ask you a moment ago?" give the same `Message::canonical` as "What did I ask you?".

**R2 intents of the requests.** `data/intents.txt`: a new `[intent jobs-here always]` BEFORE `[intent work always]` (~799), canonical
"Is there work?", with "(do you have|have you|have you got|got|is there|are there) (any|some) (work|jobs|job|tasks) [for me|here|going]" and "Any jobs?"; take
those patterns out of `work`. "I need work." and "I am looking for a job." stay in `work`. The readings of `Post` and `Reward` as the contract
says, by intents or by `topics.rs`, whichever is the smaller. `intents_tests.rs` ~260 changes the class of "Any jobs?". `crates/town/src/h3_tests.rs:75`
and `:122` ask "Any jobs?": run `cargo test -p town --lib h3_tests`; if they fail, report the new reply, do not edit them.

**R3 the calendar's reader.** `crates/kernel/src/time.rs`: `pub const DAYS_PER_WEEK: u64 = 7`, `pub enum Weekday { Monday, .. Sunday }` with
`Weekday::ALL` and `GameTime::weekday()` = day % 7, day 0 a Monday; `GameTime::day_of_season()` counted from 1 if there is none; tests at the
border of a season and of a year. In `lingua`: the first three rows of the contract; a weekday in a line ("on Monday", "Will you work on Monday?") is a time of the
message and does not break the reading. The realizer must write a weekday with a capital ("Monday"): the lexicon holds it in lower
case; find where `noun_word` is put into the line and capitalise the seven there. "When do you open?" and "When will you be at the inn?" must
give a message (today the first has none).

End of wave: `cargo test -p lingua -p grammar -p kernel` once.

## Wave 2 (only when told)
**R4 variants.** `english/lead.rs` `greeting_known` (~60) and `asked_before` take `v: u8`; 3 to 4 wordings per state; the module draws nothing. Every wording of
every state is in the read-back test (`intents_tests.rs:193-199` is the pattern). The caller `town/src/episodes.rs:348` belongs to O: pass `0` there and say so.

**R5 ontology.** `mcl/dict.rs` ~303: `Boar`, `Wolf`, `Deer`, `Squirrel` become `KindOf: "Animal"` (`Animal` is there, `KindOf: "Thing"`); mirror in
`LEX_NOUN_HYPERNYMS` and in `lexicon.rs`. A generative test in `town/src/concepts.rs`: every `things::Kind`, `world::Activity`, `Beast`, `PlaceKind` and trade of
`world` has a legend concept, an English word and a hypernym path to a root. Report what has none; do not touch `world`.
