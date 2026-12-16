# dialogs: the dialogue lab (the thread, measured line by line)

What exists: `uknown-headless dialogs --suite FILE [--profile P[,P2]] [--out DIR] [--only NAME] [--verify]`, `--compare A B` (two transcripts, or two profiles with `--suite`) and `--sample N --seed S [--from FILES] [--key FILE]` (blind exchanges with an empty grade line, the key in a separate file). Code: `crates/app-headless/src/dialogs/` (`scenario.rs` the file format, `play.rs` the runner, `judge.rs` the indicators, `report.rs` the transcript, the dialogue view and the table). Format and the first suite: `docs/dialogs/basic.txt` (59 scenarios); the measure: `docs/measures/dialogs.md`.
Honest path: `Life::say` with an `Utter` from the visitor, addressed to the resident, then game seconds until the reply (the same calls as `app-game` `send` and `chat_script`); the lab only adds an addressee always and a visitor that re-stands beside the resident before each line. Town edits: `Chat::set_lab`/`take_lab` (what the reader got, in no hash), `Chat::thread_of`, `Living::set_hunger`, `Town::start_edited` (trait overrides).
Test: `dialogs::tests` (three scenarios twice the same, header, blind sample) and `dialogs::scenario::tests`. Traits, mood and hunger of the resident can be overridden; knowledge (beliefs, vocabulary) can be read in the header but not set.

Repair list, by weight (from `docs/measures/dialogs.md`): 1. reader: unknown words of everyday talk (cheese, cheaper, smith, make) and ellipsis ("And you?", "And the cheese?", "Two.", "the cheaper one") that has no reading even with the thread; use `last`/`mentions` to complete it. 2. answers never read the facts the resident holds ("What is my name?" gets "I don't know."); `reply.rs` and `answers/` need a read of `PlayerFacts`. 3. decision: "I don't know." for the price of the store's own bread and the same answer three times; refusals ("No thanks.") with no reason; no reply to a take ("I will take the cheaper one.") and at night. 4. context: referents are made only from the resident's replies; the player's own mentions never become referents. 5. reader: "I am a smith." is not taken in.
Not found: any context lost on the player's line (indicator f 0 of 90); `everything()` is not on that path.

## F3: "Is there a cheaper one?" (reader half)

Changed: `crates/lingua/src/english/reference.rs` (`comparison` accepts "a"/"an" before a price word; `compare` reads the indefinite as "do you have it" with the newest thing mentioned when nothing is priced) and one test in `reference_tests.rs` (`is_there_a_cheaper_one_asks_for_another_of_the_thing_in_hand`).

Lab `thread-cheaper`, turn 3, before:
```
You: Is there a cheaper one?
Wina: Come again?
```
after:
```
You: Is there a cheaper one?
Wina: I don't have bread.
```
Turn 3 indicator a now ok (table `X3` before, `X2` after; the remaining turn 2 crack is F4). Turn 4 is unchanged until F5d.

Honest limit (owner decides, not done here): the word "cheaper" is lost, since `Content` has no comparison field. The resident answers about stock, not "yes, the rye is cheaper". A real answer needs a comparison field in `Content` and a price walk in `reply.rs`: design work.
