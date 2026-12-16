# Measures: the gap corpus (`docs/dialogs/gaps.txt`)

Written 2026-12-16 after the owner's complaint that many everyday questions still do not work ("what is your job", "what are you") and that nothing connects the dots. This file is the measure (Part 2) and the structural diagnosis with a proposal (Part 3). No game code was changed. Recorded as findings of the lab, not as a tuning.

## What was run

`uknown-headless dialogs --suite docs/dialogs/gaps.txt --profile dev-talk,full --out DIR` (release build in `D:\Temp\w-gaps`, removed after). The suite has 71 scenarios and **646 player lines** (the owner asked for about 400; there are more because each intent has 5 to 16 paraphrases), seed 1, 08:00. Lines of one scenario are paraphrases of one intent, not a talk: a `wait 16m` between them drops the thread (checked: `conv=true` in 0 of 646 turns), so every line is read and answered on its own. Residents, by trade, so that a gap is not one person's: run A host, cook, smith, farmer, keeper; run B farmer, keeper, warden, carpenter, stallkeeper; run C carpenter, warden, host, stallkeeper, cook (the scenarios' trades shifted by 3 and 5 places in the list `host cook smith farmer keeper carpenter warden stallkeeper`; files made by a script, not kept). `dev-talk` and `full` gave **the same class on all 646 lines** (24 answers differ in wording only); runs B and C are dev-talk.

Classification (made by a script from the transcript, then read by hand for the rules below; it is a judgement, and a lenient one):

- **R** reader: no reading (`reader: none`), or a reading that dropped the content ("Can you tell me your name?" is `Request Tell` with an empty topic), or the wrong act ("Be quiet." read as a question, "gotta go" as a request).
- **U** unknown words: the reader names a word it does not know, or the resident answers "What is a X?" (a repair question about a word), with or without a reading.
- **M** a reading, no answer: "I don't know.", "No thanks.", "Sorry, what do you mean?", "I won't say.", silence on a line that is a question or request, where an answer exists in the game.
- **C** an answer that is not the asked thing ("Which one do you mean?" to "Is it morning?", "Thank you very much." to "Ok.", "I am very glad." to "I would like some bread.").
- **G** good: on topic. Lenient: "I see." to a statement, an honest "I don't have apples.", and silence to "I see." count as good. "Which one do you mean?" to a line with no antecedent ("I'll take it.") counts as good.

## Totals

| run | G | M | U | R | C | of |
|---|---|---|---|---|---|---|
| A dev-talk | 158 | 157 | 156 | 142 | 33 | 646 |
| A full | 158 | 157 | 156 | 142 | 33 | 646 |
| B dev-talk | 156 | 153 | 162 | 142 | 33 | 646 |
| C dev-talk | 154 | 155 | 166 | 139 | 32 | 646 |

Lines good in all three residents: **150 of 646 (23%)**; good in at least one: 160. The class of a line hardly depends on the resident (the reader and the decision arms do not look at the trade), so a gap is the game's, not one person's. About 28 lines are deliberately off topic (`off-topic / nonsense`); "Sorry, what do you mean?" is the right answer to most of them, so without that block run A is 158 good of 618.

Where the cracks are, by layer (run A): reader R 142 and unknown words U 156 are 298 lines (46%) that never reach a decision; M 157 (24%) are read and then answered with a fall-through; C 33 (5%) are answered wrongly. 177 lines get `reader: none`; 103 more are read but hold an unknown word.

The replies given to the 298 dead-end lines (R, U) in run A: "Sorry, what do you mean?" 232 (both forms), "No thanks." 14, "Sorry?" 9, "I didn't catch that." 7. The fallback is one sentence for every kind of failure; it never names what the resident could have understood. For M the fall-through is "I don't know." 83, "No thanks." 34, "Sorry, what do you mean?" 27, "I won't say." 5.

## By intent (the owner's view)

`G(A)` is the number of paraphrases that work with run A's residents, `G(3)` the number that work with all three residents. Other columns are run A.

| intent | lines | G(A) | G(3) | M | U | R | C |
|---|---|---|---|---|---|---|---|
| ask the listener job (what is your job/what do you do) | 9 | 3 | 3 | 2 | 4 | 0 | 0 |
| ask whether the listener is a baker/smith/works here | 3 | 0 | 0 | 2 | 1 | 0 | 0 |
| ask employer, kind of work, living | 3 | 0 | 0 | 0 | 0 | 3 | 0 |
| ask what/who the listener is | 10 | 2 | 2 | 3 | 4 | 1 | 0 |
| ask whether the listener is a person/man | 2 | 0 | 0 | 2 | 0 | 0 | 0 |
| ask the listener name | 13 | 5 | 5 | 1 | 3 | 4 | 0 |
| ask the listener family | 7 | 0 | 0 | 3 | 4 | 0 | 0 |
| ask the listener age | 7 | 0 | 0 | 2 | 3 | 2 | 0 |
| ask the listener origin | 5 | 0 | 0 | 0 | 2 | 3 | 0 |
| ask where the listener lives | 3 | 2 | 2 | 0 | 1 | 0 | 0 |
| ask how the listener is | 11 | 5 | 5 | 1 | 3 | 1 | 1 |
| ask hunger | 6 | 0 | 0 | 4 | 1 | 1 | 0 |
| ask tiredness | 6 | 0 | 0 | 4 | 1 | 1 | 0 |
| ask mood (sad/angry/happy/worried) | 9 | 0 | 0 | 5 | 4 | 0 | 0 |
| ask health | 5 | 0 | 0 | 4 | 1 | 0 | 0 |
| ask where a place is | 8 | 3 | 3 | 2 | 3 | 0 | 0 |
| ask the way to a place | 9 | 1 | 1 | 0 | 3 | 5 | 0 |
| ask where a place is (indirect/polite) | 7 | 5 | 4 | 0 | 0 | 2 | 0 |
| ask whether a place is near/exists | 6 | 1 | 1 | 0 | 2 | 3 | 0 |
| ask where to eat/sleep/buy | 3 | 2 | 2 | 1 | 0 | 0 | 0 |
| ask distance | 5 | 2 | 2 | 0 | 0 | 2 | 1 |
| ask about this place/town | 6 | 3 | 3 | 0 | 0 | 2 | 1 |
| ask the time | 8 | 2 | 2 | 1 | 0 | 2 | 3 |
| ask the day/season/date | 6 | 3 | 3 | 0 | 2 | 0 | 1 |
| weather talk | 9 | 0 | 0 | 3 | 0 | 3 | 3 |
| ask whether stock exists (have/sell/got) | 9 | 2 | 2 | 3 | 2 | 2 | 0 |
| state a want (I want bread) | 10 | 6 | 6 | 0 | 0 | 2 | 2 |
| ask a price | 9 | 3 | 3 | 2 | 1 | 3 | 0 |
| buy (can I buy / I will take) | 10 | 6 | 6 | 3 | 1 | 0 | 0 |
| ask what is for sale | 9 | 0 | 0 | 4 | 3 | 2 | 0 |
| ask stock of other goods | 9 | 3 | 3 | 3 | 2 | 1 | 0 |
| sell to the resident | 6 | 2 | 1 | 2 | 0 | 2 | 0 |
| bargain | 10 | 4 | 4 | 0 | 4 | 1 | 1 |
| pay | 8 | 0 | 0 | 3 | 1 | 4 | 0 |
| ask for free / credit / discount | 6 | 3 | 3 | 1 | 2 | 0 | 0 |
| request help | 10 | 2 | 2 | 6 | 1 | 1 | 0 |
| request an item | 7 | 1 | 1 | 3 | 1 | 2 | 0 |
| request to lend/borrow | 7 | 2 | 1 | 5 | 0 | 0 | 0 |
| request to come along / guide | 8 | 0 | 0 | 5 | 1 | 2 | 0 |
| ask for work | 10 | 3 | 3 | 4 | 1 | 0 | 2 |
| ask for lodging | 7 | 1 | 1 | 4 | 0 | 2 | 0 |
| ask to be taught / shown how | 7 | 0 | 0 | 0 | 3 | 4 | 0 |
| ask to tell more / a story / a secret | 8 | 0 | 0 | 3 | 2 | 3 | 0 |
| ask to open / opening hours | 8 | 0 | 0 | 4 | 0 | 4 | 0 |
| ask what the listener likes | 9 | 0 | 0 | 5 | 3 | 0 | 1 |
| ask opinion of a person/town | 9 | 1 | 1 | 0 | 3 | 5 | 0 |
| ask preferences / hobbies | 7 | 0 | 0 | 0 | 5 | 2 | 0 |
| agree / doubt / are you sure | 10 | 0 | 0 | 4 | 0 | 4 | 2 |
| ask who lives here / who is the mayor | 10 | 0 | 0 | 4 | 5 | 1 | 0 |
| ask about a person (Bran, the smith) | 10 | 4 | 4 | 1 | 1 | 4 | 0 |
| ask the news / what happened | 11 | 3 | 0 | 4 | 0 | 2 | 2 |
| tell or ask gossip | 7 | 1 | 0 | 2 | 2 | 2 | 0 |
| ask about danger | 8 | 0 | 0 | 4 | 2 | 2 | 0 |
| ask where a person is | 9 | 2 | 2 | 6 | 0 | 1 | 0 |
| ask about business | 8 | 0 | 0 | 1 | 3 | 3 | 1 |
| thanks | 11 | 8 | 8 | 1 | 1 | 1 | 0 |
| apologise | 10 | 8 | 8 | 0 | 1 | 1 | 0 |
| farewell | 14 | 13 | 13 | 0 | 0 | 1 | 0 |
| greet | 15 | 11 | 11 | 0 | 3 | 1 | 0 |
| introduce oneself | 9 | 7 | 7 | 0 | 2 | 0 | 0 |
| compliment | 12 | 3 | 3 | 1 | 2 | 5 | 1 |
| insult | 10 | 0 | 0 | 0 | 8 | 2 | 0 |
| command (follow me, wait, stop) | 15 | 1 | 1 | 4 | 3 | 7 | 0 |
| meta: do you understand me | 7 | 0 | 0 | 1 | 3 | 3 | 0 |
| meta: repeat that | 12 | 1 | 1 | 9 | 0 | 0 | 2 |
| meta: I do not understand | 12 | 0 | 0 | 6 | 3 | 3 | 0 |
| acknowledge: yes/no/ok | 16 | 3 | 3 | 2 | 0 | 3 | 8 |
| politeness wrapper | 10 | 3 | 3 | 0 | 2 | 5 | 0 |
| indirect question | 10 | 4 | 4 | 2 | 1 | 3 | 0 |
| typos and chat spelling | 15 | 0 | 0 | 0 | 14 | 1 | 0 |
| off-topic / nonsense | 28 | 0 | 0 | 0 | 20 | 8 | 0 |
| tell the resident about oneself | 8 | 7 | 6 | 1 | 0 | 0 | 0 |
| smith trade talk | 10 | 1 | 1 | 4 | 2 | 2 | 1 |

### The owner's example: "ask the listener's job"

Nine paraphrases of one intent. The reader gives **three different readings** for them and only one of the three has an answer:

| line | reading | reply | class |
|---|---|---|---|
| What is your job? | old AskWh(What) Be | I don't know. | M |
| What do you do? | frame AskWh(What) Do | I work at The Ember Plow. | G |
| What do you do for a living? | old AskWh(What) Do | I work at The Ember Plow. | G |
| What is your trade? | old AskWh(What) Be; unknown ["trade"] | What do you mean? | U |
| What's your work? | old AskWh(What) Be | I don't know. | M |
| What is your occupation? | old AskWh(What) Be | What is an occupation? | U |
| whats ur job | old AskWh(What) Be; unknown ["ur"] | Sorry, what do you mean? | U |
| wat do u do | none; unknown ["wat", "u"] | Sorry, what do you mean? | U |
| What do you do here? | old AskWh(What) Do | I work at The Ember Plow. | G |

