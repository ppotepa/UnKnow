# Talking at B2/C1: analysis, review and the graph of fixes

Status: analysis and plan, 2026-12-15. Nothing in the code was changed. Owner request: the player types as in an online RPG ("T, Hi, what's up? :), Enter"), and a conversation at CEFR B2/C1 level of English should work. Spelling is assumed correct for now. This document measures the present state, reviews the code, says what B2/C1 can mean in a game without a language model, and gives the graph of fixes.

Related: [overmind.md](overmind.md) section 3 (what the language layer is for) and decision 42 in the [foundation](FOUNDATION.md). The plans this document cites for the typed chat and for organic speech were removed on 2026-12-15 and are in the git history; the 170-cell coverage matrix lives on as tests in `crates/lingua/src/english/coverage.rs`.

## 1. Summary

1. **Typing works; understanding and answering do not.** Of 120 sentences a B2/C1 writer would type, the analyser gives a reading for 45, the game answers 32, and 9 to 12 answers are adequate. All 24 sentences that test B2 and C1 grammar get silence.
2. **Three separate causes**, in the order a line meets them:
   - the analyser is a cascade of special cases over a closed lexicon of 115 concepts; one "and", "if", "who" or "which" makes it drop the whole sentence;
   - a line that was read is often not answered: an open line is answered only if it is a greeting or contains "you", every question outside trade gets "I don't know", and an understood statement gets silence by rule;
   - the interface shows the exchange poorly (filler lines, a fixed empty box, no sign that someone is about to answer) and has keyboard faults.
3. **B2/C1 is reachable for grammar, and for the vocabulary of the town's life. It is not reachable for open vocabulary without a language model.** Section 4 defines the target that a rule engine can honestly meet and how it is measured.
4. **The graph (section 6) has 39 packets: two to measure, then five waves.** Wave 1 needs no redesign and should lift adequate answers from about 10 percent to about 35 percent. Wave 3 replaces the cascade with a clause grammar; it is the largest piece of work in the project so far.
5. Seven decisions are the owner's (section 7). The first is who owns these files: another session is editing `side/say.rs` and `town/src/repertoire.rs` at the time of writing.

## 2. Measurement

### 2.1 Method

- **Corpus.** 120 sentences in ten sets of twelve, written before any run: small talk, introductions, the place, trade, work, news and opinions, B2 grammar, C1 grammar, follow-ups, statements about oneself. The table with every reading and reply is [chat-english-baseline.tsv](chat-english-baseline.tsv).
- **Analyser.** Each sentence was given to `lingua::english::Engine::analyze` with every concept known and no context, by a small program outside the repository.
- **Game.** Each set was typed through the probe in a fresh game (seed 1, plain launch, the inn, one tile inside the door), one line after another, waiting 8 game seconds for a reply.
- **Adequate** means: the reply answers what was asked or reacts sensibly to what was said. "I don't know" to a question the speaker should be able to answer is not adequate.

### 2.2 Results

| Set | Lines | Analyser gives a reading | Reading with no unknown word | Game replies |
|---|---|---|---|---|
| small talk | 12 | 6 | 3 | 5 |
| introductions | 12 | 6 | 3 | 8 |
| the place | 12 | 5 | 3 | 0 |
| trade | 12 | 7 | 6 | 8 |
| work | 12 | 4 | 3 | 5 |
| news and opinions | 12 | 6 | 0 | 0 |
| B2 grammar | 12 | 2 | 1 | 0 |
| C1 grammar | 12 | 0 | 0 | 0 |
| follow-ups | 12 | 6 | 6 | 6 |
| about oneself | 12 | 3 | 1 | 0 |
| **Total** | **120** | **45 (38 %)** | **26 (22 %)** | **32 (27 %)** |

