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
## F2: "And you?" after "How are you today?" (judge.rs, a cell)

Before (`--only thread-andyou --profile dev-talk`): `flags: a=CRACK(reader)` on turn 3; `crack a [reader]: the reading (Be) holds nothing of the previous talk ({"See"})`; the run reports `basic on dev-talk: 1 scenarios, 3 turns, 1 cracked cells`.
After: `flags: a=ok b=ok c=- d=- e=- f=ok g=ok` on turn 3; the answer stays "I am well."; the run reports `0 cracked cells`.
Test: `and_you_after_how_are_you_is_not_a_crack_but_without_it_still_is` (dialogs::tests).

## F4: unknown everyday words (judge.rs e cell, basic.txt)

Before: `--only unknown-noun`: `flags: ... e=CRACK(reader)`, `crack e [reader]: asked to say it again ("What do you mean?"); the line was read as AskIf Like`; `basic on dev-talk: 1 scenarios, 1 turns, 1 cracked cells`. `--only memory-trade-day` (tell I am a smith.): `flags: ... c=CRACK(reader)`, `crack c [reader]: told, nothing entered (not taken in); read Assert Be conf 74`.
After: `--only unknown-noun`: `flags: ... e=ok`, `0 cracked cells`. `--only unknown-trade` (new): "I am a smith." gets "What do you mean?" (e=-), "I am a cook." gets "I see." (c=ok, e=ok); `0 cracked cells`. `--only memory-trade-day` (tell I am a cook.): c=ok, the answer to the question is "I don't know." (F1's question, not this item); `0 cracked cells`.
Choice: the spec's parenthetical for `gossip-ask-me` says `say I am a cook.`, while its prose says "the same way" as `memory-trade-day` (`tell`). Followed the parenthetical (`say`); the fact is not told, so indicator c does not apply there. Owner may prefer `tell`.
Test: `a_repair_question_about_an_unknown_word_is_not_an_e_crack` (dialogs::tests).

## F5e: no reply at night (judge.rs g cell, basic.txt)

Before: `--only refuse-shop` (time 23:30): `flags: ... g=CRACK(decision)` on both turns; `basic on dev-talk: 1 scenarios, 2 turns, 2 cracked cells`.
After: `--only night-asleep` (new, time 23:30): `answer: NO REPLY (none was planned, waited 0 s)`, `flags: ... g=-`, `0 cracked cells`. `--only refuse-shop` now at time 21:30: turn 1 "No thanks." `g=ok`, `d=CRACK(decision)` (refusal with no reason); turn 2 "I don't know." `a=CRACK(reader)` (`the reading (-) holds nothing of the previous talk ({"Open", "Shop"})`). These two cracks were hidden by the silence before; they are real, not F5e's: F3/F5c items, not repaired here. Total cracked cells for refuse-shop: 2 before, 2 after.
Test: `a_sleeping_resident_at_night_is_not_a_g_crack_and_the_shop_at_dusk_answers` (dialogs::tests).
## F5a: "I don't have X." for a price the resident does not hold

Change: `reply.rs` `price`, the `else` of `priced` tells "none held" from "cannot tell" (new test `speech.rs` `the_price_of_bread_a_resident_does_not_hold_is_not_unknown`, asserts "I don't have axes." for "How much is the axe?"; "The bread costs 2 coins." for the host). No golden or pin moved (`cargo test -p town`: 505 passed).

Lab before (`--only trade-price`, `twice-price`, `thread-it`):
```
You: How much is a loaf of bread?   Wina: I don't know.
You: How much is the bread?        Wina: I don't know.  (x3 in twice-price)
You: How much is it?               Wina: I don't know.  (thread-it, after "Do you have bread?")
```
Lab after:
```
You: How much is a loaf of bread?   Wina: I don't have bread.
You: How much is the bread?        Wina: I don't have bread.  (x3 in twice-price)
You: How much is it?               Wina: I don't have bread.  (thread-it)
```
Note: `thread-it` turn 3 "And is it fresh?" still "I don't know." (not part of F5a).

## F5d: no reply to "I will take the cheaper one."

Change: `reply.rs` `unquoted`, the `let Arg::Thing` line now answers "Which one do you mean?" (plan `Act::Clarify`, `Concept::Be`, `Np::Asked`) instead of `None`. Test: `speech.rs` `taking_the_cheaper_one_with_nothing_to_compare_asks_which` (organic mode; "How much is the axe?" then the line; asserts `Act::Clarify` and "Which one do you mean?"). No golden or pin moved (`cargo test -p town`: 506 passed).

Deviation from the spec, recorded: the reading's thing is `Arg::Third(2)` (an unresolved referent), not `Arg::None` or `Arg::Unknown`, and the code path is the same (`unquoted`, organic, no open quote). The test uses the axe, not the bread: with bread open the line is bought ("Yes of course."), which is not the silent case.

Lab before (`--only thread-cheaper`, turn 4): `You: I will take the cheaper one.   Wina: (says nothing)`
Lab after: `You: I will take the cheaper one.   Wina: Which one do you mean?`

## F5a pin (app-game)

`app-game/src/organic_tests.rs` `typed_bread_at_the_store_is_not_for_sale_and_the_purse_is_unchanged`: "How much is it?" to the store (no bread) now asserts "I don't have bread." (was "I don't know."): the intended F5a move, the same line as `trade-price`.

Totals after F5a and F5d (`cargo test -p town -p app-headless -p app-game`): app-game 509 passed, 0 failed, 11 ignored; app-headless 129 passed + 4 passed (1 ignored); town 506 passed, 0 failed, 6 ignored (+1 passed).

## F5c step 1: "Can I have bread?" is the price, not a refusal

Change: `reply.rs` `respond_one`, a new `Act::Request` arm for `pred Have` with the speaker as agent and a thing, before the generic refusal; test `speech.rs` `can_i_have_bread_is_the_price_not_a_refusal`. No golden moved (`cargo test -p town`: 507 passed, 6 ignored).

Lab before (`dialogs --only NAME --profile dev-talk`):
```
thread-whynot  You: Can I have some bread for free?  Wina: No thanks.   (d=CRACK)
trait-warm     You: Can I have some bread?          Bedre: No thanks.   (d=CRACK)
trait-cold     You: Can I have some bread?          Bedre: No thanks.   (d=CRACK)
```
Lab after:
```
thread-whynot  You: Can I have some bread for free?  Wina: I don't have bread.   (d not applicable)
trait-warm     You: Can I have some bread?          Bedre: The bread costs 2 coins.
trait-cold     You: Can I have some bread?          Bedre: The bread costs 2 coins.
```
refuse-free ("Give me some bread.") unchanged: "The bread costs two coins.".

Left, by design (F5c step 3, not done): the generic refusal of a request nothing grounds still says "No." or "No thanks." with no reason: `refuse-hard` ("Can I stay here tonight?" "No."), and `refuse-loan` until step 2. Owner to choose (a), (b) or (c) in F5c.

## F5c step 2: a loan of coins is refused with its reason

Change: `reply.rs` `respond_one`, a `Lend` request with coins gets `lend_refusal` ("I won't lend you N coins because I have M coins.", the real purse) before the borrow arm; test `speech.rs` `lending_coins_is_refused_with_a_reason`.

Golden moved, one line, re-recorded (the move is the one F5c names: a lend request, "No thanks." becomes a reason): `golden/town-pin-said-corpus.txt` (not in F5c's list of files, same kind of line):
```
-059 work "Would you mind lending me a few coins?" -> [Refuse] No thanks.
+059 work "Would you mind lending me a few coins?" -> [Refuse] I won't lend you 3 coins because I have 37 coins.
```
Lab before (`--only refuse-loan`): `Wina: No thanks.` (d=CRACK), then `Wina: I don't know.`
Lab after (`--only refuse-loan`): `Wina: I won't lend you 10 coins because I have 37 coins.` (d=ok); `Why not?` is now answered `I don't know.` with a=ok (the reason is already given).
Totals: `cargo test -p town`: 508 passed, 0 failed, 6 ignored (+1 passed).

## F1: the facts the resident holds are read by the answers

Change: `reply.rs` `Trade` has `facts: &[Fact]` (`OLD` gives `&[]`); `speech.rs` passes `self.facts.of(me, speaker)` in `engage` and `self.facts.of(p.me, p.speaker)` in `speak`. New arms in `respond_one` (before the other AskWh/AskIf arms): "What is my name?" (Name, owner Speaker), "Do you know/remember my name?" (pred Know/Remember, agent Addressee, thing Name, read as printed below), "What do I do for a living?" (Do, agent Speaker, thing Asked); the helpers `held`, `told_name`, `told_trade` answer only from a fact held at 30 per cent or more, else "I don't know.". Tests: `speech.rs` `the_name_told_is_told_back`, `the_trade_told_is_told_back`.

The unverified shape, printed once (`lingua` `first(line, everything())`, throwaway, not kept):
```
"Do you know my name?"     => pred Know,     agent Addressee, thing Thing { concept: Name, det: My }, owner Speaker
"Do you remember my name?" => pred Remember, agent Addressee, thing Thing { concept: Name, det: My }, owner Speaker
```
So the name is in `thing`, and step 3 needed no bigger model.

Lab before (`--only NAME --profile dev-talk`), after the plumbing only:
```
name-later       You: What is my name?              Bedre: I don't know.
memory-name      You: Do you know my name?          Bedre: I don't know.
name-call-me     You: Do you remember my name?      Bedre: I don't know.
memory-trade-day You: What do I do for a living?    Bedre: I don't know.
```
Lab after:
```
name-later       You: What is my name?              Bedre: Your name is Ada.
memory-name      You: Do you know my name?          Bedre: Your name is Ada.
name-call-me     You: Do you remember my name?      Bedre: Your name is Tom.
memory-trade-day You: What do I do for a living?    Bedre: You are a cook.
```
All four: `0 cracked cells` (`g=ok`, `c` unchanged).

Golden moved, one line, re-recorded: `golden/town-pin-said-corpus.txt` (not in F1's list, same class of line: a name answer that was "I don't know." for a name the listener holds):
```
-021 intro "Do you remember my name?" -> [Assert] I don't know.
+021 intro "Do you remember my name?" -> [Assert] Your name is Pawel.
```
Totals: `cargo test -p town`: 510 passed, 0 failed, 6 ignored (+1 passed).
## Gap corpus (2026-12-16)

`docs/dialogs/gaps.txt`: 71 scenarios, 646 paraphrased player lines, one intent per scenario, lines separated by `wait 16m` so each is read without a thread. Measure and structural diagnosis with a proposal (paraphrase classes as a data file, six packets): `docs/measures/gaps.md`. Result: 158 of 646 good (24%) in run A, the same class on `dev-talk` and `full`, and almost the same with three other sets of residents. No game code changed.
