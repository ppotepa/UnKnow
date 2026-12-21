# Questions of five families: the contract between the readers (S1) and the answers (S2)

Written by S1 for P32b, before any code. Nothing could be run: `today` marks come from reading the
code and its corpora, not from a run; every row marked `today?` must be confirmed with `spell()` at the end.
`new` rows give the message the reader will produce. Common header of a question:
`mcl1 AskWh|AskIf sp:speaker ad:addressee c:DontKnow s:None`. Other people, places and goods stand in the
same slots ("you" is `addressee`, "I" is `speaker`, a name is `En name:0` with `| names Yora`).
A stands for the header; `D X given` is a known thing, `D X` an unknown one.

Legend notes: there is no concept Reach, Carry, Keep (a promise), Wait, Finish, Order, Trust (as an event)
and no role for a reason, a manner or a degree on an event. Nearest concepts are named in the rows.

## Movement and perception

| # | line | message | status |
|---|------|---------|--------|
| 1 | Where are you going? | AskWh `n0 Ev Go agent:n1 goal:n2 t:now a:ong \| n1 En addressee \| n2 En asked` | today? (grammar.txt, docs/lingua.md); confirm |
| 2 | Where are you going next? | as 1 with `t:fut` ("next" is the tense, no time node) | new |
| 3 | Are you going to the mill? | AskIf `n0 Ev Go agent:n1 goal:n2 t:now a:ong \| n1 En addressee \| n2 En D Mill given` | new |
| 4 | Where did you last see Yora? | AskWh `n0 Ev See agent:n1 theme:n2 place:n3 t:past \| n1 En addressee \| n2 En name:0 \| n3 En asked`; "last" is lost (no node says "most recent") | new |
| 5 | Is Yora here? | AskIf `n0 Ev Be theme:n1 place:n2 t:now a:state \| n1 En name:0 \| n2 En D Place given` ("here" is the place of the talk) | new |
| 6 | Can you see the chest from here? | AskIf `n0 Ev See agent:n1 theme:n2 place:n3 m:can \| n1 En addressee \| n2 En D Chest given \| n3 En D Place given`; "from" is the place the seeing is from | new |
| 7 | Can you reach the axe? | AskIf `n0 Ev Take agent:n1 theme:n2 m:can \| n1 En addressee \| n2 En D Axe given`. No Reach: nearest Take with the modal can | new |
| 8 | May I take the axe? | stays as today: Request `Ev Take agent:speaker theme:D Axe given m:may` | today? (request reader); keep bytes |
| 9 | Is the chest open? | AskIf `n0 Op Not n1 \| n1 Ev Be theme:n2 quality:n3 t:now a:state \| n2 En D Chest given \| n3 En D Shut` (Open is an event; "open" as a state is Not Shut) | new |

## Obligations and holdings

| # | line | message | status |
|---|------|---------|--------|
| 10 | Do you owe me anything? | AskIf `n0 Ev Owe agent:n1 recipient:n2 theme:n3 t:now a:state \| n1 En addressee \| n2 En speaker \| n3 En D Thing` | today? (recall.rs); confirm |
| 11 | What do I owe you? | AskWh `n0 Ev Owe agent:n1 recipient:n2 theme:n3 t:now a:state \| n1 En speaker \| n2 En addressee \| n3 En asked` | today? (recall.rs, intents.txt); confirm |
| 12 | When do I have to give the axe back? | AskWh `n0 Ev Give agent:n1 theme:n2 recipient:n3 time:n4 t:fut m:must \| n1 En speaker \| n2 En D Axe given \| n3 En unknown \| n4 En asked`; "back" leaves the recipient unknown | new |
| 13 | Did I keep my promise? | AskIf `n0 Op Not n1 \| n1 Ev BreakPromise agent:n2 recipient:n3 topic:n4 t:past \| n2 En speaker \| n3 En unknown \| n4 Nx 0 0`. No Keep: nearest is "did not break". Lossy (nothing said that it was done) | new |
| 14 | Whose axe is this? | as the reader gives it today (tests.rs: Be of the axe with the owner asked) | today?; keep bytes |
| 15 | What are you carrying? | AskWh `n0 Ev Have agent:n1 theme:n2 t:now a:ong \| n1 En addressee \| n2 En asked`. No Carry: nearest Have, as a progressive | new |
| 16 | Can you spare any bread? | stays as today: Request `Ev Give agent:addressee theme:D Bread recipient:speaker m:can` | today (request reader); keep bytes |

## Making and care