Adequate replies: 9 clear, 3 borderline, so 8 to 10 percent. Reproduced on 2026-12-15 by one command, `python -I scripts/chat-corpus.py --corpus baseline` (packet 0S2 of the master plan): the same 32 replies set by set, and two runs byte-identical. The development corpus of 344 lines (`lingua/src/english/b2c1.rs`, packet 0L1) gives 98 lines read by the analyser and, in the game, 73 replies: 15 answers, 8 social, 8 honest unknowns, 3 reactions, 39 repairs and 271 silences; 21 lines get the class of reply they should. Examples of each kind:

| The player types | The game answers | Verdict |
|---|---|---|
| How much is a loaf of bread? | The bread costs 2 coins. | adequate |
| Could I borrow an axe? | I don't have axes. | adequate |
| thanks! | Yes of course. | wrong social reply |
| how are you? | Hey. | the question is ignored |
| what's up :) | What is an up? | nonsense repair |
| Could you sell it to me for three coins? (the price is 2) | No thanks. | wrong: a higher offer is refused |
| Here you are. | Here you are. | echo |
| Hi! What do you have to eat today, and how much is a loaf of bread? I am very hungry after the road | What is a hungry after? | nonsense; the two questions are lost |
| Where can I find the smith? (read correctly) | silence | read, not answered |
| I'm looking for work. (read correctly) | silence | read, not answered |
| Could you tell me where the nearest farm is? | silence | not read |
| If I had more money, I would rent a room. | silence | not read |

Twenty-two lines were read and still got silence; they are listed in the baseline table. Standing at the counter, two tiles from the keeper, seven trade lines in a row got no reply at all.

### 2.3 Limits of the measurement

- One seed, one place, one listener. Each set ran as one exchange, and a villager asks for clarification only once per exchange (`town/src/speech.rs:1432`), so later lines in a set are more often silent than they would be alone. That rule is itself a fault (section 3.2).
- The analyser run used the full vocabulary. In the game each villager understands only a sample of the 115 concepts (`speech.rs:895`), so the game is worse than the analyser column.
- The corpus is small and written by one author. It is a baseline, not a claim about English in general. Packet M1 replaces it with a larger set and a reserved set.
- The verdict "adequate" is one person's judgement of 32 replies.

## 3. Review of what exists

Three read-only reviews by smaller workers, on the working tree of 2026-12-15, with the coordinator's measurements. File and line numbers are from that tree.

### 3.1 The analyser (`crates/lingua/src/english`)

- **Design.** Tokens, contractions, a split into sentences, then up to six prefix words ("hello", "yes", "thanks"), then one handler chosen by the first word (`analyze.rs:1586`, `1699`). It is hand-written pattern matching: about 40 branches on literal words and about 80 fixed social phrases. It is not a grammar.
- **Reading.** One act of 16 and one flat `Content`: a predicate with agent, patient, thing, owner, place, time, quantity, coins, negation, reason, quality and source. It cannot hold two clauses, a condition or a clause inside a clause.
- **Lexicon.** 115 concepts: 79 nouns and 36 verbs. 326 word forms, 197 function words, 6 adjectives that work only after "is". Inflection is a table of listed forms; any form not listed is an unknown word.
- **Discarded.** Tense, aspect, number and the degree of a modal. "I bought bread" and "I buy bread" read the same.

Constructions, as read from the code and confirmed by the corpus:

| Reads | Reads in part | Does not read |
|---|---|---|
| present simple with the 36 verbs; "will"; "going to"; yes/no questions; who, what, where, when, why, how much, how many; imperatives; "let's"; "there is"; possessives; negation; "because" | past simple (tense lost); present continuous (aspect lost); modals (four classes); reported speech only at the start of a sentence; time phrases; ellipsis ("Why?", "How much?") | present perfect, past perfect, passive; conditionals; relative clauses; indirect questions; "that" and "whether" clauses; "and", "but", "or", "so", "although" inside a sentence; tag questions; comparatives; phrasal verbs; gerunds; "how long", "how far", "which way", "what time"; "And you?", "Why not?" |

Failure paths that matter in play:

- A sentence with an unsupported part gives no reading. If it began with a social word, only that word survives: "Thanks, and could you ..." becomes "Thanks" (`analyze.rs:1774`).
- Unknown words next to each other are merged into one span, and the repair asks about the first span only: "What is a hungry after?" (`analyze.rs:1918`, `mod.rs:403`).
- Several sentences are read one by one with no shared context; the listener uses only the first reading (`town/src/reply.rs:320`).

### 3.2 From a reading to a reply (`crates/town/src`)

- **Who answers an open line** (`speech.rs:926` to `975`): the addressee; a villager named in the text; a member of a live conversation; for a greeting, the keeper within five tiles or two idle residents; otherwise the nearest listener, but only if the line is a greeting or its content contains "you". So "Can I buy some bread?", "How much for a loaf?" and "What's new in town?" are answered by nobody, even at the keeper's own counter.
- **What can be answered** (`reply.rs:339` to `420`): greeting, farewell, the villager's own name, whose a thing is, what they have, price, buying, haggling, lending, bringing, the road project. Every other question gets "I don't know": where, when, why, who, the time, the weather, news, directions, people, opinions.
- **Fixed replies.** Thanks and apology both get "yes" (`reply.rs:352`). "How are you" is stored as a greeting (`analyze.rs:1806`). An understood statement gets silence by rule (`reply.rs:412`).
- **Repair.** "What is a WORD?", "Which one do you mean?" or "Sorry, what do you mean?". It never repeats the part that was understood. Clarification is allowed once per exchange and an unknown word is asked about once a day; after that, silence (`speech.rs:1392`, `1432`).
- **Memory.** A conversation keeps six referents, the last utterance and four open offers for ten minutes. "It" resolves only to things the villager mentioned, not to what the player mentioned (`speech.rs:1499`). The player's name and claims are not stored. Villagers do not start talk with the player (`motive.rs:1572`, `1646`).
- **Wording.** One clause per turn, present tense, six qualities. Twelve phrasings per plan exist but only the first is used in play (`speech.rs:1468` against `realize.rs:1441`). Personality does not change wording.
- **Timing.** A reply is due 1 to 6 game seconds after the line whatever its length; at the walking pace that is 1 to 5 frames.

Not explained: "hi" from seven tiles was answered by the keeper although the code excludes more than five (`speech.rs:1021`).

### 3.3 The chat on screen (`crates/app-game/src`, `crates/pane`)

Seen in pictures at 960x540 and 640x480, with the cause found in code:

| # | Fault | Cause |
|---|---|---|
| a | After every line the stream shows "Saw: ... turns to look at you." | `side/say.rs:436` writes it; organic mode does not filter it |
| b | The open chat is always 35 percent of the height, mostly empty | `screen.rs:77` is a fixed size |
| c | A long draft scrolls sideways in one row | `side/say.rs:741` |
| d | A hint card covers a villager's bubble | `hints.rs:430` draws at a fixed corner |
| e | Every stranger of one build is "broad middle-aged..:" | `pane/src/widgets.rs:826` cuts the description from the front |
| f | A villager says their name and stays a stranger | the organic path never calls `hear_name` (`bubbles.rs:348`) |
| g | Nothing shows that someone is about to answer | no view of a pending reply |
| h | The card says "Nobody and nothing is within reach" during a talk; the head says only "Say:" | `focus.rs:17` uses the two-tile ring only |

Keyboard and text, read from code and not run on a real window:

- Pressing T may type a "t" into the box it opens (`platform-win32/src/lib.rs:644` with `main.rs:798`).
- On a Polish layout AltGr+Z sends the line and AltGr+X drops the draft (`side/say.rs:236`).
- Shift held at Enter, as when typing "?" or "!", turns the line into a call (`main.rs:794`).
- Tab drops the draft. Backspace and the arrows do not repeat when held. Up does not recall the last line.
- A pasted line break joins two words. Characters outside ASCII are drawn as "?".
- A reply to the player is drawn dim, like something overheard; whispers and calls look the same as speech in the stream.
- A bubble stays 240 frames whatever its length; a 200-character line makes a bubble about ten lines high; bubbles do not avoid each other.
- Three different reach numbers decide the addressee: 2 tiles for T, 9 for hearing, 14 for a name in the text.

