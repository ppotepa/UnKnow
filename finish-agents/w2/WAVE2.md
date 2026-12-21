# Wave 2 packets (base: branch `lg/integ-2`, all of wave 1 merged)

COMMON2.md holds, its first section above all: no builds, no tests, no running of anything built. Write by reading.

| Worker | Worktree | Start |
|---|---|---|
| R | E:\Git\uknown-lingua-wt\pkt-1 | `git switch -c lg/w2-r lg/integ-2` |
| O | E:\Git\uknown-lingua-wt\pkt-a | `git switch -c lg/w2-o lg/integ-2` |
| H1 | E:\Git\uknown-lingua-wt\pkt-b | `git switch -c lg/w2-h1 lg/integ-2` |
| H2 | E:\Git\uknown-lingua-wt\pkt-5 | `git switch -c lg/w2-h2 lg/integ-2` |
| H3 | E:\Git\uknown-lingua-wt\hk-3 | `git switch -c lg/w2-h3 lg/integ-2` |

Z works at the same time in request.rs, claims.rs, hear.rs, turns.rs, lib.rs, speech.rs, answers/news.rs, answers/takeup.rs and in `work_step`, `react`,
`meet_wish`, `needs_a_hand` of reply.rs. Edit only the files your section names. One commit for each numbered item.

## R: the reader's and the realizer's gaps (files: crates/lingua/**)

The blind cells are in `docs/measures/matrix-2026-12-19.txt` (grep ` | blind | `). Causes found by reading the list:
1. Words outside the lexicon make the whole line "What?": fight, carry, feed, hens (40 cells). Add them as other words of concepts that exist, as `alt` in
   `english/lexicon.rs` (pattern: Bread ~77 `.alt(&["loaf"])`, Bring ~152 `.alt(&["fetch"])`) and, where the new reader needs it, in `english/entry.rs`
   (~72 loaf, ~155 bring, ~403 attack), `frames.rs` (~106 bring, ~1128 attack) and `irregular.rs` (~22): fight/fought -> Attack, carry/carried -> Bring,
   "wood" is there already. For feed/fed and hen look for a concept that means it (Give, an animal); if none is honest, leave it and say so. No new concept.
2. "Does somebody <verb> ... every day?" is unread for every verb, while "Does Kana ..." is read (9 cells). Follow "somebody" in `roles.rs`/`frame.rs`/`read.rs`
   for `does` + subject, and repair the cause once, not per verb.
3. "Will you see the river / make a bowl / arrive at noon / need help / be tired / be a baker?" is unread (6 cells), "Will you buy bread?" is read. Look for the
   request reading of "will you" that takes the line and gives nothing; a state or a verb that cannot be asked as a favour is a question of the future.
4. "... every day" with a thing that has a determiner ("I give a loaf every day.") or with "at noon" is unread (16 cells), while "I buy bread every day." is read.
5. The realizer drops "for" before the coins of a deed: `Kill` with `coins` is worded "kill the boar 13 coins". It is "kill the boar for 13 coins". See how
   `Pay`, `Sell`, `Buy` and `Cost` say the sum in `english/realize.rs` and give every other verb "for N coins". It must read back to the same message.
6. A negated past with `Post`: "No, I did not post a notice." / "I did not post a notice." (Say: Assert Post, Speaker, A(Notice), `.no()`, past) must be worded.
Write a test for each in the neighbouring tests file, as tables of lines.

## O: refusals with reasons, and the bare referral (files: town `answers/own.rs`, `answers/fallback.rs`, `player_facts.rs`; in `reply.rs` only the `Concept::Name`
arms ~1732 to 1770, the arm `Act::Assert` + Name ~1910, and the last arm ~1912 for `Act::Promise`)

All of it only with `tr.intent` on; off, every line stays as it is.
1. O4a: "What is your name?" refused is "I won't say." (~1765). Say the reason that is true, by what decides it: a stranger (`familiarity` low) "I don't know
   you.", disliked or distrusted "I don't trust you." only if the realizer has the words, otherwise the form Z used, and reserved "That is my business." only if
   it can be a `Say`. Two or three wordings for each reason by `kernel::draw_below(seed, stream::TALK, me, SALT ^ asker, day, n)`. Every one a `Say`, no raw text.
   Then the same helper in `own.rs` `refuse_kin` (~248) and `withhold` (~260), whose `_a` is unused today.
2. O4b: "I am Tom." (arm ~1910, and where `player_facts` takes the name): after the fact is kept, the resident gives their own name if they have not given it in
   this talk ("Hi, Tom. My name is Yora."), and the bond moves: familiarity +10 through `Chat::note_bond(from, to, 10, 0, 0)` (speech.rs ~1352; `lib.rs` writes
   it). The reply has no `&mut Chat`: use the way the other deeds go (`Deed`), one new variant at the end if none fits, and tell me the line in speech.rs that
   must apply it; that one line you may write, in `Chat::apply`. Familiarity grows once for one name, not for every repeat.
