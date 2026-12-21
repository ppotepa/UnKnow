# The three extra workers H1, H2, H3 (small packets, exact places)

Read `COMMON2.md` first: its rules hold (slot, `cd`, own worktree and target, no push, no UPDATE_GOLDEN, test must fail without the change, report at most 120 words).
In it replace the table of worktrees by this one, and your zone is ONLY the files your packet names.

| Worker | Worktree | Target folder | Branch (checked out) |
|---|---|---|---|
| H1 | `E:\Git\uknown-lingua-wt\pkt-b` | `I:\UnKnow-Lingua\target-pkt-b` | `lg/w1-h1` |
| H2 | `E:\Git\uknown-lingua-wt\pkt-5` | `I:\UnKnow-Lingua\target-pkt-5` | `lg/w1-h2` |
| H3 | `E:\Git\uknown-lingua-wt\hk-3` | `I:\UnKnow-Lingua\target-golden-exp` | `lg/w1-h3` |

Commit trailer for you: `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`.
Six workers share one slot: always use a test filter; the whole crate once, at the end.

## H1 the beasts and the things (two commits)
Files: `crates/lingua/src/mcl/dict.rs`, `crates/lingua/src/english/lexicon.rs` (four rows), `crates/town/src/concepts.rs`.
1. `dict.rs` ~306: the rows `"Boar"`, `"Wolf"`, `"Deer"`, `"Squirrel"` get `KindOf: "Animal"` instead of `KindOf: "Thing"` (`"Animal"` is there with `KindOf: "Thing"`). In the test list `LEX_NOUN_HYPERNYMS` the four pairs become `(Eng::Boar, Eng::Animal)` and so on.
   In `lexicon.rs` ~222 `noun(Boar, "boar", "boars", Thing)` and the three after it take `Animal` as the last argument. Run `cargo test -p lingua --lib -- mcl:: inventory_tests lexicon realize`. If a test shows that a boar is now said as "an animal" where it was "a thing" for a speaker who lacks the word, that is right: name it.
2. `concepts.rs`: a new test `every_kind_of_the_world_has_a_word_and_a_place_in_the_ontology`: for every `world::things::Kind`, `world::items::Item::ALL`, every `PlaceKind`, every trade name `mcl_of_trade` knows, every `world::social::beast` code and every `world::Activity`: the legend concept exists, `lingua::concepts::from_mcl` gives an English word,
   and following `lingua::mcl::dict::related(c, Rel::KindOf)` reaches `Thing`, `Person` or `Place`. For an `Activity` use the verb its slot is told with (`answers/own.rs` `doing`, ~214). Where the enum has no list of all values, write one in the test with a `match` that stops compiling when a value is added.
3. A suspicion to prove with a test and REPORT, not to repair: `world::social::beast` has `BOAR = 0`, `SQUIRREL = 1`, while `crates/lingua/src/mcl/codes.rs:16` `ANIMALS` is `["Boar", "Wolf", "Deer", "Squirrel"]`, so code 1 is a squirrel for the world and a wolf for the language. Say which lines in the code pass a beast code from one to the other.

## H2 the greeting and the reminder in more than one wording (one or two commits)
Files: `crates/lingua/src/english/lead.rs`, `crates/lingua/src/english/intents_tests.rs`, `crates/lingua/data/intents.txt` (section with "You again." at ~689 only), `crates/lingua/src/english/recall.rs` (test lines ~1466-1482 only), `crates/town/src/episodes.rs`, `crates/town/src/episodes_tests.rs`.
1. `lead.rs`: `greeting_known(how, name, v: u8)` and `asked_before(how, text, v: u8)`. Wording `v % n` of the state; wording 0 is today's text in every state. At least three each:
   Again: "You again." / "Hello again." / "Back already?"; Soon: "Back so soon?" / "Hello again." / "So we meet again."; Warm: "Good to see you again[, N]." / "Welcome back[, N]." / "Nice to see you again[, N].";
   AsSaid: "As I said, .." / "As I told you, .." / "I told you already: .."; LikeSaid: "Like I said, .." / "As you heard, ..";
   Yesterday: "You asked me that yesterday. .." / "You asked the same yesterday. .."; Before: "You asked me that the other day. .." / "You asked me that before. ..".
   Every wording must read back: the greeting as `Act::Greet` with no unknown word, the reminder as the line without it (`intents_tests.rs` ~193 tests this; loop over all `v`). A wording that does not read back gets an example line in `intents.txt` beside "You again." or is replaced by one that does.
2. `episodes.rs` ~348, ~380, ~390: the index is `kernel::draw_below(seed, kernel::stream::TALK, me, SALT ^ other ^ count, 0, 12) as u8` in the pattern of `idiolect.rs` `profile` (~39); `count` is the number of earlier talks of the two (the length of the list in `self.done`). The index is 0 unless the switch `intent` of `features::Organic` is on: find how `episodes.rs` gets its switches; if it gets none, add a field set by
   `speech.rs` where the chat's `set_organic` is (one line there is allowed). With the switch off no reply changes: `episodes_tests.rs:142-168` stays as it is. New test: the same resident greets the same visitor on three days not always in the same words, and the same seed gives the same words.

## H3 the calendar said (two commits)
Files: `crates/town/src/answers/time.rs`, the `time` arm of `crates/town/src/reply.rs` (~1670, one line), `crates/app-game/src/side/status.rs`, `crates/app-game/src/side/mod.rs` (~108 and the tests ~776, ~853), `crates/kernel/src/time.rs` (already copied for you from worker R: do not edit).
`GameTime` there has `weekday() -> Weekday`, `Weekday::ALL`, `day_of_season_from_one()`, `season()`, `year()` (check its base).
1. `answers/time.rs`: `Ask` (~26) gains `pub calendar: bool`; the caller in `reply.rs` passes `calendar: tr.intent`; every other caller and test passes `false`. `enum Target` (~33) gains `Weekday` and `Year`. `target` (~71): `AskWh(What)` `Be` with `thing == Asked` and agent `Concept::Week` -> `Weekday`, agent `Concept::Year` -> `Year` (as `Season` there); both only when `calendar`: `asks` has no `Ask`, so let the new targets
   pass there and let `reply_in` return `None` for them when `calendar` is off. Answers: `Weekday` "It is Friday."; `Year` "It is year 1." (year 0 of the kernel is year 1); `Day` with `calendar` "It is Friday, the 5th day of autumn.", without it "It is day 61." as today.
   A name of a day, an ordinal and a season go in as `Np::Name(..)` the way `season_word` does today. Ordinals: 1st, 2nd, 3rd, 4th .. 11th, 12th, 13th, 21st, 22nd, 23rd, 28th. Tests in that file: day 60 at 09:00 is "It is Friday, the 5th day of autumn."; days 0, 27, 28 and 112; the three questions built as `Content` by hand (the reader learns them in another branch).
2. Status bar: `Status` (defined where `side/status.rs` imports it from, `crates/pane`? find it with Grep `struct Status`) keeps `day`; the header text in `side/mod.rs` ~108 becomes `"{place}   Day 61, Friday 5 autumn  09:00 morning   .."`, the added words from the same `GameTime` functions, shortened so that the line still fits its width (see how `text` is cut there).
   If `Status` lives in another crate, do not change it: build the added words in `side/mod.rs` from `g.sim.now()`. Run `cargo test -p app-game side::` and `qa_tests`. A pixel golden that moves: name it, do not record it.