## 4. What B2/C1 can mean here

CEFR levels describe a person. A B2 writer uses all the tenses, conditionals, relative clauses, reported speech and indirect questions; a C1 writer adds hedging, idiom, inversion and long sentences. Active vocabulary is about 4,000 word families at B2 and about 8,000 at C1. The game has 115 concepts.

A rule engine can meet the grammar: the constructions are a finite list (section 3.1 names about forty). It cannot model 8,000 concepts, and it does not need to: the town has a few hundred things worth talking about. The target is therefore three measurable claims.

| Claim | Meaning | Measured by | Target |
|---|---|---|---|
| **T1 Form** | A sentence built with any B2/C1 construction gets a structured reading | corpus of constructions by communicative function, expected moves written before the run | 90 % development set, 80 % reserved set |
| **T2 Words** | Every word a B2 writer is likely to use is known at least by its part of speech and a class; everything the town models has a concept | share of corpus tokens that are unknown | under 2 % of tokens unknown |
| **T3 Reply** | The reply is adequate: an answer from the world, an honest "I don't know" that names the topic, a social reply, a reaction to a statement, or a repair that repeats what was understood | reply class per corpus line in the game; a sheet graded by the owner | 85 % adequate; no nonsense; silence only for a reason the player can see |

What stays out of reach without a language model: abstract talk outside the town's life, jokes and sarcasm, long narratives, rare idiom. The villager's reaction to these is a class-level reply ("I don't know much about that"), never nonsense.

The design that makes this possible: **read the full sentence into a clause structure, then reduce it to the small set of moves the world understands, and keep the rest as colour.** "I was wondering if you could possibly spare some bread" reduces to a request for bread with high politeness. "If I had more money, I would rent a room" reduces to a wish for a room and a lack of coins. The reply rules keep working on moves; the politeness, hedges, feelings and reasons feed the register and the villager's memory.

Predictions, recorded before the work (adequate replies on the 120-line baseline): after wave 1, 35 % or more; after wave 2, 55 % or more; after wave 3 with wave 4, 80 % or more.

## 5. Causes, ranked

| # | Cause | Share of the 120 lines it blocks | Wave |
|---|---|---|---|
| 1 | No clause structure: coordination, subordination and embedded clauses abort the sentence | about 45 | 3 |
| 2 | Closed lexicon, listed forms only, six adjectives | about 40 (overlaps 1) | 2 |
| 3 | Reply content is a short hard-wired list; statements get silence | 22 read lines unanswered, 10 poor answers | 1 and 4 |
| 4 | Routing: an open line needs a greeting or "you" | every trade line at the counter | 1 |
| 5 | One reading per line; repair without echo; clarify once | long and mixed lines | 1 |
| 6 | No memory of the player; no initiative toward the player | the talk never develops | 4 |
| 7 | Single-clause, single-wording realizer | villagers sound alike | 4 |
| 8 | The chat on screen and the keyboard | every exchange | 1 |

## 6. The graph of fixes

### 6.1 Rules for every packet

- Workers are the smaller Sonnet model; the coordinator writes contracts, reviews each diff, runs the gate and looks at pictures. Workers never commit and edit only the files they own.
- The core stays deterministic: integers only, no hash-map iteration, no clock, no threads, no files, no network.
- The gate after every packet: `cargo test --workspace --no-fail-fast`, the corpus score of M1 (it may not fall), `docs/ui-baseline/check.ps1` (winter digests unchanged), and for interface packets pictures at 640x480 and 960x540 against the ui-review checklist.
- The reserved corpus is never read by a worker who changes the analyser. It is run at the wave gates only.
- A packet that changes what villagers say or when changes the organic-speech hashes; it says so and re-records its fixtures. Draw-only packets (marked D) may not change any hash.