| # | line | message | status |
|---|------|---------|--------|
| 17 | What are you making? | AskWh `n0 Ev Make agent:n1 theme:n2 t:now a:ong \| n1 En addressee \| n2 En asked` | today? (docs/lingua.md); confirm |
| 18 | What are you working on? | AskWh `n0 Ev Labour agent:n1 theme:n2 t:now a:ong \| n1 En addressee \| n2 En asked` | new |
| 19 | Can you make bread? | AskIf `n0 Ev Make agent:n1 theme:n2 m:can \| n1 En addressee \| n2 En D Bread` | today? (frames.rs pattern); confirm |
| 20 | What do you need to make bread? | AskWh `n0 Ev Make agent:n1 theme:n2 source:n3 m:must \| n1 En addressee \| n2 En D Bread \| n3 En asked`. "Need ... to" is what the making needs: the source of the making | new |
| 21 | Did you make anything today? | AskIf `n0 Ev Make agent:n1 theme:n2 time:n3 t:past \| n1 En addressee \| n2 En D Thing \| n3 En D Today` | new |
| 22 | Are you hungry? | AskIf `n0 Ev Be theme:n1 quality:n2 t:now a:state \| n1 En addressee \| n2 En D Hungry` | today? (vocab_tests, answers/own.rs); confirm |
| 23 | When did you last eat? | AskWh `n0 Ev Eat agent:n1 theme:n2 time:n3 t:past \| n1 En addressee \| n2 En unknown \| n3 En asked` | new |
| 24 | Were you hurt? | AskIf `n0 Ev Be theme:n1 quality:n2 t:past a:state \| n1 En addressee \| n2 En D Hurt`. No doer node: a doer is never made up | new |
| 25 | Who do you look after? | AskWh `n0 Ev Aid agent:n1 recipient:n2 t:now a:hab \| n1 En addressee \| n2 En asked` (nearest of looking after: Aid) | new |

## Common work and tasks

| # | line | message | status |
|---|------|---------|--------|
| 26 | What is being built? | AskWh `n0 Ev Build agent:n1 theme:n2 t:now a:ong \| n1 En unknown \| n2 En asked` | today? (b2c1 "Is anything being built?", b2_tests passive progressive); confirm |
| 27 | Is the road finished? | as the reader gives it today (analyze.rs "is the road finished"); keep bytes | today?; keep bytes |
| 28 | Who is working on the road? | AskWh `n0 Ev Labour agent:n1 theme:n2 t:now a:ong \| n1 En asked \| n2 En D Road given` | new |
| 29 | What does the road still need? | AskWh `n0 Ev Need agent:n1 theme:n2 t:now a:state \| n1 En D Road given \| n2 En asked` ("still" is lost) | today? (recall.rs, project.rs); confirm |
| 30 | Are you helping with the road? | AskIf `n0 Ev Aid agent:n1 recipient:n2 place:n3 t:now a:ong \| n1 En addressee \| n2 En unknown \| n3 En D Road given`. Lossy: no role says what the help is with | new |
| 31 | Who gave that order? | AskWh `n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past \| n1 En asked \| n2 En unknown \| n3 En D Job given`. No Order event: nearest Tell | new |
| 32 | What does the job pay? | as today (b2c1: AskWh, Pay of the job); keep bytes | today?; keep bytes |
| 33 | When must it be done? | AskWh `n0 Ev Do agent:n1 theme:n2 time:n3 t:fut m:must \| n1 En unknown \| n2 En D Thing given \| n3 En asked`. No Finish: nearest Do | new |

## People, talk and leaving

| # | line | message | status |
|---|------|---------|--------|
| 34 | What do you think of Yora? | as the reader gives it today (read.rs "what do you think of X"); keep bytes | today?; keep bytes |
| 35 | Do you trust Yora? | AskIf `n0 Ev Have agent:n1 theme:n2 t:now a:state \| n1 En addressee \| n2 En D Trust of:n3 \| n3 En name:0`. Trust is a Relation, not an event: nearest Have of a Trust "of" Yora (the one trusted) | new |
| 36 | How well do you know Yora? | none: no role carries a degree of knowing; AskIf Know would ask a different question | none |
| 37 | Who told you that? | as today (tests.rs: Tell, agent asked, recipient the listener, topic "that"); keep bytes | today |
| 38 | Are you busy? | AskIf `n0 Ev Be theme:n1 quality:n2 t:now a:state \| n1 En addressee \| n2 En D Busy` | today? (docs/dialogs); confirm |
| 39 | Do you have to go? | AskIf `n0 Ev Go agent:n1 goal:n2 t:now m:must \| n1 En addressee \| n2 En unknown` | today? (formula "have to go"); confirm |
| 40 | Are you waiting for someone? | none: no Wait and no role for the awaited; Stay would lose "someone" | none |
| 41 | Who were you talking to? | AskWh `n0 Ev Talk agent:n1 recipient:n2 t:past a:ong \| n1 En addressee \| n2 En asked` | new |
| 42 | Why did you walk away? | none: no event takes a reason (no Cause role in any signature) and no asked entity can stand as an Op argument | none |

## Ways and suppositions