3. O6: a yes/no question about an event ("Did I give a loaf?", "Did you make a bowl?", "Am I buying bread?") is answered "Ask the host." or "Ask the potter."
   (fallback.rs ~175 to 190, 31 cells). The referral is for questions of where, who and what of a thing. For `Act::AskIf` with an event: "I don't know." by
   `dont_know(a)`; when the agent is the listener and the memory or the trade tells (a farmer does not make bowls), the true "No." or "Yes." that exists already
   elsewhere is better: look for it first (`answers/me.rs`, `answers/making.rs`, `answers/exchange.rs`) and say in the report what you found.
4. O7: a first-person promise that nothing takes ("I will go to the mill.", "I will be tired.") falls to the last arm and is answered "What?" (11 cells).
   With `tr.organic && tr.intent`, an understood `Act::Promise` of the speaker is heard as any told thing: the answer `Act::Assert` gets on the same path.
Tests beside the code for every item, by the shape of the content and, where a text is fixed, by the text.

## H1: one order of the beasts (files: crates/lingua/src/mcl/codes.rs, crates/overmind/src/spell.rs, crates/app-game/src/reads.rs, crates/town/src/concepts.rs)

The world says code 0 boar, code 1 squirrel (`world::social::beast`). Three tables say 1 = Wolf: codes.rs ~16, spell.rs ~20, reads.rs ~22.
1. Put all three in the order `["Boar", "Squirrel", "Deer", "Wolf"]`. Grep every use of each table and every test that counts on a position (`ANIMALS`,
   `Who::Beast(`, `n.beast(`, `Boar#`), and follow the change where a test names code 1 as Wolf or code 3 as Squirrel. Do not touch `golden/` or any `.tsv`.
2. Turn the test `beast_code_one_is_a_squirrel_for_the_world_and_a_wolf_for_the_language` round: for BOAR and SQUIRREL the world's word, titled, is the
   language's concept. New name: `the_world_and_the_language_count_the_beasts_alike`. Where the crates allow it, one test compares the three tables.
3. List in the report every golden or fixture file that holds "Wolf" or "Squirrel" and may move (grep only).

## H2: the check of the end (files: docs/dialogs/owner-2026-12-19.txt, new docs/dialogs/owner-2026-12-19.expect.txt, new scripts/check-owner.py)

All is checked in one run at the end, so the suite must say by itself what is right.
1. Extend the suite (the format is at the head of `crates/app-headless/src/dialogs/scenario.rs`; keep the nine scenarios and their names). New scenarios:
   `calendar-year` (What year is it? / What day of the week is it?), each question first in its talk, because a busy farmer leaves after three;
   `tomorrow-work`, `tomorrow-where`; `jobs-backer` (id 4, town small, wait 22h); `jobs-words` ("Any jobs?", "Is there any work?"); `notice-words` ("Is the notice
   yours?", "How much does it pay?"); `take-up-counter` ("I will kill the boar for 60 coins." then "Yes."); `take-up-stale-yes` (the same, then "What is your name?",
   then "Yes."); `take-up-stranger` (id 2: "I will kill the boar."); `name-given` ("I am Tom." first); `promise-any` ("I will go to the mill."); `event-unknown`
   ("Did I give a loaf?"); `greet-days` (Hello. / wait 1d / Hello. / wait 1d / Hello.).
2. `owner-2026-12-19.expect.txt`: one line for each said line: `scenario | turn number | must | regex` or `... | not | regex`, the regex over the resident's reply.
   Write what must hold, not one exact wording, for instance `calendar | 1 | must | Friday.*5th day of autumn`, `just-asked | 2 | must | what I do`,
   `jobs-author | 1 | must | boar`, `take-up-stale-yes | 3 | not | pay`. Every scenario also has `* | not | ^$` and `* | not | Sorry, what do you mean|^What\?$`.
3. `scripts/check-owner.py DIALOGUE EXPECT`: reads the `*.dialogue.txt` of the lab (example: E:\uknown-lingua-evidence\finish-agents\w2\owner-1\
   owner-2026-12-19.full.dialogue.txt: `== name`, `You:` lines, the replies after them; lines before the first `You:` and other people's lines are not replies),
   prints the failed lines as a table, the total, and exits 1 on a failure. Plain Python, no packages. You may run this script on that saved example: it is
   not a build. The fails it shows there are the old state; put their number in the report.

## H3: the calendar's other questions (files: town `answers/time.rs`, `answers/when.rs`, `answers/plans.rs`)

`when.rs` has now `weekday_index(Concept) -> Option<u64>` and `span(Time::Weekday(c))` = the coming one, today counted.
1. `plans.rs`: "Will you work on Monday?", "Where will you be on Monday?": `tomorrow(m)` becomes "the line names tomorrow or a day of the week" (the legend names
   Monday to Sunday in the Time role); the answer says the same day back (`.time(Time::Weekday(..))` in place of `Time::Tomorrow`). In `promised` the deed is
   said as it is.
2. `plans.rs` `longest`: a part of the day slept through ("Where will you be tomorrow night?") gives none and "I don't know." Say where they sleep: "I will be at
   <place of that slot>". `None` stays only for an empty range. Change the test `(0, 360) ... "asleep"` with it.
3. `time.rs`, with `calendar` only: "Is it Friday today?" / "Is today Friday?" -> "Yes, it is Friday." or "No, it is Monday."; "What day is tomorrow?" -> "Tomorrow
   is Saturday." Find by reading which content the reader gives for them (`english/read.rs`, `analyze.rs`); where it gives none, leave it and say so.