### 6.2 Graph

```mermaid
graph TD
  M1[M1 corpus and score] --> M2[M2 reply classes in the game]
  M2 --> W1{{gate 1}}

  subgraph "Wave 1: no redesign"
    A1[A1 routing of open lines]
    A2[A2 repair without nonsense]
    A3[A3 social replies]
    A4[A4 reactions to statements]
    A5[A5 several moves in one turn]
    A6[A6 names both ways]
    I1[I1 stream D]
    I2[I2 dock and draft D]
    I3[I3 addressee shown D]
    I4[I4 pending reply and bubbles D]
    I5[I5 keyboard]
  end
  M1 --> A1 & A2 & A3 & I1 & I2 & I5
  A2 --> A5
  A3 --> A4
  A1 --> A6
  I1 --> I3 --> I4
  A1 & A4 & A5 & A6 & I2 & I4 & I5 --> W1

  subgraph "Wave 2: words"
    L1[L1 casual forms]
    L2[L2 morphology]
    L3[L3 world concepts]
    L4[L4 general vocabulary]
    L5[L5 formulas]
    L6[L6 verb frames]
  end
  W1 --> L1 & L2 & L3
  L2 --> L4 & L6
  L3 --> L4
  L1 --> L5
  L4 & L5 & L6 --> W2{{gate 2}}

  subgraph "Wave 3: clause grammar"
    G0[G0 contract: clause tree and reduction]
    G1[G1 noun and verb groups]
    G2[G2 clause boundaries]
    G3[G3 roles and question kinds]
    G4[G4 reduction to moves]
    G5[G5 context and ellipsis]
    G6[G6 switch-over]
  end
  W1 --> G0
  G0 --> G1 --> G2 --> G3 --> G4 --> G6
  L2 --> G1
  L6 --> G3
  L5 --> G4
  A5 --> G4
  G3 --> G5 --> G6
  W2 --> G6
  G6 --> W3{{gate 3}}

  subgraph "Wave 4: things to say"
    K1[K1 places and directions]
    K2[K2 people and opinions]
    K3[K3 oneself]
    K4[K4 time, season, weather]
    K5[K5 news and work]
    K6[K6 memory of the player]
    K7[K7 villagers start talk]
    K8[K8 realizer: tenses, clauses, lists]
    K9[K9 variety and persona]
  end
  W1 --> K1 & K2 & K3 & K4 & K5 & K8
  A6 --> K6 --> K7
  K8 --> K9
  L3 --> K4
  K1 & K2 & K3 & K4 & K5 & K7 & K9 --> W3

  subgraph "Wave 5: proof"
    Q1[Q1 reserved set and owner's sheet]
    Q2[Q2 long plays by probe]
    Q3[Q3 typo tolerance, optional]
    Q4[Q4 model as a fallback reader, optional]
  end
  W3 --> Q1 & Q2
  Q1 --> Q3
  Q1 --> Q4
```

### 6.3 Packets

**Wave 0: measure first**

| Packet | Goal | Owns | Done when |
|---|---|---|---|
| M1 | A corpus of about 300 development lines and 150 reserved lines: construction by function, with the expected moves written before the first run; one command prints the score per construction and per function. The reserved set is written by a different worker who does not read the analyser. | new `lingua/src/english/b2c1.rs` (tests) and `b2c1_reserved.rs`, `docs/chat-english-corpus.md` | the score is printed and recorded; gaps are `#[ignore]` with reasons, as in `coverage.rs` |
| M2 | The same lines played in the game by a script: who answered, with which reply class (answer, honest unknown, social, reaction, repair, silence with reason, nonsense). | `app-headless` chat script fixtures and a small scorer; `docs/chat-english-corpus.md` | the 120-line baseline of this document is reproduced by one command; a second run gives the same output |

**Wave 1: no redesign** (prediction: 35 % adequate)