| # | line | message | status |
|---|------|---------|--------|
| 43 | How can I get bread? | none: "how" asks a way; no role holds a way. Nearest AskIf Have(m:can) answers another question | none |
| 44 | How could you get flour? | none, as 43 | none |
| 45 | What if I sold you flour? | AskWh, scope Supposed, no offer: `n0 Op If.open n1 n2 \| n1 Ev Sell agent:n3 theme:n4 recipient:n5 \| n2 Ev Happen topic:n6 t:fut \| n3 En speaker \| n4 En D Flour \| n5 En addressee \| n6 En asked` | new |

## Rows S2 cannot rely on

36, 40, 42, 43, 44 have no message (reasons above). 13, 15, 30, 33, 35 use a nearest concept and lose part of the line:
S2 must not answer more than the message says. Rows marked `today?` keep whatever message the reader gives now.

## Decision of the coordinator on the rows without a message (2026-12-19)

A way, a reason and a degree are not roles of an event, and the legend gets none for them now. These rows become
forms of the talk in `languages/en/turns.txt` and `english/dialogue.rs`, with typed children, and the town answers
the form. S1 adds the forms, the coordinator the arms in `interpret.rs`, S2 the answers.

| # | form | children | answer (S2, `answers/families.rs`) |
|---|------|----------|-------------------------------------|
| 36 | `Form::Closeness { name: String }` (`Form::Acquaintance` exists for "Have you met Yora?") | a name; "him", "her", "them" stay ordinary | `acquaintance(a, whom: PersonId)` |
| 40 | `Form::Waiting` | none; "for Yora" keeps `name: Some(..)` when that is one construction | `waiting(a)` |
| 42 | `Form::WhyLeft` | none; any walking away of the one addressed ("Why did you leave?") | `why_left(a)` |
| 43, 44 | `Form::Way { mine: bool, goods: Concept, possible: bool }` | `mine`: the asker wants it; `possible`: "could" | `ways(a, mine, goods)` |

A subject of another kind ("How can Yora get bread?", "Why did Yora walk away?") is none of these forms.
Row 9: the answer reads `Not(Be Shut)` as "open" and says it with the word for open, never as "not shut".

## Rows 46 onward (P28c): quarrels, what is held, steering a story

Header and notation as above. Rows 46 to 53 and 55 are made from the views and attachments of `families.txt`
(a generic question over any verb whose view is of the family Conflict), not from sentences. A phrase the table
declares and no message can say is left out of the message and named as a typed gap over its words, never put
in another role. `Attack` is the sense of "fight" and "attack", `Quarrel` of "quarrel" and "argue".

| # | line | message | status |
|---|------|---------|--------|
| 46 | Who attacked Yora? | AskWh `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En asked \| n2 En name:0` (`\| names Yora`) | new |
| 47 | Did you fight anyone? | AskIf `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En addressee \| n2 En D Person` | new |
| 48 | Who did you fight? | AskWh `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En addressee \| n2 En asked` | new |
| 49 | Did Yora fight Mara? | AskIf `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En name:0 \| n2 En name:1` (`\| names Yora,Mara`) | new |
| 50 | Did you quarrel with Yora? | AskIf `n0 Ev Quarrel agent:n1 patient:n2 t:past \| n1 En addressee \| n2 En name:0` | new |
| 51 | What did you quarrel about? | `Form::DisputeMatter { fight: false, listener: true, name: None }`: a topic cannot hold `asked` on Quarrel (validity), so no message | form |
| 52 | What did they fight over? | `Form::DisputeMatter { fight: true, listener: false, name: None }`; "What did Yora quarrel about?" gives `name: Some("Yora")` | form |
| 53 | Did you fight alongside John? | AskIf `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En addressee \| n2 En unknown`, plus `Gap::Unsupported` over "alongside John": the side is declared and not projectable, never the opponent. "Did you fight with John?" keeps both readings: opponent John (as 50), or this one with the gap | new |
| 54 | Who won? | none: the legend has no outcome of a fight and no role for it; no form is added | none |
| 55 | Were you attacked? | AskIf `n0 Ev Attack agent:n1 patient:n2 t:past \| n1 En unknown \| n2 En addressee`: no doer is made up | new |
| 56 | Is it true that Yora stole the axe? | AskIf `n0 Ev Steal agent:n1 theme:n2 source:n3 t:past \| n1 En name:0 \| n2 En D Axe given \| n3 En unknown`; the claim keeps its own roles; who holds it is not said | new |
| 57 | How do you know? | `Form::Held(Held::HowKnow)`: no role holds a way of knowing | form |
| 58 | Who says so? | `Form::Held(Held::WhoSays)`: the claim is the one just talked of | form |
| 59 | Does Tom say the same? | `Form::Held(Held::SameSay { name: String })` | form |
| 60 | Who else knows? | `Form::Held(Held::WhoElse)`: "else" is the rest of those who hold the claim just talked of | form |

Forms to answer: `Form::DisputeMatter { fight: bool, listener: bool, name: Option<String> }`, `Form::Held(Held)` with
`Held::{HowKnow, WhoSays, SameSay { name: String }, WhoElse}`. Steering a story (commit 3) adds `Story::{Again, Stop,
About(String)}`; they are listed in the report of that commit.