"What do you do?" (a `Do` event with the thing asked) is answered from the work place ("I work at The Ember Plow."). "What is your job?" and "What's your work?" are read correctly as `Be` with a `Job` theme and answered "I don't know.": no arm of `town/src/reply.rs` handles `Be` + `Job`. "What is your trade?" has an unknown word (`trade`), "What is your occupation?" is read but the repair question "What is an occupation?" comes back, and "whats ur job" and "wat do u do" fail at the spelling (`ur`, `wat`, `u`). Run on a smith, a farmer and a carpenter the result is the same: 3 of 9.

## The gaps, by intent

Run A, every line that is not G: the layer, the exact line, the reading the reader gave (frame/old/act-only/none, act, predicate, unknown words), the reply, and the class in runs B and C (`-` when the line is G there). Lines that are G are listed after the table of each intent.

### ask the listener job (what is your job/what do you do) (9 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What is your job? | old AskWh(What) Be | I don't know. | M | M |
| lexicon / reader (U) | What is your trade? | old AskWh(What) Be; unknown ["trade"] | What do you mean? | U | U |
| decision (M) | What's your work? | old AskWh(What) Be | I don't know. | M | M |
| lexicon / reader (U) | What is your occupation? | old AskWh(What) Be | What is an occupation? | U | U |
| lexicon / reader (U) | whats ur job | old AskWh(What) Be; unknown ["ur"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | wat do u do | none; unknown ["wat", "u"] | Sorry, what do you mean? | U | U |

Good: What do you do?; What do you do for a living?; What do you do here?

### ask whether the listener is a baker/smith/works here (3 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Are you a baker? | old AskIf Be; unknown ["baker"] | What do you mean? | U | U |
| decision (M) | Are you a smith? | frame AskIf Be | I don't know. | U | U |
| decision (M) | Do you work here? | frame AskIf WorkV | I don't know. | M | M |

### ask employer, kind of work, living (3 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Who do you work for? | none | Sorry, what do you mean? | R | R |
| reader (R) | What kind of work do you do? | none | Sorry, what do you mean? | R | R |
| reader (R) | How do you make a living? | none | Sorry, what do you mean? | R | U |

### ask what/who the listener is (10 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What are you? | old AskWh(What) Be | I don't know. | M | M |
| reader (R) | Who am I talking to? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Tell me about yourself. | old Request Tell; unknown ["yourself"] | What is a yourself? | U | U |
| lexicon / reader (U) | Introduce yourself. | none; unknown ["yourself"] | Sorry, what do you mean? | U | U |
| decision (M) | what are you | old AskWh(What) Be | I don't know. | M | M |
| lexicon / reader (U) | who r u | none; unknown ["r u"] | Sorry, what do you mean? | U | U |
| decision (M) | And you are? | old AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | What should I call you? | old AskWh(What) Do; unknown ["call"] | Sorry, what do you mean? | U | U |

Good: Who are you?; Can you tell me who you are?

### ask whether the listener is a person/man (2 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Are you a person? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Are you a man? | frame AskIf Be | I don't know. | M | M |

### ask the listener name (13 lines, 5 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | May I ask your name? | old Request Ask | No thanks. | R | R |
| lexicon / reader (U) | whats ur name | old AskWh(What) Name; unknown ["ur"] | Sorry, what do you mean? | U | U |
| reader (R) | Can you tell me your name? | old Request Tell | No thanks. | R | R |
| lexicon / reader (U) | Who are you called? | old AskWh(Who) Name; unknown ["called"] | What do you mean? | U | U |
| reader (R) | Tell me your name. | old Request Tell | No thanks. | R | R |
| reader (R) | I did not catch your name. | none | Sorry, what do you mean? | R | R |
| decision (M) | You are? | old AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | How do they call you? | none; unknown ["call"] | Sorry, what do you mean? | U | U |

Good: What is your name?; What's your name?; What are you called?; Do you have a name?; Name?

### ask the listener family (7 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Do you have a family? | frame AskIf Have | I won't say. | M | M |
| lexicon / reader (U) | Are you married? | old AskIf Be; unknown ["married"] | What do you mean? | U | U |
| decision (M) | Do you have children? | old AskIf Have | Sorry, what do you mean? | M | M |
| lexicon / reader (U) | Do you have a wife? | old AskIf Have; unknown ["wife"] | I didn't catch that. | U | U |
| lexicon / reader (U) | Do you have any brothers or sisters? | none; unknown ["sisters"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Who is your father? | old AskWh(Who) Be; unknown ["father"] | What is a father? | U | U |
| decision (M) | Do you have kids? | old AskIf Have | Sorry, what do you mean? | M | M |

### ask the listener age (7 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | How old are you? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What is your age? | old AskWh(What) Be; unknown ["age"] | What do you mean? | U | U |
| lexicon / reader (U) | how old r u | none; unknown ["r u"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | When were you born? | old AskWh(When) Be; unknown ["born"] | I didn't catch that. | U | U |
| decision (M) | Are you old? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Are you young? | frame AskIf Be | I don't know. | M | M |
| reader (R) | May I ask how old you are? | none | Sorry, what do you mean? | R | R |

### ask the listener origin (5 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Where are you from? | none | Sorry, what do you mean? | R | R |
| reader (R) | Where do you come from? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Where were you born? | old AskWh(Where) Be; unknown ["born"] | What do you mean? | U | U |
| reader (R) | Are you from around here? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Are you a local? | old AskIf Be; unknown ["local"] | Sorry? | U | U |

### ask where the listener lives (3 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | whr r u from | none; unknown ["whr r u"] | Sorry, what do you mean? | U | U |

Good: Where is your home?; Where do you live?

### ask how the listener is (11 lines, 5 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| composer / answer (C) | How is it going? | old AskWh(What) Go | Which one do you mean? | C | C |
| decision (M) | Are you well? | frame AskIf Be | I don't know. | M | M |
| reader (R) | Are you ok? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | what's up | old AskWh(What) Go; unknown ["up"] | Which one do you mean? | U | U |
| lexicon / reader (U) | how r u | none; unknown ["r u"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Is everything all right? | none; unknown ["everything"] | Sorry, what do you mean? | U | U |

Good: How are you?; How are you today?; How do you do?; How are you doing?; How have you been?

### ask hunger (6 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Are you hungry? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Do you want to eat? | frame AskIf Want | I don't know. | M | M |
| reader (R) | Have you eaten today? | none | Sorry, what do you mean? | R | R |
| decision (M) | Do you need food? | frame AskIf Need | I don't know. | M | M |
| lexicon / reader (U) | are u hungry | old AskIf Be; unknown ["u"] | What do you mean? | U | U |
| decision (M) | Would you like some bread? | old Offer Give | Sorry, what do you mean? | M | M |

### ask tiredness (6 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Are you tired? | frame AskIf Be | I don't know. | M | M |
| decision (M) | You look tired. | old Assert Look | Sorry, what do you mean? | M | M |
| decision (M) | Did you sleep well? | old AskIf Sleep | I don't know. | M | M |
| decision (M) | Do you want to rest? | old AskIf Want | Sorry, what do you mean? | M | M |
| lexicon / reader (U) | Are you sleepy? | old AskIf Be; unknown ["sleepy"] | What is a sleepy? | U | U |
| reader (R) | Have you had enough sleep? | none | Sorry, what do you mean? | R | R |

### ask mood (sad/angry/happy/worried) (9 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | You look sad. | old Assert Look | Sorry, what do you mean? | M | M |
| decision (M) | Are you sad? | frame AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | Is something wrong? | old AskIf Be; unknown ["wrong"] | What do you mean? | U | U |
| lexicon / reader (U) | What is the matter? | old AskWh(What) Be; unknown ["matter"] | What is a matter? | U | U |
| decision (M) | Why are you sad? | old AskWh(Why) Be | I don't know. | M | M |
| decision (M) | Are you angry? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Are you happy? | frame AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | You seem upset. | none; unknown ["seem upset"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Are you worried? | old AskIf Be; unknown ["worried"] | Hm? | U | U |

### ask health (5 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Are you sick? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Are you hurt? | frame AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | Do you need a doctor? | old AskIf Need; unknown ["doctor"] | What is a doctor? | U | U |
| decision (M) | Do you feel well? | old AskIf Be | I don't know. | M | M |
| decision (M) | Do you have a cold? | old AskIf Have | Sorry, what do you mean? | M | M |

### ask where a place is (8 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Where can I find the smith? | old AskWh(Where) Find; unknown ["smith"] | What do you mean? | U | U |
| lexicon / reader (U) | whers the inn | none; unknown ["whers"] | Sorry, what do you mean? | U | U |
| decision (M) | Where is the market? | frame AskWh(Where) Be | I don't know. | M | M |
| lexicon / reader (U) | Where is the church? | old AskWh(Where) Be; unknown ["church"] | What is a church? | U | U |
| decision (M) | Where is the mayor? | frame AskWh(Where) Be | I don't know. | U | M |

Good: Where is the inn?; Where is the well?; Where is the store?

### ask the way to a place (9 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | How do I get to the well? | none | Sorry, what do you mean? | R | R |
| reader (R) | How do I get to the inn? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | How can I reach the store? | none; unknown ["reach"] | Sorry, what do you mean? | U | U |
| reader (R) | Which way to the inn? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What is the way to the smithy? | old AskWh(What) Be | What is a smithy? | U | U |
| reader (R) | Can you show me the way to the inn? | old Request Tell | No thanks. | R | R |
| reader (R) | Point me to the well. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Which direction is the inn? | none; unknown ["direction"] | Sorry, what do you mean? | U | U |

Good: Which way is the well?

### ask where a place is (indirect/polite) (7 lines, 5 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Can you tell me how to get to the inn? | none | Sorry, what do you mean? | R | R |
| reader (R) | Any idea where the well is? | none | Sorry, what do you mean? | R | R |

Good: Do you know where the inn is?; Could you tell me where the well is?; I was wondering where the store is.; Do you happen to know where I can find the smith?; Excuse me, where is the inn?

### ask whether a place is near/exists (6 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Is there a shop near here? | none | Sorry, what do you mean? | R | R |
| reader (R) | Is there a well around here? | none | Sorry, what do you mean? | R | R |
| reader (R) | Is there a place to sleep? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Is there somewhere to eat? | none; unknown ["somewhere"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Is there a smith in town? | old AskIf Be; unknown ["smith"] | What do you mean? | U | U |

Good: Is there an inn nearby?

### ask where to eat/sleep/buy (3 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Where can I buy bread? | frame AskWh(Where) Buy | I don't know. | M | M |

Good: Where can I eat?; Where can I sleep?

### ask distance (5 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | How far is it from here? | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Is it close? | old AskIf Be | Which one do you mean? | C | C |
| reader (R) | How long does it take to walk there? | none | Sorry, what do you mean? | R | R |

Good: How far is the inn?; Is it far?

### ask about this place/town (6 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | What village is this? | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Is this a town? | old AskIf Be | Which one do you mean? | C | C |
| reader (R) | How big is this town? | none | Sorry, what do you mean? | R | R |

Good: What is this place?; What is this town called?; Where am I?

### ask the time (8 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What's the time? | old AskWh(What) Be | I don't know. | M | M |
| reader (R) | Do you know the time? | frame AskIf Know | I don't know. | R | R |
| composer / answer (C) | Is it morning? | old AskIf Be | Which one do you mean? | C | C |
| composer / answer (C) | Is it late? | old AskIf Be | Which one do you mean? | C | C |
| reader (R) | Could you tell me the time please? | old Request Tell | No thanks. | R | R |
| composer / answer (C) | Is it still early? | old AskIf Be | Which one do you mean? | C | C |

Good: What time is it?; what time is it now

### ask the day/season/date (6 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| composer / answer (C) | Is it Monday? | old AskIf Be | Which one do you mean? | C | C |
| lexicon / reader (U) | What day of the week is it? | none; unknown ["week"] | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What is the date? | old AskWh(What) Be; unknown ["date"] | What do you mean? | R | U |

Good: What day is it?; Is it spring?; What season is it?

### weather talk (9 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | How is the weather? | old AskIf Be | I don't know. | M | M |
| reader (R) | What is the weather like? | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Is it going to rain? | old AskIf Go | Which one do you mean? | C | C |
| reader (R) | Nice weather. | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Is it cold today? | old AskIf Be | Which one do you mean? | C | C |
| composer / answer (C) | It is hot today. | old Assert Be | Which one do you mean? | C | C |
| decision (M) | Will it rain tomorrow? | old AskIf Be | I don't know. | M | M |
| reader (R) | Lovely day, isn't it? | none | Sorry, what do you mean? | R | R |
| decision (M) | what a nice day | old Exclaim Be | (no reply) | M | M |

### ask whether stock exists (have/sell/got) (9 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Do you sell bread? | frame AskIf Sell | I don't know. | M | M |
| reader (R) | Got any bread? | none | Sorry, what do you mean? | R | R |
| reader (R) | Have you got any bread? | none | Sorry, what do you mean? | R | R |
| decision (M) | Is there bread? | old AskIf Be | I don't know. | M | M |
| decision (M) | You got bread? | old AskIf Take | I don't know. | M | M |
| lexicon / reader (U) | Do you have some bread for sale? | old AskIf Have; unknown ["sale"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Is bread available? | old AskIf Be; unknown ["available"] | What do you mean? | U | U |

Good: Do you have bread?; any bread?

### state a want (I want bread) (10 lines, 6 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| composer / answer (C) | I would like some bread. | old Assert Like | I am very glad. | C | C |
| composer / answer (C) | I'd like a loaf of bread. | old Assert Like | I am very glad. | C | C |
| reader (R) | Bread please. | none | Sorry, what do you mean? | R | R |
| reader (R) | One bread, please. | none | Sorry, what do you mean? | R | R |

Good: I want some bread.; I want bread.; I need bread.; Give me some bread.; I am looking for bread.; Can I get some bread?

### ask a price (9 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What does the bread cost? | old AskWh(What) Cost | I don't know. | M | M |
| reader (R) | What is the price of bread? | none | Sorry, what do you mean? | R | R |
| reader (R) | Price of the bread? | none | Sorry, what do you mean? | R | R |
| reader (R) | how much bread | none | Sorry, what do you mean? | R | R |
| decision (M) | How much do you want for the bread? | old AskWh(HowMuch) Want | I don't know. | M | M |
| lexicon / reader (U) | What do I owe you for the bread? | none; unknown ["owe"] | Sorry, what do you mean? | U | U |

Good: How much for the bread?; How much is the bread?; How much is a loaf?

### buy (can I buy / I will take) (10 lines, 6 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | I'll buy the bread. | frame Promise Buy | Sorry, what do you mean? | M | M |
| decision (M) | I will take two. | old Promise Take | Sorry, what do you mean? | M | M |
| decision (M) | Sell me some bread. | old Request Sell | No thanks. | M | M |
| lexicon / reader (U) | Could I purchase some bread? | old Request Do; unknown ["purchase"] | Sorry, what do you mean? | U | U |

Good: Can I buy bread?; Can I buy some?; I would like to buy bread.; I want to buy a loaf.; I'll take it.; Let me buy a loaf.

### ask what is for sale (9 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What do you have? | old AskWh(What) Have | I don't know. | M | M |
| decision (M) | What do you sell? | frame AskWh(What) Sell | I don't know. | M | M |
| reader (R) | What have you got? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What is for sale? | old AskWh(What) Be; unknown ["sale"] | What do you mean? | U | U |
| decision (M) | What can I buy here? | old AskWh(What) Buy | I don't know. | M | M |
| decision (M) | Show me what you have. | old AskWh(What) Have | I don't know. | M | M |
| lexicon / reader (U) | What is on the menu? | old AskWh(What) Be; unknown ["menu"] | I didn't catch that. | U | U |
| reader (R) | What is there to eat? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | what u got | none; unknown ["u"] | Sorry, what do you mean? | U | U |

### ask stock of other goods (9 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Do you sell eggs? | frame AskIf Sell | I don't know. | U | M |
| reader (R) | Got any milk? | none | Sorry, what do you mean? | U | R |
| lexicon / reader (U) | Do you have any cheese? | old AskIf Have; unknown ["cheese"] | What is a cheese? | U | U |
| decision (M) | Do you sell tools? | frame AskIf Sell | I don't know. | M | M |
| decision (M) | Do you have ale? | frame AskIf Have | What do you mean? | M | M |
| lexicon / reader (U) | Do you have fish? | old AskIf Have; unknown ["fish"] | Come again? | U | - |

Good: Do you have apples?; I need an axe.; Do you have meat?

### sell to the resident (6 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Will you buy my knife? | old Request Buy | I don't know. | M | M |
| decision (M) | Do you buy things? | frame AskIf Buy | I don't know. | M | M |
| reader (R) | I have something to sell. | none | Sorry, what do you mean? | R | R |
| reader (R) | Would you like to buy this? | none | Sorry, what do you mean? | R | R |

Good: I want to sell my knife.; How much will you give me for it?

### bargain (10 lines, 4 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Can you do it cheaper? | none; unknown ["cheaper"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Can you lower the price? | old Request Do; unknown ["lower"] | Sorry, what do you mean? | U | U |
| composer / answer (C) | I'll give you two coins. | frame Promise Give | Thank you very much. | C | C |
| lexicon / reader (U) | That is a fair price. | old Assert Be; unknown ["fair"] | Which one do you mean? | U | U |
| reader (R) | It costs too much. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Make it cheaper. | none; unknown ["Make", "cheaper"] | Sorry, what do you mean? | U | U |

Good: That is too expensive.; Too much.; Is that your best price?; What about three?

### pay (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Here is the money. | none | Sorry, what do you mean? | R | R |
| reader (R) | Here you go. | none | Sorry, what do you mean? | R | R |
| reader (R) | Here are the coins. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Keep the change. | old Request Have | What is a change? | U | U |
| decision (M) | I will pay now. | frame Promise Pay | Sorry, what do you mean? | M | M |
| decision (M) | Can I pay later? | old Request Pay | Sorry, what do you mean? | M | M |
| decision (M) | Can I pay with eggs? | old Request Pay | No thanks. | M | U |
| reader (R) | How would you like to be paid? | none | Sorry, what do you mean? | R | R |

### ask for free / credit / discount (6 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Can you give it to me for nothing? | old Request Give; unknown ["nothing"] | Which one do you mean? | U | U |
| lexicon / reader (U) | Will you give me a discount? | old Request Give; unknown ["discount"] | What is a discount? | U | U |
| decision (M) | I cannot pay. | old Refuse Pay | Sorry, what do you mean? | M | M |

Good: Can I have it for free?; I have no money.; Give it to me on credit.

### request help (10 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Can you help me? | frame Request HelpV | No thanks. | M | M |
| decision (M) | Help me please. | old Request HelpV | No thanks. | M | M |
| decision (M) | Could you help me? | frame Request HelpV | No thanks. | M | M |
| decision (M) | Will you help me? | frame Request HelpV | No thanks. | M | M |
| decision (M) | Would you mind helping me? | old Request HelpV | No thanks. | M | M |
| decision (M) | Please help. | old Request HelpV | No thanks. | M | M |
| lexicon / reader (U) | Can you do me a favour? | old Request Do | What is a favour? | U | U |
| reader (R) | Can I ask you for something? | old Request Ask | No thanks. | R | R |

Good: I need help.; I need your help with something.

### request an item (7 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Give me some water. | old Request Give | I don't know. | M | M |
| decision (M) | Can you give me a coin? | frame Request Give | I don't know. | M | M |
| decision (M) | Can I have some water? | frame Request Have | No thanks. | M | M |
| lexicon / reader (U) | May I have a glass of water? | none; unknown ["glass"] | Sorry, what do you mean? | U | R |
| reader (R) | Please give me something to eat. | none | Sorry, what do you mean? | R | R |
| reader (R) | Could I have a drink? | none | Sorry, what do you mean? | R | R |

Good: Could you give me some bread?

### request to lend/borrow (7 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Lend me your axe. | old Request Lend | No thanks. | M | M |
| decision (M) | Can you lend me ten coins? | frame Request Lend | No thanks. | M | M |
| decision (M) | Could you spare a coin? | old Request Give | I don't know. | M | M |
| decision (M) | Can you spare some food? | old Request Give | I don't know. | M | M |
| decision (M) | lend me 10 coins | old Request Lend | No thanks. | M | M |

Good: Can I borrow your hammer?; May I borrow a knife?

### request to come along / guide (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Will you come with me? | old Request Come | No thanks. | M | M |
| decision (M) | Come with me. | old Request Come | No thanks. | M | M |
| decision (M) | Can you come with me? | old Request Come | No thanks. | M | M |
| reader (R) | Would you come along? | none | Sorry, what do you mean? | R | R |
| reader (R) | Can you show me around? | none | Sorry, what do you mean? | R | R |
| decision (M) | Can you walk with me? | old Request Go | No thanks. | M | M |
| decision (M) | Will you go with me to the inn? | old Request Go | No thanks. | M | M |
| lexicon / reader (U) | Could you guide me? | old Request Do; unknown ["guide"] | Sorry, what do you mean? | U | U |

### ask for work (10 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Where can I find work? | old AskWh(Where) Find | I don't know. | M | M |
| lexicon / reader (U) | Are you hiring? | old AskIf Be; unknown ["hiring"] | What do you mean? | U | U |
| decision (M) | Can I work for you? | old Request WorkV | No thanks. | M | M |
| decision (M) | Do you need a hand? | frame AskIf Need | I don't know. | M | M |
| composer / answer (C) | Does anyone need help? | frame AskIf Need | I heard that you need work. | C | C |
| decision (M) | Can I help you? | frame Request HelpV | No thanks. | M | M |
| composer / answer (C) | Is there any work? | old AskIf Be | I heard that you need work. | C | C |

Good: Do you have any work for me?; I need work.; I am looking for a job.

### ask for lodging (7 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Can I stay here tonight? | old Request Stay | No thanks. | M | M |
| reader (R) | I need a place to sleep. | none | Sorry, what do you mean? | R | R |
| decision (M) | May I sleep here? | old Request Sleep | No thanks. | M | M |
| reader (R) | Can I rest here? | none | Sorry, what do you mean? | R | R |
| decision (M) | Is there a bed free? | old AskIf Be | I don't know. | M | M |
| decision (M) | Can I stay a while? | old Request Stay | No thanks. | M | M |

Good: Do you have a room?

### ask to be taught / shown how (7 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Can you teach me? | old Request Do; unknown ["teach"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Will you teach me to cook? | old Request Do; unknown ["teach"] | Sorry, what do you mean? | U | U |
| reader (R) | Show me how. | none | Sorry, what do you mean? | R | R |
| reader (R) | Can you show me how to do it? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | I want to learn. | old Assert Want; unknown ["learn"] | What do you mean? | U | U |
| reader (R) | How do you make bread? | none | Sorry, what do you mean? | R | U |
| reader (R) | How is it done? | none | Sorry, what do you mean? | R | R |

### ask to tell more / a story / a secret (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Tell me something. | old Request Tell | No thanks. | R | R |
| reader (R) | Can you tell me something? | old Request Tell | No thanks. | R | R |
| lexicon / reader (U) | Tell me a story. | old Request Tell; unknown ["story"] | What do you mean? | U | U |
| decision (M) | Say something. | old Request Say | No thanks. | M | M |
| decision (M) | Tell me more. | old Request Say | No thanks. | M | M |
| decision (M) | Go on. | old Request Say | No thanks. | M | M |
| reader (R) | What else? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Can you tell me a secret? | old Request Tell; unknown ["secret"] | What is a secret? | U | U |

### ask to open / opening hours (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Open the shop. | frame Request Open | No thanks. | U | U |
| decision (M) | Open the door. | frame Request Open | No thanks. | M | M |
| decision (M) | Can you open the shop for me? | old Request Open | No thanks. | M | M |
| reader (R) | Let me in. | none | Sorry, what do you mean? | R | R |
| reader (R) | Is the shop open? | none | Sorry, what do you mean? | R | R |
| decision (M) | When do you open? | frame AskWh(When) Open | I don't know. | M | M |
| reader (R) | When do you close? | none | Sorry, what do you mean? | R | R |
| reader (R) | Are you open? | none | Sorry, what do you mean? | R | R |

### ask what the listener likes (9 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| composer / answer (C) | Do you like it here? | old AskIf Like | Which one do you mean? | C | C |
| decision (M) | Do you like your work? | frame AskIf Like | I won't say. | M | M |
| decision (M) | Do you like bread? | frame AskIf Like | I won't say. | M | M |
| decision (M) | Do you like me? | frame AskIf Like | I won't say. | M | M |
| lexicon / reader (U) | Do you like cats? | old AskIf Like; unknown ["cats"] | What do you mean? | U | U |
| lexicon / reader (U) | Do you enjoy your job? | none; unknown ["enjoy"] | Sorry, what do you mean? | U | U |
| decision (M) | Are you happy here? | old AskIf Be | I don't know. | M | M |
| decision (M) | Do you like this town? | frame AskIf Like | I won't say. | M | M |
| lexicon / reader (U) | do u like it here | old AskIf Like; unknown ["u"] | Hm? | U | U |

### ask opinion of a person/town (9 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | What do you think about the mayor? | none; unknown ["he ma"] | Sorry, what do you mean? | U | U |
| reader (R) | What do you think of me? | none | Sorry, what do you mean? | R | R |
| reader (R) | What do you think of this town? | none | Sorry, what do you mean? | R | R |
| reader (R) | What is your opinion of the smith? | none | Sorry, what do you mean? | R | U |
| reader (R) | How do you find the town? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What are your thoughts on the war? | old AskWh(What) Be; unknown ["thoughts", "war"] | What is a thought? | U | U |
| reader (R) | Do you trust me? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Do you trust the mayor? | none; unknown ["mayor"] | Sorry, what do you mean? | U | U |

Good: What do you think of Bran?

### ask preferences / hobbies (7 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Which do you prefer, bread or cheese? | none; unknown ["cheese"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | What is your favourite food? | old AskWh(What) Be; unknown ["favourite"] | Sorry, what do you mean? | U | U |
| reader (R) | What do you like to eat? | none | Sorry, what do you mean? | R | R |
| reader (R) | What do you like to do? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What do you do for fun? | old AskWh(What) Do; unknown ["fun"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Do you have any hobbies? | old AskIf Have; unknown ["hobbies"] | What is a hobby? | U | U |
| lexicon / reader (U) | What is your favourite colour? | old AskWh(What) Be; unknown ["favourite colour"] | What do you mean? | U | U |

### agree / doubt / are you sure (10 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | I think so. | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | I agree. | act-only Accept | Thank you very much. | C | C |
| composer / answer (C) | You are right. | old Assert Be | Yes of course. | C | C |
| reader (R) | I do not agree. | none | Sorry, what do you mean? | R | R |
| decision (M) | I don't think so. | act-only Refuse | Sorry, what do you mean? | M | M |
| reader (R) | Maybe. | none | Sorry, what do you mean? | R | R |
| decision (M) | Really? | act-only AskIf | I don't know. | M | M |
| decision (M) | Are you sure? | old AskIf Be | I don't know. | M | M |
| decision (M) | Is that true? | act-only AskIf | I don't know. | M | M |
| reader (R) | I doubt it. | none | Sorry, what do you mean? | R | R |

### ask who lives here / who is the mayor (10 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Who lives here? | old AskWh(Who) Live | I don't know. | M | M |
| decision (M) | Who is the mayor? | frame AskWh(Who) Be | I don't know. | U | M |
| lexicon / reader (U) | Who runs the store? | none; unknown ["runs"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Who is the smith? | old AskWh(Who) Be; unknown ["smith"] | What do you mean? | U | U |
| lexicon / reader (U) | Who is in charge? | old AskWh(Who) Be; unknown ["charge"] | What is a charge? | U | U |
| decision (M) | Who owns the inn? | frame AskWh(Who) Own | I don't know. | M | M |
| lexicon / reader (U) | Who is the richest person here? | old AskWh(Who) Name; unknown ["richest"] | Sorry, what do you mean? | U | U |
| reader (R) | Who can I talk to? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Who is the oldest person here? | old AskWh(Who) Name; unknown ["oldest"] | Sorry, what do you mean? | U | U |
| decision (M) | Who are your neighbours? | old AskWh(Who) Name | I don't know. | M | M |

### ask about a person (Bran, the smith) (10 lines, 4 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Tell me about the smith. | old Request Tell | No thanks. | R | U |
| reader (R) | Tell me about this town. | old Request Tell | No thanks. | R | R |
| decision (M) | What do you know about Bran? | old AskWh(What) Know | I don't know. | M | M |
| reader (R) | Do you know the smith? | old AskIf Know | I think I know Kas Yarr. | R | R |
| lexicon / reader (U) | What can you tell me about the mayor? | old AskWh(What) Tell; unknown ["mayor"] | Sorry, what do you mean? | U | U |
| reader (R) | Is Bran a good man? | none | Sorry, what do you mean? | R | R |

Good: Tell me about Bran.; Do you know Bran?; Who is Bran?; What is Bran like?

### ask the news / what happened (11 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Any news? | frame AskIf Have | I don't have news. | M | M |
| composer / answer (C) | What's new? | old AskWh(What) Go | Which one do you mean? | C | C |
| composer / answer (C) | What is going on? | old AskWh(What) Go | Which one do you mean? | C | C |
| decision (M) | What happened here? | old AskWh(What) Happen | I don't know. | M | M |
| decision (M) | Anything interesting? | old AskIf Have | I don't have things. | M | M |
| reader (R) | Heard anything? | none | Sorry, what do you mean? | R | R |
| decision (M) | Did you hear the news? | frame AskIf Hear | I don't know. | M | M |
| reader (R) | Is something going on in town? | none | Sorry, what do you mean? | R | R |

Good: What is the news?; What happened?; Has anything happened lately?

### tell or ask gossip (7 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | I heard the smith lost his hammer. | old Assert Lose; unknown ["smith", "hammer"] | What do you mean? | U | U |
| decision (M) | Did you hear about the smith? | old AskIf Hear | I don't know. | M | M |
| reader (R) | Have you heard anything about the mayor? | none | Sorry, what do you mean? | R | R |
| decision (M) | What do people say about the mayor? | old AskWh(What) Say | I don't know. | M | M |
| reader (R) | Is it true that the smith is leaving? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Any rumours? | none; unknown ["rumours"] | Sorry, what do you mean? | U | U |

Good: They say the mayor is ill.

### ask about danger (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Is it safe here? | none | Sorry, what do you mean? | R | R |
| reader (R) | Is it dangerous? | none | Sorry, what do you mean? | R | R |
| decision (M) | Are there wolves? | old AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | Are there thieves? | old AskIf Be; unknown ["thieves"] | What is a thieve? | U | U |
| decision (M) | Is there any trouble? | old AskIf Be | I don't know. | M | M |
| decision (M) | Should I be afraid? | frame AskIf Be | I don't know. | M | M |
| decision (M) | Is the road safe? | frame AskIf Be | I don't know. | M | M |
| lexicon / reader (U) | Are there bandits on the road? | old AskIf Be | What is a bandit? | U | U |

### ask where a person is (9 lines, 2 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Has anyone seen my friend? | none | Sorry, what do you mean? | R | R |
| decision (M) | Is Bran here? | old AskIf Be | I don't know. | M | M |
| decision (M) | Have you seen Bran? | frame AskIf See | I don't know. | M | M |
| decision (M) | Do you know where Bran is? | frame AskWh(Where) Be | What do you mean? | M | M |
| decision (M) | Where is Bran? | frame AskWh(Where) Be | I don't know. | M | M |
| decision (M) | Where does Bran live? | frame AskWh(Where) Live | I don't know. | M | M |
| decision (M) | Is Bran at home? | old AskIf Be | I don't know. | M | M |

Good: I am looking for someone.; I am looking for Bran.

### ask about business (8 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | How is business? | old AskWh(What) Go; unknown ["business"] | Which one do you mean? | U | U |
| lexicon / reader (U) | Is business good? | none; unknown ["business"] | Sorry, what do you mean? | U | U |
| decision (M) | Are you busy? | frame AskIf Be | I don't know. | M | M |
| reader (R) | Busy day? | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Is it quiet today? | old AskIf Be | Which one do you mean? | C | C |
| reader (R) | Is it always this quiet? | none | Sorry, what do you mean? | R | R |
| reader (R) | How is the harvest? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | How are the crops? | none; unknown ["crops"] | Sorry, what do you mean? | U | U |

### thanks (11 lines, 8 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Much obliged. | none; unknown ["obliged"] | Sorry, what do you mean? | U | U |
| reader (R) | That is very kind of you. | none | Sorry, what do you mean? | R | R |
| decision (M) | Cheers. | act-only Exclaim | (no reply) | M | M |

Good: Thank you.; Thanks.; Thank you very much.; Thanks a lot.; thx; Many thanks.; I appreciate it.; ty

### apologise (10 lines, 8 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | I apologize. | act-only Apologize; unknown ["apologize"] | Sorry, what do you mean? | U | U |
| reader (R) | I did not mean it. | none | Sorry, what do you mean? | R | R |

Good: Sorry.; I am sorry.; Excuse me.; Pardon me.; My bad.; Forgive me.; sorry about that; Oops.

### farewell (14 lines, 13 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | gotta go | old Request Need | No thanks. | R | R |

Good: Goodbye.; Bye.; See you.; See you later.; Farewell.; Good night.; I must go now.; I have to go.; Take care.; Have a nice day.; cya; Until next time.; Bye for now.

### greet (15 lines, 11 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Good evening. | act-only Greet; unknown ["evening"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | yo | act-only Greet; unknown ["yo"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Well met. | act-only Exclaim; unknown ["met"] | Sorry, what do you mean? | M | U |
| reader (R) | Hail. | none | Sorry, what do you mean? | R | R |

Good: Hello.; Hi.; Hey.; Hello there.; Good morning.; Good day.; Greetings.; Hi there!; hey there; Howdy.; hello???

### introduce oneself (9 lines, 7 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Nice to meet you. | old Greet Meet; unknown ["meet"] | Sorry, what do you mean? | U | - |
| lexicon / reader (U) | They call me Ada. | none; unknown ["call"] | Sorry, what do you mean? | U | U |

Good: Hello, my name is Ada.; Hi, I am Ada.; I'm Ada.; Call me Ada.; My name is Ada.; Pleased to meet you.; Ada is my name.

### compliment (12 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | You are very helpful. | old Assert Be; unknown ["helpful"] | What do you mean? | U | U |
| reader (R) | Nice shop. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | You are wise. | old Assert Be; unknown ["wise"] | Sorry? | U | U |
| reader (R) | You are a good baker. | none | Sorry, what do you mean? | U | U |
| reader (R) | Good job. | none | Sorry, what do you mean? | R | R |
| decision (M) | Well done. | act-only Exclaim | (no reply) | M | M |
| composer / answer (C) | That is great. | old Assert Be | Which one do you mean? | C | C |
| reader (R) | Great. | none | Sorry, what do you mean? | R | R |
| reader (R) | Wonderful. | none | Sorry, what do you mean? | R | R |

Good: You are kind.; I like your bread.; You are nice.

### insult (10 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | You are stupid. | old Assert Be; unknown ["stupid"] | What is a stupid? | U | U |
| lexicon / reader (U) | You are ugly. | old Assert Be; unknown ["ugly"] | What do you mean? | U | U |
| lexicon / reader (U) | I hate you. | none; unknown ["hate"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Shut up. | none; unknown ["up"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | You are a fool. | old Assert Be; unknown ["fool"] | Sorry? | U | U |
| reader (R) | Go away. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | You are useless. | old Assert Be; unknown ["useless"] | I didn't catch that. | U | U |
| lexicon / reader (U) | You are a liar. | old Assert Be; unknown ["liar"] | Sorry? | U | U |
| reader (R) | Idiot. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | You smell. | none; unknown ["smell"] | Sorry, what do you mean? | U | U |

### command (follow me, wait, stop) (15 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Follow me. | none | Sorry, what do you mean? | R | R |
| decision (M) | Wait here. | old Request Stay | No thanks. | M | M |
| reader (R) | Stop. | none | Sorry, what do you mean? | R | R |
| decision (M) | Wait. | old Request Stay | No thanks. | M | M |
| decision (M) | Stay here. | old Request Stay | No thanks. | M | M |
| decision (M) | Come here. | old Request Come | No thanks. | M | M |
| reader (R) | Go away. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Leave me alone. | old Request Leave; unknown ["alone"] | What do you mean? | U | U |
| reader (R) | Come back. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Hurry up. | none; unknown ["up"] | Sorry, what do you mean? | U | U |
| reader (R) | Hold on. | none | Sorry, what do you mean? | R | R |
| reader (R) | Be quiet. | old AskIf Be | I don't know. | R | R |
| reader (R) | Listen. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Do not move. | none; unknown ["move"] | Sorry, what do you mean? | U | U |

Good: Look at this.

### meta: do you understand me (7 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Do you understand me? | none | Sorry, what do you mean? | R | R |
| decision (M) | Can you hear me? | frame Request Hear | No thanks. | M | M |
| lexicon / reader (U) | Do you speak my language? | none; unknown ["speak", "language"] | Sorry, what do you mean? | U | U |
| reader (R) | Do you know what I mean? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Are you listening? | old AskIf Be; unknown ["listening"] | What do you mean? | U | U |
| lexicon / reader (U) | Do you follow? | none; unknown ["follow"] | Sorry, what do you mean? | U | U |
| reader (R) | Can you understand what I say? | none | Sorry, what do you mean? | R | R |

### meta: repeat that (12 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | Repeat that. | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | What did you say? | old AskWh(What) Say | I don't know. | M | M |
| decision (M) | Say that again. | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | Pardon? | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | Sorry, what? | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | Come again? | act-only Clarify | Sorry, what do you mean? | M | M |
| composer / answer (C) | Could you repeat that? | old Request Say | Which one do you mean? | C | C |
| decision (M) | What was that? | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | Huh? | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | What? | act-only Clarify | Sorry, what do you mean? | M | M |
| composer / answer (C) | Can you say it again? | old Request Say | Which one do you mean? | C | C |

Good: I did not hear you.

### meta: I do not understand (12 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | I do not understand. | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | I don't understand. | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | I don't get it. | act-only Clarify | Sorry, what do you mean? | M | M |
| decision (M) | What do you mean? | act-only Clarify | Sorry, what do you mean? | M | M |
| reader (R) | What does that mean? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Can you explain? | old Request Do; unknown ["explain"] | Sorry, what do you mean? | U | U |
| reader (R) | Explain. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Could you say it more simply? | none; unknown ["simply"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | I am confused. | old Assert Be; unknown ["confused"] | What do you mean? | U | U |
| decision (M) | Why? | act-only AskWh(Why) | I don't know. | M | M |
| decision (M) | Why not? | act-only AskWh(Why) | I don't know. | M | M |
| reader (R) | How so? | none | Sorry, what do you mean? | R | R |

### acknowledge: yes/no/ok (16 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| composer / answer (C) | Ok. | act-only Accept | Thank you very much. | C | C |
| composer / answer (C) | Okay. | act-only Accept | Thank you very much. | C | C |
| composer / answer (C) | Yes. | act-only Accept | Thank you very much. | C | C |
| decision (M) | No. | act-only Refuse | Sorry, what do you mean? | M | M |
| composer / answer (C) | Yes please. | act-only Accept | Thank you very much. | C | C |
| decision (M) | No thanks. | act-only Refuse | Sorry, what do you mean? | M | M |
| composer / answer (C) | Sure. | act-only Accept | Thank you very much. | C | C |
| composer / answer (C) | Fine. | act-only Accept | Thank you very much. | C | C |
| composer / answer (C) | Alright. | act-only Accept | Thank you very much. | C | C |
| reader (R) | Good. | none | Sorry, what do you mean? | R | R |
| reader (R) | Got it. | none | Sorry, what do you mean? | R | R |
| reader (R) | I understand. | none | Sorry, what do you mean? | R | R |
| composer / answer (C) | Of course. | act-only Accept | Thank you very much. | C | C |

Good: I see.; Never mind.; Forget it.

### politeness wrapper (10 lines, 3 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| reader (R) | Would you be so kind as to tell me the time? | old Request Tell | No thanks. | R | R |
| lexicon / reader (U) | Sorry to bother you, but what is your name? | act-only Apologize; unknown ["bother"] | Sorry, what do you mean? | U | U |
| reader (R) | If you don't mind, how old are you? | none | Sorry, what do you mean? | R | R |
| reader (R) | Would you mind telling me what you do? | none | Sorry, what do you mean? | R | R |
| reader (R) | Pardon me, could you tell me the way to the well? | old Request Tell | No thanks. | R | R |
| reader (R) | Please, may I ask what your job is? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | I was wondering what you do for a living. | none; unknown ["wondering"] | Sorry, what do you mean? | U | U |

Good: Could you please tell me where the inn is?; I was wondering if you have bread.; Excuse me, do you have any bread?

### indirect question (10 lines, 4 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Do you know who the mayor is? | old AskWh(Who) Be; unknown ["mayor"] | What do you mean? | U | U |
| decision (M) | Can you tell me what you do? | frame AskWh(What) Do | I don't know. | M | M |
| reader (R) | I would like to know where you are from. | none | Sorry, what do you mean? | R | R |
| decision (M) | Tell me what you sell. | old AskWh(What) Sell | I don't know. | M | M |
| reader (R) | Tell me how old you are. | none | Sorry, what do you mean? | R | R |
| reader (R) | Let me know the price. | old Request Know | No thanks. | R | R |

Good: Do you know what time it is?; I wonder what your name is.; I want to know how much the bread is.; Tell me where the inn is.

### typos and chat spelling (15 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | wat is ur job | old Assert Be; unknown ["wat", "ur"] | What do you mean? | U | U |
| lexicon / reader (U) | hellp | none; unknown ["hellp"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | hw are you | old Assert Be; unknown ["hw"] | I don't follow. | U | U |
| lexicon / reader (U) | wher is teh inn | old Assert Be; unknown ["wher", "teh"] | I didn't catch that. | U | U |
| lexicon / reader (U) | do u have bred | old AskIf Have; unknown ["u", "bred"] | Sorry? | U | U |
| lexicon / reader (U) | how mush is the bread | none; unknown ["mush"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | thank u | none; unknown ["u"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | goodbey | none; unknown ["goodbey"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | plz help me | none; unknown ["plz"] | Sorry, what do you mean? | U | U |
| reader (R) | i want to by bread | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | whats ur name | old AskWh(What) Name; unknown ["ur"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | how old r u | none; unknown ["r u"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | Do yu sell bread? | old AskIf Sell; unknown ["yu"] | Come again? | U | U |
| lexicon / reader (U) | wher do you live | none; unknown ["wher"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | can i hav som bread | old Request Do; unknown ["hav som"] | Sorry, what do you mean? | U | U |

### off-topic / nonsense (28 lines, 0 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| lexicon / reader (U) | Asdf qwerty. | none; unknown ["qwerty"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | blah blah | none; unknown ["blah blah"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | The moon is made of cheese. | none; unknown ["moon", "made", "cheese"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | I like turtles. | frame Assert Like | What is a turtle? | U | U |
| lexicon / reader (U) | What is the meaning of life? | none; unknown ["meaning", "life"] | Sorry, what do you mean? | U | U |
| reader (R) | Do you believe in God? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | What is two plus two? | old AskWh(What) Be; unknown ["plus"] | Sorry, what do you mean? | U | U |
| reader (R) | Can you fly? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Are you a robot? | old AskIf Be; unknown ["robot"] | What do you mean? | U | U |
| lexicon / reader (U) | Is this a game? | old AskIf Be; unknown ["game"] | Sorry? | U | U |
| lexicon / reader (U) | Who made you? | none; unknown ["made"] | Sorry, what do you mean? | U | U |
| reader (R) | ... | none | Sorry, what do you mean? | R | R |
| reader (R) | ??? | none | Sorry, what do you mean? | R | R |
| reader (R) | !!! | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | lol | none; unknown ["lol"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | hmm | act-only Exclaim; unknown ["hmm"] | Sorry, what do you mean? | U | U |
| reader (R) | Tell me a joke. | old Request Tell | Say that again? | R | R |
| lexicon / reader (U) | Sing a song. | none; unknown ["song"] | Sorry, what do you mean? | U | U |
| lexicon / reader (U) | What is quantum physics? | old AskWh(What) Be; unknown ["quantum physics"] | What do you mean? | U | U |
| lexicon / reader (U) | Where is the moon? | old AskWh(Where) Be; unknown ["moon"] | Sorry? | U | U |
| lexicon / reader (U) | Do you like pizza? | old AskIf Like; unknown ["pizza"] | I don't follow. | U | U |
| lexicon / reader (U) | Do you have a phone? | old AskIf Have; unknown ["phone"] | I didn't catch that. | U | U |
| lexicon / reader (U) | What is the internet? | old AskWh(What) Be; unknown ["internet"] | What is an internet? | U | U |
| reader (R) | How do I get to London? | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | Who is the king? | old AskWh(Who) Be; unknown ["king"] | I didn't catch that. | U | U |
| lexicon / reader (U) | What is your favourite game? | old AskWh(What) Be; unknown ["favourite game"] | Sorry? | U | U |
| reader (R) | I like trains. | none | Sorry, what do you mean? | R | R |
| lexicon / reader (U) | My dog is sick. | old Assert Be; unknown ["dog"] | Sorry? | U | U |

### tell the resident about oneself (8 lines, 7 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | I have a sword. | frame Assert Have | I don't follow. | M | M |

Good: I am hungry.; I am tired.; I am lost.; I am cold.; I am a cook.; I am a smith.; I come from Oakfield.

### smith trade talk (10 lines, 1 good)

| layer | line | reading | reply | B | C |
|---|---|---|---|---|---|
| decision (M) | What do you make? | frame AskWh(What) Make | I don't know. | M | U |
| decision (M) | What do you make here? | old AskWh(What) Make | I don't know. | M | M |
| decision (M) | Can you make me a knife? | old Request Make | No thanks. | M | U |
| lexicon / reader (U) | Can you fix this? | old Request Do; unknown ["fix"] | Which one do you mean? | U | U |
| lexicon / reader (U) | Can you repair my axe? | old Request Do; unknown ["repair"] | Sorry, what do you mean? | U | U |
| composer / answer (C) | Can you sharpen this? | old Request Cut | Which one do you mean? | C | U |
| decision (M) | What do you sell here? | old AskWh(What) Sell | I don't know. | M | M |
| reader (R) | How long will it take? | none | Sorry, what do you mean? | R | R |
| reader (R) | When will it be ready? | none | Sorry, what do you mean? | R | R |

Good: Do you have a hammer?

## Part 3: how the reader maps wording to meaning today, and why paraphrases of one intent do not meet

### The path of a line (read from the code, not from the notes)

1. `crates/lingua/src/english/read.rs` `analyze` (line 322) is the entry. It tries `reference::resolve` (a follow-up that points back), then `analyze_piece` -> `analyze_lines` -> `base`, then `frame::improve` and `sequence::read`.
2. `base` calls the older parser `analyze.rs` `analyze` (line 2204): `token.rs` cuts the line and expands contractions with `casual()` (token.rs:249, **36 rows** such as "whats", "gonna", "thx", "cya"); `make_word` (analyze.rs:40) looks every word up in `lexicon.rs` (a closed table of spellings per `Concept`) and in the class table of `general.rs`; a word with no concept, or a concept outside this resident's `knows` (91 to 97 of the 115 sayable ones, so a resident can lack a word), is **unknown**. Then every sentence goes to `P::sentence`, and before general syntax to `social()` (analyze.rs:2023 to 2150): about 150 whole-line phrases written as Rust string literals in `match` arms ("how are you" | "how are you doing" | "how do you do" | ... => `AskWh(What)` of wellbeing).
3. Where that gives no reading, an unknown word or unsupported syntax, `read_question` (`roles.rs` `assign` for who/what/where/when/how shapes, `read.rs` `content_of`) is tried; then `constructions::read` (ten modules: indirect question and request, conditional, tag, hedge, polite, cleft, reported, tense, joined).
4. The reading is an `(act, Content{pred, agent, thing, ...})`. In the town, `reply.rs` `respond_one` (line 662) matches it with guarded arms: `answers::{place,people,time,own,news}::asks()` each recognise a handful of exact tuples (for the job: `own.rs:48`, only `AskWh(What)` + `Do` + agent you + thing asked), then the generic arms: `AskWh(_) | AskIf => "I don't know."` (reply.rs:847), `Request if w >= 25 => "No thanks."` (855), and `Clarify` for the rest.

So there is no place where a meaning is written once. Equivalence of two wordings is **implicit in which Rust arm both strings happen to reach**. Evidence in the table above:

- "How are you today?", "How are you doing?", "How have you been?" are listed strings in `social()`, so they work; "Are you well?" is read (`AskIf Be`) and answered "I don't know."; "Are you ok?" has no reading; "how r u" and "Is everything all right?" have unknown words. Five of eleven wordings of one intent.
- "What do you do?" reaches `Want::Trade`; "What is your job?" is a correct, different reading (`Be`, theme `Job` of you) that no arm takes. Same meaning, two tuples, two fates.
- "Where is the inn?" works; "How do I get to the inn?", "Which way to the inn?", "Point me to the well." give `none`; "Which way is the well?" works because the roles reader has a shape for it. Of the 9 ways to ask the way, 1 works.
- `formula.rs` (the table of fixed expressions with their acts) is read only by the hedge construction; `b2c1.rs` is a development corpus used by tests (`dev_report`), not a runtime map; its casual lines are about one in twelve, where in the typed corpus here the block of 15 typo and chat-spelling lines has 0 good.

Three separate causes, with their counts in run A (488 lines that are not good):

| cause | layer | lines | what it is |
|---|---|---|---|
| a reading that exists but no arm answers it | decision (M) | 157 | 83 "I don't know.", 34 "No thanks.", 27 "Sorry, what do you mean?", 13 other. The fall-through arms are the same for every unhandled question |
| no reading, or one that lost its content | reader (R) | 142 | 177 lines have `reader: none` in all (some count as U); wordings the shapes of `roles.rs`, `social()` and `constructions` do not list |
| a word with no concept | lexicon (U) | 156 | 129 distinct unknown strings: chat spelling (`u`, `ur`, `r u`, `wat`, `wher`), and words with no `Concept` (age, born, married, wife, father, doctor, church, sleepy, worried, cheese, sale, cheaper) |
| a wrong or off-topic answer | composer / answer (C) | 33 | 18 "Which one do you mean?" to a line with a clear referent, 10 "Thank you very much." to "Ok.", 2 "I am very glad." to a want, ... |

The synonym question was tested, because it is the first thing one would build. A word-level rewrite (trade, occupation, profession to job; purchase to buy; "where can I find the X" to "where is the X") closed **1 line** of 646 (below). Words are not the main block: the unit that is missing is the **construction** ("what (is|are) your job" is one thing and "what do you do for a living" another way to say it), plus an answer arm per meaning.

### The proposal: one data file of paraphrase classes (do not build yet)

**What.** A text file `crates/lingua/data/intents.txt`, included with `include_str!`, read once into a sorted `Vec` (no hash map, no float, no clock), with three kinds of section:

```
[words]                       # concept-level synonym classes, used inside patterns
@job   = job | work | trade | occupation | profession | career | line of work
@buy   = buy | purchase | get | take
@have  = have | got | sell | stock | carry

[softener]                    # removed before reading; the line keeps its original spans
excuse me, | pardon me, | sorry to bother you, but | if you do not mind, | please

[casual]                      # exact spellings -> word (extends token.rs casual(); rows of 36 today)
u=you  ur=your  r=are  yu=you  wat=what  hw=how  wher=where  whr=where  teh=the  mush=much  hav=have  som=some

[intent ask-job]              # canonical = a line the reader and an arm already take
canonical: What do you do?
what (is|are) your @job
what (kind|sort) of work do you do
what do you do [for a living|here]
how do you (make|earn) a living
are you a {N}                 # slot {N}: one to three words, copied to the canonical's {N} when it has one
```

Pattern syntax: words, `(a|b)` choice, `[x]` optional, `@class` a class of `[words]`, `{N}` a noun group slot. Matching is on the tokens after `casual()`, left to right, the longest match wins, ties by file order, so the result is deterministic. The class's `canonical` line goes through the existing reader unchanged, so everything downstream (arms, goldens) sees the same `(act, Content)` it already knows. An optional `examples:` list in each class is the class's own test.

**Where it plugs.** Three places, all before the existing logic, none inside it: `token.rs` `casual()` reads `[casual]` (rows added, same code); `constructions/read/polite.rs` reads `[softener]`; and `read.rs` `analyze` (line 322) calls `intents::canonical(text) -> Option<String>` first and, on a match, analyses the canonical line with the same `LanguageContext` (the unknown spans of a matched line are empty, the original text is kept for the transcript). A class marked `always` replaces a reading that exists but has no answer ("What is your job?"); an unmarked class applies only when the direct reading has none, unknown words or unsupported syntax, so a line the parser already reads correctly is never overridden.

**Fallback.** When nothing reads the line and no class matches, `mod.rs` `repair_question` (line 780) gains a branch: the class whose patterns share the most words with the line (integer count, ties by file order) gives "Do you mean: what do you do for a living?", with the class's canonical line as the text; below two shared words the generic "What do you mean?" stays. This closes no gap by the table's definition (the line is still not answered) but it turns the 298 dead-end replies into a question the player can answer with "yes".

**Cost.** The 18 classes and about 70 patterns of the experiment below are about 4 KB; a catalogue that covers every intent of this corpus (about 70 classes, 5 to 10 patterns each) is about 20 KB of text, 4% of the 500 KB budget, no code size beyond a parser of about 250 lines. Run time: a linear scan of at most a few hundred patterns over at most a dozen tokens per line, no allocation but the token vector the reader already makes. The player's line is the only input, so determinism is not touched; the town hash does not move (the reader is not in it). Hand work: each class is written once and tested with its own examples, which is the same work as writing a new `match` arm in `social()` today, but then it covers every paraphrase and every resident.

### What it would close: measured on this corpus (run A, dev-talk, resident of the same trade)

Method: the three stages were written as a script that rewrites each `say` line as the table would, the rewritten suite was run through the same lab, and the lines were classified by the same script (script and rewritten files are in the scratch folder, not kept). This **is an upper bound and overfitted**: the rules were written while reading this corpus, so a held-out set of paraphrases is the first test of packet 1.

| stage | good lines | change | lines lost |
|---|---|---|---|
| none (the corpus as typed) | 158 | | |
| 1 casual spellings, softeners, typos (about 25 rows) | 175 | +17 | 0 |
| 2 concept synonyms as word rewrites | 176 | +1 | 0 |
| 3 construction classes (18 classes, about 70 patterns) | 230 | +54 | 2 ("I'll take it." now asks "Which one do you mean?" after a rewrite to "I want to buy it."; "I did not hear you." became "Pardon?") |
| total | 230 (36%, from 24%) | **+72 net** | |

After the three stages 416 lines are still not good: M 154, R 116, U 110, C 36. Of those, the table cannot close and the work is elsewhere:

- **Decision layer (M 154 + part of R)**: the reading is right and no arm answers: 83 "I don't know." and 34 "No thanks." Among them are all of hunger, tiredness, mood and health (26 lines; `how_i_am` in `reply.rs:1299` exists and is used for "How are you?" only), all requests to help, come along, wait, open the shop, tell more (30 lines answered "No thanks." with no reason, the F5c item), "Repeat that." and the other 9 repeat requests, "Really?" and "Are you sure?".
- **Concept and lexicon work (U 110)**: the world models a person's age and home (`own.rs` header) and the reader has no concept for "old"/"age"/"born"/"from", so the questions about age and origin (12 lines) have no reading; family and marriage (7), the insults and compliments (about 20: stupid, ugly, liar, wise, helpful), church, doctor, thieves, hobbies, cheese, rumours. These are concept rows in `Concept::MORE` (which does not move the 115 sayable concepts and so no draw) plus an arm.
- **Composer / answer (C 36)**: "Which one do you mean?" to "Is it morning?" and the other yes/no lines about the day (the time module handles "What time is it?" and not "Is it late?"); every Accept answered "Thank you very much." (10); "I am very glad." to a want.
- **Off topic (28)**: not gaps; "Sorry, what do you mean?" is right for most.

### The plan: six small packets, ordered by lines closed

Counts for the class packet and the casual-spelling packet are measured above; for the others they are the number of lines in the intents the packet touches that are not good today (an upper bound, not measured, and overlapping the measured gains: a line closed by the class packet is also counted in its intent).

| # | packet | lines closed | files | tests |
|---|---|---|---|---|
| 1 | **Paraphrase classes.** The `intents.txt` format, its parser and matcher, the plug in `read::analyze`, and the first 18 classes of the experiment (job, name, where-is by way/direction/indirect, stock by "got any", what-do-you-sell, price by "what does X cost", buy by "I'll take", time, how-are-you, farewell/greeting/thanks/apology wordings, acknowledgement) | 54 measured, minus 2 to repair | new `crates/lingua/data/intents.txt`, new `crates/lingua/src/english/intents.rs`, `read.rs` (about 10 lines), `mod.rs` (one `mod`), new `intents_tests.rs` | each class: every example reads to the same `(act, Content)` as the canonical; 5 held-out paraphrases per class written before the patterns; `b2c1::tests::dev_report` not lower; lab: `gaps.txt` good lines at least 205, `basic.txt` cracked cells not more than now |
| 2 | **Decision for requests and commands** the reader already reads: help, come along, wait/stay, follow, open, lend, ask for work, lodging, tell more, go on. Each gets an answer with a reason or an acceptance from willingness, not the generic "No thanks." | up to 77 (38 M, 25 R, 12 U, 2 C) | `town/src/reply.rs` `respond_one`, `town/src/speech.rs`, goldens (one at a time) | exact reply strings per intent; lab blocks `req-*`, `cmd`, `place-how`: no "No thanks." without a reason |
| 3 | **Meta and acknowledgement**: "Repeat that." repeats the resident's last reply; "I do not understand" rewords; "Ok.", "Yes." answered by what was open, not "Thank you very much."; "Really?" and "Are you sure?"; "Do you understand me?" | up to 53 (22 M, 13 R, 12 C, 6 U) | `town/src/reply.rs`, `speech.rs` (the last reply is in the thread), `intents.txt` classes | lab blocks `meta-*`, `opin-agree` |
| 4 | **Identity and state answers**: age, origin, hunger, tiredness, mood, health, family, "are you a person". New concepts appended to `Concept::MORE`, lexicon rows, one class each in `intents.txt`, arms in `answers/own.rs` from what the world models (age, home, hunger, tension; kin and origin are refused as today) | up to 50 (26 M, 17 U, 7 R) | `crates/lingua/src/concepts.rs`, `lexicon.rs`, `intents.txt`, `town/src/answers/own.rs`, `reply.rs` dispatch (line 104) | exact answers in `speech.rs` tests; lab blocks `id-age`, `id-origin`, `feel-*` |
| 5 | **Casual spellings and softeners** as data: `[casual]`, `[softener]`, a table of exact misspellings of lexicon words (bred, mush, hellp, goodbey, plz, teh) | 17 measured | `token.rs` `casual()` (rows), `constructions/read/polite.rs`, `intents.txt` sections, `token` tests | one test per row; lab block "typos and chat spelling": 12 of 15 good (today 0) |
| 6 | **The nearest-intent repair question** and lexicon rows for the most frequent unknown words | 0 by definition; changes the reply of up to 298 dead ends | `mod.rs` `repair_question`, `intents.rs` `nearest`, `lexicon.rs`/`concepts.rs` rows | at least 40% of the lab's R and U lines get a reply that names an intent; the generic reply stays for off-topic lines |

Order: packet 1 first because it is the only one measured, it makes packets 2 to 4 mostly data (a new intent is a few rows, not a Rust arm) and it needs no change in the town. Packets 2 to 4 have larger or similar upper bounds but are decision work and need design calls the worker must not make (refusal reasons are the F5c step 3 item, what a villager may say of their age and kin is a game rule); they follow in the order of their bounds. Packet 5 is cheap, low risk and measured at 17: it can run beside packet 1 if it is limited to the `token.rs` rows and the data sections wait for packet 1's loader. Packets 2 to 4 touch `reply.rs` and `speech.rs` and must run one at a time with the goldens re-recorded each time.

### Limits of this study

One seed, one town, 16 minutes between lines; each line classified by one script and one reader; "good" is lenient (an honest "I don't know Bran." counts). The experiment's rules were written from this corpus. Memory, the thread and the follow-ups were deliberately left out (that is `basic.txt`). Two classes of line are treated as correct although a reader might not: the silence after "I see." and "Never mind.", and "Which one do you mean?" to a line with no antecedent.

## After answers

Packets 2, 3 and 4 of the plan above (the decision layer for lines the reader already reads), `crates/town/src/answers/{own,requests,talk,me}.rs`, seed 1, `dev-talk`, the same `gaps.txt` before and after (release build in `D:\Temp\w-answers`, the base built from the same commit in a second folder). "Answered" is a count made by a script from the transcript: a reply that is not one of the dead ends ("I don't know.", "No thanks.", "Sorry, what do you mean?", "What do you mean?", "Sorry?", "I didn't catch that.", "Hm?", "What is a X?", "Which one do you mean?", "Thank you very much." to an "Ok.", "I won't say."; silence counts only for the acknowledgement and thanks scenarios). It is a lenient proxy, not the classification of run A above (that script was not kept), and it counts replies whether or not the reader got the line right.

| intent group (scenario ids) | lines | answered before | answered after |
|---|---|---|---|
| identity (`id-*`: job, name, what/who, family, age, origin) | 62 | 12 | 23 |
| feelings (`feel-*`: how, hungry, tired, mood, health) | 37 | 5 | 18 |
| requests (`req-*`: help, give, lend, come, work, stay, tell, open) | 72 | 13 | 44 |
| commands (`cmd`: follow, wait, stay, come here) | 15 | 0 | 3 |
| meta (`meta-*`: understand, repeat, not understand, ok) | 47 | 4 | 15 |
| agree and doubt (`opin-agree`) | 10 | 1 | 3 |
| these 243 lines | 243 | 35 | 106 |

By reply, all 1221 turns of the suite: "No thanks." 45 to 0; "I don't know." 86 to 56; "Thank you very much." (to an "Ok.") 10 to 1; a refusal with a `because` 2 to 9; "Sorry, what do you mean?" 230 to 241 (the generic request fallback is now this, where nothing grounds a request, instead of a bare refusal: honest, F5c option b). Cracked cells of the lab: gaps 332 to 318, basic 63 to 63, new `answers.txt` 41 to 28.

What stays unanswered in these groups is the reader's: no reading of "How old are you?", "Where are you from?", "Are you married?", "Do you understand me?", "Who do you work for?", "How do you make a living?", "Follow me.", "Stop.", "Show me how." and the lines with unknown words (these are 138 of the 243). The age and origin arms are written and tested with a hand-built reading. `docs/dialogs/answers.txt` (14 scenarios, 43 turns) holds what `gaps.txt` cannot: the talk about the talk with its thread kept, and the resident's hunger, hour and character set. Facts the world lacks: `docs/state/answers.md`.
## After intent classes (2026-12-16)

Built: `crates/lingua/data/intents.txt` (25 classes, about 500 patterns, casual and softener rows, synonym classes) and `crates/lingua/src/english/intents.rs`, plugged in `read::analyze` (see `docs/state/intents.md`). Measured with the same lab, `gaps.txt` on `dev-talk`, seed 1, one run, before and after the same binary build apart from this change. The audit's classification script was not kept, so the table below is a new proxy script over the transcripts (reply class: fallback replies "Sorry, what do you mean?", "What is a X?" and the like are U when a word was unknown and R otherwise; "I don't know.", "No thanks.", "I won't say." are M; "Which one do you mean?" and "Thank you very much." to Ok/Yes/No are C; the rest G). It counts 170 good lines before (the audit's by-hand count was 158), so compare the proxy with itself: the change is **+97 good lines (170 to 267)**. The audit's by-hand bound was +72 net; the proxy gain is larger because several classes (the way, the date, news, a bed and a meal, employment) close lines the experiment had not written rules for. Not tuned on the corpus: classes were written from the intent, and the corpus was only read afterwards for what each class missed.

| class | before | after |
|---|---|---|
| G | 170 | 267 |
| M | 136 | 116 |
| U | 149 | 104 |
| R | 153 | 124 |
| C | 38 | 35 |

`basic.txt` on dev-talk: cracked cells 63 before, 61 after (lines: Hello again., Good evening., Where can I find work? now answered). `gaps.txt` cracked cells (lab flag count) 332 before, 364 after: more lines are read and then fail a decision indicator, as expected; no line went from good to not good.

By scenario (good before, good after; then M/U/R/C before to after):

| scenario (first line) | lines | G before | G after | change | M/U/R/C |
|---|---|---|---|---|---|
| id-job ("What is your job?") | 9 | 3 | 9 | +6 | 2/4/0/0 to 0/0/0/0 |
| id-job-2 ("Are you a baker?") | 6 | 0 | 2 | +2 | 2/1/3/0 to 2/1/1/0 |
| id-what ("What are you?") | 6 | 2 | 6 | +4 | 1/2/1/0 to 0/0/0/0 |
| id-what-2 ("what are you") | 6 | 0 | 4 | +4 | 4/2/0/0 to 2/0/0/0 |
| id-name ("What is your name?") | 8 | 4 | 8 | +4 | 2/2/0/0 to 0/0/0/0 |
| id-name-2 ("Tell me your name.") | 5 | 1 | 4 | +3 | 2/1/1/0 to 1/0/0/0 |
| id-family ("Do you have a family?") | 7 | 0 | 0 | +0 | 1/4/2/0 to 1/4/2/0 |
| id-age ("How old are you?") | 7 | 0 | 0 | +0 | 2/3/2/0 to 2/3/2/0 |
| id-origin ("Where are you from?") | 8 | 2 | 2 | +0 | 0/3/3/0 to 0/3/3/0 |
| feel-how ("How are you?") | 11 | 5 | 11 | +6 | 1/2/1/2 to 0/0/0/0 |
| feel-hungry ("Are you hungry?") | 6 | 0 | 0 | +0 | 3/1/2/0 to 4/0/2/0 |
| feel-tired ("Are you tired?") | 6 | 0 | 0 | +0 | 2/1/3/0 to 2/1/3/0 |
| feel-sad ("You look sad.") | 9 | 0 | 0 | +0 | 4/4/1/0 to 4/4/1/0 |
| feel-sick ("Are you sick?") | 5 | 0 | 0 | +0 | 3/1/1/0 to 3/1/1/0 |
| place-where ("Where is the inn?") | 8 | 3 | 4 | +1 | 2/3/0/0 to 2/2/0/0 |
| place-how ("How do I get to the well?") | 9 | 1 | 8 | +7 | 1/3/4/0 to 0/1/0/0 |
| place-indirect ("Do you know where the inn is?") | 7 | 5 | 7 | +2 | 0/0/2/0 to 0/0/0/0 |
| place-near ("Is there a shop near here?") | 9 | 3 | 7 | +4 | 1/2/3/0 to 1/1/0/0 |
| place-far ("How far is the inn?") | 5 | 1 | 1 | +0 | 0/0/2/2 to 0/0/2/2 |
| place-here ("What is this place?") | 6 | 3 | 4 | +1 | 0/0/2/1 to 0/0/1/1 |
| time-now ("What time is it?") | 8 | 2 | 5 | +3 | 3/0/0/3 to 0/0/0/3 |
| time-day ("What day is it?") | 6 | 3 | 5 | +2 | 0/2/0/1 to 0/0/0/1 |
| weather ("How is the weather?") | 9 | 1 | 1 | +0 | 2/0/3/3 to 2/0/3/3 |
| goods-have ("Do you sell bread?") | 9 | 2 | 6 | +4 | 3/2/2/0 to 3/0/0/0 |
| goods-want ("I want some bread.") | 10 | 8 | 8 | +0 | 0/0/2/0 to 0/0/2/0 |
| goods-price ("How much for the bread?") | 9 | 3 | 9 | +6 | 2/1/3/0 to 0/0/0/0 |
| goods-buy ("Can I buy bread?") | 10 | 4 | 5 | +1 | 1/1/2/2 to 1/0/2/2 |
| goods-what ("What do you have?") | 9 | 0 | 0 | +0 | 4/3/2/0 to 4/3/2/0 |
| goods-other ("Do you have apples?") | 9 | 3 | 4 | +1 | 2/2/2/0 to 2/2/1/0 |
| goods-sell ("I want to sell my knife.") | 6 | 1 | 1 | +0 | 2/0/2/1 to 2/0/2/1 |
| goods-bargain ("That is too expensive.") | 10 | 1 | 1 | +0 | 0/3/1/5 to 0/3/1/5 |
| goods-pay ("Here is the money.") | 8 | 0 | 0 | +0 | 1/1/6/0 to 1/1/6/0 |
| goods-gift ("Can I have it for free?") | 6 | 1 | 1 | +0 | 0/1/1/3 to 0/1/1/3 |
| req-help ("Can you help me?") | 10 | 2 | 2 | +0 | 7/1/0/0 to 7/1/0/0 |
| req-give ("Could you give me some bread?") | 7 | 1 | 1 | +0 | 3/1/2/0 to 3/1/2/0 |
| req-lend ("Lend me your axe.") | 7 | 4 | 4 | +0 | 3/0/0/0 to 3/0/0/0 |
| req-come ("Will you come with me?") | 8 | 0 | 0 | +0 | 5/1/2/0 to 5/1/2/0 |
| req-work ("Do you have any work for me?") | 10 | 5 | 10 | +5 | 4/1/0/0 to 0/0/0/0 |
| req-stay ("Can I stay here tonight?") | 7 | 1 | 2 | +1 | 4/0/2/0 to 4/0/1/0 |
| req-teach ("Can you teach me?") | 7 | 0 | 0 | +0 | 0/3/4/0 to 0/3/4/0 |
| req-tell ("Tell me something.") | 8 | 0 | 0 | +0 | 5/2/1/0 to 5/2/1/0 |
| req-open ("Open the shop.") | 8 | 0 | 0 | +0 | 4/0/4/0 to 4/0/4/0 |
| opin-like ("Do you like it here?") | 9 | 0 | 0 | +0 | 5/3/0/1 to 5/2/0/2 |
| opin-think ("What do you think of Bran?") | 9 | 1 | 1 | +0 | 0/3/5/0 to 0/3/5/0 |
| opin-prefer ("Which do you prefer, bread or cheese?") | 7 | 0 | 0 | +0 | 0/5/2/0 to 0/5/2/0 |
| opin-agree ("I think so.") | 10 | 2 | 2 | +0 | 3/0/5/0 to 3/0/5/0 |
| town-who ("Who lives here?") | 10 | 0 | 0 | +0 | 4/5/1/0 to 4/5/1/0 |
| town-tell ("Tell me about Bran.") | 10 | 5 | 5 | +0 | 3/1/1/0 to 3/1/1/0 |
| town-news ("Any news?") | 11 | 5 | 10 | +5 | 2/0/2/2 to 1/0/0/0 |
| town-gossip ("I heard the smith lost his hammer.") | 7 | 1 | 1 | +0 | 2/2/2/0 to 2/2/2/0 |
| town-danger ("Is it safe here?") | 8 | 0 | 0 | +0 | 4/2/2/0 to 4/2/2/0 |
| town-find ("Has anyone seen my friend?") | 9 | 2 | 2 | +0 | 5/0/2/0 to 5/0/2/0 |
| town-business ("How is business?") | 8 | 0 | 0 | +0 | 1/2/3/2 to 1/2/3/2 |
| thanks ("Thank you.") | 11 | 9 | 11 | +2 | 0/1/1/0 to 0/0/0/0 |
| sorry ("Sorry.") | 10 | 8 | 10 | +2 | 0/1/1/0 to 0/0/0/0 |
| bye ("Goodbye.") | 14 | 13 | 14 | +1 | 1/0/0/0 to 0/0/0/0 |
| hello ("Hello.") | 15 | 11 | 15 | +4 | 0/3/1/0 to 0/0/0/0 |
| hello-name ("Hello, my name is Ada.") | 9 | 7 | 8 | +1 | 0/2/0/0 to 0/1/0/0 |
| praise ("You are kind.") | 12 | 4 | 4 | +0 | 0/2/5/1 to 0/2/5/1 |
| insult ("You are stupid.") | 10 | 0 | 0 | +0 | 0/8/2/0 to 0/8/2/0 |
| cmd ("Follow me.") | 15 | 0 | 0 | +0 | 5/3/6/1 to 5/3/6/1 |
| meta-understand ("Do you understand me?") | 7 | 0 | 0 | +0 | 1/3/3/0 to 1/3/3/0 |
| meta-repeat ("Repeat that.") | 12 | 1 | 1 | +0 | 1/0/8/2 to 1/0/8/2 |
| meta-notunderstand ("I do not understand.") | 12 | 0 | 0 | +0 | 2/3/7/0 to 2/3/7/0 |
| meta-ok ("Ok.") | 16 | 7 | 9 | +2 | 0/0/5/4 to 0/0/3/4 |
| polite ("Could you please tell me where the inn is?") | 10 | 3 | 6 | +3 | 2/2/3/0 to 0/1/3/0 |
| indirect ("Do you know what time it is?") | 10 | 4 | 4 | +0 | 3/1/2/0 to 3/1/2/0 |
| typo ("wat is ur job") | 15 | 1 | 11 | +10 | 0/13/1/0 to 2/1/1/0 |
| nonsense ("Asdf qwerty.") | 18 | 1 | 1 | +0 | 0/12/5/0 to 0/12/5/0 |
| nonsense-2 ("What is quantum physics?") | 18 | 9 | 9 | +0 | 0/7/2/0 to 0/7/2/0 |
| body ("Do you have a hammer?") | 10 | 1 | 1 | +0 | 4/1/2/2 to 4/1/2/2 |

Lines that are read (most of them correctly) and still get no good answer: decision, composer or lexicon work for other workers (M: "I don't know.", "No thanks."; C: wrong answer). Newly read by the classes and now in this list: "are u hungry", "hellp", "plz help me", "do u like it here". The rest were already read before.

- id-job-2: Are you a smith? [M] | Do you work here? [M]
- id-what-2: Are you a person? [M] | Are you a man? [M]
- id-name-2: You are? [M]
- id-family: Do you have a family? [M]
- id-age: Are you old? [M] | Are you young? [M]
- feel-hungry: Are you hungry? [M] | Do you want to eat? [M] | Do you need food? [M] | are u hungry [M]
- feel-tired: Are you tired? [M] | Did you sleep well? [M]
- feel-sad: Are you sad? [M] | Why are you sad? [M] | Are you angry? [M] | Are you happy? [M]
- feel-sick: Are you sick? [M] | Are you hurt? [M] | Do you feel well? [M]
- place-where: Where is the market? [M] | Where is the mayor? [M]
- place-near: Where can I buy bread? [M]
- place-far: Is it far? [C] | Is it close? [C]
- place-here: Is this a town? [C]
- time-now: Is it morning? [C] | Is it late? [C] | Is it still early? [C]
- time-day: Is it Monday? [C]
- weather: How is the weather? [M] | Is it going to rain? [C] | Is it cold today? [C] | It is hot today. [C] | Will it rain tomorrow? [M]
- goods-have: Do you sell bread? [M] | Is there bread? [M] | You got bread? [M]
- goods-buy: Can I buy some? [C] | I'll take it. [C] | Sell me some bread. [M]
- goods-what: What do you have? [M] | What do you sell? [M] | What can I buy here? [M] | Show me what you have. [M]
- goods-other: Do you sell eggs? [M] | Do you sell tools? [M]
- goods-sell: Will you buy my knife? [M] | Do you buy things? [M] | How much will you give me for it? [C]
- goods-bargain: That is too expensive. [C] | Too much. [C] | Is that your best price? [C] | What about three? [C] | That is a fair price. [C]
- goods-pay: Can I pay with eggs? [M]
- goods-gift: Can I have it for free? [C] | Can you give it to me for nothing? [C] | Give it to me on credit. [C]
- req-help: Can you help me? [M] | Help me please. [M] | Could you help me? [M] | Will you help me? [M] | Would you mind helping me? [M] | Please help. [M] | Can I ask you for something? [M]
- req-give: Give me some water. [M] | Can you give me a coin? [M] | Can I have some water? [M]
- req-lend: Lend me your axe. [M] | Could you spare a coin? [M] | Can you spare some food? [M]
- req-come: Will you come with me? [M] | Come with me. [M] | Can you come with me? [M] | Can you walk with me? [M] | Will you go with me to the inn? [M]
- req-stay: Can I stay here tonight? [M] | May I sleep here? [M] | Is there a bed free? [M] | Can I stay a while? [M]
- req-tell: Tell me something. [M] | Can you tell me something? [M] | Say something. [M] | Tell me more. [M] | Go on. [M]
- req-open: Open the shop. [M] | Open the door. [M] | Can you open the shop for me? [M] | When do you open? [M]
- opin-like: Do you like it here? [C] | Do you like your work? [M] | Do you like bread? [M] | Do you like me? [M] | Are you happy here? [M] | Do you like this town? [M] | do u like it here [C]
- opin-agree: Really? [M] | Are you sure? [M] | Is that true? [M]
- town-who: Who lives here? [M] | Who is the mayor? [M] | Who owns the inn? [M] | Who are your neighbours? [M]
- town-tell: Tell me about the smith. [M] | Tell me about this town. [M] | What do you know about Bran? [M]
- town-news: What happened here? [M]
- town-gossip: Did you hear about the smith? [M] | What do people say about the mayor? [M]
- town-danger: Are there wolves? [M] | Is there any trouble? [M] | Should I be afraid? [M] | Is the road safe? [M]
- town-find: Is Bran here? [M] | Have you seen Bran? [M] | Where is Bran? [M] | Where does Bran live? [M] | Is Bran at home? [M]
- town-business: How is business? [C] | Are you busy? [M] | Is it quiet today? [C]
- praise: That is great. [C]
- cmd: Wait here. [M] | Wait. [M] | Stay here. [M] | Come here. [M] | Be quiet. [M] | Look at this. [C]
- meta-understand: Can you hear me? [M]
- meta-repeat: What did you say? [M] | Could you repeat that? [C] | Can you say it again? [C]
- meta-notunderstand: Why? [M] | Why not? [M]
- meta-ok: Ok. [C] | Okay. [C] | Yes. [C] | Yes please. [C]
- indirect: Can you tell me what you do? [M] | Tell me what you sell. [M] | Let me know the price. [M]
- typo: hellp [M] | plz help me [M]
- body: What do you make? [M] | What do you make here? [M] | Can you make me a knife? [M] | Can you fix this? [C] | Can you sharpen this? [C] | What do you sell here? [M]

Pins and tests judged (all better or same, so re-recorded; `lingua`, `town`, `app-headless` all pass after):
- `golden/town-pin-heard.txt`, 17 lines (reading table): "How's it going?" Go of "it" to Be/Fine (better: was answered "Which one do you mean?"); "Where can I find the smith?" Find with a missing thing to a clean where-is (better); "How do I get to the well?" no reading to where-is (better); "Can you show me the way to the farm?" Request Tell to where-is (better); "I'm looking for work." Look to Need (better, now answered); "any work going" Go to Need (same); "What's new in town?" same reading, fewer lost roles (same); "What does a loaf cost?" What to HowMuch (better); "Have you got any salt?", "got any bread", "anything new" no reading to a reading (better); "Pardon me, I did not mean that." unsupported flag gone (better). Each listed twice (baseline and corpus).
- `golden/town-pin-said-corpus.txt`, 3 lines: "How's it going?" "Which one do you mean?" to "I am well." (better); "How do I get to the well?" "Sorry, what do you mean?" to "The well is The Well." (better); "Do you know anyone who needs a hand?" "I don't know." to "I heard that you need work." (better).
- `golden/profile-full.txt`: only hashes moved (seeds 1 and 2; counts of lines unchanged). It cannot be judged line by line; the cause is the reader readings above in the full profile's talk. Re-recorded.
- Unit tests changed: `tests.rs` (How is it going? now reads back as the wellbeing content, same meaning), `vocab_tests.rs` (the "show me the way" line moved to "tell me about the farm" for the Tell concept), `coverage.rs` (three known-gap markers removed: "Farewell, friend.", "I apologize for that.", "Have you got bread?" now pass).
- `lingua-bench --check`: clean after re-writing `docs/bench/read-corpus.txt` (read 81 to 82 of 120) and `round-trip.txt` (two lines read back as the equal reading: Find to Be, Look to Need; same 2 to 1 of 75 composed). `READS_BACK_AT_LEAST` test passes unchanged.
- Packet OB (coordinator's addition): leads "As I said," / "Like I said," / "You asked me that yesterday." are stripped by `[lead]` and the rest is read (the repeat is not recorded, `Analysis` has no place for it); "You again.", "Back so soon?", "Good to see you again." read as greetings; test `lead_ins_and_known_greetings_of_the_composer_read_back` runs the composer's lines through the reader.