| Packet | Goal | Owns | Needs |
|---|---|---|---|
| A1 | An open line is answered: the keeper in their own place answers any understood question, request or offer; otherwise the last partner of the last ten minutes; otherwise the nearest listener the player faces. A counter does not hide the keeper. | `town/src/speech.rs` (answerer choice only) | M1 |
| A2 | Repair never produces nonsense: unknown words are not merged; a line with a usable reading is answered and the unknown extras ignored; repair repeats what was understood ("You want bread. What is a hide?"); after the clarification quota a varied short line, not silence. | `lingua/src/english/mod.rs` (repair), `analyze.rs` (unknown spans), `town/src/speech.rs` (repair gate) | M1 |
| A3 | Social replies: thanks, apology, "how are you" (answered from the villager's needs and mood), "nice to meet you", compliments, agreement, "really?", "are you sure?", "say that again", "never mind", "and you?". | `analyze.rs` (`social`), `town/src/reply.rs` (social arm), `realize.rs` (new plans) | M1 |
| A4 | An understood statement gets a reaction: acknowledgement, and where the world offers one, a useful next step ("I'm hungry" at the inn brings the bread and its price; "I'm looking for work" brings known work or whom to ask). | `town/src/reply.rs` (statement arm) | A3 |
| A5 | One turn answers every move in the line, up to three: greeting, then each question. The realizer joins them into two or three sentences. | `analyze.rs` (order of readings), `reply.rs` (`respond` over readings), `speech.rs` (`engage`), `realize.rs` (turn of several clauses) | A2 |
| A6 | Names both ways: the player learns a name a villager says in their hearing; the villager stores the name the player gives and uses it. | `app-game/src/bubbles.rs` (`project_speech`), `known.rs`; `know` (a claim about the player), `reply.rs` | A1 |
| I1 | The stream: no "Saw" lines; replies to the player in normal ink; whisper and call marked; strangers told apart by the end of their description ("keeper in orange"). D | `side/chat.rs`, `pane/src/widgets.rs` (`short_speaker`, `ent`), `bubbles.rs` (`project`) | M1 |
| I2 | The open chat is as high as its lines, at most 35 percent; the draft wraps to as many rows as it needs. D | `side/mod.rs`, `screen.rs`, `side/say.rs` (draw) | M1 |
| I3 | The head shows who will hear the line and updates as a name is typed; the focus card shows the person being talked to; one reach rule instead of three. D for the drawing; the reach rule is not D | `side/say.rs` (`head_text`), `focus.rs`, `side/slash.rs` | I1 |
| I4 | A pending reply shows as dots over the villager for a time that grows with the reply's length; a bubble stays longer for a longer line, is capped in height and avoids other bubbles and hint cards. D | `bubbles.rs`, `hints.rs` (card place), `town/src/speech.rs` (expose `replying` read-only) | I3 |
| I5 | Keyboard: no stray "t"; AltGr letters are letters; Shift does not change Enter (a call gets its own key); Tab keeps the draft; Backspace and arrows repeat; Up recalls the last lines; a pasted line break is a space. | `platform-win32/src/lib.rs`, `app-game/src/main.rs` (events), `side/say.rs` (keys) | M1 |

**Wave 2: words** (prediction: 55 % adequate)

| Packet | Goal | Owns | Needs |
|---|---|---|---|
| L1 | Casual chat forms read as their full forms: lower-case "i" and names, missing apostrophes ("im", "dont"), missing final punctuation, "gonna", "wanna", "'d" as had or would, "'s" as is, has or possessive by what follows. | `token.rs` | gate 1 |
| L2 | Morphology by rule: regular plural, past, participle, "-ing", third person, comparative and superlative, with a table of about 180 irregular verbs and 40 irregular nouns. A word is a lemma with features; tense, aspect and number are kept in the reading. | new `lingua/src/english/morph.rs`, `lexicon.rs` (lookup) | gate 1 |
| L3 | A concept for everything the town models and does not yet name: every kind of thing, place and trade, parts of the day, seasons, needs and feelings, about forty qualities usable before a noun and after "is". | `lexicon.rs`, `mod.rs` (`Quality`), the vocabulary samples in `town/src/speech.rs` | gate 1 |
| L4 | General vocabulary: about 3,000 lemmas with a part of speech, a class (feeling, weather, body, family, money, time, motion ...) and, where one fits, the nearest concept. A word known only by class never breaks a parse and gives the villager a class-level reply. | new `lingua/src/english/general.rs` (data), `lexicon.rs` | L2, L3, decision 2 |
| L5 | Formulas: about 300 fixed expressions and discourse markers with what they do ("to be honest" marks candour; "I was wondering if" makes a polite request; "never mind" withdraws; "how's it going" asks after someone). | new `lingua/src/english/formula.rs` | L1 |
| L6 | Verb frames: for about 250 verbs, which complements they take (object, two objects, preposition, "to" clause, "-ing" clause, "that" clause, question clause) and their particles ("pay back", "look for", "get along"). | new `lingua/src/english/frames.rs` | L2 |

**Wave 3: clause grammar** (prediction with wave 4: 80 % adequate)

| Packet | Goal | Owns | Needs |
|---|---|---|---|
| G0 | The contract, written by the coordinator and reviewed before any code: the clause tree (predicate, arguments, tense, aspect, voice, modality, polarity, adjuncts, subordinate and coordinated clauses) and the reduction of a tree to moves plus colour. The present `Content` stays as the format of a move, so the reply rules do not change. | `docs/chat-english-contracts.md`, new `lingua/src/english/clause.rs` (types only) | gate 1 |
| G1 | Groups: the noun group (determiner, adjectives, noun, "of", possessive) and the verb group (the chain of auxiliaries gives tense, aspect, voice, modality, negation), with adverbs. | new `lingua/src/english/chunk.rs` | G0, L2 |
| G2 | Clause boundaries: "and", "but", "or", "so"; "because", "if", "unless", "when", "while", "although", "until", "before", "after", "since"; "that", "whether" and question-word clauses; relative clauses; tag questions; inversion ("Had I known", "Not only am I"). | new `lingua/src/english/segment.rs` | G1 |
| G3 | Roles from the frames, and every question kind: how long, how far, how often, which, what time, what kind, whose. | new `lingua/src/english/roles.rs` | G2, L6 |
| G4 | Reduction: indirect requests and questions become their direct move; a conditional becomes a wish or plan with its condition; reported speech becomes hearsay with its source; "What I need is X" becomes a need; hedges and politeness become register; the result is a list of moves. | new `lingua/src/english/reduce.rs` | G3, L5, A5 |
| G5 | Context: both speakers' mentions become referents; a topic is kept; "And you?", "Why not?", "the cheaper one", "they", "we" resolve. | `town/src/speech.rs` (conversation context), `lingua/src/english/reduce.rs` (ellipsis) | G3 |
| G6 | The new reader replaces the cascade when it scores higher on both sets and loses no cell of `coverage.rs`; the cascade stays behind a switch until two wave gates have passed. | `lingua/src/english/mod.rs`, `analyze.rs` | G4, G5, gate 2 |

**Wave 4: things to say** (runs beside waves 2 and 3)

| Packet | Goal | Owns | Needs |
|---|---|---|---|
| K1 | Places and directions from what the villager knows: where a place or person is, how to get there, whether it is far, where to sleep or eat, what this place is called, who runs it. | new `town/src/answers/place.rs`, `reply.rs` (dispatch) | gate 1 |
| K2 | People and opinions: who someone is, whether the villager knows them, what they think of them; how much is told depends on trust in the player. | new `town/src/answers/people.rs` | gate 1 |
| K3 | Oneself: trade, home, family, how long in the town, how they are, what they are doing, what they like. | new `town/src/answers/own.rs` | gate 1 |
| K4 | Time, day, season and weather, as far as the world models them. | new `town/src/answers/time.rs` | gate 1, L3 |
| K5 | News and work: what happened that the villager saw or heard, what is on the board, who needs help, what there is to do. | new `town/src/answers/news.rs` | gate 1 |
| K6 | Memory of the player: what the player claimed (name, origin, trade, needs, promises) is stored per villager, recalled, and can travel as hearsay. A villager can ask an open question and read the answer. | `know` (claims), `town/src/reply.rs`, `motive.rs` | A6 |
| K7 | Villagers start talk with the player: a greeting to a newcomer, a question out of curiosity, a follow-up to what was said, an offer from a keeper. | `town/src/motive.rs` (audience and candidates) | K6 |
| K8 | The realizer says more: past, perfect and progressive; "because", "if", "when", "that" clauses; lists; comparisons; turns of several sentences. | `lingua/src/english/realize.rs` | gate 1 |
| K9 | Variety: the twelve phrasings are used in play; personality and mood change the wording. | `town/src/speech.rs` (the call), `variants.rs`, `repertoire.rs` | K8 |

**Wave 5: proof**

| Packet | Goal | Done when |
|---|---|---|
| Q1 | The reserved set is run once and reported as found; the owner grades a sheet of 60 exchanges from 1 to 5. | T1, T2 and T3 are stated with their numbers, met or not |
| Q2 | Ten long plays by probe (thirty lines each, several villagers, two seeds), read as text. | no nonsense reply; every silence has a visible reason |
| Q3 | Optional, when the owner lifts "spelling is correct": a word one edit away from a known word is read as it, and the villager's reply shows the corrected word. | score on a misspelt copy of the corpus |
| Q4 | Optional, the owner's decision 3: a language model reads only the lines the native reader could not, into the same moves, with the one-line confirmation the foundation describes. | recorded cases; the game plays the same without it |

### 6.4 Order and size

- Wave 1 is eleven packets, most of them small, and three workers at a time can do it: A1, A2, A3 with I1, I2, I5 first; then A4, A5, A6, I3; then I4.
- Waves 2 and 4 run together after gate 1. Wave 3 starts with G0 at once, because the contract takes thought and no code.
- The single-owner files are `town/src/speech.rs`, `town/src/reply.rs`, `lingua/src/english/analyze.rs`, `realize.rs` and `app-game/src/side/say.rs`. No two packets hold one of them at the same time; the tables above already split them by function, and the coordinator serialises them.
- Wave 3 is new design. It is planned as six packets but each is large; G1 to G4 will each split into two or three once G0 exists.

## 7. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | Who owns the chat and speech files. Another session built the typed chat and is editing `side/say.rs` and `town/src/repertoire.rs` now. | One coordinator for this graph; the other session stops editing these crates or takes this graph itself |
| 2 | Where the 3,000 general words come from: written by workers class by class, or taken from an open list. A list must have a licence that allows it, checked per source. | Written class by class; no outside list |
| 3 | A language model as a fallback reader (Q4). Foundation H allowed it; 19.8 L4 excludes it from that graph. | Decide after Q1, on the measured gap |
| 4 | The meaning of B2/C1 in section 4: grammar in full, vocabulary of the town's life, class-level replies outside it. | Accept |
| 5 | "Correct spelling": do lower case, missing apostrophes and missing full stops count as correct? Chat is typed that way. | Yes: L1 reads them from wave 2 on |
| 6 | The reply's delay: a view-only hold (no hash changes, I4) or a real delay in the simulation that grows with the reply's length. | View-only now |
| 7 | Retaking the interface baseline after wave 1 (the other session's U9 is waiting for the same approval). | Once, at gate 1 |

## 8. Not checked

- Nothing was run on a real window: the stray "t", the AltGr letters and key repeat are read from code.
- The predictions in section 4 are estimates from the baseline table, not measurements.
- The realizer's English was not graded by a person.
- The count of forty constructions and the sizes of the tables (3,000 words, 300 formulas, 250 frames) are planning figures.
- Whether the world models weather was not looked up (K4 says "as far as the world models them").
- The reviews read the working tree while another session was changing three files.
