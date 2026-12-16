# Measures: the dialogue lab on the first suite

Run: `uknown-headless dialogs --suite docs/dialogs/basic.txt --profile dev-talk,full --out DIR --verify`. The suite has 59 scenarios and 166 turns, each in a town of its own (seeds 1; the resident is chosen by trade and described in the transcript header). Every scenario was played twice on each profile and the two texts were the same. Transcripts are not kept in the repository (150 KB each); the command makes them in about a minute.

## What the lab does

A line is sent through `Life::say` with an `Utter` from the visitor's stand, addressed to the resident as `/to NAME` does in the game; this is the path the game's `send` uses. The next line goes out only after the reply was spoken or 300 game seconds passed (then the turn says NO REPLY, timeout). Per turn the transcript has the line, the answer with its text, its MCL message and its delay, what the reader made of the line (frame, old, act-only or none, the MCL message, unknown words), the context the reader got (conversation found, referents, last, mentions, vocabulary sizes), the same line read with no thread as a control, what entered the resident's memory, the thread after the turn, and the indicator cells.

## Is the thread lost on the player's line? (indicator f)

No. The player's line is read in `Chat::route` with `self.lang(listener, speaker, g)`, which hands the reader the conversation's referents, last utterance and mentions. `LanguageContext::everything()` appears in `speech.rs` only as the vocabulary for `acquire` and `learn` (the thread fields are copied over it) and as a fallback that is never reached (`heard_by` always holds the analysis). The other uses (`motive.rs` 2208 and 2252, `hear.rs`, `player_facts.rs`, `reply.rs` 1646) are for lines overheard or in tests, not the answer to the player. Over 90 turns with an open thread the reader never got an empty context. The thread given is thin: referents stay at 0 in every turn (they are made only from the resident's own replies that name a thing with a referent), and `last` after a bare answer such as "I don't know." is `Assert` with no content.

## The table (both profiles gave the same cells)

| indicator | applied | cracked |
|---|---|---|
| a follow-up resolved | 34 | 26 |
| b answer not a repeat | 98 | 11 |
| c told is held later | 13 | 2 |
| d refusal has a reason | 5 | 5 |
| e answer on topic | 103 | 31 |
| f context not empty with a thread | 90 | 0 |
| g answered | 159 | 3 |

The scenario by indicator table is at the end of each transcript.

## Cracks by layer (78 cracked cells)

Reader 55 (a 26, e 27, c 2): lines the reader gives no reading or one that ignores the thread ("And you?" is read as `AskWh What Be` with the previous answer `Exclaim See` ignored; "And the cheese?" has an unknown word "cheese" and then "Sorry, what do you mean?"; "cheaper", "smith", "make" are unknown words). Decision 23 (b 11, d 5, e 4, g 3): a bare "I don't know." for the bread's price asked three times; "No thanks." and "No." with no reason; no reply at all to a line said at 23:30 and to "I will take the cheaper one."; "Hello." answered to "Hello again." Context 0, composer 0, memory 0 as the lab can see them.

What the indicators do not see: memory is held but never spoken. In `memory-name` the resident takes "My name is Ada." into the facts (indicator c is ok) and a later "What is my name?" gets "I don't know."; `reply.rs` and `answers/` never read the player's facts (a search of `facts()` finds only `speech.rs`). A line "I am a smith." is not taken in at all (confidence 74, kept: not taken in).

## Differences between the profiles

`full` and `dev-talk` differ in 7 of 166 exchanges, all of them the wording of a "Come again?" style non-answer ("I don't follow." against "Come again?"); the cells are the same.

## The three worst examples

1. `thread-andyou`: "How are you today?" "I am well." "I am fine, thank you." "I see." "And you?" gets "I am well." The reader got `last = Exclaim See`, read "And you?" as the question "how are you" again and so the resident repeated its own earlier answer.
2. `thread-cheaper`: "How much is the bread?" "I don't know." "And the cheese?" "Sorry, what do you mean?" "Is there a cheaper one?" "Come again?" "I will take the cheaper one." (no reply). The thread held `mentions=[Bread]` and was unused: the words "cheese" and "cheaper" are unknown, so the lines had no reading at all.
3. `name-later` and `memory-name`: "My name is Ada." "Hello, Ada." ... "What is my name?" "I don't know."
