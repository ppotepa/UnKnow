# Master plan

The opening status and lane instructions below describe the original plan. See section 6 for progress, section 8 for the 2026-12-18 review, and [the repository instructions](../AGENTS.md) for the current integration procedure.

Status: written 2026-12-15 on the owner's order. Nothing in it is started. It gathers everything agreed in [FOUNDATION.md](FOUNDATION.md) (decisions 41 to 45), [overmind.md](overmind.md), [lingua.md](lingua.md), [gameplay.md](gameplay.md) and [chat-english-analysis.md](chat-english-analysis.md) into one graph of packets, to be carried out stage by stage with three agents per stage. The state of each packet is kept in section 6 and updated with the work.

How it was checked: a script read this file and confirmed that every packet named in a "Needs" cell, in section 2 or in the coverage tables exists, that no packet needs one from a later stage or a later one of its own lane, that the needs form no cycle, and that every packet appears in the coverage tables. It did not check that the packets are enough for each requirement; that is a judgement, made by reading the briefs.

## 1. How a stage runs

**Three lanes, one agent each.** The crates are split so that three agents never edit the same file.

| Lane | Agent's work | Owns |
|---|---|---|
| **L** Language | lingua: MCL, the composer, the reader, the lexicon | `lingua` |
| **S** Society | minds, feelings, knowledge, the town, governance, runs without a window | `know`, `mind`, `overmind`, `town`, `talk`, `phrase`, `voice`, `chronicle`, `sim`, `app-headless`, `app-trace` |
| **G** Game | world, graphics, interface, controls, sound, the probe | `app-game`, `pane`, `present`, `art`, `solid`, `scenery`, `genesis`, `world`, `audio`, `platform`, `platform-win32`, `kernel`, `scripts`, `docs/ui-baseline` |

A packet that must touch a file of another lane names it in its "Owns" cell; no other crossing is allowed. Where two lanes name the same crate in one stage (`sim` in stage 7, `app-game/src/main.rs` in stages 2 and 5, `world` in stage 3), the coordinator lists the exact files in both contracts before either starts, and if one file is shared the two packets run one after the other.

**The coordinator** writes each packet's contract from its row (the packet skill), answers nothing in a worker's place, reads every diff, runs the gate, updates the state in the briefs and the log. Specification packets marked "coordinator" are written by the coordinator and checked by the lane's agent.

**Rules for every packet.**

1. Workers are the smaller model. They never commit, push, stash or reset, and edit only what the packet owns.
2. A lane's packets run in the listed order. "Needs" lists what must be finished in another lane or an earlier stage. A need inside the same stage is a hand-off: the giving lane does that packet first.
3. The core stays deterministic: integers only, no hash-map iteration, no clock, no threads, no files, no network.
4. A worker runs its own crate's tests. The coordinator runs the gate after every packet: `cargo test --workspace --no-fail-fast`; the corpus score may not fall; `docs/ui-baseline/check.ps1`; for a packet that draws, pictures at 640x480 and 960x540 against the ui-review checklist.
5. A packet that changes what people say or do re-records its fixtures and says so. A packet marked **D** draws only and may change no digest. A packet marked **=** changes representation only: every digest must stay the same.
6. The reserved corpus is never read by an agent who changes the reader.
7. At the end of a stage each lane's whole diff is read by another lane's agent, read-only (L reads S, S reads G, G reads L), and by the coordinator.
8. Behaviour is checked through the probe and text state; pictures are for layout.

## 2. Decisions the owner still has to make

Each has a default, so that no stage waits. A default is replaced the moment the owner decides. Stages may overlap where a lane's next packet needs nothing still open in another lane; a gate is still checked in full.

| # | Decision | Needed by | Default until decided |
|---|---|---|---|
| OD1 | A remote for the repository, so that work can be pushed | stage 0 | local only |
| OD2 | How far the network replaces the rules: adds to them, decides with the rules as a check, or decides alone | 5S2 | decides among what the rules propose; rules check and fall back |
| OD3 | Training with outside tools and a graphics processor, if only integer weights ship; floating point in training | 7S4, 8L1 | our own trainer on the processor, integers in play |
| OD4 | Typography: outside fonts or only our own | 4G4 | our own, a second face drawn by code |
| OD5 | The screen: permanent side at 60 to 40, an optional side, or overlays on a full-screen world | 4G3 | keep 60 to 40, add a key that folds the side; pictures in docs/ui-layouts (1G7) |
| OD6 | MCL as specified in stage 1 (lingua.md 7.4) | gate 1 | changed 2026-12-15, when the owner set the goal of carrying the plan to its end: work goes on with version 1 as written; any change the owner asks for raises the legend's version and is carried through |
| OD7 | Where a small model's English may come from | 7L5 | lingua's output and lines typed in play only |
| OD8 | First use of a small model: composer, reader's helper, or whichever the experiment favours | 8L1 | the experiment decides |
| OD9 | A tiny second language as a test of independence from English | 8L4 | not built |
| OD10 | Lingua as a project of its own | 8L6 | stays a crate here |
| OD11 | The older demo and the older speech path: converted and kept, or retired | 6S1 | converted and kept |
| OD12 | Committing at each gate without asking again | gate 0 | ask at each gate |

Taken as decided from earlier documents unless the owner says otherwise: general vocabulary is written class by class with no outside list; lower case, missing apostrophes and missing full stops count as correct spelling; the reply's delay is shown only, not simulated; the baseline pictures are retaken once at a gate that changed them; both the look of the game and the minds go forward at once, in separate lanes.

## 3. The stages

```mermaid
graph LR
  subgraph "Lane L: language"
    L0[0 corpus, maps] --> L1[1 MCL specified] --> L2[2 MCL built] --> L3[3 one inventory, words] --> L4[4 composer] --> L5[5 reader] --> L6[6 levels, old path out] --> L7[7 proof] --> L8[8 model, options]
  end
  subgraph "Lane S: society"
    S0[0 runs, baselines] --> S1[1 chat fixes, specs] --> S2[2 feelings on] --> S3[3 town on MCL] --> S4[4 things to say, feelings in speech] --> S5[5 the network decides] --> S6[6 governance] --> S7[7 training] --> S8[8 experiments]
  end
  subgraph "Lane G: game"
    G0[0 audit] --> G1[1 chat on screen] --> G2[2 collisions, mouse] --> G3[3 items, book] --> G4[4 camera, type, board] --> G5[5 assets, figures] --> G6[6 animation, use, combat] --> G7[7 light, legibility] --> G8[8 integration]
  end
  L1 -. hand-offs .- S1
  L2 --> S3
  L2 --> G3
  S3 --> L4
  G3 --> L4
  L3 --> S4
  L4 --> L5
  L5 --> S6
  S6 --> L6
  S6 --> G7
  L6 --> L7
  S5 --> S7
```

| Stage | Name | What exists at its gate |
|---|---|---|
| 0 | Ground | Every "not audited" and "not checked" resolved; a catalogue of faults; baselines of language, minds and speed; a green build |
| 1 | Specifications and the chat's quick fixes | MCL specified and accepted; the chat answers open lines, repairs without nonsense, shows whom it reaches |
| 2 | MCL exists, feelings on, the world holds | MCL in code with text and bytes; the feelings model on by default; no walking through walls; the mouse on every element |
| 3 | done: 3L4 (word forms both ways: 186 irregular verbs, 44 nouns, 1,264 forms checked), 3L6 (valency of 298 verbs, 613 patterns), 3L7 (958 lexicon entries, 242 with an MCL concept), 3L1 and 3L2 (concepts and acts defined in the core, English maps onto them), 3L5 (legend version 2: 283 concepts, a word for every kind code) | The frame replaced in every crate; a mind is given a context and returns an answer; what is heard is remembered; items never lost |
| 4 | The composer, and feelings in what is said | Sentences composed from MCL with tense, clauses and manner; villagers answer about places, people, themselves, news; camera, type and board |
| 5 | The reader, and the network decides | Text read into MCL through the same tables; "and", "if", "who" read; the network chooses; assets and figures complete |
| 6 | The whole path, governance, movement | Only the new language path remains; levels of English per person; a leader with powers; tasks that arise; animation, use of objects, combat |
| 7 | Proof and training | The reserved set run; rewards and a trainer; light, shadow, palettes, speeds |
| 8 | Integration and options | The seed suite and regression; the experiments reported; a small model, a second language, two towns if the owner wants them |

**Predictions carried from the chat analysis**, on its 120-line baseline (adequate replies were about 10 percent): 35 percent or more at gate 1; 55 percent or more at gate 4; 80 percent or more at gate 6. On the reserved set at 7L1: form read 80 percent, unknown tokens under 2 percent, adequate replies 85 percent.

## 4. The packets

Columns: the packet's id (stage, lane, number); what it does; what it owns; what it needs; when it is done; where it comes from. Sources: G-n is requirement n of gameplay.md, R-nn its order of work, GD its deliverables; O-n is section n of overmind.md, E-nn its experiments; LI-n is section n of lingua.md, LS-n its step; C-xx is packet xx of chat-english-analysis.md, CF its list of faults; D-n is decision n.

### Stage 0: Ground

Nothing changes in behaviour except repairs of the build.

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 0L1 | Development corpus as tests: about 300 lines, a construction by a function each, the expected meaning written before the first run; one command prints the score per construction and per function | `lingua/src/english/b2c1.rs` | | two runs give the same score; recorded in lingua.md | C-M1 |
| 0L2 | Paired cases for the present composer and reader: 40 pairs in which one changed field must change the sentence and the sentence must read back; failing pairs ignored with a reason | `lingua/src/english/pairs.rs` | | count of passing pairs recorded | LI-11 |
| 0L3 | Migration map: every use of `Frame`, `Mode`, `Ref`, `Thing`, `When`, `Where`, `Verb`, `Content`, `Utterance`, `SpeechPlan`, both `Act`s, `StateKey` and `Claim`, by crate and file with counts | lingua.md (a table) | | the counts come from one command, given with the table | LI-4, D-45 |
| 0L4 | One list of every concept-like code in the game: the 20 verbs, the 115 concepts, kinds of thing, place and trade, state kinds, feelings, drives, intents; which duplicate which | lingua.md (a table) | | every enum named with its size | LI-7 |
| 0L5 | Checklist of constructions by level, A1 to C2, about 200 rows in our own words, each marked read or not, written or not, today | `languages/en/catalogue/` | 0L1 | every row has both marks from a test or the corpus | LI-10, LS-8 |
| 0L6 | Comments in `lingua` that name removed documents point to the briefs | `lingua` (comments) | | no removed document named | D-43 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 0S1 | Reserved corpus, about 150 lines, written without reading the reader's code | `lingua/src/english/b2c1_reserved.rs` (new file only) | | file exists, sealed from lane L | C-M1 |
| 0S2 | The corpus played in the game by script: who answered, with which class of reply (answer, honest unknown, social, reaction, repair, silence with reason, nonsense) | `app-headless` (script, scorer) | | the 120-line baseline is reproduced by one command, twice the same | C-M2 |
| 0S3 | Network against rules as they stand: 30 days on 5 seeds, rules, network and compare, feelings off and on, learning off and on; where choices differ and whether the town still eats, trades and talks | runs only; overmind.md | | a table of differences and of the town's health | O-18.1, E-16 |
| 0S4 | Baselines of the experiments the tools already allow: no office holder, a person removed, starts swapped, 100 days without a player, a report's spread and distortion from the speech log | runs only; overmind.md | | numbers in overmind.md section 16 | E-01, E-05, E-06, E-08, E-11, E-12 |
| 0S5 | Every "not checked" in overmind.md resolved by reading: fading by importance, a source forgotten, lapse of a task, the frame as bytes, counts of families, trades, buildings, resources, intents, episodic capacity, limited memory | overmind.md | | no "not checked" left | O-8, O-12, O-17, E-10 |
| 0S6 | Comments in lane S crates that name removed documents | lane S (comments) | | none left | D-43 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 0G1 | Green build: the failing test of the score's themes repaired; the warning in `app-game` removed | `audio`, `app-game` | | all workspace tests pass; clippy clean | R-01 |
| 0G2 | Audit by probe on 5 seeds: walls, corners, doors, entering and leaving, decorations, roofs, navigation | none (report) | | each fault with a seed and steps | G-7, R-01 |
| 0G3 | Audit by probe: every item operation and every action offered; an item given to a door; loss or duplication | none (report) | | each fault with a seed and steps | G-18, G-19, R-01 |
| 0G4 | Audit by pictures: every palette (water against grass in mono), the change of day, animals, equipment on the figure, fence joints, the board, hover, where "Standing", "Office", "Town mood" show, fast time and the player | none (report) | | each finding with a picture | G-4, G-5, G-8, G-12, G-17, G-21, G-23, G-25, G-26 |
| 0G5 | Audit on a real window: the keyboard faults of the chat, full screen at 16:9, 16:10 and 21:9, the mouse | none (report) | | each fault confirmed or cleared | CF, G-9, G-12 |
| 0G6 | The catalogue of confirmed faults; every "not audited" in gameplay.md replaced; a short audit of the code and architecture of lane G; the graph of how systems depend on each other; the analysis of the generators; the baseline of speed (frame time at two sizes, days per second without a window) | gameplay.md | 0G2, 0G3, 0G4, 0G5 | no "not audited" left; numbers recorded | GD, R-01 |
| 0G7 | Comments in lane G crates that name removed documents | lane G (comments) | | none left | D-43 |

**Gate 0.** All three baselines recorded; the briefs carry no "not audited" or "not checked"; the build is green.

### Stage 1: Specifications and the chat's quick fixes

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 1L1 | Repair without nonsense, language part: unknown words are not merged; a usable reading is kept and the unknown extras dropped; the repair repeats what was understood | `english/mod.rs` (repair), `analyze.rs` (unknown spans) | 0L1 | corpus score not lower; "What is an up?" cannot occur | C-A2 |
| 1L2 | Social lines read and worded: thanks, apology, "how are you", "nice to meet you", compliments, agreement, "really?", "are you sure?", "say that again", "never mind", "and you?" | `analyze.rs` (`social`), `realize.rs` | 0L1 | each has a reading and a wording, tested | C-A3 |
| 1L3 | A line of several sentences is a sequence, an ambiguous sentence a choice: the two are told apart; the composer joins up to three clauses in one turn | `analyze.rs`, `english/mod.rs`, `realize.rs` | 1L1 | tests for both; old callers unchanged | C-A5, LI-2 |
| 1L4 | MCL legend, coordinator: the final list of acts with what each asserts, asks or commits; certainty and source | lingua.md section 7 | | list complete; every act of overmind.md section 3 placed | LS-1, O-3 |
| 1L5 | MCL, coordinator: the role set; the one inventory of concepts from 0L4, each with the roles it takes and needs and its class | lingua.md | 0L4 | every present concept and verb has a row | LS-1, O-2 |
| 1L6 | MCL, coordinator: attributes (time, aspect, polarity, modality) and operators (not, and, or, three kinds of if, because, so that, before, after, while, says, believes, knows, wants, asks) | lingua.md | | each with a worked line | LS-1, O-2 |
| 1L7 | MCL, coordinator: entities and references: a record of the context, a world id, a description, speaker and addressee; the ladder of knowing less for each | lingua.md | | ladders written for every kind | LS-1, O-9 |
| 1L8 | MCL, coordinator: the context's kinds of record and the answer's operations, with `say` and manner; the fifteen present operations placed | lingua.md | 1S1 | every present operation and input of a mind has a place | LS-1, D-28 |
| 1L9 | MCL, coordinator: the one-line text form as a grammar, the byte form, the canonical order, validity, the bound on size, the legend's version | lingua.md | 1L4, 1L5, 1L6, 1L7 | grammar complete | LS-1 |
| 1L10 | Worked examples by hand: 60 corpus lines in MCL, among them the 24 grammar lines, and 20 answers of a villager with their context | lingua.md (annex) | 1L9, 0L1 | every example is valid by the grammar of 1L9 | LS-1 |
| 1L11 | The clause plan of English specified: its types, the operators of the verb group and their constraints, the constructions for stages 4 and 5, the trait of a language module | lingua.md section 8 | 0L5 | every construction of 0L5 assigned to a packet of stage 4, 5 or 6 | LS-4, LI-8 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 1S1 | Specified: what a mind is given today for each kind of decision (weighing, reply, self-started line) and what it returns, as the record kinds and operations for 1L8 | overmind.md | | every input and output listed with its place in the code | O-13, D-28 |
| 1S2 | Specified: feelings in speech: for each feeling, tension and part of a relation, what it does to revealing, concealing, refusing, lying, approaching, and to manner; what is recorded | overmind.md section 7 | | a table with no empty cell | D-41, O-7 |
| 1S3 | Specified: the leader and the town's state: the leader's picture, powers, the protocol of an order, the fields of a task; the terms of the two rewards; the eight needs and sixteen traits | overmind.md sections 6, 11, 12, 15 | | each power and field named | O-6, O-11, O-12, O-15 |
| 1S4 | An open line is answered: the keeper in their own place answers any understood question, request or offer; else the last partner of ten minutes; else the nearest listener faced; a counter does not hide the keeper. Exposes read-only whether a reply is pending | `town/src/speech.rs` (answerer choice) | 0S2 | the seven trade lines at the counter are answered | C-A1 |
| 1S5 | Repair, town part: the gate uses the new repair; after the quota a varied short line and not silence | `town/src/speech.rs` (repair gate) | 1L1 | no silence without a reason in the baseline | C-A2 |
| 1S6 | Social replies: "how are you" answered from the person's needs and mood; thanks and apology answered rightly | `town/src/reply.rs` (social arm) | 1L2 | each social line of 1L2 gets its reply | C-A3 |
| 1S7 | An understood statement gets a reaction: an acknowledgement and, where the world offers one, a next step | `town/src/reply.rs` (statement arm) | 1S6 | the 22 read and unanswered lines are answered | C-A4 |
| 1S8 | One turn answers every sentence of the line, up to three | `reply.rs` (`respond`), `speech.rs` (`engage`) | 1L3 | a greeting with two questions gets three parts | C-A5 |
| 1S9 | The villager stores the name the player gives and uses it | `know` (a claim about the player), `reply.rs` | 1S4 | the name comes back in a later line | C-A6 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 1G1 | The stream: no "Saw" lines; replies to the player in normal ink; whisper and call marked; strangers told apart by the end of their description. D | `side/chat.rs`, `pane/src/widgets.rs`, `bubbles.rs` (`project`) | | pictures | C-I1, CF |
| 1G2 | The open chat is as high as its lines, at most 35 percent; the draft wraps. D | `side/mod.rs`, `screen.rs`, `side/say.rs` (draw) | | pictures at both sizes | C-I2, CF |
| 1G3 | Keyboard: no stray "t"; AltGr letters are letters; Shift does not change Enter; Tab keeps the draft; Backspace and arrows repeat; Up recalls; a pasted line break is a space | `platform-win32`, `app-game/src/main.rs` (events), `side/say.rs` (keys) | 0G5 | each fault of 0G5 has a test or a probe check | C-I5, CF |
| 1G4 | The head shows who will hear the line and follows a typed name; the focus card shows the person talked to; one rule of reach in place of three | `side/say.rs` (`head_text`), `focus.rs`, `side/slash.rs` | 1G1 | pictures; one constant of reach | C-I3, CF, G-14 |
| 1G5 | A pending reply shows as dots over the villager; a bubble stays by its length, is capped in height, avoids other bubbles and hint cards. D | `bubbles.rs`, `hints.rs` | 1S4, 1G4 | pictures with three bubbles and a card | C-I4, G-16 |
| 1G6 | The player learns a name a villager says in their hearing | `bubbles.rs` (`project_speech`), `known.rs` | 1G1 | probe: the stranger becomes named | C-A6, G-14 |
| 1G7 | Three layouts as pictures at both sizes: a full-screen world with a minimal HUD; a world with an optional right side; a world with temporary overlays; compared for legibility, ergonomics and space | `docs/ui-baseline` (pictures), gameplay.md | | the owner can choose from them | G-10, GD |
| 1G8 | Acceptance criteria for every step R-01 to R-17, the strategy of automatic tests, the plan of modules | gameplay.md | 0G6 | each step has criteria that a probe or test can check | GD |

**Gate 1.** Adequate replies 35 percent or more; the owner accepts the MCL specification (OD6) and chooses a layout (OD5); baseline pictures retaken once.

### Stage 2: MCL exists, feelings on, the world holds

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 2L1 | MCL types: the table of nodes, ids, the bound on size; the legend's enums and version | `lingua/src/mcl/` | 1L9 | every type of the specification exists | LS-2 |
| 2L2 | Canonical order, equality, ordering, hashing | `mcl/` | 2L1 | the same meaning built two ways is equal | LS-2 |
| 2L3 | The text form: spelling and parsing, total; names through `Names` | `mcl/` | 2L1 | every example of 1L10 parses and spells back | LS-2 |
| 2L4 | The byte form with the legend's version | `mcl/` | 2L1 | round trip over generated messages | LS-2, O-2 |
| 2L5 | Validity by signature; the part marked "not understood" with its span | `mcl/` | 2L1 | invalid messages of a test list are refused with a reason | LS-2 |
| 2L6 | Knowing less: the ladders; covers, merge and contradicts over MCL | `mcl/` | 2L2 | the frame's tests of blur, merge and contradiction pass on MCL | LS-2, O-8 |
| 2L7 | The context and the answer: records, references by id, the snapshot's fingerprint; the operations with `say` and manner | `mcl/` | 2L1, 1L8 | a context reordered gives the same fingerprint of content and the same resolved answer | LS-2, D-28 |
| 2L8 | Frame to MCL and back | `mcl/`, `lingua/src/frame.rs` | 2L1 | every frame of the existing tests converts and returns | LS-2, D-45 |
| 2L9 | Adapters: a present reading into MCL; MCL into a present speech plan for what it can say, the rest reported as lost | `english/adapt.rs` | 2L7 | every corpus reading converts; losses listed | LS-7 |
| 2L10 | Property tests: text and bytes round trips; no change under reordered records; the examples of 1L10 | `mcl/` (tests) | 2L3, 2L4, 2L7 | all pass on 10,000 generated messages | LI-11 |
| 2L11 | Casual forms read as their full forms: lower-case "i" and names, missing apostrophes, missing final punctuation, "gonna", "wanna", "'d", "'s" | `english/token.rs` | 1L1 | the casual lines of the corpus read | C-L1 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 2S1 | The feelings model on by default in the game and without a window; the switch to turn it off stays; fixtures re-recorded | `app-game/src/main.rs` (one default), `app-headless`, `town` | 0S3 | the town's health on 5 seeds is no worse than in 0S3 | D-41, O-7 |
| 2S2 | The fuller relation (respect, resentment, obligation, reliability) feeds willingness to talk, patience and interruption on the present speech path | `overmind/src/affect.rs`, `town/src/reply.rs` | 2S1 | the speech log shows the difference between two pairs | O-10, D-41 |
| 2S3 | Refusal and curtness from feelings in the present reply rules: a resentful or suspicious person declines or answers shortly | `town/src/reply.rs` | 2S2, 1S2 | probe: the same question to two people in two moods | D-41 |
| 2S4 | Admission wired into speech: a person asserts only what their knowledge supports, or a deception that is recorded as one; the audit goes to the chronicle | `town/src/admit.rs`, `speech.rs` | | no assertion without support in a 30-day run; deceptions counted | D-41, O-3, O-9 |
| 2S5 | Feelings and tension weigh which self-started lines are chosen and when | `town/src/motive.rs` | 2S1 | the count and kind of started lines differ by mood in the log | D-41 |
| 2S6 | The relation gains fear, hostility, dependency, shared events and the last meeting, with decay | `overmind/src/affect.rs` | 2S2 | each part moves on its events in a test | O-10 |
| 2S7 | Bread does not stop. Cause found on 2026-12-15: the carpenter saws every piece of wood into planks that nothing uses (seed 1: 402 planks made, none used, in 100 days), so the bakery has no wood for its oven; and wood comes in at 256 in the first 30 days but only 32 in the next 70. Repair: saw only while planks are wanted (a stock below a cap, or a project asking), keep wood for the oven first, and find why gathering wood dwindles; a test over 100 days | `town` (living, ledger, shift) | 0S4 | on seeds 1 to 3 loaves are baked and eaten every week of 100 days | E-12, O-17 |
| 2S8 | A shortage is felt: hunger and missing goods raise need and tension, change what people say (complaints, requests) and what they do (seek food, trade) | `town/src/drive.rs`, `motive.rs`, `sim` | 2S7 | with `--without food` talk, mood and requests differ from the control | E-07, O-5 |
| 2S9 | The town feeds itself. Found on 2026-12-15 (packet 2S8): with nothing missing, about 25 of 30 people stand at hunger 60 or more from day 6. Hunger rises 25 a day and a meal takes 50, so 30 people need 15 meals a day; the cook bakes once a day (3 loaves), and the harvests bring about 3.6 grain a day where 10 are needed. Repair: the cook bakes and stews while there is demand and stock, bounded; harvests and fields sized to the households; meals at home from the family's stores | `town/src/living.rs`, `town/src/ledger.rs` (recipes only) | 2S7, 2S8 | over 30 and 100 days on seeds 1 to 5 fewer than one person in ten is hungry on a median day; the ledger balances; quarrels are measured again against 0S3 | E-12, O-5 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 2G1 | One definition per object for its picture, its collision and its navigation | `world`, `app-game/src/room.rs`, `sim` (movement) | 0G6 | the same test answers for the player, the pointer, the probe and villagers | G-7, R-02 |
| 2G2 | Every collision and door fault of the catalogue repaired, each with a test on its seed | `world`, `app-game` | 2G1 | the catalogue's section is empty | G-7, R-02 |
| 2G3 | Roofs hide figures; layers; a decoration blocks or does not by its definition | `app-game/src/view.rs`, `art` | 2G1 | pictures and probe | G-7 |
| 2G4 | Fences: gates, ends, T-joints, crossings, posts, broken parts; the same neighbour rule for roads, walls, rivers and shores | `art`, `genesis`, `world` | 2G1 | a sheet of every joint; gates open | G-8, R-02 |
| 2G5 | The town as a place that functions: districts, a public space, farms, services, nature; every building has an entrance, a road and room to use | `genesis` | 2G1 | tests on 50 seeds | G-6 |
| 2G6 | The mouse on every element: hover; right click opens the actions of any object; running; an action offered is an action that works | `app-game/src/pointer.rs`, `hints.rs`, `pane` | 0G6 | the test "no shown key does nothing" extended to the mouse | G-12, R-03 |
| 2G7 | Context marks in a cycle: hidden, available, hovered, selected, executing, done or failed; fade and pulse; cursor change; dimming of what is unavailable | `app-game/src/hints.rs`, `view.rs` | 2G6 | pictures of each state | G-13 |
| 2G8 | Seed suite, first part: over 50 seeds, unreachable buildings and doors, objects inside objects, people outside reachable ground, broken fences and roads, stuck navigation; a failure prints its seed and a minimal scenario | `genesis` (tests), `app-headless` | 2G5 | the suite runs in the gate | G-27 |

**Gate 2.** MCL round trips pass; the feelings model is on and the town is healthy; no fault of collision or door remains.

### Stage 3: One representation

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 3L1 | One inventory of concepts in the core; the English lexicon maps its words onto it | `mcl/`, `english/lexicon.rs` | 2L1, 1L5 | no concept is defined in the English module. = | LS-3 |
| 3L2 | One set of acts in the core; the English acts map onto it | `mcl/`, `english/mod.rs` | 2L1, 1L4 | = | LS-3 |
| 3L3 | The frame's users inside `lingua` moved to MCL; what `world` re-exports becomes MCL | `lingua`, `world/src/lib.rs` (the export) | 2L8 | = | LS-3, D-45 |
| 3L4 | Word forms by rule, both ways: regular plural, past, participle, "-ing", third person, comparative and superlative; about 180 irregular verbs and 40 irregular nouns; a word read is a lemma with features, several candidates where the form is ambiguous | `english/morph.rs`, `lexicon.rs` | | written forms correct on the lexicon at 99.5 percent or more; tense, aspect and number kept by the reader | C-L2, LI-2, LS-4 |
| 3L5 | A concept for everything the town models and does not yet name: every kind of thing, place and trade, parts of the day, seasons, needs, feelings, about forty qualities before a noun and after "is" | `mcl/`, `english/lexicon.rs` | 3L1 | every kind code of 0L4 has a word | C-L3 |
| 3L6 | Valency: for about 250 verbs the complements they take and their particles; classes of verbs that share the constructions they allow | `english/frames.rs` | 3L4 | "give" has four patterns from one entry | C-L6, LI-2 |
| 3L7 | The lexicon's entry: lemma, category, paradigm, exceptions, class, valency, register, level | `english/lexicon.rs` | 3L4, 3L6 | every entry valid by a test | LI-2 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 3S1 | `know` on MCL: beliefs, episodes, telling, witnessing, contradiction | `know` | 2L8, 2L6 | = | D-45, LS-3 |
| 3S2 | `overmind` on MCL: operations, rules, the record, the society | `overmind` | 2L8 | = | D-45 |
| 3S3 | `talk`, `phrase` and `chronicle` on MCL; the chronicle's lines stay the same text | `talk`, `phrase`, `chronicle`, `app-trace` | 2L8 | = | D-45 |
| 3S4 | `town` on MCL: the board, recall, reports, the living world | `town` | 3S1, 3S2 | = | D-45 |
| 3S5 | A state is an MCL fact: a state key with its value becomes "has"; the claim passed beside a plan is read from the message (2026-12-15: done in two halves: `know::state::to_message` and `from_message`; then `Candidate.claim` replaced by `Candidate.message`, the state as an MCL message, which admission reads through `from_message`. The criterion "the side-passed claim is gone" is met only in part: the state still travels beside the plan, now as a message, because the plan's own message names the speaker and a concept, not the place or the kind of stock the state key needs; reading it from the plan's message is 4L11's, when the composer's messages carry them. Found: a mutter's "I need wheat" is claimed against the work place's key, so its plan and its claim differ by construction) | `know/src/state.rs`, `town/src/admit.rs` | 3S1 | = ; the side-passed claim is gone | LI-4 |
| 3S6 | The context builder: for one decision of one person the numbered records (self, facing, near, recalled, heard, open offers and promises, needs and feelings) with a fingerprint | `town/src/context.rs` | 2L7, 1S1 | reordering the records changes no decision on 5 seeds | LS-7, D-28 |
| 3S7 | The answer: a reply and a self-started line return operations with `say` in MCL, worded through the adapter | `town/src/reply.rs`, `motive.rs`, `overmind/src/op.rs` | 3S6, 2L9 | = for what was said before | LS-7, D-28 |
| 3S8 | What is heard is kept: the reader's output, through the adapter, enters the listener's memory as MCL with its source and sureness; an understood statement is remembered | `town/src/speech.rs`, `know` | 3S1, 2L9 | probe: a fact told to a villager comes back when asked | LS-7, O-9 |
| 3S9 | The record of a speech decision: the context's fingerprint and the answer in the chronicle; recording and verifying a run cover speech (found by 3S2p, 2026-12-15: 133 of 1,322 records of a pinned run do not replay, all the speaker's own react record: `overmind/src/society.rs` about line 424 builds it with an empty earshot, from line 352, while `reading.heard_by` counts the listener's, and `replay.rs` about line 150 refuses it) | `chronicle`, `town`, `app-headless` | 3S7 | a recorded run verifies; one speech decision can be replayed | D-41, O-13 |
| 3S10 | One purse. Today a person has two: the society's holdings (`soc.goods`, what the player sees and trades through the window and the operations of `overmind`) and the living world's ledger (wages, meals, sales of things); neither moves the other, so a purchase in the window leaves the ledger's purse as it was (audit I1, found 2026-12-15). The ledger becomes the one account and the society's coins are read from it | `town/src/lib.rs`, `town/src/ledger.rs`, `overmind/src/apply.rs` | 3S2 | a purchase, a wage and a meal each move one purse; the ledger balances on 5 seeds over 30 days | G-19, E-12 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 3G1 | `app-game` on MCL: what the player knows, the journal, the board's windows, bubbles, the older demo | `app-game` | 2L8 | = ; pictures unchanged | D-45 |
| 3G2 | Item operations validated in one place: drop, place, give, store, equip, use, consume; range, receiver, state | `world/src/things.rs`, `app-game/src/game.rs` | 0G6 | the catalogue's item faults are closed | G-19, R-04 |
| 3G3 | Nothing lost, nothing doubled: 30 days on 5 seeds with a scripted player doing every operation, checked against the ledger; the five disagreements of `check` and `apply` that 3G2's step C found (gameplay.md 9) are closed | `app-headless` (script), tests | 3G2 | the totals balance | G-19, G-27 |
| 3G4 | The book: an equipment page; every item with a name, an icon, a category and a use | `app-game/src/book.rs`, `side` | | pictures at both sizes | G-11, R-07 |
| 3G5 | The inventory by mouse: click, drag, equip, use, drop; the figure's preview changes at once | `app-game/src/side`, `pane`, `art` | 3G4, 3G2 | probe and pictures | G-11, G-4, R-07 |
| 3G6 | The starting coins and loaf have a purpose the game shows: a first purchase and a first gift | `app-game`, `genesis` | 3G2 | probe: both can be done in the first minutes | G-11 |
| 3G7 | The book's pages completed: character, requests, journal, people, a map | `app-game/src/book.rs`, `side` | 3G4 | each page reachable by key and mouse | G-11, R-07 |

**Gate 3.** Every digest unchanged by the packets marked =; the frame has no user left outside its conversion; nothing is lost in 30 days.

### Stage 4: The composer, and feelings in what is said

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 4L1 | The frame deleted (found by 3G1f, 2026-12-15: `know`'s `all_held` converts every belief at each call, so the chat model became about 80 times slower, 72 microseconds a call; a belief that stores its claim removes the conversion; found by the design of 3G1, 2026-12-15: the 13 uses of the frame in `app-headless`'s own files belong to no earlier packet and are moved here) | `lingua`, `world/src/lib.rs` (the export), `app-headless` | 3L3, 3S4, 3S3, 3G1 | the type does not exist | D-45 |
| 4L2 | The clause plan's types and the trait of a language module; determiners and pronoun codes live inside the English module | `lingua/src/plan/`, `english/` | 1L11 | the trait mentions only MCL, the plan and text | LS-4, LI-8 |
| 4L3 | The verb group from operators: modal, perfect, progressive, passive, negation, "do" where English needs it; which combinations are allowed | `english/verbgroup.rs` | 4L2, 3L4 | one verb gives the twelve forms of the brief and refuses the wrong ones | LS-4, LI-2 |
| 4L4 | The noun group: determiner, adjectives, noun, "of", possessive, number, quantity; the pronoun chosen from the context | `english/noungroup.rs` | 4L2, 3L5 | tests | LS-4 |
| 4L5 | The order of a clause: statement, yes-no and wh question, command; constraints as data in three strengths: required, preferred, by context | `english/order.rs` | 4L3, 4L4 | tests | LS-4, LI-1 |
| 4L6 | Words out: a clause plan to text through the forms of 3L4; punctuation, contractions | `english/compose.rs` | 4L5 | the corpus of 0L2 composes | LS-4 |
| 4L7 | Constructions as data, simple clauses: MCL to a clause plan for every act with one proposition | `english/constructions/` | 4L6, 3L6 | every act of the legend has a wording | LS-6, LI-1 |
| 4L8 | Constructions, joined and embedded: and, but, or; because; three kinds of if; when; "that" clauses; reported speech; relative clauses; lists; comparisons | `english/constructions/` | 4L7 | the worked answers of 1L10 compose | C-K8, LS-6 |
| 4L9 | Certainty, source and hedging in the wording; register; families of paraphrase in place of the twelve fixed phrasings | `english/constructions/` | 4L7 | the same message in four registers and five certainties | C-K9, LI-2 |
| 4L10 | Manner: brevity, dropped words, broken and cut-off sentences | `english/compose.rs` | 4L6 | the same message whole, short and broken; each still reads back | D-41 |
| 4L11 | The composer behind the adapter's interface for everything the town says; the old one behind a switch; the paired cases pass (measured by the design of 3S7, 2026-12-15, seeds 1 to 5 over 10 days: the adapter words from the message 1,724 of 3,542 self-started lines and 1,467 of 1,619 replies; the rest fall back to the old plan: quantities, determiners, `Want`, `Need` with an infinitive, named things such as "the two loaves"; 4L11 is done when none falls back) | `english/adapt.rs`, `english/mod.rs` | 4L8, 4L9, 4L10 | every line of a 30-day run composes; pairs of 0L2 pass | LS-4, LS-6 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 4S1 | The board shows more than six notices and gives each its category, date and whether it is new | `town/src/board.rs` | | a board of twelve in a test | G-17 |
| 4S2 | Answers from what the person knows: where a place or a person is, how to get there, whether it is far, where to sleep or eat, what this place is called, who runs it | `town/src/answers/place.rs`, `reply.rs` (dispatch) | 3S7 | the corpus lines on places | C-K1 |
| 4S3 | People and opinions: who someone is, whether they are known, what is thought of them; how much is told depends on trust in the asker | `town/src/answers/people.rs` | 3S7 | the same question at two levels of trust | C-K2 |
| 4S4 | Oneself: trade, home, family, how long in the town, how they are, what they are doing, what they like | `town/src/answers/own.rs` | 3S7 | the corpus lines on the person | C-K3 |
| 4S5 | Time, day, season and weather, as far as the world models them | `town/src/answers/time.rs` | 3S7, 3L5 | the corpus lines on time | C-K4 |
| 4S6 | News and work: what happened that was seen or heard, what is on the board, who needs help, what there is to do | `town/src/answers/news.rs` | 3S7, 3S8 | the corpus lines on news, none silent | C-K5 |
| 4S7 | Memory of the player: what the player claimed (name, origin, trade, needs, promises) is kept per person, recalled, and travels as hearsay; a villager asks an open question and reads the answer | `know`, `town/src/reply.rs`, `motive.rs` | 3S8, 1S9 | a claim made to one villager is heard back from another | C-K6 |
| 4S8 | Feelings shape what is said: reveal or conceal by trust, suspicion and the weight of the matter; refuse; exaggerate; lie, recorded by admission | `town/src/reply.rs`, `motive.rs`, `admit.rs` | 3S7, 2S4, 1S2 | paired runs: one changed feeling changes the content, as the table of 1S2 says | D-41, O-3, O-7 |
| 4S9 | Villagers start talk with the player: a greeting to a newcomer, a question from curiosity, a follow-up, a keeper's offer; weighed by feelings | `town/src/motive.rs` | 4S7, 2S5 | in a 10-minute probe play the player is approached | C-K7, D-41 |
| 4S10 | Manner chosen by the mind: register, brevity and brokenness from tension and feelings; wording varies with character and mood | `town/src/reply.rs`, `speech.rs`, `repertoire.rs` | 2L7, 1S2 | the same answer from a calm and a rattled person differs in manner only | D-41, C-K9, O-7 |
| 4S11 | Measured: the corpus in the game; network against rules with speech decisions | runs; overmind.md | 4S2, 4S3, 4S4, 4S5, 4S6, 3S9 | numbers recorded against the prediction | E-16 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 4G1 | Zoom in whole steps; the camera follows smoothly and leads in the direction of movement; at 16:10 and 21:9 the view is wider, not stretched | `app-game/src/view.rs`, `main.rs` | | pictures at three shapes of screen | G-9, R-05 |
| 4G2 | The interface scales apart from the world | `pane`, `app-game/src/screen.rs` | 4G1 | text stays readable at every zoom | G-2, G-9, R-05 |
| 4G3 | The layout the owner chose | `app-game/src/side`, `screen.rs` | 1G7 | pictures against the chosen mock-up | G-10, R-06 |
| 4G4 | Typography: sizes, spacing and hierarchy as a system; a second face if wanted; letters beyond ASCII, so that typed text draws | `present/src/font.rs`, `pane` | | a sheet of every size and glyph | G-22, CF, R-06 |
| 4G5 | Names the player understands: "Standing", "Office" and "Town mood" renamed or taken from view; reputation, trade, position, relations, condition and feeling kept apart; no internal name on screen | `app-game`, `pane` | 0G6 | a search of the screen texts finds none | G-26 |
| 4G6 | The board as its own screen: pinned papers; tabs for news and rumours, jobs, requests, market; author, date, category, a portrait; new notices marked; reading, noting and accepting told apart | `app-game/src/windows.rs`, `art` | 4S1 | pictures; probe for the three actions | G-17, R-13 |
| 4G7 | The chat's history scrolls; the speaker is marked with a portrait; an optional letter-by-letter effect that a key skips | `app-game/src/side/chat.rs`, `pane/src/chat.rs` | 1G2 | pictures | G-15, R-08 |

**Gate 4.** Adequate replies 55 percent or more; a rattled person visibly speaks otherwise than a calm one; the frame is gone.

### Stage 5: The reader, and the network decides

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 5L1 | Groups read from the composer's own tables: the noun group and the verb group, giving tense, aspect, voice, modality, negation | `english/chunk.rs` | 4L3, 4L4 | every verb group of 4L3 reads back | C-G1, LS-5 |
| 5L2 | Clause boundaries: and, but, or, so; because, if, unless, when, while, although, until, before, after, since; "that", "whether" and question-word clauses; relative clauses; tag questions; inversion | `english/segment.rs` | 5L1 | the grammar lines of the corpus are segmented | C-G2, LS-5 |
| 5L3 | Roles from valency, and every kind of question: how long, how far, how often, which, what time, what kind, whose | `english/roles.rs` | 5L2, 3L6 | tests per verb class and question | C-G3, LS-5 |
| 5L4 | Constructions recognised: a clause plan to MCL; an indirect request or question to its direct act; a conditional to its operator; reported speech to "says" with its source; a cleft to focus; hedges to certainty; politeness to manner | `english/constructions/`, `english/read.rs` | 5L3, 4L8 | each construction of 4L7 and 4L8 reads back | C-G4, LS-6 |
| 5L5 | Reference to the context: mentions become records; "And you?", "Why not?", "the cheaper one", "they", "we" resolve | `english/read.rs` | 5L4, 2L7 | the follow-up set of the corpus | C-G5, LS-6 |
| 5L6 | A line gives a sequence of messages; an ambiguity gives alternatives with what tells them apart; parts not understood keep their spans | `english/read.rs`, `mcl/` | 5L4 | "I saw the man with a telescope" gives two | LI-2, LS-5 |
| 5L7 | General vocabulary: about 3,000 lemmas with a part of speech, a class and the nearest concept, written class by class; a word known only by class never breaks a reading (measured by 3S8p, 2026-12-15: of 504 lines through `reading_to_mcl`, the chat baseline, the corpus and 40 sentences a player might tell, 243 give no reading, and only 11 of the 40 read plainly; "stole", "steal" and "attacked" have no concept; `golden/town-pin-heard.txt` is the table this packet improves) | `english/general.rs` | 3L7 | unknown tokens of the development corpus under 2 percent | C-L4 |
| 5L8 | Formulas: about 300 fixed expressions and discourse markers with what they do | `english/formula.rs` | 2L11 | each has a reading | C-L5 |
| 5L9 | The gate: everything the composer can say reads back as the same MCL, exhaustively to depth two and by sample beyond | `english/` (tests) | 5L5, 4L11 | all of it, with no exception list | D-45, LI-6, LI-11 |
| 5L10 | The new reader takes over when it scores higher on the development set and loses no cell of the coverage tests; the old one stays behind a switch | `english/mod.rs`, `adapt.rs` | 5L9, 5L7, 5L8 | score recorded; the switch works | C-G6, LS-5 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 5S1 | The network's inputs come from the context's records: counts, a summary of relations, the act heard, needs and feelings | `town/src/minds.rs`, `mind` | 3S6 | the old inputs are a subset; compare mode still runs | O-13, O-4 |
| 5S2 | The network decides, to the extent of OD2, among the answers the rules propose; the rules check and fall back; both choices recorded | `town/src/minds.rs`, `weigh.rs` | 5S1, 0S3 | a 30-day run on 5 seeds is healthy; differences counted | D-41, O-13, O-18.4 |
| 5S3 | Heads for speech: whether, when, to whom, which act, and which record to speak of, as a pointer over the context | `mind`, `town/src/minds.rs` | 5S1, 3S7 | choices are record ids; a reordered context gives the same choice | O-13, LI-6 |
| 5S4 | Learning in play on by default if 0S3 and 5S2 show no harm; otherwise off, with the reason written | `app-game/src/main.rs` (one default), `town` | 5S2 | decision recorded with its numbers | O-5, O-13 |
| 5S5 | Character: the eleven further traits, drawn from the seed and used in weighing | `world` (temperament), `genesis`, `town/src/weigh.rs` | 1S3 | two people in the same situation choose differently by trait, in a test per trait | O-6 |
| 5S6 | Neuroticism in full: an unclear event is read worse; confirmation is sought; rates of growth and recovery of stress | `sim`, `town` | 5S5 | the boar example of the brief gives the five reactions | O-6, D-14 |
| 5S7 | Needs extended to the eight of the brief, with physiology | `town/src/drive.rs`, `sim` | 1S3 | each need moves and is acted on | O-5, O-17 |
| 5S8 | Memory: a count of recalls, an emotional weight, fading by importance and feeling, a fact kept after its source is forgotten; 256 episodes a person | `know` | 3S1 | a rumour without a source arises in a 30-day run | O-8 |
| 5S9 | Belief about belief to any depth the operators allow; attention and working memory as limits on what enters a context | `know`, `town/src/context.rs` | 3S6 | "A believes B believes X" is held and used in a test | O-9, O-5 |
| 5S10 | Network against rules again: behaviour, adaptation, speed | runs; overmind.md | 5S2, 5S3 | reported against 0S3 | E-16 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 5G1 | The asset engine's hierarchy completed: lighting, particles and interface assets as categories; shared style, variants, levels of detail | `art` | | each category has a sheet | G-3, R-09 |
| 5G2 | Cache and atlases; a test of determinism per category; export of sheets | `art`, `present` | 5G1 | the same seed gives the same bytes | G-3 |
| 5G3 | An asset studio: a program that shows any asset by seed and parameters | `art` (a program) | 5G1 | it runs and writes a picture | G-3 |
| 5G4 | The figure's layers completed: skin, face, hair, clothing, armour, headwear, accessories, what is held, the state of animation; a change of equipment shows at once; portraits from the same parameters | `art` | | a sheet of 32 people with their portraits | G-4, R-10 |
| 5G5 | A 64-pixel variant, and timings of 16, 24, 32, 48 and 64; the choice of size recorded | `art`, `docs/art-study` | 5G2 | the comparison has pictures and times | G-2, GD |
| 5G6 | Reference sheets regenerated; the note of the art study brought up to date | `docs/art-study` | 5G4, 5G5 | every sheet matches the current generator; the note names the chosen size | G-2 |

**Gate 5.** Everything composed reads back; the grammar lines of the corpus are read; the network's choices are recorded beside the rules'.

### Stage 6: The whole path, governance, movement

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 6L1 | B2 constructions, both ways: mixed conditionals, modal deduction and criticism, reported speech in full, embedded questions, indirect requests, reduced relatives, concession, discourse markers | `english/constructions/` | 5L10 | their rows of 0L5 marked read and written | LI-10, LS-8 |
| 6L2 | C1 constructions, both ways: inversion, clefts, participial clauses, hedging, the subjunctive, ellipsis, nominalisation, complex modality | `english/constructions/` | 6L1 | their rows of 0L5 marked | LI-10, LS-8 |
| 6L3 | A language profile per person: levels of understanding and of speaking, sizes of vocabulary, accuracy, wordiness, depth of embedding; the composer and the reader keep to it | `mcl/` (profile), `english/` | 6L1 | one message at six levels, as a fixture | LI-2, LS-8 |
| 6L4 | Errors by profile: a dropped article, agreement, tense, an irregular form made regular, a preposition | `english/compose.rs` | 6L3 | each error appears at its rate and never above the profile's level | LI-2, LS-8 |
| 6L5 | The adapters, the old reader, the old composer and their types removed | `lingua` | 6S1 | they do not exist | D-45, LS-7 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 6S1 | Every speech path emits `say` in MCL and stores what is heard as MCL; the older talk and demo converted or retired by OD11 | `town`, `talk`, `phrase`, `voice` | 5L10 | no caller of the adapters | D-45, LS-7 |
| 6S2 | Acts handled by minds: order, permit, forbid, advise, complain, praise, comfort, confirm, deny, introduce, report, correct, explain, describe, announce, assign, delegate, cancel, suggest, recommend, doubt, verify, recall, retell | `town/src/reply.rs`, `motive.rs`, `answers/` | 6S1 | each has a reply and can be started, in a test | O-3 |
| 6S3 | The town's state, true and believed: food security, economic stability, public trust, felt safety, cohesion, known threats, public needs; the leader's picture built only from what reaches them | `overmind/src/town.rs`, `town` | 1S3 | a hidden shortage is absent from the leader's picture | O-10, O-1 |
| 6S4 | Collective belief and the town's memory as a thing of its own, apart from the chronicle and the board | `overmind`, `know` | 6S3 | the town can hold something false | O-10, O-9 |
| 6S5 | The leader: an ordinary mind with other information and other actions; notices and tasks with a cause, an author, a receiver, a budget, a deadline, consequences and a lapse | `overmind/src/standing.rs`, `town/src/project.rs`, `board.rs` | 6S3 | a task is published from a reported need and lapses when the cause is gone | O-11, O-12 |
| 6S6 | Orders through MCL: the receiver may accept, refuse, bargain, postpone or judge it impossible | `town` | 6S5, 6S2 | all five outcomes occur in a 30-day run | O-11 |
| 6S7 | The leader's economy: common stores by decision, hiring and organising work, taxes, repairs, local rules, reaction to shortage, warnings, delegation | `town`, `sim` | 6S5 | each power used at least once in 100 days on 5 seeds, through the ledger | O-11 |
| 6S8 | Tasks that arise: the general chain from any unmet need through reports to a task that the player or a villager takes; the world does not wait | `town/src/intent.rs`, `project.rs` | 6S5 | the woodcutter's chain of the brief happens from a removed person | O-12, D-13 |
| 6S9 | Groups and localities with their own mood and standing | `overmind/src/group.rs` | 6S3 | two groups of one town differ and persist | O-10, D-10 |
| 6S10 | One leader, a highly neurotic leader, a change of leader: the same seed gives different histories | runs; overmind.md | 6S7 | reported | E-02, E-04, E-13 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 6G1 | Animation tied to the real state: idle, walk, run, talk, listen, work, carry, chop | `art`, `app-game/src/view.rs` | 5G4 | a sheet of each; probe state matches the picture | G-5, R-11 |
| 6G2 | Animation: attack, defend, hit, stunned, sleep, death; animals | `art`, `app-game/src/beasts.rs` | 6G1 | a sheet of each | G-5, R-11 |
| 6G3 | Objects used through one mechanism of capabilities: tree (look, fell), bush, flowers, stone, door, chest, bed, chair, well, fire, table, fence, gate | `world` (capabilities), `app-game/src/game.rs` | 2G6 | each object offers and performs its actions by key and mouse | G-18, R-12 |
| 6G4 | Combat that can be read: start, target, attack, damage, end; marks of damage; the enemy's portrait; states named | `app-game`, `art` | 6G2 | a fight with the boar by probe and pictures | G-20, R-12 |
| 6G5 | Talk between villagers seen in the world: out of range, detected, partly heard, fully heard, ended; far off a dimmed bubble with moving dots | `app-game/src/bubbles.rs` | 1G5 | pictures at four distances | G-16 |

**Gate 6.** Adequate replies 80 percent or more; only the new language path exists; a task arises from a need and is taken.

### Stage 7: Proof and training

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 7L1 | The reserved set run once and reported as found: form read, unknown tokens, adequate replies | runs; lingua.md | 6L5 | the three numbers stated, met or not | C-Q1 |
| 7L2 | A sheet of 60 exchanges for the owner to grade from 1 to 5 | `docs/lingua-sheet.tsv` | 7L1 | the owner's grades recorded | C-Q1 |
| 7L3 | Ten long plays by probe, thirty lines each, several villagers, two seeds, read as text | `scripts` (probe files) | 6L5 | no nonsense; every silence has a reason the player can see | C-Q2 |
| 7L4 | The targets of lingua.md measured: written forms, known forms read, the round trip, the paired cases, coverage of the checklist by level, time per line | runs; lingua.md | 6L2 | the table filled | LI-11 |
| 7L5 | The experiment of rules against a small model written down before it is run: arms, measures, predictions, where the text comes from | lingua.md section 9 | 7L4 | the owner has settled OD7 and OD3 or the defaults are named | LI-9, LS-9 |
| 7L6 | A generator of training pairs: MCL and text from the composer with its variety; typed lines with their readings and repairs from the logs | `lingua` (a tool), `app-headless` | 7L5 | pairs written for 100 days on 5 seeds | LI-9 |
| 7L7 | Optional: a word one edit from a known word is read as it, and the reply shows the corrected word | `english/read.rs` | 7L1 | the score on a misspelt copy of the corpus | C-Q3 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 7S1 | Levels of cognitive detail by distance from the player; an important event wakes anyone; history stays continuous | `town`, `sim` | 5S2 | far people think less often and the 30-day outcome is within a stated margin | O-14 |
| 7S2 | The reward of a person: health, safety, needs met, goals reached, relations, less the cost of acting, weighted by character | `mind`, `town` | 5S7, 5S5 | computed per person per day in the chronicle | O-15 |
| 7S3 | The reward of the town: food, economic stability, safety, well-being, quality of information; kept apart from the person's | `overmind` | 6S3 | computed per day in the chronicle | O-15 |
| 7S4 | A trainer for the shared weights from the chronicles of many runs, within OD3; play stays on integers | a tool outside the core | 7S2, 7S3 | weights written from 100 runs; the same input gives the same weights | O-15, O-18.6 |
| 7S5 | Trained against untrained against rules | runs; overmind.md | 7S4 | reported with the two rewards | E-16 |
| 7S6 | The prototype town as a named setting: 32 people, 8 families, 10 trades, 16 buildings, 12 resources; the counts of acts and of physical actions set against the brief's 32 and 32, with the difference explained | `app-headless`, `town` | 7G6 | the setting runs 100 days; the table of overmind.md section 17 has no open cell | O-17 |
| 7S7 | Experiments run and reported: no leader, a rumour, false information, shortage, a lost person, no communication (a switch that turns talk off), limited memory, different characters, no player, a newcomer | runs; overmind.md | 7S6 | each with its measure | E-01, E-05, E-06, E-07, E-08, E-09, E-10, E-11, E-12, E-14 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 7G1 | Palettes: a test of contrast for any new palette; every terrain told apart without colour by texture, edge and moving water; a reference sheet | `present/src/palette.rs`, `art` | 0G6 | the test runs in the gate; the mono fault is closed | G-21, R-14 |
| 7G2 | Day and night continuous, tied to schedules and opening hours; the time shown in the world's own style | `present`, `app-game`, `sim` | | pictures every game hour | G-23, R-15 |
| 7G3 | Light: global by the time of day; local from windows, lamps, torches and fires; stopped by obstacles | `present`, `art`, `app-game/src/view.rs` | 7G2, 5G1 | pictures at dusk and night | G-24, R-15 |
| 7G4 | Shadows of buildings and trees that change length and direction | `art`, `app-game/src/view.rs` | 7G3 | pictures at four hours | G-24 |
| 7G5 | Speeds apart: simulation, world time, the player, villagers, animation, drawing; developer controls for each; a developer view of collisions, paths, points of interaction, ids, seed and timings; none of it in ordinary play | `app-game`, `sim` | 0G6 | each speed set alone by a key or option | G-25, R-16 |
| 7G6 | The generator's setting for the prototype town | `genesis` | 2G5 | the town of 7S6 generates on 50 seeds | O-17 |
| 7G7 | Faster where the baseline of 0G6 shows a cost | lane G | 7G3 | not slower than the baseline at either size | R-16, GD |
| 7G8 | Tasks on screen: those of 6S8 in the requests page and on the board; taking and declining | `app-game/src/book.rs`, `windows.rs` | 6S8, 4G6 | a task taken and finished by probe | G-11, G-17, O-12 |

**Gate 7.** The reserved set's three numbers stated; trained weights exist and are compared; the town is lit.

### Stage 8: Integration and options

**Lane L**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 8L1 | A small model in its first use by OD8: inference in our own integer code; every line it writes passes the reader's gate or the rules' wording is used | `lingua` (a module behind a switch) | 7L6, 7S4 | the game plays the same without it | LI-9, LS-9 |
| 8L2 | The experiment run and set against its predictions | runs; lingua.md | 8L1, 7L5 | reported | LI-9 |
| 8L3 | The model as the reader's helper: ranking of readings, an unseen wording mapped to the nearest MCL, its output held to MCL's grammar | `lingua` (behind a switch) | 8L1 | recorded cases; score on the reserved set with and without | C-Q4, LI-9 |
| 8L4 | Optional by OD9: a second language of a few dozen words with another word order and case, through the same engine | `lingua/src/second/` | 6L5 | it composes and reads its own sentences; the engine needed no change, or the changes are listed | LI-8, LS-10 |
| 8L5 | Optional: a text format for language modules and a tool that turns it into tables, outside the core | a tool | 8L4 | English rebuilt from the format gives the same tables | LI-8, LS-10 |
| 8L6 | Optional research, each on the owner's word: rules discovered from a corpus; a language invented for a town; lingua as a project of its own by OD10 | to be set | 8L5 | a written proposal per item | LI-1, LS-10 |

**Lane S**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 8S1 | A council in place of one leader | `overmind`, `town` | 6S7 | reported beside 6S10 | E-03 |
| 8S2 | Two towns: relations between communities, traders, news that crosses | `sim`, `town`, `overmind` | 8G5 | 100 days of two towns | E-15 |
| 8S3 | The final report of the experiments, E-01 to E-16, with the answer to whether the network earns its place | overmind.md | 7S5, 7S7, 8S1 | every experiment has a result or a reason for none | E-16, O-16 |
| 8S4 | The town for 100 days without a player on 10 seeds, as a regression | `app-headless` (test) | 6S8 | it runs in the gate | E-12, G-27 |
| 8S5 | The speed of minds: thinking rates at 32 and at 200 people against the brief's 1 to 5 a second | runs; overmind.md | 7S1 | measured | O-13, O-14 |

**Lane G**

| ID | Packet | Owns | Needs | Done when | Source |
|---|---|---|---|---|---|
| 8G1 | The seed suite completed by the brief's list: missing sprites, bad palettes, unreachable interactions, lost or doubled items, slower runs | tests, `app-headless` | 2G8, 3G3, 7G1 | every item of the list has a check | G-27, R-17 |
| 8G2 | Regression: reference pictures at both sizes retaken and each change explained; the audit of what the interface gives away run again | `docs/ui-baseline` | 7G4 | the check script passes | R-17, D-37, G-14 |
| 8G3 | Acceptance: the "when it is done" list of gameplay.md by a probe script and by the owner's play | `scripts` | 8G1 | each line of the list checked | R-17 |
| 8G4 | The release build with its size reported against the first target; the README brought up to date | `scripts`, README | 8G2 | size recorded | D-38 |
| 8G5 | Two towns in the generator and on the map | `genesis`, `world` | 7G6 | two towns generate with a road between | E-15 |

**Gate 8.** The seed suite and regression pass; the experiments are reported; the briefs' states say "built" or give the reason.

## 5. Coverage

Every item of the sources, and the packets that carry it.

### Gameplay brief

| Item | Packets |
|---|---|
| G-2 resolution and style | 0G6, 4G2, 5G5, 5G6 |
| G-3 asset engine | 5G1, 5G2, 5G3 |
| G-4 character generator | 0G4, 3G5, 5G4 |
| G-5 animation | 0G4, 6G1, 6G2 |
| G-6 a town that functions | 2G5 |
| G-7 collisions | 0G2, 2G1, 2G2, 2G3 |
| G-8 fences | 0G4, 2G4 |
| G-9 window and camera | 0G5, 4G1, 4G2 |
| G-10 interface layouts | 1G7, 4G3 |
| G-11 character menu | 3G4, 3G5, 3G6, 3G7, 7G8 |
| G-12 mouse | 0G4, 0G5, 2G6 |
| G-13 context marks | 2G7 |
| G-14 identification | 1G4, 1G6, 8G2 |
| G-15 dialogue | 4G7, 1G1, 1G2 |
| G-16 talk in the world | 1G5, 6G5 |
| G-17 board | 0G4, 4S1, 4G6, 7G8 |
| G-18 use of objects | 0G3, 6G3 |
| G-19 item operations | 0G3, 3G2, 3G3, 3S10 |
| G-20 combat | 6G4 |
| G-21 palettes | 0G4, 7G1 |
| G-22 typography | 4G4 |
| G-23 day and night | 0G4, 7G2 |
| G-24 light and shadow | 7G3, 7G4 |
| G-25 speeds and developer tools | 0G4, 7G5 |
| G-26 names | 0G4, 4G5 |
| G-27 tests over seeds | 2G8, 3G3, 8S4, 8G1 |
| GD deliverables before building | 0G6, 1G7, 1G8, 5G5, 7G7 |
| R-01 | 0G1, 0G2, 0G3, 0G6 |
| R-02 | 2G1, 2G2, 2G4 |
| R-03 | 2G6 |
| R-04 | 3G2 |
| R-05 | 4G1, 4G2 |
| R-06 | 4G3, 4G4 |
| R-07 | 3G4, 3G5, 3G7 |
| R-08 | 4G7 |
| R-09 | 5G1 |
| R-10 | 5G4 |
| R-11 | 6G1, 6G2 |
| R-12 | 6G3, 6G4 |
| R-13 | 4G6 |
| R-14 | 7G1 |
| R-15 | 7G2, 7G3 |
| R-16 | 7G5, 7G7 |
| R-17 | 8G1, 8G2, 8G3 |

### Overmind brief

| Item | Packets |
|---|---|
| O-1 three levels of intelligence | 5S2, 6S3 |
| O-2 MCL as notation | 1L5, 1L6, 2L4 |
| O-3 acts of communication | 1L4, 2S4, 4S8, 6S2 |
| O-4 one shared model | 5S1 |
| O-5 anatomy of a mind | 2S9, 5S4, 5S7, 5S9 |
| O-6 personality and neuroticism | 1S3, 5S5, 5S6 |
| O-7 feelings | 1S2, 2S1, 4S8, 4S10 |
| O-8 memory | 0S5, 2L6, 5S8 |
| O-9 knowledge, belief, reality | 1L7, 2S4, 3S8, 5S9, 6S4 |
| O-10 relations and the town as an organism | 2S2, 2S6, 6S3, 6S4, 6S9 |
| O-11 the leader | 1S3, 6S5, 6S6, 6S7 |
| O-12 tasks that arise | 0S5, 1S3, 6S5, 6S8, 7G8 |
| O-13 the network | 1S1, 3S9, 5S1, 5S2, 5S3, 5S4, 8S5 |
| O-14 levels of cognitive detail | 7S1, 8S5 |
| O-15 learning | 1S3, 7S2, 7S3, 7S4 |
| O-16 experiments as a whole | 8S3 |
| O-17 the prototype's parameters | 0S5, 5S7, 7S6, 7G6 |
| O-18 first steps | 0S3, 5S2, 7S4 |
| E-01 | 0S4, 7S7 |
| E-02 | 6S10 |
| E-03 | 8S1 |
| E-04 | 6S10 |
| E-05 | 0S4, 7S7 |
| E-06 | 0S4, 7S7 |
| E-07 | 2S8, 7S7 |
| E-08 | 0S4, 7S7 |
| E-09 | 7S7 |
| E-10 | 0S5, 7S7 |
| E-11 | 0S4, 7S7 |
| E-12 | 0S4, 2S7, 2S9, 3S10, 7S7, 8S4 |
| E-13 | 6S10 |
| E-14 | 7S7 |
| E-15 | 8S2, 8G5 |
| E-16 | 0S3, 4S11, 5S10, 7S5, 8S3 |

### Lingua brief

| Item | Packets |
|---|---|
| LI-1 the brief's ideas | 4L5, 4L7, 8L6 |
| LI-2 the parts and their state | 1L3, 3L4, 3L6, 3L7, 4L3, 4L9, 5L6, 6L3, 6L4 |
| LI-4 the review of representations | 0L3, 3S5 |
| LI-6 what MCL is here | 5L9, 5S3 |
| LI-7 MCL proposed | 0L4 |
| LI-8 two levels and a language as a module | 1L11, 4L2, 8L4, 8L5 |
| LI-9 rules or a small model | 7L5, 7L6, 8L1, 8L2, 8L3 |
| LI-10 order of work | 0L5, 6L1, 6L2 |
| LI-11 targets | 0L2, 2L10, 5L9, 7L4 |
| LS-1 MCL specified | 1L4, 1L5, 1L6, 1L7, 1L8, 1L9, 1L10 |
| LS-2 MCL in the core | 2L1, 2L2, 2L3, 2L4, 2L5, 2L6, 2L7, 2L8 |
| LS-3 the frame replaced, one inventory | 3L1, 3L2, 3L3, 3S1 |
| LS-4 the clause plan and a composer | 1L11, 3L4, 4L2, 4L3, 4L4, 4L5, 4L6, 4L11 |
| LS-5 the reader | 5L1, 5L2, 5L3, 5L6, 5L10 |
| LS-6 constructions and the gate | 4L7, 4L8, 4L11, 5L4, 5L5 |
| LS-7 the town on the three channels | 2L9, 3S6, 3S7, 3S8, 6S1, 6L5 |
| LS-8 levels | 0L5, 6L1, 6L2, 6L3, 6L4 |
| LS-9 the experiment | 7L5, 8L1 |
| LS-10 later options | 8L4, 8L5, 8L6 |

Sections 3, 5 and 13 of lingua.md describe and ask for nothing to be built. Its section 12, the questions for the owner, is section 2 here (OD3, OD6 to OD10). Of its section 14, the speed and size of a small model on this kind of processor are measured in 8L2.

The aim and the "when it is done" list of gameplay.md (sections 1 and 5) are checked in 8G3. The open questions of the foundation are section 2 here: a is OD2, b is OD3, d is OD4, e is OD5, f is OD1, g is OD6 to OD10; c (the look of the game or the minds first) is answered by the lanes, which carry both at once.

### Chat analysis

| Item | Packets |
|---|---|
| C-M1 | 0L1, 0S1 |
| C-M2 | 0S2 |
| C-A1 | 1S4 |
| C-A2 | 1L1, 1S5 |
| C-A3 | 1L2, 1S6 |
| C-A4 | 1S7 |
| C-A5 | 1L3, 1S8 |
| C-A6 | 1S9, 1G6 |
| C-I1 | 1G1 |
| C-I2 | 1G2 |
| C-I3 | 1G4 |
| C-I4 | 1G5 |
| C-I5 | 1G3 |
| C-L1 | 2L11 |
| C-L2 | 3L4 |
| C-L3 | 3L5 |
| C-L4 | 5L7 |
| C-L5 | 5L8 |
| C-L6 | 3L6 |
| C-G0, the contract | 1L11 |
| C-G1 | 5L1 |
| C-G2 | 5L2 |
| C-G3 | 5L3 |
| C-G4 | 5L4 |
| C-G5 | 5L5 |
| C-G6 | 5L10 |
| C-K1 | 4S2 |
| C-K2 | 4S3 |
| C-K3 | 4S4 |
| C-K4 | 4S5 |
| C-K5 | 4S6 |
| C-K6 | 4S7 |
| C-K7 | 4S9 |
| C-K8 | 4L8 |
| C-K9 | 4L9, 4S10 |
| C-Q1 | 7L1, 7L2 |
| C-Q2 | 7L3 |
| C-Q3 | 7L7 |
| C-Q4 | 8L3 |
| CF faults on screen and keyboard | 0G5, 1G1, 1G2, 1G3, 1G4, 4G4 |

### Decisions

| Item | Packets |
|---|---|
| D-41 minds that feel; feelings in content and form; the decision recorded | 1S2, 2S1, 2S2, 2S3, 2S4, 2S5, 3S9, 4S8, 4S9, 4S10, 4L10, 5S2 |
| D-42 the player types; B2/C1 | 0L1, 0L5, 6L1, 6L2, 7L1 |
| D-43 few documents that carry the state | 0L6, 0S6, 0G7 |
| D-44 lingua, in Rust, with an intermediate language | 1L9, 2L1 |
| D-45 MCL replaces the frame; text is the source of truth | 0L3, 2L8, 3L3, 3S1, 3S2, 3S3, 3S4, 3G1, 4L1, 5L9, 6S1, 6L5 |
| D-28 a decision as a list of operations | 1S1, 1L8, 2L7, 3S6, 3S7 |
| D-10, D-13, D-14, D-37, D-38 | 6S9, 6S8, 5S6, 8G2, 8G4 |

## 6a. Speeding up the work (wave W, 2026-12-15)

By 2026-12-15 about 60 of the 213 packets were done. A review of the session found where the time went: workers edited one working tree at once, so one worker's half-done edit broke another's tests and every result had to be checked in a clean copy and committed by cutting files; recorded hashes (`BASELINE` in `town/src/speech.rs`, `GOLDEN` in `town/src/minds.rs`, `GOLD` in `app-headless/src/probe.rs`, the world hashes of `genesis`, `docs/ui-baseline/digests*.csv`) moved with every change of speech or the economy, so two workers could not work there at once; reviews came after the commit; four packets carried the coordinator's own errors; measurements were made by hand; one test suite takes 87 seconds. The repairs, before stage 3 goes on:

| Id | Repair | Who | After | Done when |
|---|---|---|---|---|
| W0 | Tidy: commit and push what is finished; set aside the stopped 2G3 | coordinator | | tree clean, `main` pushed |
| W1 | A worktree and a branch per worker; the coordinator merges (AGENTS.md) | coordinator | W0 | one packet goes the whole way |
| W2 | Recorded hashes as text files, re-recorded by one command (`UPDATE_GOLDEN=1`) | worker | W0 | the workspace passes; one command re-records all |
| W3 | One gate, `scripts/gate.ps1`: `-Fast` (changed crates, under a minute), `-Full` (workspace), `-Measure` (5 seeds by 30 days, one table) | worker | W2, W8 | the same result for worker and coordinator |
| W4 | A review of the branch before the merge, by a fixed checklist | coordinator | W1, W3 | a packet merged after its review |
| W5 | A corpus bench for `lingua`, outside the game: the reports of reading, composing and reading back, as text in the repository | worker | | under 5 seconds; a change shows as a text difference |
| W6 | Packet templates per lane; a worker repairs an obvious error in its packet and names it | coordinator | W1, W3 | the packet skill updated |
| W7 | Lanes: L two or three at once; S and G merged in batches, hashes re-recorded once a batch | coordinator | W1, W2, W5 | written here |
| W8 | The slow suite: shortened, or run by `-Full` only | worker | | `-Fast` under a minute |
| W9 | The five faults of the 2S9 review (a closed home chest, the inn's till, stews, baking into the barrel, the host's first coins) | worker | W2 | nobody hungry; home bread eaten |
| W10 | A natural source of hostility and fear: quarrels and broken promises reach the relation; the store's clock set every hour | worker | W9 | feuding pairs in a plain run |
| W11 | 2G3 again, in a worktree | worker | W1 | as row 2G3 |
| W12 | Small: the hover card's capital, the dead `felt_food`, the probe's left-click rule taken from the pointer | worker | | done |

3S10 (one purse) follows W9. The plan goes on after W4, W6, W7 and W10.

**State of wave W (2026-12-15).** Done: W0, W1, W2 (`golden/` and the crate `golden`), W3 (`scripts/gate.ps1`: `-Fast`, `-Full` 146 s, `-Measure`), W4 and W6 (the skills `packet` and `review-branch`), W5 (`crates/lingua-bench`, reports in `docs/bench/`: read 56 of 120, composed 60 of 82, the same in content after reading back 3 of 60, mostly for lost tense), W8 (one test made 4 billion rows: the everyday run went from about 130 s to 16 s), W11. W7, the lanes from now on: lane L runs two or three workers at once, checked by the bench; lanes S and G merge in batches, and the coordinator re-records `golden/` once per batch and reads its difference; each merge is followed by `gate.ps1 -Full`. W12 (one left-click rule; `know` keeps relation rows sparse). W9: the home chest is eaten from (871 of 900 meals at home in 30 days, the counter's surplus as overmind.md section 16 means), the till is a day of meals, stews stack, the oven fires only with a place for the bread, wages are the day's takings read from the ledger since the last wages (the mark saved, living save version 2). W10: a heated talk is an insult to both speakers and a broken promise one to the promisee; resentment fades with a half-life of 30 days; curt answers rose from about 10 to 164 a seed in 30 days, all from willingness lowered by quarrels; hostile pairs stay rare (2 of 870 on one seed). The wave is finished. A cache copied from another checkout does not help a worktree (its paths differ), so workers build fresh.

**Test speed (2026-12-20, decision 309).** Five test binaries are 96 percent of a full run (app-headless, its `profile` test, town, lingua, app-game), and each lasts as long as its longest test: libtest gives one thread to a test, so seeds in a loop or a run done twice leave the other threads idle. Such tests run their jobs through `golden::par` (test code only). A test that stays long goes in a module `slow` or takes the name prefix `slow_`: `gate.ps1 -Fast` skips them and says how many, `-Full` runs everything; `-Times` writes the seconds of every test to one file and prints the slowest 15. Builds go to one standing folder per lane (`F:\Build\uknown-lingua\<lane>\cargo`), because a cold workspace build is 2.5 to 5 minutes. The measurements and the reasoning are in the evidence folder `test-speed-2026-12-20`.

**Second review of the pace (2026-12-15, at 99 of 212, about one percent an hour).** Measured, not guessed:
- *Ready work is not the limit.* About 40 packets have every dependency done; two or three workers ran at a time.
- *Builds are not the limit.* A worker's cold build is about 1.5 minutes (gate log, `D:\Temp\gate-times.csv`) of a 10 to 25 minute task; the full gate went from 83 to 29 seconds (test binaries side by side), `-Fast` likewise.
- *Rework is.* Three of the last six deliveries (3G5, 3S8, 3G7) went back once: wording, persons in a recalled sentence, a map that did not read. Each cost 7 to 25 minutes more. The packets named tests but not what the player would see or read.
- *Steps are.* The MCL packets ran as 9 to 12 one-step workers (3S1, 3S4, 3G1, now 4L1): each step pays a worker's start (reading the documents) and a coordinator's merge and record, for 0.47 percent at the end. 3S8c to e as one worker was the fastest packet of its kind.
- *Small models on integration are.* Haiku took 20 minutes and a repair on 3S8c to e; it was quick and right on pins, tables and documents.
- *Stopped sessions lose workers.* Two workers (3G7's repair, 4L1a) were stopped with their work uncommitted in their worktrees.

The rules that follow: (R1) a packet goes to one worker whole, its steps as commits, unless two steps can run at once in different files; (R2) every packet names what the player sees or reads when it works, as examples, and the worker pastes the real lines or looks at the pictures against them before reporting; (R3) a worker commits on its branch after every step, so a stop loses nothing, and a stopped worker's worktree is finished by the next; (R4) Haiku takes pins, tables, documents and audits, Sonnet takes integration; (R5) one worker per lane at least (L: `lingua`; S: `know`, `overmind`, `town`; G: `app-game`, `pane`), since the lanes own different files; (R6) the stage 1 packets marked "specified" are audited against their "done when" and closed where it is met.

**Audit of stage 1 (R6, 2026-12-15).** Each packet marked "specified" in section 6, and 1G7, checked against its "done when" in section 4 and the sections it names; counts by script where the criterion counts. The state table is not changed by this audit, and no missing content was written.
- 1L4: not met. The act list in lingua.md 7.4 has 37 acts (its text says 36; `Act` in `crates/lingua/src/mcl/mod.rs` also has 37). Of the 42 acts wanted in overmind.md section 3, 33 are placed; not placed: buy, sell, negotiate, complain, believe, lie, conceal, exaggerate; inform is not named.
- 1L5: met. `docs/mcl-legend.tsv` has 283 rows (legend version 2, lingua.md section 15 item 8; the 232 in 7.4 is version 1). All 204 variants of `Concept` (`crates/lingua/src/concepts.rs`) and all 20 of `Verb` (`crates/lingua/src/verb.rs`) have a row by name or join (Builder by Carpenter, Seek by Find and Look, Dwell by Live); every row has a class and a signature.
- 1L6: not met. Worked lines in 7.4 cover Not, And, Or, the three kinds of If, Because, SoThat, Before, Says, Believes and AsksWhether. Missing: After, While, Knows, Wants, AsksFor(role); the four attributes (time, aspect, polarity, modality) have no worked line in 7.4.
- 1L7: not met. Ladders exist for person, place, thing, time, amount, event and source. Missing: a ladder for animal descriptions (a class of 7.4; four animal rows in the legend); none is written for speaker or addressee.
- 1L8: not met. All 15 variants of `Op` (`crates/overmind/src/op.rs`) have a place in the answer table, and `say` carries manner. Inputs of overmind.md 13.1 with no record in the 7.4 context table: the person's own weight of each drive; the seeded roll; valence, arousal and control; the rules' willingness; the competence believed of the target; the society's state given to `rules`; the frame that prompted a weighing, unless `memory` is meant to hold it.
- 1L9: not met. The grammar in 7.4 uses undefined symbols: act, ent, certainty, source, concept, role, opname, num, day. Section 15's amendments (the names segment, the If.open and AsksFor.role spellings, the order of attributes) are not in it. The text form carries no legend version, which the 7.4 header requires. Size bounds (32 nodes, depth 6), canonical order, validity and the byte form are stated.
- 1L11: not met. The 228 rows of levels A1 to C2 in `languages/en/catalogue/` are assigned in 8.1 (31, 36, 49, 46, 39, 27). The file's other 53 rows, level FAM (act families such as greet/warm), are not assigned; 4L9 names "families of paraphrase" but maps no rows. The trait and the verb group are present.
- 1S1: not met. Section 13.1 gives four decisions with their code place, but no place for each input or output; "valence, arousal, control" and the 39 weighing features have none. Not checked: whether `town::request::weigh_taker` and `town::project::weigh_pledge` are minds' decisions that belong in 13.1.
- 1S2: not met. The table in overmind.md 7.1 has 51 blank cells of 120 (18 of its 20 rows). The relation parts familiarity, respect and reliability (7.4) have no row. The 16 feelings and the three parts of tension are covered.
- 1S3: met. Ten powers (post, task, hire, order, store, tax, repair, rule, warn, delegate), ten task fields, the terms of both rewards, eight needs and sixteen traits are named (sections 6, 11, 12, 15). "Organise work" and "react to shortage" from the wanted list of section 11 are not named as powers.
- 1G7: not met. No picture of any of the three layouts exists. `docs/ui-layout` holds pictures of the current screen; `docs/ui-baseline` holds split-layout pictures at 960x540 and 640x480, and the old full-screen set in `before/`, which its README says is no longer taken. The owner's choice is not recorded.
- 1G8: not met. Rows R01 to R17 each have an accepted-when line (gameplay.md section 7). R01 is a document check, not a probe or test, and "not audited" still stands in section 2, row 12 (line 53). R05 and R06 rest on pictures or the owner's judgement, R12 and R15 partly on pictures.

## 6. State

| Stage | Lane L | Lane S | Lane G | Gate |
|---|---|---|---|---|
| 0 | done: 0L1 to 0L6 | done: 0S1 to 0S6 | done: 0G1, 0G7; 0G5 written as the owner's check (gameplay.md 8); done: 0G2 to 0G4, 0G6 (catalogue: gameplay.md 9) | |
| 1 | done: 1L8 (seven record kinds added; the drives' pressure and `Vector.bias` are read but not in 13.1), 1L9 (every symbol of the grammar defined; the legend says `legend version 2`), 1L1 to 1L3, 1L10, 1L4, 1L6, 1L7, 1L11 (the audit's gaps written: 42 of 42 acts placed, the worked lines, the animal ladder, 53 of 53 FAM rows assigned), 1L5 (the legend: 283 rows, every concept and verb placed; audit R6) (mcl-examples.txt, lingua.md 15) | done: 1S1 (overmind.md 13.2: 71 inputs and outputs of weighing, reply, self-started line and rules, each at its file:function), 1S2 (the 7.1 table, 138 cells, none blank; what code lacks names 4S8 or 4S9; familiarity, respect and reliability rows; the manner cells broken, short and cut off have no code: `Said::of` fixes them, for 4L10's wiring), 1S3 (powers, task fields, rewards, needs and traits named; audit R6), 1S4 to 1S9 (organic speech only; the name is kept by the chat, not in `know`) | done: 1G8 (each of R-01 to R-17 has a check a probe or test can run; 33 tests and 2 probe scripts named "to write"; F11 and the frame time need a window); done: 1G1 to 1G6 (no real window yet: the owner's check; the head repeats the addressee before the draft, to tidy in 2G7); done: 1G7 (three layouts as pictures in docs/ui-layouts, `--layout side|full|overlay`, the key V folds the side; recommended: keep the side with V, offer full for small windows; the choice is OD5) | |
| 2 | done: 2L1 to 2L5, 2L10 (`lingua::mcl`: types, canonical form, text, bytes, validity, 10,000 generated round trips), 2L6 to 2L9 (ladders, compare, context, answer, frame conversion, English adapters), 2L11: lane L of stage 2 complete | done: 2S7 (bread), 2S1 (feelings on by default), 2S8 (a shortage is felt, partly: food-seeking falls when the inn is empty); 2S6 (fear, hostility, dependency, shared events, last meeting), 2S2 and 2S3 (the relation stored, saved and read by speech: willingness, patience, cutting in, refusal and curtness by grudge or heat; overmind.md 7.3; the town does not yet raise hostility on its own); 2S9 (the town feeds itself: nobody hungry on a median day; the inn's takings shared out daily stand in for wages until 3S10) | done: 2G1 (one rule of standing: `Game::standable`), 2G2 (faults W1 to W7, each with a test), I1 in part (the window and the state agree; the ledger is 3S10); 2G8 first part (six invariants over 50 seeds: doors, reachability, furniture, room spots, homes and work, determinism; all hold); 2G4 in part (`world::joint`, the one neighbour rule; `art::joint` draws fences, walls, roads, rivers and shores from it, `studio joints <kind>` writes every joint; fence gates closed and open and broken fences by seed in the studio; not in play: the world has no gate tile and the live fence still uses its own mask in app-game), 2G3 (layers by base; gameplay.md requirement 7), 2G6 and 2G7 (the mouse on every person, beast, door, board, stall, well, tree and piece of furniture: hover card, right-click menu with no dead rows on seeds 1 and 7, walk up and act; marks hidden, available, hovered, selected, executing, done, failed; the ring prompt clear of heads and bubbles) | |
| 3 | done: 3L1 (the inventory of concepts), 3L2 (acts), 3L4 (word forms), 3L5 (the inventory's tests; the legend at 283 concepts), 3L6 (frames and valency), 3L7 (entries and irregular forms), 3L3 (the builders of `world::social` give MCL messages and every caller in overmind, town and app-game uses them; `english::to_frame` deleted; the frame's own files and converters stay for 4L1, lingua.md 13.8): lane L of stage 3 complete | 3S1 (`know` on MCL, in 12 steps of lingua.md 13.1: a claim beside each belief, the view read and the message changed; the pins and the state hashes of five seeds unchanged after every step; the frame's names in shipped code 127 to 93, the rest for 4L1); 3S2 (`overmind` on MCL, nine steps of lingua.md 13.2, everything the same; the count of frame names rose 119 to 130 with the twins, to fall with 3S4, 3G1 and 4L1); 3S3 (`talk`, `phrase` and `chronicle` on MCL, eight steps of 13.3; the chronicle's lines the same text); 3S5 first half (a state as an MCL fact); 3S8 (what the player tells a villager is kept as a `Held`, persons resolved, and recalled from the listener's side: "I think you gave me the bread yesterday."; hearsay discounted once; the reader's coverage measured, for 5L7; past tense only for yesterday, which the realiser lacks); 4L1 in steps (4L1p; 4L1a: a claim's hash and token from the message, its order from its view, the state hashes re-recorded once, lingua.md 13.9 and the note after it; 4L1b: `know` stores `Held` and reads borrow, the five frame reads and `world::Belief` gone, tests reach the frame through `know::fx` until 4L1h; the chat model 24.5 microseconds a call, from 59 to 78; 4L1c: `Move.topic`, utterances and notices hold claims, `Move` lost `Copy`, a notice boxes its claim, `Talk::pushed` and the chronicle's sources take claims, the `_claim` twins gone, the frame's names 283 to 253 over the three crates, `Circle::hash_into` and town's `Notice` and conversation still hash the view until 4L1h, the private `Reading` record not built), 4G7 (the chat's history scrolls by wheel and PageUp/PageDown with marks for earlier and newer lines and keeps its place when scrolled up; a named speaker's line carries a 10-pixel portrait from the card's figure; `--typewriter`, off by default, one letter each two frames, any key completes; history is today's lines and one line for earlier days), 4L1d (overmind's `Op` fields, `Rumour` and `Situation.heard` hold claims, `Op` lost `Copy` and grew from 60 to 288 bytes with no slower run (0.99 of before); `overmind/src/spell.rs` spells from the message, equal to `spell_frame` on all 7,121 frames, 4,252 from the message alone; the frame's names in overmind 171 to 155), 5L7 (2,948 lemmas in 143 classes, read only for words the lexicon lacks; a word known only by its class is asked about, never committed to ("I disagree." -> "What do you mean, disagree?"), a capitalised word stays a name, a table noun before a lexicon noun stays unknown; the probe's plain lines read 11 to 19 of 40; the state hashes of seeds 1 and 5 moved, because a refusal to an overheard "I have to sleep" is no longer said: now seed 1 b0b3444cc4289768, 5 6dc02af4dc436b46), 7G5 (simulation, player, animation and drawing rates apart, defaults as before; under `--dev` keys 8 sim, 7 player, 6 animation, 5 drawing, 0 the developer view of collision boxes, person ids, the seed and frame timings; leftovers: the boxes are drawn over the F2 panel, two panels overlap at the top left, timings read 0 in shots, route dots faint; world time and villagers stay with the simulation; found by the gameplay catch-up and since repaired: F2 needs `--dev`, F4 speeds only the simulation), 5G1 (lighting, particles and interface as art categories beside the seven others, a shared style of palette indexes, one ink outline for figures and interface, dithered gradients; three or more variants by seed, two levels of detail; a sheet each; not drawn by the game yet), 2G5 in part (genesis/tests/town_function.rs: on seeds 1 to 50 every building has an entrance with room in front that reaches a road, the roads are connected, a square of 30 open tiles or more, farms outside the centre, the services, trees kept; all 50 pass, nothing to fix; districts are not tested), 4L1h done (the frame type deleted: `Frame`, `Verb`, `Ref`, `Where`, `When`, `Thing`, `Mode` and the frame's `Role` gone; `lingua::mcl::gist::Gist` reads a message; claims hash and write by their message's bytes, token version 2, version 1 and the `P1|` line refused; 13.1's count 0; the state hashes moved once; so 4L1 is done), 4S7 (what the player says is kept per listener, passed on as hearsay and said back: "I heard you are a farmer."; a villager who knows nothing asks one open question; left: "Ada said you need work." and name hearsay do not realise), the hunger fix (a hunger ask is remembered: once a day per person, believed-empty skipped, `note_unmet` when no one is open; a no-food run says 2.6 times fewer replies, still 2.4 times the control), 5L7 done (unknown tokens 104 to 13 per mille; 18 concepts, rows 299 to 316; left: happened, baked, bothering, burned, busier, call, charge, crowd, disagree), 7S6 done (day 0 of seeds 1 to 5: families 13 to 18 against 8, trades 11 to 13 against 10, buildings 18 to 23 against 16, resources 12 against 12; seed 1 at 30 days uses 8 of 16 speech-act kinds, 4 of 8 intents, 3 of 13 report acts, 0 of 15 ops; seeds 1 to 3 run 100 days, ledger ok, 0 hungry; section 17 has no open cell); 2G5 met (`genesis::districts`: centre, homes, services, farms, nature derived from the places and the map, `district_at`; over 50 seeds every plot has one, every kind present, the centre in one piece), 2G3 met (roof tests in `layer_tests.rs`, a table test of which decorations block), 2S8 met again (`app-headless/tests/shortage.rs`: with `--without food` against the control on seeds 1 and 2 over 30 days, talk at least 1.0 a day fewer, mood 0.5 lower, requests 150 per mille more; ignored for its 16 minutes in release; seeds 1 to 5 the same direction: talk 42.6 against 45.6, mood 33.8 against 34.8, requests 347 against 63 per mille; the shortage run says about five times as many replies, not profiled), 3G3 met (`Op::Store.at` names the place; `apply` refuses a store into a place that is not a store with `check`'s reason; the record is `14,from,item,n,at`, an old four-field record reads with no place and is refused), 2S9 done after a fix (the town starved of coins, not food: `pay_wages` paid the day's takings divided by 29 rounded down, 0 most days, so the host kept every coin, 690 of 706 by day 45 with 60 meals on the counter; now every coin of the takings is paid out, the remainder one coin each in turn; 100 days on seeds 1 to 5: 0 of 30 hungry on the median and the worst day; seed 1 days 51 to 60: 464 trades against 1; state hashes now 1 61ffd656e790a5d2, 2 f881e1d6daee0001, 3 fe6a645e0458b4ea, 4 c5430905477b03c9, 5 cac686cd27ce5362; why seed 5 kept its coins before is not explained), 4L8 done (A07.1: a denied knowing worded by its content, "I don't know where the smith is."; A08.1: `Who.name`, "My name is Tomas.", in the game still a gap until the town supplies names; 22 of 22), 5L7 vocabulary (unknown tokens 104 to 75 per mille; the rest needs MCL concepts: last, start, best, harvest, hungry, left, next, nice, talk, brother), 4L1h2 (`world::social`'s five builders take MCL concept names and `edit::Val`s; `Deed` holds a message, `Witnessed.took` claims; town no longer calls `overmind::doors`, which is built only under overmind's feature `fx`; `Claim::{denial, wished_by, done_by, question}`; know's tests build claims and pin their old oracles as goldens, know drops `fx`; hashes unchanged; left for h3: `Claim.view` and the hashes reading its bytes, `spell.rs`, `doors.rs`, `world::About for Frame`, frame sites in town, app-game's pin and stage files, phrase's `sentence.rs`, overmind's tests), 6G3 (`world::capabilities`: thirteen objects, one pure rule per action; fell with an axe through the ledger, doors by the place's hours, gate tiles that swing, chest and table through the handle, bed, chair, fire and well a sentence and a time cost; E and the right-click menu list them, a dimmed row says why not; probe `object`, `action`, `act NAME`; left: no bush or flower tile in the town, `Draw` at the well, chests not drawn, the generator lays no gate), the done-when audit of `docs/leftovers.md` (2026-12-15) reopens 2S8 (no test compares talk, mood and requests with the control), 4L8 (20 of 22 worked answers compose: A07.1 and A08.1 do not) and 5L7 (no count of unknown tokens exists); 6 more are met only in part, with work items there; 5L5 (`english/reference.rs`: mentions of people, things with prices and refusals become records in the conversation's context, newest first, filled from both sides; "And you?", "Why not?", "the cheaper one", "the other one", it, he, they and a bare "How much?" resolve; a tie keeps "Which one do you mean?"; the follow-up set 27 of 27 with a context; a sale takes the thing named among the open quotes; left: "Where is he?" in town), 2S9 measured (`docs/measures/2S9.md`: 0 of 30 hungry at 30 days on seeds 1 to 5, but about 29 of 30 at 100 days on seeds 1 to 3 and seed 4 collapsing on day 66: open, a fix is being found; quarrels 7.2 a day against 6.8 in 0S3; 2S8 met at 30 days, not at 100), 4G6 (the board is a cork screen of pinned papers, tabs News and rumours, Jobs, Requests, Market with counts; each paper shows category, day and author; new ones marked until read; Read (E), Note (J, to the journal) and Accept (T, after reading, on jobs and requests) told apart; probe state lines `board` and `paper`, `goto board`; jobs empty on seed 1 outside winter), 4L1h in parts (h1 in part: know, overmind, chronicle, talk and phrase name the frame in shipped code only in know's `claim.rs` and gated `fx`, overmind's `doors.rs`, `past.rs`, `rules.rs`, phrase's old `sentence.rs` and private `Reading`; `golden/talk-pin-script.txt`; the `fx` dev-dependency gone from chronicle, talk and phrase; left for h1: the tests of know and overmind, about 610 sites; h2: `world::social`'s builders still take `Verb`, `Ref`, `Thing`, `Deed.frame`, `Witnessed.took`, town's use of `overmind::doors`; h3: `Claim.view` and the hashes of circle and town that use the view's bytes, which move when it goes), the figure's shadow from the ground and art's expression layer, blink and breath (52 baseline pictures re-taken), 4L1g (`world::social` ships only the five message builders; the frame builders kept for tests in a `fx` feature, which 4L1h deletes; `overmind/past.rs` reads `Deed.frame` through `to_frame(&deed_message(..))`; `golden/world-pin-messages.txt`, 443 lines, pins the twins' text; left for 4L1h: `Frame` named in know, overmind, town, app-game, phrase, world, chronicle, talk and lingua, about 270 shipped and 530 in tests), 5L3d (lingua.md 15.10: `ALL` stays at 115, the old parser's gate understands any concept beyond it as `read.rs` did; remember, lose and like lines read; bench 61 to 64; a fault found: a statement about the speaker ("I lost my axe in the forest.", "I like this place.") is answered "Yes of course.", the acceptance of a request; a fix in reply is underway), 5L4 (`english/constructions/read/`: conditional, joined, reported, question, request, cleft, tag, hedge, polite, tense, wired through `read.rs` with 5L2's segments; the 15 joined messages of 4L7 and 4L8 read back, corpus 63 of 72, table rows 43 of 45; 12 of the audit's 36 lines; bench 64 to 74 of 120; `morph::analyse` cached per spelling, the bench 0.30 s against 0.11 before; the state hashes moved because `dress` keeps the paraphrases that read back and "Can you please ..." now does, so the pick among them shifted: now seed 1 cf71ebfa5e9b1f1b, 2 997074b933f72ce7, 3 f54586c392e67fd5, 4 48da29e7a421a53d, 5 8cc40b7ef7a50d24; a bare Accept with no price open is thanked), a statement acknowledged (composer plans "I am sorry to hear that.", "I am glad.", "I see."; a loss gets sympathy, a liking gladness, a fact "I see.", an unwilling listener a curt "I see."; never the Accept of a request; since then a wish to buy is priced ("The two loaves cost 3 coins."), what coins buy is told, a need for rest is pointed to the inn, a reported offer of help gets "What do you need?"; left: "What else do you sell?" has no reading, credit ("Can I pay you tomorrow?") has no rule), 5G4b (the game draws people, the card's picture and the chat's portraits with art's layered figure through the cache, `figures::person_of` from the world record, equipment shown at once, the tile footprint and feet kept; draw time the same; dropped: expression, breath and blink, which art has no layer for; the shadow is green on sand), 7G3 (lit windows lift the ground two tiles in front of them and hearth doors three, one palette step, dithered, stopped by walls, none from 06:00 to 18:00; the world has no lamps, torches or fires), 7G2 (light by the minute in fixed point, smooth from 05:00 to 08:00 and 17:00 to 20:00 with warmth at dawn and dusk; windows lit where people are awake at home, the inn lit in its open hours; the header names the part of the day beside the digits; 52 baseline pictures re-taken; left: lamps, torches and fires, the stall awnings at night), 7G3 (local light: a faint lift, one palette step at most, on the ground in front of lit windows and of the doors of lit buildings with a hearth, at dusk and night, dithered at its edge, stopped by walls, roofs, doors, trees and rocks; none from 06:00 to 18:00; the world has no lamps, torches or fires outside, so none are lit; state hashes unchanged; 2 of 52 baseline pictures differ, both 20:00), 5L3c (MCL gains `Talk` and `NoticeBoard`, 290 concepts; English `Happen`, `Arrive`, `Remember`, `Lose`; multi-word entries joined by the tokenizer ("notice board", "these days"), "board" alone a plank; "nearby" as near; `english/topics.rs`; 4S6's five news questions read and answered; "What is this place called?" -> "The place is X."; "Is there a shop nearby?" -> "The shop is a short walk."; bench 60 to 61; left: "interesting" has no quality; lines with arrive, remember and lose stay unread because the old parser knows only the 115 `ALL` concepts), 5L3b (MCL gains `Season`, `Family`, `Like` (the verb), `Distance`, `Duration`, 288 concepts, and the progressive `a:ong` as `Content.ongoing`; lingua.md 15.9; "What season is it?" -> "It is autumn."; "What are you doing?" -> "I am going to work."; "How far is the inn?" -> "It is near." up to 10 tiles, "It is a short walk." up to 30, else "It is far."; likes, kin and years in the town are not modelled, so "I won't say.", which sounds curt: when kin are modelled the answer comes from them; "called" and "nearby" not done), the vocabulary follow-up of docs/reader-gaps.md (only "hand" as help added; the other 21 word lines lack a concept, not a word: "happen", "talk", the board as a place to post, and the lexicon has no multi-word entries such as "notice board": the next lingua packet after 5L3b adds those concepts and multi-word entries), 4G4 (pane's type roles Title, Heading, Body defined once in `Role::spec`, the same pixels; 195 glyphs beyond ASCII: Latin-1, Latin Extended-A, quotes, dashes, ellipsis; any other character draws a box; typed letters stay in the chat; no second face (decision 24); app-game's 44 pane font calls use the roles, a scan test `no_literal_font_scale`; 43 canvas calls draw the old 8-pixel cell and stay, listed), 4S6 in part (`answers/news.rs`: news held, newest and most confident first, heard news as "I heard that ..."; who needs help; work and the board as read by the villager; "What's new in town?", "Does anyone need help?", "Who needs help?", "Is there work?" read and answered; not read yet: "news", "happened", "notice board", "a hand"; the composer has no "Nothing much." so the empty answer is "I don't know."; the teller's name is lost; only today's or yesterday's events can be told; boar, quarrel, attack and kill have no words in the legend), 4L1e (`lingua/src/mcl/edit.rs`: `event`, `with_role`, `without_role`, `ask_role`, `as_fact`, `as_not`, `wanted_by`, `as_asks_if`, 18,172 role edits and 8,130 mode edits equal the frame's; town's 14 builders build no frame; every stored frame field of town is a claim (`Intent`, `Choice`, `Weighing`, `Request`, `Note`, `Posted`, `Draft`, `Appeal`, `Dispute`, `Cause` boxed, `What`, `Act::Asked`, `Step.told`), none `Copy`; `know::Faded` holds claims; the frame forms and doors gone, `attack_frame` too; town's names 939 to 879; the worker's timing on a busy machine 1.04 to 1.11, about 250,000 claim clones a 30-day run; the coordinator's alternated pair over 8 runs 0.97, no slowdown), 4L1f (app-game's reads, claims, scribe, journal and app-headless's verify and stage hold claims; claims are built as MCL text pinned against the old builders; no shipped file of app-game or app-headless names the frame; names 623 to 431), 5L3 (`english/roles.rs` and `read.rs`: roles from valency and every question kind; "What time is it?", "What day is it?", "Is it winter?", "Will it rain?", "How is the weather?", "What do you think of X?", "Do you like X?", "What is X like?", "Which way is the well?" read and answered; not read for want of an MCL concept: season, progressive aspect ("What are you doing?"), the verb like, family, duration, distance; bench 57 to 59 of 120), 5G2 (an asset key with a total order, a cache, a shelf-packed atlas with its text index, `studio --atlas`; present left alone: no game code draws with art yet), the developer view repaired (clipped to the world under the panels, below the corner line, timings "-" in pictures; F2 needs `--dev`; F4 speeds only the simulation; no layer covers a portrait's eyes at any size, a test over 256 seeds), 5G3 (the asset studio, `cargo run -p art --example studio -- <category> <kind> [--seed N | --seeds A..B] [--lod all] [--night] [--param k=v]`, `--list` names everything; the smoke's fourth frame, cut at the top, since fixed: no particle frame touches its cell's edge), 5L2 (`english/segment.rs`: every cutting of a line into clauses, most likely first, with link, parent, verb group, subject, form and inversion; 24 of 24 grammar lines of the corpus, 7,760 composed lines segment back; relative clauses tested by hand, the composer writes none; not wired, 5L4 wires it; chunk lacks "rain", "spare", "gather", "mind" as verbs and refuses stative progressives), 5G4 in part (the art crate's figure in fixed layers, skin to held item, an `accessory` parameter, a change of equipment shows at once, the portrait from the same parameters, a sheet of 32; not wired: the game does not draw people with it yet; on the sheet a hood's shade covers the eyes in four portraits (seeds 5, 16, 22, 30): to fix when wired), 4S4 in part (`answers/own.rs`: trade, home, workplace from the world; kin, years in the town and likes not modelled, so "I won't say."; the reader cannot read "What are you doing?", "What do you like?", "Do you have a family?", "How long have you lived here?": waits for 5L3), 4S5 in part (`answers/time.rs`: the part of the day, whether it is late, the day; season named, weather not modelled: "I don't know."; the reader cannot read "What time is it?", "What day is it?", season and weather questions, so no corpus line answered yet: waits for 5L3), 3G6 (the first card names a purchase at the inn and a gift of the loaf; a person in reach offers "Give a loaf of bread"; "Thank you, I was hungry."; both written in the journal; the probe's `journal` command), 3G7 (the book's seven pages, a map of the town with its streets and the places learned, the wheel, each page by key and mouse; the baseline pictures re-taken for the seventh tab), 3G5 (the inventory by mouse: click, double click, drag to the figure or the world; a dropped pile is drawn and picked up; the baseline unchanged); 3S5 (a state is an MCL fact; admission reads it from a message; in part, see its row); 3S9 (the record of a speech decision: each reply and self-started line is recorded with its context's fingerprint, its answer and what the reverse of `say` would lose, `TOWN-RUN-4`; a recorded run verifies and a changed line fails at its decision; the replay fault closed: a react record carries no earshot list and the replay no longer asks for one, so every record of the pinned scenarios replays, 133 more than before); 3S7 (the answer: a reply and a self-started line carry a `say` operation with an MCL message, worded through the adapter where it can and through the old plan where it cannot; every line said pinned and the same text; six steps of lingua.md 13.6); 3S4 (`town` on MCL, ten steps of lingua.md 13.4: builders in one file, twins at every public place, the view read and the message changed; the pins and the state hashes of five seeds unchanged after every step; the frame's names in shipped code 371 to 329, the rest for 4L1); 3S6 (the context of a speech decision: 13 kinds of record, at most 64 by a drop rule, a fingerprint over the records sorted by content; built at each live decision and kept with it, the decision unchanged; reversing the records changes no state hash on 5 seeds); 3S10 (one purse: coins move only through the ledger, settled after every change of the holdings; adopted once at day 0; a test of a window purchase, a reward, a trial shift and a winter bed finds no unpaired coin) | done: 3G4 (the book's Gear page: every item with its name, category and use; key G), 3G2 (item operations checked in one place, `world::things::check`, for the player and the residents; faults I1, I2, I3 closed; five faults of overmind's `apply` found and given to 3G3), 3G3 (nothing lost, nothing doubled: a scripted player does 13 operations a day and the totals of coins, items and things balance against the ledger every midnight, 30 days on five seeds, with and without organic speech; of the five faults of `apply`, three closed, one a wrong test case (`Use` of a weapon is wielding), and the store into a place that is not a store left until the record names the place), 3G1 (`app-game` on MCL, nine steps of lingua.md 13.5: its fields are claims, the frame named in four files only, a scan test keeps it so; pins and pictures unchanged) | |
| 4 | done: 4L2 (the clause plan's types and the trait of a language module, lingua.md 8.1), 4L3 (the verb group: twelve tense forms, do, modals, passive, refusals), 4L4 (the noun group and the choice of pronoun), 4L5 (the order of a clause: statement, questions, command; ordering rules as data), 4L6 (words out: capitals, marks, commas, contractions; 19 lines of the old realizer composed alike), 4L9 (certainty, source and register: hedges, "X told me that ..., I think", families of formulas in four registers), 4L11 (the composer speaks every line the town says, `constructions::say_set` with the town's voice in `constructions/voice.rs`: seeds 1 to 5 over 10 days and 8 seeds over 30 days, 0 lines differ from the old realizer, state hashes equal; the adapter words every line from its message, none falls back; the old path behind `UKNOWN_COMPOSER=old`; left: a two-word name, which MCL's one-word names lose, is worded by the old realizer, and the used/lost check and the phrase forms still run on its text), 4L10 (manner: whole, short, cut off and broken; three short forms that do not read back are named gaps), 4L8 (joined and embedded clauses: and, but, so, because, if in three kinds with "were", reported speech with backshift after a past reporting verb, "want ... to", lists; composed 72 of 82 meanings of the corpus; two examples of the corpus used Bad for tired, which the legend has; corrected), 4L7 (simple constructions as data: every act has a wording; 60 of 82 example messages compose, 24 checked word for word; the table's new column "composed" marks 41 A1 and A2 rows) | done: 4S3 in part (`answers/people.rs`: who someone is, whether they are known, what is thought of them, by trust in the asker: below 0 a refusal, 0 to 39 guarded, from 40 what is held, a deed at 50 percent or more, else liking; the same question at two levels of trust tells more; the reader cannot read "What do you think of X?", "Do you like X?", "What is X like?": only "Tell me about X."; one clause an answer; people have no sex in the world, so "they"), 4S2 in part (`town/src/answers/place.rs`: where a place or person is, where to sleep or eat, where am I, what is this place called, from what the villager knows, "I think" for an old sighting; "You can sleep at The Ember Plow."; no direction or distance, MCL has no compass or distance concept; "Is it far?", "Who runs ...?" and "How do I get to ...?" are not read: the reader lacks "far", "called", "nearby" (5L7); of the 12 corpus lines on places 2 answered, none before), 4S1 (a board of twelve, each notice with its category, day and whether it is new, `Board::listing`; the screen does not yet draw the category, day and mark: the G lane) | done: 4G1 (zoom 1x to 3x in whole steps by + and -, the wheel or `--zoom`; the camera eases a quarter of the gap, at most half a tile a frame, never past its goal, leads the walk by two tiles; 16:10 and 21:9 show more tiles at the same size; windows and bubbles in the world scale with the zoom, for 4G2), 4G5 (the self page in plain words: Condition, Trade, Feeling, Relations, Reputation, Position, Skill; `qa_tests::no_internal_name_on_screen` over the street, a card, seven pages, the board and a talk; the developer views F2 and --research keep internal names)  | |
| 5 | done: 5L1 (`english/chunk.rs`: every verb group 4L3 composes reads back, 30,056 of 30,056 for ten verbs, and every noun group of 4L4, 71,075 of 71,075; ambiguous words give every reading: subject-dropped statement or question, agreement, could and might, saw, fish, your, you, her, it; not wired, 5L4 calls it), 5L8 (`english/formula.rs`: 314 fixed expressions in 21 kinds, each mapped to an act, a certainty, a register, an operator or a `Discourse` move; not wired into the reader, 5L4 does that; `Discourse` (contrast, conclusion, order, topic shift, floor, attention, hesitation, focus) has no type in the legend yet: 5L4 decides whether MCL takes it) | not started | not started | |
| 6 | not started | not started | done: 6G5 (talk seen in the world: out of range nothing, seen but not heard a dimmed bubble with moving dots, partly heard blurred, fully heard the line, an ended talk fades in 30 frames; on organic speech, since the older `hearing.talks` path never fires in the default game on seed 1: a finding for OD11; an organic bubble keeps the state of the moment it was said) | |
| 7 | not started | not started | done: 7G1 (a contrast test over every palette, integer luminance; every terrain told apart in grey by texture, water by motion; the mono fault closed: ripples had grass's tone; ten colours changed; a reference sheet by `cargo run -p art --example palette_sheet`; tree and water differ only by shape in grey, dirt and water by texture) | |
| 8 | not started | not started | not started | |

## 7. What this plan does not settle

- The size of a packet is not estimated. Stages 4 to 6 of lane L and stage 6 of lane S hold the largest ones; each will be split when its specification exists.
- Packets of stage 0 can remove or add later packets: an audit that finds no fault closes the repair that waits for it, and a fault nobody listed opens a new one. The graph is corrected at every gate.
- The predictions are carried from the chat analysis and were estimates there.
- Whether three lanes stay evenly loaded was not measured; lane G is lighter in stages 5 and 8.

## 8. Architecture review, 2026-12-18

Review of `2dffcdf`. This is a proposed order of work. The product code and the recorded baselines have not been changed by the review. The references below name that revision. The audit covered the structure of 551 Rust files in 25 workspace packages and 33 Rust files in the terminal and experiments. Manual review followed selected paths. The most important findings have small reproductions below. A risk identified in source still needs its own failing test.

### 8.1 First protect the contracts

1. **D01–D03, price and delivery.** In release chat with seed 1 at 10:00, use `/cast host`, ask “Do you have bread and do you have grain?” and say “I'll take it.” The resident gives the price of bread (2), mentions grain without its price, then sells grain for 3. Reversing the goods gives the price of grain and sells bread for 2. Naming grain in the first case also buys it. Naming bread repeats its price. In `town/src/speech.rs` the pair is joined at 2364, rendered at 2486 and registered from the main plan at 2601. `lingua/src/english/mod.rs:682` takes three parts. The separate path for local text does not impose that cap. `town/src/reply.rs:984` already has a different composition policy. Select the delivered parts once, preserving each main answer, and bind prices to the parts the customer actually received. Check both orders, both named selections, a pronoun, a withdrawn offer and an interrupted delivery. A hidden price must never be spendable. The interrupted case is a risk inferred from the order of writes and routing.
2. **L09, best reading.** In `grammar/src/chart.rs:167`, the first eight paths survive until cost comparison at 265. Compile a one-token construction over class N. Supply the same N readings with penalties 0 through 8 in each order. The minimum reported is 0 ascending and 1 descending. With 16 readings it is 0 and 8. Preserve the minimum independently of the alternative budget. Verify nested completions against a small exhaustive reference and specify how equal costs are ordered. No frequency in the live lexicon was measured.
3. **G01, platform safety.** Review `platform-win32/src/lib.rs:417–462` before expanding input. The mutable reference to window state crosses a call to `ReleaseCapture`. A notification can reenter the same callback and acquire another mutable reference. Finish updating state before making a reentrant OS call. Test a nested callback and actual capture loss on Windows. This is a source finding. See [Microsoft on WM_CAPTURECHANGED](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-capturechanged) and the [Rust Reference on aliasing](https://doc.rust-lang.org/reference/behavior-considered-undefined.html).
4. **T01, event history.** A KEY event with the payload `hello because:#1` and no causes becomes `hello` with cause 1 through `chronicle::spell` and `parse`. The suffix `because:ordinary` fails to parse. Encode the free text unambiguously, retain a reader for old logs, and compare event objects including causes in round-trip tests.
5. **T04–T06, automation.** `scripts/merge-worker.ps1:25–33` matches worktrees by a substring and forces removal. The ancestor check protects the named branch alone. Resolve an exact worktree and branch, verify it is clean, stop on any unexpected state and check process exit codes. Verify the integrated tree before cleanup. No cleanup was run for this review. `scripts/gate.ps1:68–92` can skip a change confined to compiled data under `languages/en`. Exercise the consumer tests on a data-only change.
6. **G02, baseline.** With Town, seed 1, side 44 and 16 people the fence at (16,40) has a fence to the west and an open gate to the east. The shared rule in `world/src/joint.rs:43` gives 10. The oracle in `app-game/src/view.rs:1184` counts only fences and gives 8. Add an independent fixture with an open gate, a closed gate and a gap. Investigate the other recorded simulation differences separately before updating any expected hashes.

7. **S09, transfer conservation.** In an isolated test through `Society::alone` without a deal, one Hide given to a full stack changed the combined count from 65,536 to 65,535 and returned Done. A payment of one coin to a full purse panicked in the test profile after debiting the sender. Both empty-destination controls succeeded. Check both resulting balances before either mutation in `overmind/src/apply.rs:302–320`. Preserve equipment and social state on failure. The special deal path already checks capacity.

### 8.2 Move one question through the language boundary

The public `lingua::plan::Language` accepts MCL, but its only implementation found was `EchoLanguage` for tests. The live `english::LanguageEngine` exchanges English types, and Town calls concrete English functions directly. A static adapter selected by the application is enough to test substitution. Keep the rules of the world out of the language module.

- **L01–L04, dependency inversion.** Start with age and repair. Keep a person, a measured quantity and its unit through question, answer and recall. Remove the use of a name for age in `town/src/answers/own.rs:255` and the matching surface exception in `lingua/src/english/reference.rs:105` together. Move articles, stock vocabulary and recognition of “What is a” from `town/src/answers/fallback.rs:32,254` to English. Run a second small language adapter with different words and order. The same evidence, missing roles, refusals and deeds must survive.
- **L05–L08, L10, construction graphs.** `english/composition.rs:63,118` reconstructs direct English and selects one outer reading before local interpretation. Preserve the source spans, roles, costs and alternatives of children up to the listener's choice. Keep word order, conjunctions and inflection in the plugin. Compile the labels it consumes from the English description. Keep stable MCL IDs independent of wording. Report when the grammar's path count, visits or depth limit excluded predictions. Verify that changing a connector updates prediction, parsing and both meanings.
- **D04–D08, responsibility.** A repeated age question currently produces “I am 47. I am 47.” Test equivalent and contrasting subjects. In `town/src/speech/interpret.rs:706,723` a diagnostic string influences the reading. Replace it with a typed source. Separate interpretation, commitment, rendering and delivery records. Use a shared part ID to distinguish the speaker's plan, audible parts, listener knowledge, active offers and quotations. A fingerprint produced in `town/src/context.rs:560` currently describes the built context. Check replay of the actual operation and arguments as well.
- **L11–L12, alternative surfaces.** Compare menu dialogue via `phrase` and `talk`, short `voice` cues and typed dialogue via Town. Share meanings and lexical resources where the acts agree. Keep UI labels and cheap ambient cues separate. Consolidate the three copies of `capital_i` and two copies of `analysis_of` within English after parity tests.

### 8.3 Work by subsystem

| Review | Scope | Change to test |
|---|---|---|
| S01–S02 | genesis, world, town | Share geometry duplicated in layout and road. Preserve generation order. Keep item inflection outside the world. Check every mapping to stable legend IDs. |
| S03–S05 | mind, overmind, town | Validate state dimensions against topology and the population slices in Book before indexing. Measure scratch buffers in network sweeps before reusing them. |
| S06–S08 | know, town, sim, kernel, overmind, lingua | Preserve source identity across retention policies. Compare default and reference-step runs at event boundaries. Unify the description code shared by Gist and social records. |
| S10–S11 | town, overmind, app-headless | Compare the people in the daily hunger count, the meals loop, the leader's share and the headless report. At `town/src/chain.rs:181` departures and the leader leave the numerator but stay in the denominator. Pin the intended population around the 20% reporting threshold. |
| G03–G04 | pane, app-game, platform, present | Parsing `root = column a:2147483647l b:1` succeeds and solving it overflows the line-to-pixel calculation in the test profile. Check the conversion. At zoom above one, measure reuse of the full scratch frame against identical pixels and pointer coordinates. |
| G05–G07 | pane, spikes, audio, art, present, world | Count prototype copies separately. Share the repeated eight-bar phrase helper when changing the score. Check the 16 directional masks across renderers without adding a world dependency to present. |
| T02–T03 | app-headless, app-trace | The speech validator rejects the writer's optional motive suffix and treats p1 and p01 as distinct. Test both writer modes, typed identifiers, duplicate deliveries and self-delivery. |
| T07–T09 | scripts, talk-tui, golden, lingua-bench | Give the checker stable fields independent of diagnostic prose. Test a stalled terminal response. Compare failures by identity. Run the fixed dialogue suites alongside the corpus check. |
| T10–T12 | app-headless, kernel, workflow | Separate argument handling, setup and execution. Preserve the generated input sequence when sharing the three identical next functions. Align the helper and written process with the current project instructions. |

The full gate preceding this audit still had ten failures. Keep the original dialogue prompts fixed. Add counterexamples to a separate set. For changes to the execution path record text, delivered meanings, balances on both sides, active obligations, deterministic replay and release size. A source split alone does not establish a corrected contract.

### 8.4 Remaining work as a dependency graph

Starting point `e0dc7de`. The two repair batches fixed the parser's missing cheapest reading, ordinary transfer overflow, ambiguous chronicle payloads, unspoken prices in paired answers, price registration after delivery, ambiguous purchase selection, and the mouse capture borrow. English now owns clarification wording. Several of these areas still need the wider tests or architecture changes below.

The four roles are **Sol** for interfaces and integration, **Luna A** for language and dialogue, **Luna B** for simulation and game, and **Luna C** for tooling and validation. These are assignments for future work. Every row has one owner. A worker owns only the relevant module in a separate worktree. Across rows, the same files are edited in dependency order. A dash in the dependency column marks a node ready to start. Group arrows summarize the main flow. The tables govern readiness for each individual packet.

```mermaid
flowchart LR
    A["A · Baseline and tooling · Luna C"]
    B["B · Dialogue stages · Sol"]
    C["C · Language port · Sol"]
    D["D · Construction graphs · Luna A"]
    E["E · Conversation state · Sol"]
    F["F · World and simulation · Luna B"]
    G["G · Game and platform · Luna B"]
    H["H · Adapters and diagnostics · Luna C"]
    Z["Z · Final integration · Sol"]
    A --> B --> C --> D --> E --> Z
    A --> F --> Z
    A --> G --> Z
    A --> H --> Z
    B --> H
    C --> F
    G --> F
```

#### A. Baseline and tooling · Luna C

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| A1 | Luna C | — | Catalogue the last ten workspace failures by identity. Prepare one final-window replay that distinguishes pre-existing failures from new failures without regenerating expected results. |
| A2 | Luna C | — | Bind worktree cleanup to the exact branch and path. Refuse dirty, locked or ambiguous candidates. Remove forced deletion. Check process status and report actual authorship. Exercise the decisions with a fixture and no deletion of real worktrees. T04, T06, T12. |
| A3 | Luna C | A1 | Map language files to Grammar, Lingua, Town and corpus checks. Ensure producer changes run the consumer checks. Cover fixtures, release dialogue checks and optional features. Separate checking from recording goldens. T05, T09. |
| A4 | Luna C | A1 | Define an execution order for builds, suites and benchmarks. Use one heavy job at a time, two Cargo jobs by default and process affinity under 70% of available logical processors. Keep logs and measurements together outside any directory that may be cleaned during the session. |

#### B. Dialogue stages · Sol

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| B1 | Sol | A1 | Define one reply part with ID, meaning, role, wording result and optional effect. Separate interpretation, decision, realisation and delivery. Keep action validation inside the engine. D02, D05. |
| B2 | Luna A | B1 | Replace the two composition paths with one bounded selection policy. Preserve the main answer to each question. Compare single, paired and quoted replies, including mixed generated and explicit wording. D02. |
| B3 | Sol | B2 | Use one record of delivered parts for offers, context and quotations. Cover interrupted or partial delivery, lost semantic roles, an expired offer and both named selections. No purchase should be possible from an unseen price. D01, D03, D08. |
| B4 | Luna A | B3 | Replace diagnostic string branching with typed interpretation sources. Add cases for repeated and paraphrased questions, contrasting subjects and different times. D04, D06. |
| B5 | Sol | B4 | Replay the chosen operation and its arguments alongside the input fingerprint. Compare decisions, delivered meanings, both balances and obligations. D07. |

#### C. Language port · Sol

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| C1 | Sol | B1 | Define a neutral read and write port using MCL, source spans, alternatives, gaps and losses. Put implementation selection in application wiring. Keep optional parse diagnostics on a separate interface. L01. |
| C2 | Luna A | C1 | Add an English adapter and a small alternate adapter with different words and order. Feed both the same meaning and compare outcomes on a small fixture. L01, L02. |
| C3 | Sol | B5, C2 | Move age and clarification end to end through the port. Represent age as a quantity with a unit and a person. Keep refusal and recall intact, then remove the numeric-name workaround. Model the stock decision separately from the English compatibility vocabulary. L03, L04. |
| C4 | Sol | C3 | Migrate trade, place, kinship, reporting and ordinary dialogue in slices. Compare participant roles and effects in both adapters. Prevent new direct English imports in migrated decision modules. L02. |
| C5 | Luna A | C4 | Consolidate affordances shared by typed dialogue, menu and ambient speech. Keep their distinct UI and performance needs. Consolidate equivalent English helpers after parity checks. L11, L12. |

#### D. Construction graphs · Luna A

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| D1 | Luna A | C1 | Project each child into typed meaning while retaining original spans, labels, penalties and competing readings. Verify the same meaning in direct and embedded questions without rebuilding English text for the reader. L05. |
| D2 | Luna A | D1 | Put connector metadata and label validation in the English adapter. Check changes to a connector across prediction, parsing and both meanings. Keep stable MCL IDs independent of wording. L06, L08. |
| D3 | Luna A | D2 | Expose truncation reasons for prediction depth, work and output. Compare the cheapest result and equal-cost order with a small exhaustive reference. Measure growth of the packed chart. L07, L09 follow-up. |
| D4 | Sol | C4, D3 | Pass competing child readings to listener choice. Merge the remaining legacy reader paths only after comparing selected meanings, source spans and recovery. L10. |

#### E. Conversation state · Sol

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| E1 | Sol | B5, D4 | Define shared event and participant identity across Town and Know. Preserve separate visibility, retention, recall and belief rules. Prevent a quote or a second-hand assertion from becoming a witnessed fact. D08, S06. |
| E2 | Luna A | E1 | Rank alternatives using recent turns, current topic and unresolved questions. Check interruption, return to a prior topic and changes of interlocutor. |
| E3 | Sol | E2 | Add explicit inputs for emotional significance, unfinished intentions and competing needs. Compare identical wording across histories while keeping ground truth and action permission in the engine. |
| E4 | Luna C | E3, H1 | Add multi-turn controls for repeat, attention shift, memory loss, interrupted transaction, speaker change and after-event recall. Check meanings and state transitions alongside natural wording. |

#### F. World and simulation · Luna B

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| F1 | Luna B | A1, G1 | Reproduce and classify remaining world, society, profile and game digest differences. Re-record only intentional changes backed by an independent invariant test. |
| F2 | Luna B | F1 | Consolidate duplicate road and town geometry while preserving generation order. Compare layouts and reachability. S01. |
| F3 | Luna B | F2, C4 | Move item wording and inflection out of World. Check stable IDs and round-trips for all physical kinds. Share the MCL description codec where meanings agree. S02, S08. |
| F4 | Luna B | F1 | Validate mind topology and state dimensions and Overmind population slices before indexing. Exercise corrupt and incompatible inputs. Measure allocation cost before changing network scratch storage. S03–S05. |
| F5 | Luna B | F1 | Use one explicit residency policy for meals, hunger metrics and reports. Cover departures, returns, the leader, an empty population and the 20% reporting boundary. S10, S11. |
| F6 | Luna C | F2, F4, F5 | Compare default simulation with reference stepping at midnight, movement and same-second event boundaries. Check the event trace and final world hash. S07. |

#### G. Game and platform · Luna B

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| G1 | Luna B | A1 | Replace the fence oracle with independent fixtures for open gate, closed gate and gap. Compare all 16 masks between world, art and presentation. G02, G07. |
| G2 | Luna B | A1 | Check size arithmetic in Pane. Cover overflow and tiny frames. Reuse zoom scratch only after comparing pixels, allocations and pointer coordinates. G03, G04. |
| G3 | Luna B | G2 | Identify whether the Pane prototype is a historical snapshot or a consumer. Share audio phrase arithmetic only where score and audio digest remain equal. Coordinate with the independent synth change. G05, G06. |
| G4 | Sol | A4 | Verify the mouse capture fix in a native window and cover nested capture loss, two buttons, focus changes and release outside the window. Review other OS calls that may reenter while holding state. G01 follow-up. |

#### H. Adapters and diagnostics · Luna C

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| H1 | Luna C | B3 | Version machine-readable facts for selected readings, delivered parts and effects. Keep human-oriented diagnostics independent. Check the dialogue checker when prose changes. T07. |
| H2 | Luna C | A1 | Unify speech-log writer and reader for optional motive, escaped payloads and numeric person IDs. Cover aliases, duplicates, self-delivery and legacy logs. Extend chronicle coverage for escaped causal markers and old records. T01–T03. |
| H3 | Luna C | H1 | Make a stalled or failed terminal child cancellable. Test a half reply, missing terminator, timeout and restart. T08. |
| H4 | Luna C | H2 | Split headless options, validated setup and run execution. Consolidate the scenario generators while preserving their sequences. Check invalid options and matching output across entry points. T10, T11. |

#### Z. Final integration · Sol

| Node | Owner | Needs | Remaining work and acceptance |
|---|---|---|---|
| Z1 | Sol | A2, A3, A4, C5, E4, F3, F6, G3, G4, H3, H4 | Review and integrate all packets statically. Review the dependency direction and confirm every expected result belongs to a named invariant. |
| Z2 | Luna C | Z1 | Run builds, tests and benchmarks after coding and integration. Run sequentially under the CPU cap. Include the workspace gate, both fixed dialogue suites, reference-step equivalence, release size and native platform checks. Compare failure identities with A1. |
| Z3 | Sol | Z2 | Check outcomes and test evidence. Fix any new regressions and repeat affected checks. Update briefs, log, limitations and verified results. |

While coding, prepare fixtures and perform source review. The coordinated validation window starts after integration. If a folder read stalls, stop scheduling additional work and resume with one bounded operation against a known path.

The Windows entry point for the coordinated window is `scripts/validate-refactor.ps1 -Target DIR -Logs DIR`. It claims one validation slot, sets the process affinity before spawning commands, then runs the full sequential gate, the release build, the two fixed dialogue suites, a reference-step replay and the native mouse fixture in that order. The gate includes the corpus check. The replay compares two in-game days on each of five seeds and requires the world and final state digests. Supply separate, persistent locations for logs and build output. The native fixture opens two Win32 windows to verify capture changes and focus loss.

#### A1. Historical workspace baseline · Luna C

The earlier run registered 3,019 passes and these ten failures. Use target and test name together for comparison. The following list is a comparison record from that run, not a result of a new run.

The coordinated gate records the package, target kind, target name, test name and outcome from Cargo's test artifacts. The comparison reports historical failures that still fail, pass, or were unobserved, plus newly failing tests. Build errors and harness failures without named cases remain gate failures and have their own diagnostic output.

F1 evidence, 2026-12-18. Substituting dirt for open farm gates reproduced all 64 historical Genesis world digests (32 small and 32 large). The two Genesis fixtures were then refreshed and all 59 Genesis tests passed. Both Overmind world fixtures show the same three world digest differences, eight records with an optional debt theme absent in `topic` and `heard`, and one changed call digest with identical Society and Town hashes. Restoring the unknown debt theme in four `P2` fields in the captured call body reproduced its historical digest `0d76b5afe165acb5`. The commitment fixture verifies debt with known coins, debt without an amount, and an unknown broken-promise topic through the canonical record token.

At the first divergent Full decision (seed 1, resident 21, time 5637600), the historic run held five claims. The current grain vocabulary control held the same five and 128 additional Be, Labour, Live and Sell claims, all acquired at time 5207280. The historical and current values were 512 and 595 marks, curiosity 55 and 15, and draws 4660486413526233145 and 11153806717782733324. The Attack meaning and the available Warn, Avoid and Nothing options match. The historic run warned and made the extra visit; the current run avoided. The lore toggle measures how much of that divergence comes from startup seeding, and the final digest remains open.

The paired lore runs confirmed that seeding takes resident 21 from three to 131 claims at time 5207280. With seeding withheld, the resident has curiosity 55 at the decision, matching history. The global decision counter is 513 rather than the historical 512, so the deterministic draw differs and the historical visit still does not occur. The final digest with seeding withheld is `060a7284fbdeaabe`. The report alignment below locates the extra mark.

Alignment of the first 620 marks locates the extra advance at mark 431. With lore withheld, resident 15 loses the claim `Need agent P12` before resident 21's decision. In the historical run resident 15 retains the claim until mark 578 and generalizes its agent to a kind at that point. The earlier score differences leave the event counts aligned through mark 430. The fading inputs below identify the difference in retention.

Both runs acquired that claim at time 5346060 as hearsay with two hops. The historic strength is 22404 and the current strength is 16803 on the same integer scale. At time 5637600 the current claim is more than three days old and is below the existing 30% weak-memory threshold. The historic claim is above it. The fading rule itself is byte-identical between the snapshots. The lower confidence is therefore established before the first fading pass.

The paired hearing trace finds identical teller P12, listener P15, trust 37, and base confidence 50921. The historic listener receives `Say, I need ... sleep.` with 20% of words lost. The current listener receives `Well, I need ... ...` with 40% lost. The same overhearing formula yields 22404 and 16803 respectively. The delivery trace below records the inputs to that mask.

Both runs have seed 1, clarity 27099, distance four tiles, no barrier, and normal speech volume. The historic speech ID is 270 and the current ID is 273. Both surfaces contain five words. The algorithm draws word survival from the world seed, speech ID, listener and word position. The counterfactual passes historical ID 270 to that mask for this one current delivery. It retains current wording, routing, recorded ID and all other masks. The run also captures the resulting confidence, fading, decision marks and visit.

The mask counterfactual restored the historical one-word loss and confidence 22404. With lore also withheld, resident 21's decision matches the historical 512 marks, curiosity 55 and draw 4660486413526233145. The resident pursues the same Warn for the same Attack at time 5640060. The final state is `09e57e46521313ae`, still distinct from the historical Full oracle. The following component and raw event checks track the subsequent movement.

The paired final-component run confirms the same outbound route to resident 20 at time 5640060 and the same return plan at time 5640660. Both final worlds have 27 places, 30 people and static hash `825a7ef53109971f`. The Sim hashes are `c75f873198df6041` and `a90119381ecf3432`, the Society hashes are `22036975e6615855` and `4705bfc510f7ee9b`, and the Town hashes are `6da60d6a4cd8a86b` and `41684238e0a5414b`. The evidence explains the named visit and isolates the remaining mismatch to dynamic state. The restored visit cannot stand in for all ten days of dynamic parity.

The raw event streams agree for the first 2,586 rows. On day 66 the historical resident 0 makes a round trip between places 7 and 14, absent from the control. On day 68 the control adds trips by residents 11 and 14 and a conversation between them, while the historical resident 21 makes a second trip between places 17 and 16. The streams contain 4,256 and 4,257 rows overall. These later differences are separate from the restored day-65 visit.

The paired seed-1 dawn traces match all six observed calls on claim, held count, pressures, resident vector, available options and ownership. Only the roll differs among the logged weighing inputs. The control is one knowledge mark behind at resident 0's decision on day 66 (613 versus 614) and three behind for all five calls on day 68. This narrows the later decision differences to the mark-derived draws in these cases. The traces do not yet account for every intervening mark or the final digest.

A second pair of runs records 441 counted reports in each snapshot from marks 510 through 950. Reports match through mark 582. The historical mark 583 generalizes resident 16's belief about resident 12's need to occupation kind 8. The control has no corresponding fade. The next 31 reports match with the one-mark offset, up to resident 0's dawn decision. History then records Seek and GaveUp for the visit that the control skips. On day 68 history generalizes the same belief a second time, from kind 8 to an unspecified person, at mark 849. These four absent reports explain the main offset changes, with intervening day-67 read and intent activity partly compensating. Both runs reproduced their earlier final hashes. The origin of resident 16's different retention still needs attribution.

Applying the historical acoustic draw to resident 16 at the same utterance restores the historical two-hop belief at the same acquisition time and confidence 20184. It restores both fades, resident 0's Tell and Seek/GaveUp, the two Nothing decisions for residents 11 and 14, and resident 21's later Tell. The counted reports now match through 635. The first residual is a one-point difference on resident 9's unchanged Nothing decision at mark 636. Intent and movement-act totals match, but the control has 1031 speech lines and final state `4e41230bf46bd66b` versus historical 1016 and `f1fee08e29a9be90`.

The paired emission logs match routing through the first 71 lines, and every delivery row for emissions 1–36 matches exactly. The first wording change is at emission 37, time 5210520, where resident 9 says ten measures of flour historically and ten measures of wheat in the control. Resident 19 receives the entire line in both runs at clarity 65535. The first missing routed lines are historical only: a flour report from resident 3 to resident 1 at time 5226780 and the follow-up clarification at 5226840. The comparison establishes that the first observed difference is in the emitted words, before hearing the line. The exact cause of the later missing follow-up remains open.

With both listener draws restored, all 4,256 raw simulation events match the historical seed-1 run in order and content through the ten-day endpoint. The starting world hash and ledger reconciliation also agree. The event equality covers driving and movement, while the separate speech log still contains the 15-line count difference and changed wording. The residual study can therefore focus on speech and the state it affects.

The two snapshots share the same autonomous `Chat::vary` call and item draw, but the English construction realizer's voice table has a separate alias rule. History allows `wheat` to become `flour` for odd variants. The control had restored that alias in the compatibility realizer only. A scoped diagnostic switch restores the alias in the construction voice too, with the physical mapping, lore and acoustic controls held fixed.

For emissions 37 and 38 the trace confirms identical `Have(Inn, Wheat, 10)` plans and identical item variant 1, with phrase slots 2 and 4 respectively. Both base texts already differ on the noun. The first lexical divergence therefore comes from realization, with no change in world quantity, meaning, variant draw or phrase slot.

Restoring only the construction voice alias reproduced the text of emissions 37 and 38 and kept the control's 1031 speech lines and exact final digest `4e41230bf46bd66b`. The missing routed report at 5226780 remained absent. Its precursor at 5226060 uses inn in history and tavern in the control, but both deliveries to resident 3 masked that word and the quantity, leaving exactly the same audible flour report at clarity 27004. This gives a paired input for examining the missing transmission in resident state and motive choice.

Holding seed-selected lexical synonyms in addition to the voice alias still yields 1031 emissions and state `4e41230bf46bd66b`. The first missing transmission stays at time 5226780. The next paired capture traces the listener's parser result for the partial line and resident 3's candidate evidence and scores up to that time.

Both readers return no usable reading for the addressed, blurred report at 5226060. At 5226720 both residents consider the same Wait, KeepWorking and Greet options with identical scores. Only history also considers Tell to resident 1 with stock key `(266, 2147483650)` and rule score 786432. Historical autonomous Tell stored the speaker's full stock claim for its intended listener after emission. The current path creates that evidence only after understood delivery. A scoped counterfactual will restore the historical recording rule on just this one emission to test the missing Tell and follow-up.

Restoring recording on that one blurred line reproduces the Tell candidate and score, its emission at 5226780, the receiver's identical blurred text and the clarification at 5226840. The structural prefix now agrees through emission 74. The next missing historical Tell is that same receiver passing the stock claim on to resident 0 after receiving the restored blurred line. The one-line intervention ends at 998 emissions and state `28bee9cca39b1212`. The next isolated run restores historic autonomous Tell recording for the entire replay to test the repeated loss of those propagation steps.

Restoring historic autonomous Tell recording for the entire replay extends structural agreement to the first 561 emissions, including the missing flour chain. The first additional current turn is resident 29 asking resident 28 "What is a pleasant?" at time 5600160. The control ends with 1020 emissions versus the historical 1016, the same intent and movement-act totals, and final state `ce982601db6c3d4d`. This isolates the earlier stock propagation from the remaining repair and final state differences.

All 4,256 raw events still match with historic Tell recording enabled. Both snapshots emit and deliver "The evening is pleasant." in full at emission 561, with the same speaker, listener, time and clarity. Only the current control requests clarification. A separate English wording fixture passed after using the adjective's dictionary category to produce "What do you mean, pleasant?" The wording fix does not decide when a repair is warranted.

Both listeners produce the exact same `Assert Be` reading with Evening as agent, an unknown complement, confidence 74 and unknown span 15..23. The current scheduler reaches `UnknownWord` repair at 5600160. The historical scheduler has no repair at that turn. The code review locates a current rule that can ask about unknown words at low engagement before applying the older whole-sentence restriction. A scoped trace and one-turn hold of that rule are queued to verify causality.

Chronicle causes identify the later trips. Day 66 Bedre reads the same contempt claim in both runs. History chooses Tell to Elna at score 28, seeks her at 06:21 and gives up at 06:31. The control chooses Nothing at score 26. Day 68 the control chooses Warn for Wila and Fana after the same historic Attack report, then seeks Elna and Sara at 06:21 and 06:31. History chooses Nothing for those reads. History instead sends Yodre to tell Kas about a contempt claim, then gives up. The control chooses Nothing for Yodre. These differences come from selected social intentions before path planning.

Before Bedre's day-66 decision, the 06:00 fading records match after removal of journal IDs and cause links, except for one historical record. Jod's belief that Vad needs something generalises to a carpenter; the control has no corresponding fade. Because fading advances the global decision counter, this is a measured additional difference in the earlier input stream. The comparison does not yet isolate the inputs of Bedre's actual draw and score.

Aligning emitted lines by time, speaker, audience, volume and place shows 277 historical and 280 current emissions through 5346060. The first 71 structural keys match. Earlier omissions include reports about the inn's flour and their clarification replies. Immediately before the sleep line, the historical sequence was ahead by two, then five reports about seven measures of wheat appear only in the current sequence. The next 13 structural keys agree with the resulting three-ID offset. The emitted-word records therefore account for the difference between IDs 270 and 273 without changing the acoustics rule.

The Speed noon vocabulary difference starts before the later Grain candidate can affect Society. The vocabulary hash records understood, used and heard concepts. The historic starter iterates `Concept::ALL`; the current learner starter iterates `Concept::every()`, which also includes `Concept::MORE`. In the first traced resident the difference is 216 versus 91 understood concepts and 215 versus 90 used concepts, with both heard tables empty. The next controlled trace changes only the learner's candidate inventory back to `ALL`, with the world and other controls held fixed.

That controlled trace preserves the conversation sequence until time 5212860, when resident 6 tells resident 9 about ten measures of grain in the current run and four pieces of timber with the old candidate inventory. The historical line at that time uses flour. The vocabulary intervention changes autonomous meaning selection and consequently changes the conversation and Society hash already at noon. This control cannot serve as a historical replacement fixture. Independent world and Society controls retain their original scope.

Source history confirms the vocabulary expansion was deliberate. The observed Speed oracle snapshot `897aa19` precedes `4ab4be5`, whose change description explicitly adopts every English concept as a learner's candidate vocabulary. The Full oracle already includes that expansion. `a2eb331` explicitly adds wide hearing and seeded resident memory and records the existing Full-profile failure. These changes therefore belong to different histories. The current native-vocabulary invariant passes, but it does not by itself establish the cause of the final Speed digest.

Independent Town checks pass for the active wide-hearing and lore rules. `wide_hear_keeps_origin_trade_liking_and_need_scaled_by_listening` checks that the broader intake scales confidence with listening. `stock_is_not_a_claim` keeps the narrow path's stock guard, and `seed_residents_records_only_self_and_met_neighbours` checks the startup scope. These check the feature intent. The paired traces above separately establish how speech changes can propagate into memory, decision draws and actions.

The two Genesis pin files and the shared Overmind world pin were refreshed after the field-level comparisons. The Overmind file matches the independently captured output byte for byte, and all 17 tests in `pin` and `rules_diff` pass. The app-game capture classified all 80 line-pin changes as open-gate world hashes or their derived digests. The dirt entrance control reproduced all 40 historical chronicles and all four pin surfaces, and passed the three scripted UI digest tests. The historical failure list stays as recorded. In the Full profile, a historical two-input control reproduced the newer Avoid decision and removed the first missing round trip. In Speed, changing the choice of one stock report restored Society across all 1,226 compared frames. Both final digests still differ.

A hash-only Speed control filters the dialogue vocabulary to the same 115 concepts as the historic list. With the dirt, single-stock-candidate and item-learning controls applied, the named start, after-script and end checkpoints agree on world, Sim, Society, variant preferences and every Chat prefix through counters. The first remaining Chat mismatch at all three checkpoints occurs when hashing resident repertoires. Filtering their receptive and productive lists makes no change to the digests. The field trace finds the same resident IDs at each checkpoint, with only residents 6 and 9 differing. Each has one working-context mention of historic Wheat or current Grain at the same position, with identical reference and mention status. The next hash control changes only the encoding of these Grain mentions. The runs produced different numbers of repeated hash calls, so the comparison uses the three named checkpoints.

Source review confirms the mapping behind those mentions. The historical motive reader maps both physical Flour and Grain to Wheat, with Wheat accepting both kinds on reverse lookup. The current reader maps each physical kind to its own concept. This accounts for the two observed context entries and is consistent with the earlier stock-selection difference.

The final Speed control restored the original pinned `0a2b07528b16ea93` exactly. It combines the dirt entrance and one withheld Grain news candidate with hash projections for the original learner vocabulary and Wheat context mentions. Item-word learning remains active. The control restores variant 1 exposure on the two confirmed historical flour lines at time 5212860, for resident pairs 6 to 9 and 9 to 6. The uninstrumented integrated run still records `35f55f79a523d1fa`. The altered fields have separate gate, physical-kind, vocabulary and stock evidence.

| Target | Test |
|---|---|
| genesis library | `pinned::the_town_scenario_keeps_its_world_hashes` |
| overmind integration rules_diff | `the_societies_of_generated_worlds` |
| overmind integration pin | `the_societies_of_generated_worlds` |
| app-headless integration profile | `full_is_pinned_deterministic_and_the_books_balance` |
| app-game binary | `converse::live_tests::every_baseline_row_that_never_talks_keeps_its_digest` |
| app-game binary | `converse::live_tests::the_live_table_keeps_the_baseline_and_its_talks_give_their_digest_twice` |
| app-game binary | `pin::the_recorded_behaviour_of_app_game_holds` |
| app-game binary | `qa_tests::every_row_of_both_digest_tables_gives_its_line_at_two_sizes_and_with_the_swapped_table` |
| app-game binary | `speeds_tests::defaults_are_todays_behaviour` |
| app-game binary | `view::tests::the_live_fence_uses_the_shared_rule` |

#### Integration checkpoint, 2026-12-18

The focused checks in the log establish the following implementation evidence. The sequential workspace gate reruns the tests together and compares their identities with A1.

| Nodes | Evidence and remaining checks |
|---|---|
| A1–A4 | The checker reports historical, new and unobserved failures by test target and name. The checkout fixture passed in the third and fourth windows. It checks exact branch and path matching, ambiguous and locked records, dirty and ignored files, and a failed status command. It does not remove a worktree. The Windows runner caps CPU affinity and serialises build, replay and native checks. The Fast selector scheduled Grammar, Lingua, Town and the corpus for both producer changes. The fourth window passed the optional probe build. The corrected dialogue fixture passed all 1,402 checks against that release binary, and all 337 complex checks passed. |
| B1–B5 | Parts retain IDs, completeness and price authority through rendering. Town checks repeated issues, subjects, times and safe coordination. Chat lab compares typed operation arguments and outcome, delivered meanings, both holdings changes and obligations. Both composition paths now reserve the main answers through the same selection rule. Coordinated named lots retain both complete prices. The stale-belief sale control passed. Both named purchases, the interrupted and expired offers, the paired report, and the 120-row corpus passed in focused Town checks. The main reply part owns the selected deed. The 49 chat lab tests include a sale replay that detects a changed deed price while the reply text stays equal. |
| C1–C5 | Both applications select the adapter. Live alternate-adapter fixtures cover age, location, greeting, occupation, simple family questions and clarification. Occupation wording uses the delivered MCL operation and exercises English fallback. The alternate adapter words complete kinship, stock, price, schedule, quoted answers and farewells, with the same delivery meanings and exact effects where applicable. A fresh Town build verified that the schedule retains the public place ID and exact clock hour through quotation, with no deed. General trade and conversational replies still use compatibility paths. English number, casing, noun inflection and article selection are shared. Phrase pins and the exact inventory inflection check passed. Named stock, named prices and explicit-site hours have direct and embedded parity. |
| D1–D4 | Age, concrete location, simple occupation, workplace, kinship, preferences and explicit-site hours project from the local graph with their own spans. Occupation and kinship have direct and embedded parity and a live alternate-port test. Connector changes have a metadata fixture. The bounded chart has an exhaustive comparison, a packed-size measurement and a nested tied-derivation test. Work, home and sleep preserve the same Place role and original spans. The Town check treats differing node numbers as equivalent and differing goods as distinct. The latest bounded child alternatives and compatibility changes are in the integrated validation window. |
| E1–E4 | Scheduled deeds carry their occurrence IDs through witness memory. The listening tests cover prior topics, participant changes and motives. The same wood question was replayed with and without a promise and competing hunger, while applying no deed. The fixed conversation suite covers private recall between two residents and guarded transactions. Four live dialogue controls independently restore the pre-event claim store and occurrence memory, checking that a witnessed news answer depends on the claim and emits no deed. The live quotation check preserves the witnessed occurrence records and delivers a Report about the Attack. |
| F1–F6 | Dirt controls explain the Genesis, game scene and scripted UI hashes. The Overmind call digest is reproduced by restoring the optional debt theme. The later Full profile controls are recorded below. The Speed dirt control matches the historical world and identifies the first Society change in Minds at frame 360, while the separate `Society.town` knowledge digest matches through all 1,226 frames. This does not cover the dialogue state in `Life`. Geometry matched 128 worlds in an external differential. MCL descriptions, topology bounds, residency and the midnight burst have focused fixtures. The full window repeats the five-seed reference replay. |
| G1–G4 | World and Art enumerate 16 fence masks. Presentation checks each edge for each mask, and live gate tests cover horizontal, vertical and corner cases. Zoom checks cover fresh versus reused pixels, stable scratch pointers, resize and normal pointer scaling. The scratch allocation probe counted one backing allocation at each surface size change and none for repeat draws or zoom changes. The independent Pane spike is a historical prototype. Audio scores rendered identical WAV files with the same synth input. The native two-window test passed the two-button, outside-release, nested capture and focus-loss cases. Independent static review confirmed that mouse tracking and capture calls occur after the input-state borrow ends, and keyboard state, clipboard and default processing calls retain no input-state borrow. |
| H1–H4 | Machine-readable dialogue facts are versioned and the checker exercises them. A two-day speech log passed the shared reader. Speech reader fixtures cover aliases, duplicate IDs and self-delivery. Chronicle fixtures cover old records and escaped terminal cause markers. The real partial-child cancellation test and native engine handshake passed. The fake-child timeout fixture covers an unfinished reply. Headless `run` calls `Options::parse`, then `run_setup::prepare`, then dispatches the prepared mode. The pairs and dialogue generators share `sample_rng`, with a sequence fixture for the original generators. The ordinary and resumed headless CLI agree at the same endpoint for both Dev and Full, with matching ledger reconciliation. |
| Z1–Z3 | The eighth full window recorded 3,101 passes, 67 ignored, two historical failures and no new or unobserved outcomes. Both release dialogue suites passed, reference replay matched all streams and digests, and native capture passed. The ninth window covers the typed adapter rank and validated projected spans. |

Static review of the language path, 2026-12-18. `LanguagePort` carries MCL candidates, source ranges, gaps and wording losses. `/expect` uses English construction diagnostics separately. The live bridge in `lingua::english::speech::direct_question` adapts the migrated MCL decisions into English `Analysis` for Town. The adapter now explicitly distinguishes projected children from compatibility children. Projected children carry their own analysis and validated original slice. Compatibility children retain their original range and supply normalized direct text to the fallback. The remaining C4 and D4 checks must demonstrate exact role, span, repair and deed parity in those fallback paths before removal. The connector validation and packed-chart fixtures provide direct evidence for D2 and D3. C5 shares English wording and mapped pricing arithmetic. The typed, menu and ambient entry points still use distinct stock and social inputs, with paired controls for matched and intentionally different inputs.

C4 dependency audit, 2026-12-18. The original age change added one direct English speech helper call in the answer policy. The revised rule chooses disclosure, exact years and brevity in Town. Its exact MCL assertion is built before the compatibility plan, and both wording ports receive that assertion and one brevity preference. The answer-module diff now adds no direct English helper call. The focused release checks passed the old and new meaning comparison, privacy, mixed reply recall and declined-port fallback. Existing compatibility plan types still cross the return boundary.

D4 polar-child review, 2026-12-18. The English chart records separate subject and verb nodes under an embedded `if` or `whether`. Its current named projection uses those nodes for kinship. The live preference fixture confirms that simple ordinary questions outside that projection have a working compatibility route. A graph projection here must preserve the original child range, form an AskIf over the original predicate and roles, and compare the qualified and unresolved cases against the compatibility route before replacing it. The Town request binder must continue to decide which readings can be answered and which effects are permitted.

D3 packed-chart measurement, 2026-12-18. Eight equal readings per token produced 5 positions, 5 items and 32 edges for four tokens, and 9 positions, 9 items and 64 edges for eight tokens. The existing exhaustive fixture also compares the cheapest derivation and equal-cost order over 16 two-token lexical penalty combinations. The growth measure applies to this repeated-ambiguity grammar.

D4 hours questions, 2026-12-18. The adapter passes the local site's typed opening-hours form and original span directly to Town. The two live comparisons preserve the form, reply and effects in direct and embedded order for now and at night. The thirteenth integration window passed the updated fixture. Complete schedule replies deliver an MCL part with the exact site and spoken time. A later quote preserves that meaning, and the alternate language port words the same meaning without applying a deed. The standard English inventory failure is fixed in the focused release build. All 16 selected Lingua tests passed, including the structural adjunct's separate `at` and `until` cases and the distinction between clock hours and calendar days.

C3 follow-up verification, 2026-12-18. The twelfth integrated gate recorded 3,104 passing named tests, 67 ignored, and two failures. The existing Full profile failure reproduced and the 120-line speech corpus passed. The autonomous Town speech fixture reported ten changed digests across three of five seeds. A paired control compared 5,394 emissions per mode from one executable. All nine changed lines replaced “What is a pleasant?” with “What do you mean, pleasant?” while preserving participants, time, order and counts. The old mode matched the previous oracle. The coordinator refreshed the new oracle with `UPDATE_GOLDEN=1` and integrated the ten changed digest rows. The thirteenth integrated run passed the refreshed speech pin and the 120-line corpus with the new construction alternatives present.

C5 lexical rule, 2026-12-18. English noun groups supply head inflection and indefinite articles to graph wording, inventory labels and trade wording. The trade phrase still selects the head of a preformatted compound, preserves its complement and chooses how to express a countable portion of a mass noun. Inventory and the trade menu read their existing holdings, and physical stock speech reads its existing physical authority. Wording receives the chosen quantity after that policy runs.

C5 pricing review, 2026-12-18. Menu pricing and typed quotes for physical kinds mapped to an `Item` already call the same `overmind::trade::ask` formula. The menu inputs are holdings, `Society::standing` and locality mood. The typed inputs are sale lots, the stored relation, and the seller's tension. Grain and flour have separate physical-stock rules. Trade wording receives a deal and has no price authority. Cross-entry verification must distinguish equality with matched inputs from policy differences caused by unmatched market and personal state.

Z1 dependency review, 2026-12-18. The integration manifest changes add the in-workspace `app-trace` dependency to the headless adapter and promote the existing `phrase` dependency on `lingua` from test-only to runtime for shared English inflection. The lockfile adds only the headless-to-trace edge. The language and simulation crates acquire no dependencies on an application or platform crate through these manifest changes.

| Follow-up verification | Earlier evidence | Latest evidence and outstanding checks |
|---|---|---|
| C4 trade, place, kinship, reporting and ordinary dialogue | The live port fixtures cover selected slices, including an alternate wording for a reported answer. The current release selects the distinct polar availability graph on ten dialogue turns. The alternate port ordinary-question test passes whole-span canonical round trip and rejects a partial span and a Request. The focused Town test now verifies precedence when the selected port and English chart recognize the same surface with different meanings. A separate greeting-plus-age turn still verifies fallback when the port declines it. | The schedule matrix covers all seven output branches, exact site roles, habitual transitions, and the wide gist site and closing bound after a wire round trip. The current and night-open cases preserve delivered meaning and zero deeds with either adapter, and the night response retains its exact quote. The hearing tests admit the opening transition from a refusal-plus-opening answer and separately admit state and transition from a night-closed answer, with exact sites and teller evidence. The reported compound test also preserves the same claims, the reported source, and Hearsay evidence. Independent alternate input readings for stock, price and the previous answer passed their role and effect comparisons. The contextual hours fallback retained the selected site role, original range and delivered meaning in both ports. The `cbba236` integration run passed the preceding-exchange and adapter fixtures, both release suites and exact reference replay. |
| C5 shared affordances | The same morphology is used by graph wording, inventory and trade speech. The phrase pins and inventory wording check passed. The live menu and typed-price fixture agrees with eight loaves in both holdings, then keeps only the typed quote when legacy stock is zero. Both sessions preserve the buyer holdings. The shared sale-stock count passed workplace and embedded-stock tests and the speech corpus. The twelfth workspace gate again passed the matched-input price fixture. | Carry the verified sale and inventory results into the final packet audit. |
| D4 child reading and listener choice | Projected questions keep original surfaces. The ninth workspace window verified the typed rank, the lossy-role distinction, the speech corpus and both release suites. All 50 release complex cases had a graph. The live preference fixture checks projection of the exact source span, equivalent delivered meaning and no deed. Explicit-site hours project through their own local graph, while unresolved reference examples still select the compatibility route. The thirteenth workspace run passed the role comparison, attention margin, same-rank local forms, and both live projected embedded tests. | Clock and calendar child projection preserved selected meaning, source spans, reply and effects in x17 and x38. Typed personal details passed all 182 Town speech tests and preserved those fields in x08, x12 and x48. All six detail aliases and six fixed paraphrases passed both release suites and preserved the selected reading and behavior in their live occurrences. The former generic rewrite table now has typed forms for all thirteen entries. The seller comparison passed for ordinary wares and specialised noun recovery. The integrated release selected the typed seller referral with the original ware and locality ranges, no deed, and the same reply as before. All 281 conversation turns and 50 complex inputs preserved replies, selected meanings and effects against the preceding release. The unqualified first-person sleep child now retains Can and May directly, and x14 and x45 preserved replies, graph spans, chosen meanings and effects. A contextual hours child now uses the typed site of its own coordinated candidate and keeps the original range. Live Town comparisons cover coordinated and preceding-exchange binding and exact delivered meaning with no deed. Other contextual references, modal child readings and repair still need targeted parity before their compatibility paths can be merged. |
| F1 remaining profile differences | The Speed controls reproduced the historical digest, and the refreshed oracle passed in production. In Full, two learned readout changes move willingness across 25 with equal speaking features and recurrent activation. Holding the historical values at those two decisions restores all 1,016 emission records structurally, all 4,256 simulation event rows and the exact Sim and Society digests. The 58 changed surfaces contain 55 greeting variants and three follow-up changes at equal acoustic scores. Independent Town Life checks match conversations, vectors, plans, requests, reports, clocks, living and attention. The resident mind, dialogue policy and dialogue state differ. | The capped production test passed all six ten-day runs with deterministic results, balanced books and a hungry median of zero. The coordinator refreshed the three oracle rows to the independently observed values. The final gate reread the refreshed oracle successfully. The independent ten-day reference comparison passed all three seeds and reproduced those same state digests and line counts. |
| Z1–Z3 integration and closure | The twelfth window passed both release dialogue suites, 20 reference streams with ten exact digests and native capture. The release measured 3,921,920 bytes headless and 3,955,712 bytes game. The thirteenth window passed the refreshed speech pin and materialized the new packed alternatives in live Town tests. The Full profile results are identical across those two windows. The thirteenth window found the structural `ClockHour` inventory failure. | The final workspace gate recorded 3,113 passes and 67 ignored, with all ten A1 failures now passing and zero new or unobserved outcomes. The release dialogue suites reported zero flagged turns across 281 conversation turns and 50 complex inputs. The checker, terminal, real-engine handshake and optional probe passed. The measured executable sizes were 3,950,592 bytes headless and 3,987,456 bytes game, above the package target. The five-seed reference replay matched all 20 streams and the exact world and state digests. The native nested mouse-capture check passed. The additional ten-day Full reference comparison passed all three seeds with identical world and state digests, speech counts, event streams and speech streams, and reconciled ledgers. The subsequent D4 window recorded 3,185 named outcomes, with all ten A1 cases passing again. Both release corpora, Clippy, the Lingua bench, the probe and the terminal tests passed. Release size was 3,954,176 bytes headless and 3,990,016 bytes game. The repeated reference and native checks passed, with all 20 streams and exact world and state digests matching again. The ten-day Full comparison for the D4 window passed all three pairs with exact world and state digests, event and speech files, organic line counts and reconciled ledgers. Subsequent modal and schedule projections passed their focused Lingua tests and are being checked in Town and release. |

Candidate-local references, 2026-12-19. The coordinated hours and proximity fixtures compared a pronoun with the explicit site and checked delivered meanings, exact child text and absence of deeds. The proximity fixture gave the preceding exchange a different place. The embedded hours repair test verified an explicit contentless clarification, a question in the reply and no deed when no site is available. Full validation of `cbba236` passed 3,125 workspace tests, all ten A1 cases, both release suites, exact five-seed reference replay and native capture. The two suites matched the preceding release across all 331 inputs on reply, spans, selected meaning and effects.

Child-chart forms, 2026-12-19. The isolated grammar run passed 16 release composition tests, including seven contextual comparisons and the ordinary reading of impersonal `it`. The integrated Town release run passed 195 speech tests. A controlled fixture feeds two different places through the binder for the same paired question. The winning place follows the higher attention in both directions, and a lead below eight leaves the pair unresolved. Both fixed release suites passed for this snapshot. All 331 cases retained replies, spans, selected meanings and effects. The subsequent modal-place projection passed the 17 focused Lingua composition tests.

C4 dependency audit, 2026-12-19. The `crates/town/src/answers` diff from the plan checkpoint to `cbba236` shows no added direct English imports or qualified references. Independent alternate adapter inputs cover stock, price, reported answers, location and family. The embedded hours test compares preceding-exchange binding and delivered meaning with the read-declining alternate adapter.

Validation records, 2026-12-19. The evidence directories are named by the validation runner inside the external log root. `20261218-234958-28844` covers `49d11d9`, `20261219-002159-23264` covers `cbba236`, and `20261219-004648-29196` covers `9c7f87f`. In each directory, `gate-outcomes.tsv` lists the named workspace results, `gate-comparison.log` compares them to A1, the two `turns.tsv` files carry the dialogue evidence, and `reference-replay.log` and `native-mouse.log` cover F6 and G4. The focused modal exchange records are `d4-modal-exchange-lingua.log` and `d4-modal-exchange-town-v2.log`. The earlier focused fixture failures and their corrected role comparison are recorded in the log.

Modal exchange and child-reader inventory, 2026-12-19. `20261219-011139-22180` covers `77872a3`. The fixed suites matched the preceding snapshot across all 331 inputs. The separate `d4-complex-child-inventory.log` identifies 67 distinct highest-ranked child rows in the 50 complex inputs by case, source range, projection status and form. Thirty-eight supplied a reading from the local graph. Twenty-nine deferred the reading, including known forms for names, kinship, stock and places, as well as a past-event question, the world-dependent `here` and four rows with no form. These are candidate rows in this suite, not a count of all possible English readings.

Classified child normalization, 2026-12-19. `d4-normalized-child-inventory.log` repeats the same inventory on the integrated release library. The total remains 67. Sixty-five now supply a reading from the labelled child and two defer: x09 asks about a remembered speech event and x26 uses `here` to refer to the speaker's place in the world. The normalized form and source range both survive, and the listener still owns authority to recover the event or resolve the place. The pending-name fixture verifies the stored direct-question completion alongside the original projected range. Both ports give the same unbound-hours clarification and the same resolved liking answer without a deed. All 626 release library tests in Lingua and 197 speech tests in Town passed. The full integration gate verifies the release behavior and the remaining cross-module invariants.

Release recovery, 2026-12-19. The first normalized release kept all selected MCL messages and source ranges but changed three replies, recorded in `20261219-014514-26176/dialogue-parity.log`. The compatibility act, predicate and owner select the name answer. The dummy agent with the Late quality selects the time answer. The projected helpers now carry the exact standalone readings found in `d4-native-question-probe.log`, including the existing pronoun loss in MCL. In `20261219-020533-12152`, both release suites match the preceding release across all 331 inputs. The five-seed reference replay and native two-window capture passed. The full workspace run reported 3,138 passes, 67 ignored, and one failure in the new test's loss expectation. Correcting only that expectation gave a passing focused rerun in `d4-normalized-loss-recheck.log`. The combined `gate-comparison-plus-rerun.log` shows all ten A1 cases passing again, with no remaining historical, unobserved, or new failures. The release executables measured 3,965,440 bytes headless and 4,002,304 bytes game, above the package size target.

Static review of reply assembly, 2026-12-18. A ReplyPart carries its compatibility plan, MCL operation and explicit wording together. Sentence replies and coordinated replies both use the same retention rule to reserve each main answer. Town references selected part positions while realizing the reply, delivering meanings, updating context and opening prices. Two full priced lots can both be retained in the coordinated path. The guarded tests distinguish a delivered quote from an unheard emission and verify the exact lot, ledger entries, expiry and both named purchases. The final integrated run should repeat the corpus after the explicit wording change, which restored the earlier clarification text when no explicit response exists.

Third integrated window, 2026-12-18. The workspace completed 63 binaries with 3,078 passed, 67 ignored, and four failures. Eight of the ten historical failures passed. The two remaining historical cases are the Full profile and default-speed digests. Both new Town failures concern expected evidence for intentional features: the family answer changed to a known spouse and the opened route answer now delivers a greeting as well. The subsequent focused controls and Town corpus passed. Clippy, the language corpus gate, the optional probe build, terminal tests and real-engine handshake, and the native mouse capture passed. The release found zero flagged turns in 50 dialogues and 50 complex inputs. The five-seed reference replay matched all 20 streams and ten exact world and final state digests. Release size was 3,899,392 bytes for headless and 3,943,424 bytes for the game, above the foundation's package target.

## 9. Conversations, stories and evidence · 2026-12-19

N0 and N1 are done, N2 has no native comparison yet, N5 to N7 have first slices, and N3, N4 and N8 to N14 are open. Section 11 carries the rest forward. Decision 244. See [Lingua §21](lingua.md#21-discourse-constructions-proposal-2026-12-19) and [Overmind](overmind.md#remembering-and-telling-a-day-proposal-2026-12-19). First demonstration: ask about yesterday, hear a five-sentence account when enough evidence exists, interrupt after the second sentence, clarify a person, resume, then ask about the first event. A short honest answer is correct when little was remembered.

### 9.1. Freeze the experiment before changing behaviour

Use the real headless chat engine with scripted input or its serving protocol. Keep talk.ps1 for interactive reproduction. Compare selected cases through the game probe, including walk-away, background voices and interrupted delivery. Explicitly set the seed in both paths. Check the same starting state and time progression before interpreting differences.

| Group | Allocation | Player turns each | Comparison |
|---|---:|---:|---|
| Core | 50 scripts × seeds 1–10 = 500 | 8–15 | Same player lines, role selectors and clock across worlds |
| Language | 50 core scripts × 3 rewrites on seed 1 = 150 | 8–15 | Synonym, alternate syntax, ellipsis with a recoverable antecedent |
| Long stories | 20 scripts × seeds 11–15 = 100 | 20–40 | Today, yesterday, midnight, older events, interruption and return |
| Several speakers | 20 scripts × seeds 1–5 = 100 | 8–15 | Address switch, witness, gossip, overhearing and silence |
| Noisy input | 25 core scripts × 3 mutations on seed 1 = 75 | 8–15 | Typo, fragment, ambiguity requiring clarification |
| Adaptive | 10 policies × seeds 16–20 = 50 | 8–15 | Follow the actual answer, log choices and fallback branches |
| Exact repeats | 25 specified core cases on seed 1 = 25 | 8–15 | Fresh identical starts, compare full deterministic traces |
| **Total** | **1,000 sessions** | **9,200–17,500 turns** | Exclude control commands and setup |

Sol freezes case IDs, script hashes, role resolution, profiles, initial inventory, prior days simulated, starting tick, waits, audience, stop rules, expected meaning and allowed refusals per turn. Prepare yesterday by actually simulating the previous day. Include a first-day negative control. Reject missing roles during preflight and record rejected setups. Never silently substitute a different person or replace a failed session. Archive first attempts, crashes and retries separately.

Luna C records build and language revisions, configuration, world digest and seed per run. Capture each input, addressee, audible lines in order, timing, silence, token spans, missing senses, construction candidates and rejection reasons, selected graph, unresolved roles, attention competitors, remembered sources, expectations, selected plan, delivered parts, deeds and memory changes. Mark unavailable fields explicitly. Keep raw transcripts and structured records outside the package. Verify trace on/off equivalence. Diagnostic queries must not advance time or teach residents facts.

For adaptive cases freeze a deterministic policy based only on what the player heard. Save the actual path and replay those exact inputs separately against the candidate. Compare live policies by goal completion and branch coverage. Report divergent paths separately. Reserve 50 additional unseen scripts on seeds 21–25, ten per seed, outside the 1,000. Lock before tuning and open only at final review. Replace exposed holdouts for a later cycle.

### 9.2. Dependency graph and ownership

Each row names the owner of all its subtasks. Sol owns interfaces, integration and decisions. Luna A owns language, Luna B owns minds and Luna C owns tooling and validation. Split work by module in isolated worktrees. A different reviewer reads each branch. Build and test only after the relevant implementation window closes. Baseline tooling is a separate window before any behaviour edits.

| ID | Owner | Requires | Delivery and check |
|---|---|---|---|
| N0 | Sol | — | Inventory current ports, capacities and traces. Freeze the manifest, semantic rubric, failure taxonomy and holdout. Check required roles across seeds. |
| N1 | Luna C | N0 | Implement batch runner, per-turn capture, timeouts, replay and report. Check incomplete records, a refused command, crash recovery and tracing neutrality. |
| N2 | Sol | N1 | Run the untouched behaviour baseline, audit the two screenshot sequences in game and headless, publish failure IDs by earliest broken stage. Freeze evidence before fixes. |
| N3 | Luna A | N2 | Audit vocabulary, senses, role classes, valency and synonym collisions. Cover name fragments, trade/barter, spelling repair and unknown goods. Recognition of wine must never create stock. Keep keeper, clerk and trader distinct. |
| N4 | Sol | N2 | Define bounded discourse references, expectations and delivery acknowledgements over existing meanings. Specify stable IDs, ordering, expiry and overflow. Check unchanged single-turn callers. |
| N5 | Luna A | N3, N4 | Compose nested clauses and multi-sentence moves using Lingua §21. Test optional, repeated and missing children, cycles, ambiguous spans and equivalent paraphrases. Keep English choices in the plugin. |
| N6 | Luna B | N4 | Bind follow-ups to delivered roles per conversation. Test destination after going to work, location after referral, intervening overheard speech, competing antecedents and abandoned questions. Preserve privacy and ask a specific clarification on ties. |
| N7 | Luna B | N6 | Select episodes by day, evidence and perspective. Test participant versus witness, missing evidence, fading, midnight, differing emotions and a planned but unperformed deed. |
| N8 | Sol | N5, N7 | Join selected episodes to a bounded story plan. Exercise orientation, sequence, complication, reaction, resolution and evaluation when supported. Check five linked sentences, a short summary and expansion without invented causes. |
| N9 | Luna A | N8 | Realize tense, pronouns, connective choice, reported speech and resumptions. Read back the account and compare roles, polarity, time, attribution and certainty. Check ambiguous pronouns and repeated stock details. |
| N10 | Luna B | N8 | Track pending, delivered and suspended moves. Test interruption after each sentence, nested clarification, resume, explicit abandonment, departure and a busy speaker. No unsaid detail enters listener memory. |
| N11 | Luna B | N9, N10 | Read a player's story, request missing details, correct a claim and retell through two listeners. Test conflicting testimony, hearsay loops, trust, disclosure and reputation. A quoted command never executes. |
| N12 | Sol | N9, N10 | Extend the same graph to introductions, autobiography, directions, explanation, comparison, negotiation, argument, justification, persuasion, promises, plans, predictions, hypotheticals, confrontation and farewell. Pair each with a successful and a refused or unresolved case. Hypotheses never become past events. |
| N13 | Luna C | N11, N12 | Replay the frozen campaign and both adaptive tracks. Run regression, platform and resource checks in §9.4. Produce a paired report and minimal reproducers. |
| N14 | Sol | N13 | Adjudicate regressions, repeat affected packets and rerun the full comparison after fixes. Open the unseen set only after acceptance on the frozen set. Record limits, decisions and release evidence. |

### 9.3. Review every conversation

Luna C assigns each turn its earliest failing stage and optional downstream symptoms. Distinguish setup, input, lexicon, grammar, reference, attention, knowledge, planning, realization, delivery, repetition and memory. Count missing answers even when no output record exists. Compare expected roles, actual knowledge and side effects. An honest unknown, refusal or clarification can pass. A polished answer with invented evidence fails.

Luna A and Luna B split all transcripts for semantic review, blinded to build where practical. Swap a stratified 10% sample and all disputed or high-impact cases. Sol resolves disagreements against the trace. Record case, turn, expected alternatives, actual answer, evidence, suspected cause, confidence and smallest reproducer. Preserve the full conversation when reducing it changes the failure. Group by shared cause and prioritize false facts, unintended deeds, private disclosures and cross-speaker contamination before frequency and style.

### 9.4. Acceptance and iteration

- Luna C runs builds, tests and benchmarks sequentially after coding, with at most 70% CPU affinity, one campaign job and a separate target directory. Record machine, revision, commands, timings, peak memory, trace volume and release size against the foundation target.
- Require 1,000 accounted sessions, no missing traces or unclassified turns, 25/25 deterministic repeats and no trace-induced state changes. Report attempted, finished and passed separately. A broken runner invalidates the measurement.
- Report paired fixes, regressions, unchanged failures and passes by group, seed, role, turn depth and construction. Publish both turn and whole-dialogue rates with denominators. Keep duplicate controls separate from independent coverage. Check graph binding, unsupported claims, repetition, appropriate clarification and successful resumption.
- Sol requires all packet examples to pass, zero unintended deeds, invented evidence or disclosure leaks, and no new unexplained regression. Every remaining broken line reopens its owning packet. Record baseline failures separately and keep the campaign open until corrected or explicitly deferred by the owner.
- Luna C reruns the existing 331 inputs, 50 dialogues, 50 complex inputs, workspace gate, five-seed reference checks and native chat checks. Inspect intentional output changes before updating any reference. Sol reviews dependency direction, duplication, responsibility boundaries, language leakage and bounded storage after each fix cycle.

### 9.5. First campaign

The scenario source is `docs/dialogs/campaign.json`. It extends the existing 50 core scripts with dedicated follow-ups. The long stories use five distinct starting histories and four ways of questioning each. The 75 noise cases use one late turn each for a spelling error, a change to capitalization and punctuation, or a chat abbreviation. They measure immediate handling. Recovery after noisy mid-conversation input is a separate follow-up.

Use Python 3.11 or newer. From the repository, run `python -B scripts/dialogue-campaign.py freeze --manifest PATH` and then `python -B scripts/dialogue-campaign.py run --manifest PATH --engine EXE --out NEW_DIR` under the CPU limit. The freeze uses the full profile by default. Keep the manifest, exact executable hash, raw protocol lines, structured frames and per-case results. The fixed turn-level checks remain in the original conversation suite. Added story and witness cases have a prose goal for semantic review.

The first archive uses the headless serving protocol. It has speaker names, setup descriptions, a selected decision and a separate grammar analysis. It lacks per-listener state hashes, exact delivery times and rejected interpretations. The protocol query comparison tests observable neutrality. A native delivery comparison needs additional evidence. Keep first-run data under its original manifest and runner revision.

Run `python -B scripts/analyze-dialogue-campaign.py --manifest PATH --run RUN --out REPORT` to index the archive, with `--compare OTHER_RUN` for paired inputs. The review queue and repeated-input clusters are signals for adjudication. Only matching original seed-one turns have the original assertion checks. Use `--replay-from RUN` on a candidate run to keep the archived adaptive inputs fixed. Run live policies separately to measure their own branch choices. Candidate runs can request `--state-digests` for initial and final domain hashes.

For a timed candidate run, `--focus-first` puts stories, witness scenes and adaptive cases ahead of the cross-seed matrix, then checks the seed-one core cases and their repeats. `--budget-seconds N` stops between conversations and preserves pending case IDs in the archive request and results. Exit status 2 denotes a partial run without a detected execution failure.

The first semantic review found a dated past `Do` query routed to occupation on `long-day-store-4-s11/s12/s13` turn 8. The first implementation reads the date and addressee from that graph, even if a general construction supplied it. The same scenarios show that `Go on.` can currently fetch a loosely related recollection. That is evidence for N10, which needs a delivered story and a resumable state.

Two other recurring failures remain separate. `core-d06-s01/s02/s03` turn 7 reads `just now` as present time after a confirmed purchase. Repair requires a recent past role and an evidence window that can cross midnight. A daily total cannot describe the last purchase. `core-d04-s01/s02/s03` turn 7 asks for a place to request wood. The response names a trade without grounding a location. A referral needs a different location role from the respondent's own workplace. The midnight dialogue controls advanced the clock correctly, but their hosts were asleep, so they do not measure an awake resident's date binding.

The lexical queue also groups recurring misses around `first`, `same`, `answer`, `mentioned` and `yourself`. Their proposed roles are ordinal position, identity, earlier delivered response, earlier mention and firsthand evidence. Check each role in a construction and against the relevant history before adding aliases. Repeated inputs across seeds contribute multiple observations to these clusters.

The adaptive review found one script that interpreted a denial of needing wood as a reason to promise wood. Keep that input in comparisons with the first archive. The next manifest requires an affirmative reply in the live test. The multi-speaker setups exercised addressed turns with distinct names. Their logs contain organic speech during waits, but no competing audible response inside an explicitly directed player's response frame. Add a controlled interleaving and a private sentinel with both a successful recall and a negative witness control.

The candidate replay changed `adaptive-branch-locate-s16` turn 2 from an unknown answer to `I work at Corder Forge.` The delivered movement now has a Goal edge. Turn 3 still loses the proximity relation in `Is that near the well?` and asks whether the player wants the well. The reply to a work-location question supplies the forge correctly. The next construction must represent proximity between the forge and the well, with separate roles for each. A bare location follow-up to an already named workplace also remains unresolved in the Bedre control.

In `long-day-store-4-s11` turn 8 the candidate replaces an occupation answer with two recorded destinations. A separate seed-one control gives an honest unknown before the first full simulated day, followed by a remembered destination after it. The original seed-one ambient simulation and candidate match byte for byte in the two-day speech log. Their ordinary output differs only in the domain hash. A controlled replay with and without diagnostic queries has the same observed trace and initial and final domain digests.

## 10. Action graphs and deduction · 2026-12-19

Design only. The action inventory and inference contract are in Overmind under “Actions, methods and evidence as a graph”. English phrase attachments and the list of conversational families are in Lingua. Decision 249 fixes the ownership of the execution boundary. Build a shared path that can resolve a named public place and answer an exchange question before migrating other families.

| Packet | Owner | Requires | Proof of completion |
|---|---|---|---|
| A10.1 | Sol | — | Inventory the authoritative variants, roles, guards, outcomes and event projections. Distinguish implemented methods, knowledge-only relations and proposals. Add an exhaustive variant-coverage control for each source as it is migrated. |
| A10.2 | Sol | A10.1 | Specify stable concept and role boundaries, freshness, explicit unknown, effect authorization and proof records. Preserve MCL numbering and existing saves. Assert that reading, asking and proposing cannot execute an action. |
| A10.3 | Luna A | A10.2 | Implement typed complement attachments with reusable expectations for prepositions, noun phrases and questions. Cover “trade with”, “trade in”, “trade at” and nested attachments without fixed strings for every combination. Keep both supported readings of a genuine tie. |
| A10.4 | Luna B | A10.2 | Bind typed world identities from the addressed conversation and known places. Test optional article and capitalization, alternative names, a duplicated title, an unknown title and refusal to reveal a private place. |
| A10.5 | Luna B | A10.2 | Define exchange and item method descriptions over existing ownership, stock, reach, workplace authority and offer checks. Verify that a farmer can sell an eligible surplus and a trader without a usable lot cannot. Verify the destination account after a real authorized sale. |
| A10.6 | Sol | A10.3, A10.4, A10.5 | Deliver a read-only role query with attributable evidence and ranked bindings. Use the screenshot controls for the inn and trader. Refuse to infer a partner, price or past sale from an occupation. Keep proximity between two explicit place roles. |
| A10.7 | Luna B | A10.6 | Add bounded backward search from goals to alternative methods and their typed prerequisites. Find buy, receive and bake paths for acquiring bread where supported. Expose blocking guards and preserve state when proposing a path. |
| A10.8 | Luna B | A10.6 | Project actual outcomes, failure reasons, witness access and timestamps. Invalidate stale offers by identity and evidence. Test quoted instructions, hypothetical consequences, delayed acceptance, sale to another buyer, and ambiguous or conflicting reports. |
| A10.9 | Luna A | A10.6, A10.8 | Word answers and method explanations from the proof graph. Retain the requested slot across an interruption. Verify language aliases, passage across sentences, and correctly scoped clarifications through the same plugin interface. |
| A10.10 | Sol | A10.7, A10.8, A10.9 | Migrate the remaining inventory by executor family, in separate slices. Prioritize movement and items, then production and needs, projects and civic work, followed by social and narrative control. Record uncovered methods and semantic losses. |
| A10.11 | Luna C | A10.6, A10.7, A10.8, A10.9 | Freeze the new controls and replay the thousand-dialogue archive before opening a fresh holdout. Check proof completeness, role accuracy, no unauthorized effects, deterministic trace equality, and cost by candidate count and query depth. |
| A10.12 | Sol | A10.10, A10.11 | Review coupling and duplication. Remove a compatibility path only when measured equivalent coverage exists. Repeat affected controls for each fix and report what remains unsupported. |

Use the running system's enum variants and validators as the inventory source. For an unsupported operation, return an explicit unresolved result with the originating span or missing fact. The first slice should have one place-resolution control, one participant-role ambiguity control and one trade-state control in the same multi-turn fixture. Later slices should show that the same operator and evidence rules work for a different action family. Do not equate adding one alias with implementing a method.

## 11. Language graph migration · 2026-12-19

The migration moves one family of conversation at a time from the present readers and reply branches to a single path: heard text, candidate graphs, bound roles, accessible evidence, a decision, a pending reply, delivered parts. It carries sections 9 and 10 to their end. The first family is exchange, because a short talk with a shopkeeper fails there: `Do you want to buy something?` is read correctly and then echoed as `Do you want to buy?`, and the player's correction `No, I'm asking if you want to buy.` is read as a refusal.

### 11.1. How the work runs

On 2026-12-20 the direct, complete inquiry about the listener wanting to buy unspecified goods moved to selection from the turn graph in Town. Other exchange questions and repairs still have compatibility routes. The core WorldGraph pack supplies typed requirements and predictions for trade, barter and negotiation. Other frames can still carry prose conditions and effects.

- The coordinator owns interfaces, `speech.rs`, shared registration, goldens, documents and merges. Two workers build, one for `grammar` and `lingua`, one for `town`. One worker each has tooling, fixtures, review and the inventories of the next families. A branch is reviewed by someone who did not write it.
- Workers read and write at the same time, but `scripts/slot.ps1` lets one build, test run or campaign run at a time.
- A packet passes its crate's tests, `gate.ps1 -Fast` and a review. The full validation and the paired campaign run at the milestones marked M, and for any change that can execute a trade.
- A family moves through Legacy, Observe, Compare, Selected, Primary and Retired. One route has authority at every step, and an uncertain reading never falls through to a more permissive old branch.
- The held-out conversations are opened once, in P39.

### 11.2. Packets and state

The owner ordered the code first and every build and test at the end. "Written" means committed and read by the coordinator, and neither compiled nor tested.

P37 reports the live reader and answer-family decisions as separate fields. Family counts use event views from the English package. Pairing compares stages in order on matching inputs, reports absent observations and retains the replay case ID. The blind review samples paired turns with family coverage and puts the build labels in a separate key. The release mode of `dialogue_score.py` (`dialogue_release.py`) needs identity, scenarios, units and an evidence root and exits 3 on a gap; exploratory scoring is unchanged.

| ID | Requires | Delivery | Carries | State |
|---|---|---|---|---|
| P00 | none | Preflight, safe worktrees, sealed evidence | N0 | done |
| P01 | P00 | Campaign runner checks, build slot, gate base | N1 | done; runs at the end |
| P02 | P00 | Inventory of the language layer | N3 | done |
| P03 | P00 | Inventory of routes, state and effects in Town | N4 | done |
| P04 M | P01, P02, P03 | Untouched baseline and first broken stage per turn | N2, A10.1 | baseline tests and operations map done; campaign at the end |
| P05 | P04 | Stage contracts, identity and loss rules | N4, A10.2 | written |
| P06 | P05 | Trace formatter and normalized comparison | N1 | written |
| P07 | P05 | Senses, families and identifiers as checked data | N3 | written |
| P08 | P05 | Immutable listener and conversation snapshots | N4 | written |
| P09 M | P06, P07, P08 | Observer at the real route, behaviour unchanged | N4 | written |
| P10 | P09 | Typed syntax expectations and attachments | A10.3 | written |
| P11 | P09 | Public place identities and recent mentions | A10.4 | written |
| P12 | P09 | Contrast corpus and trace oracles | A10.11 | written |
| P13 | P10 | Controlled infinitives, indefinite goods, roles, scope | A10.3 | written |
| P14 | P11 | Read-only exchange evidence | A10.5 | written |
| P15 M | P12, P13, P14 | Named inn and exchange question through the live port | A10.6 | written |
| P16 | P15 | Correction, restatement, scoped denial | N5 | written |
| P17 | P15 | Thread state, suspended expectations, expiry | N6 | written |
| P18 | P15 | State matrix and forced misunderstanding | A10.11 | written |
| P19 M | P16, P17, P18 | First playable milestone, headless and native | N2, N6 | open |
| P20 | P19 | Composed graphs of three and more clauses | N5 | written |
| P21 | P19 | Calendar grounding and episode selection | N7, A10.8 | written |
| P22 | P19 | Deterministic generation and stress | N13 | written |
| P23 | P20, P21, P22 | Story plans from eligible memories | N8 | written |
| P24 | P23 | Realization through the language adapter | N9, A10.9 | written |
| P25 | P23 | Bounded methods and hypothetical consequences | A10.7 | written |
| P26 | P25 | Pending, delivered and suspended transitions | N10 | whole-line delivery active, see decision 265 |
| P27 M | P24, P26 | Reading, response and narration joined | N9, N10 | written |
| P28 | P27 | Descriptive conflict family | A10.3 | written |
| P29 | P27 | Accounts, corrections, retelling, rumours | N11 | written, see decision 266 |
| P30 | P27 | Rehearsal of the thousand sessions | A10.11 | tooling in work |
| P31 M | P28, P29, P30 | Coupling audit | A10.12 | static reviews and first repairs recorded; acceptance queued for validation |
| P32 | P31 | Movement, routine, perception, objects | A10.10 | written |
| P33 | P32 | Inventory, gifts, loans, payments, exchange | A10.10 | written; gifts and payments stay with the older answers |
| P34 | P33 | Gathering, production, food, rest, care, incidents | A10.10 | written |
| P35 | P34 | Projects, assignments, civic work | A10.10 | written |
| P36 M | P35 | Social, epistemic, attention, departure, narrative | A10.10, N12 | written |
| P37 M | P36 | Full paired replay and blind semantic review | N13, A10.11 | tooling written (release scoring, evidence cross-checks, pair refusals; R5.1, uncompiled and not run); no paired replay and no blind review done |
| P38 M | P37 | Repairs, retirement of old routes, rollback | A10.12 | new routes behind switches (lingua-graph R1-R3, lingua.md 22.22; uncompiled); retirement waits for a shadow comparison |
| P39 M | P38 | Frozen candidate, unseen set once, records | N14 | open; held-out set unopened |

### 10 Repair wave 2026-12-20

Repairs of the audit v2 findings (`39e1cff`), in four waves. An arrow waits for the wave before it.

```mermaid
graph TD
  W1[wave 1: H1-H6, committed 094008d] --> W2[wave 2: W1-W3, D1, R1, R2, committed 094008d]
  W2 --> W3[wave 3: X1-X10, uncompiled until the lead builds]
  W3 --> W4[wave 4, not started: G3 reader classes, old-path G9, re-measurement on a new held-out set]
```

## 12. The world as solids · 2026-12-24

Decisions 466 to 468; the mechanism is in `docs/gameplay.md` section 10. The coordinator works on the branch `solid-world`, each worker on `solid/<packet>` in a worktree of its own. At most five workers at a time (the owner's word of 2026-12-24), a packet starting as soon as a worker is free: the stronger model (O) for the picture's arithmetic, the core and the view, the smaller one (S) for solids translated one to one, tools and removal; at most three of either. Only the crates being changed are built; the whole game is tested at the gates. A branch is read by a worker who did not write it, then merged by the coordinator.

```
E0 pilot -> G0 -> wave 1 (R1 R2 R3 K1-K7 N1 F1) -> G1 -> C1 -> wave 2 (C2 C3 C4 C5 N2 T1) -> G2 -> V0 -> wave 3 (V1-V5 F2) -> G3
```

| Packet | Model | What | Owns | Done when | State |
|---|---|---|---|---|---|
| E0 | lead | skeletons with interfaces, `math`, `kit`, `tex`, camera and fill, fixtures, the pilot | `solid`, `scenery`, `spikes/world-2d5/fixtures.mjs` | pilot meshes and depth equal the mock-up's | done 2026-12-24: arithmetic, the yard's meshes, world and six fillings equal |
| R1 | O | shadow maps, light of the hour, layers and the view | `solid/src/{shade,light,layer,view}*` | depth, shadow maps and touched boxes equal | merged 2026-12-24: 5,696 stages equal; joined with R3 in J1 |
| R2 | O | the painter: tones, corners, lines, strokes, sky | `solid/src/paint*` | painted layers within the threshold | merged 2026-12-24: 131 pictures equal, bit for bit |
| R3 | O | finish, palettes, styles and their file | `solid/src/{finish,palette,style,looks}*` | finished pictures equal for given layers; a styling read and written the same | merged 2026-12-24: 786 cases equal |
| J1 | O | Review of R1 and R3 by a worker who wrote neither, then the view uses the real finish and palettes | `solid` (view, layer, finish, palette, styles) | no stand-in left; frames with real styling equal the mock-up within 1 of 255 | merged 2026-12-24: 12 findings, 11 repaired; whole frames of the yard equal bit for bit (7,288 stages) |
| K1 | S | houses and roofs | `scenery/src/{houses,roofs}*` | meshes equal: every kind, 12 seeds, every choice | merged 2026-12-24: door, house, shed equal; gate 33 of 34 and one known tie |
| K2 | S | furniture | `scenery/src/furniture*` | as K1 | merged 2026-12-24: 24 kinds equal, one known tie (hearth) |
| K3, K4 | S | things of the street, a half each | `scenery/src/street*` | as K1 | merged 2026-12-24: all 28 kinds of the street equal |
| K5 | S | nature and the ground | `scenery/src/{nature,ground}*` | as K1; the ground also as a picture | merged 2026-12-24: 12 kinds equal, the ground at 16,000 places |
| K6 | O | rooms, their cameras and zones, scenes | `scenery/src/{rooms,scene,town}*` | rooms and cameras of 40 houses equal; six scenes give the same worlds | merged 2026-12-24: 77 cases equal, with the whole street |
| K7 | S | goods and what can be used | `scenery/src/{goods,usable}*` | as K1; moving parts in eight states | merged 2026-12-24: 12 kinds equal, use 643 answers equal |
| N1 | O | solids the mock-up lacks: inner walls and doors, stairs, hatch and ladder, cellar | `scenery/src/inside*` | nothing floats, nothing passes through; pictures looked at | merged 2026-12-24: partition, stairs, hatch, cellar, rack, floors with a well; 11 tests; sheet looked at |
| F1 | O | characters: a kept comparison with the mock-up; checks for showing through, floating, gait and contact | `spikes/rig-2d5/fixtures.mjs`, `faces/examples`, the library's tests | the comparison runs from the repository | merged 2026-12-24, reviewed: 1,272 figures, 8 at a tie of rounding (a cloak's middle line in sleep); 69 tests |
| C1 | lead | the plan in the core: types, questions, hash, `tile_cm`, `At::Floor`, what can be used | `world/src/built*`, `world/src/{lib,things,capabilities}.rs` | `world` tests | merged 2026-12-24 (done by a worker): the world holds its buildings, `At::Floor`, queries; 82 tests |
| C2 | O | the generator: plan of a house from its lot, levels, cellar, stairs, furnishing | `genesis/src/built*`, `genesis/src/{geometry,layout,lamps}.rs` | every house of 20 towns can be walked from door to every station | merged 2026-12-24: plans for every building, 71 tests; pinned world hashes to re-record |
| C3 | O | walking with floors, paths through doors and over stairs, stations (lane S) | `sim/src/{lib,path,walk,contact,errand,setup}.rs` | `sim` tests; hash version 4 | merged 2026-12-24: 84 tests on generated towns; 60 days 0.29 s -> 0.40 s |
| C4 | O | reach, sight and hearing by room; things on furniture from the plan (lane S) | `town/src/{handle,delivery,conversation,overhear}.rs`, `town/src/living`, `town/src/answers`, `world/src/things/rules.rs` | `town` tests | merged 2026-12-24: 1,894 pass, the 23 red before are the 23 red after |
| C5 | S | probe text with room and level, the town's scripts | `app-headless`, `scripts/town_*.py`, `scripts/game_talk.py` | scripts run on the new town | waits |
| N2 | S | shrine, water and bridge, field, gate, fire basket, den; goods the game has and the mock-up lacks | `scenery/src/extra*` | as N1 | merged 2026-12-24: 18 kinds, and the check that nothing floats as a test |
| T1 | S | a picture from a scene and a style file; a small comparison in the gate | `scenery/examples`, `scripts/gate.ps1` | the gate runs it | merged 2026-12-24: 54 whole frames of the six scenes equal bit for bit; `solid_check.ps1` 54 s |
| P1 | O | the picture on threads, the same picture; a table of times | `solid` (not `kit`, `mesh`, `math`, `tex`, `json`) | every comparison at 0 differ with 1 to 12 threads | merged 2026-12-24: equal with 1 and 12 threads; at 1152 x 918 a room 53 ms, a street 27 ms, ten walkers 8.2 ms (target 8) |
| S1 | O | the crate `setting`: its interface; a building of the plan as a house of solids, levels as worlds, set cameras per room, kept pictures, `see` and `pick` | `setting` (not `street`) | tests on generated towns; pictures of rooms looked at | merged 2026-12-24: 24 fixture kinds, 1 to 4 cameras a room, 14,195 free cells clear of solids; pictures looked at |
| S2 | O | the street in `setting`: the map as ground and things, outsides of buildings, pieces of background, light by the hour | `setting/src/street*` | pictures of a generated town; a piece within 50 ms | merged 2026-12-24 (done on a smaller model, the right picture first): 7 tests; pictures of a generated town looked at; speed is S3 and after |
| S3 | S | trees light enough for a forest: a `detail` setting that leaves the mock-up's tree as it is by default | `scenery/src/nature*`, the choice in `setting/src/street*` | a fifth of the triangles, the same tree from above; comparisons unchanged | merged 2026-12-24: a fifth of the triangles; forest edge 2.6 s to 1.2 s; the same tree by eye, the measured likeness not reached (65 % of points differ, asked 12 %) |
| S4 | O | the picture fast enough to play: a worker thread for still pictures, the street as pieces fixed to the world and drawn ahead, light piece by piece | `setting`, additions in `solid` | no call over 8 ms on the game's thread on a walk through a town; pieces equal to the whole picture | running |
| RC | O | a review of the core's change (world, genesis, sim, town) by a worker who wrote none of it; read-only | none | findings by weight | done 2026-12-24: 0 heavy, 7 middle, 17 light findings |
| RF | O | repairs of the core after its review, a failing test first for each middle finding; then the town's 60 days back to seconds | `world`, `genesis`, `sim`, `town` | the town's failures within the 23 known; 60 days under 8 s with equal hashes | running |
| D2 | S | people who sit, lie and work where the furniture is: a sitting pose, a sleeper on the bed's top | `faces/src/folk*`, the figure library, one function of the game | tests; a sheet looked at | running |
| D1 | S | people as solids: figures of a moment into one world with anchors, poses kept, feet that do not slide; pairs and carrying | `faces/src/folk*` | tests; a sheet of people looked at | merged 2026-12-24: 17 tests; 30 people 110 ms fresh, 18 ms kept; sheet looked at |
| A1 | O | the game on the new core: the player with a floor and a position in units, walking on the lattice and over stairs, furniture and things by fixtures; the old view removed; it compiles and shows `setting`'s picture | `app-game` (not its overlays) | `cargo test -p app-game` on what does not draw | merged 2026-12-24: compiles, the street and a room shown; 611 tests pass, 14 fail (5 recorded digests, 9 not traced); 30 files and 6,548 lines of the old drawing deleted |
| E1 | O | what lies over the world on the new picture: pointer, hover, bubbles, hints, marks, minimap, probe | `app-game/src/{pointer,hover,bubbles,hints,minimap,devview}*`, `probe/*` | the probe's mouse tests | running |
| F3 | S | the headless tools and scripts on the new core | `app-headless`, `overmind/tests/item_check.rs` | `game_talk.py` runs | merged 2026-12-24: compiles; 340 pass, 23 fail (not traced); `game_talk.py` 72/97, 107/112, 155/160 against 68, 112, 157; 60 days 267 s against 4.2 s: open |
| G3 | S | tests and pins of the game moved; old pictures of the world deleted | `app-game` tests, `art`, `present/src/{tiles,light,lighting}*` | the gate | running |

Gates. **G0**: pilot equal, time measured, own `sin` and `cos` decided. **G1**: six scenes at three hours as in the mock-up, nothing floats. **G2**: everything compiles, the town lives sixty days, talk not worse than recorded. **G3**: `gate.ps1 -Full`, tables recorded again, frame time, a list for the owner at the keyboard.

### 12.1 What the game does not show yet · 2026-12-25

Merged into `main` on 2026-12-25. The joints between the packets (`On::Counter`, `With::share`, `Rest::upper`, `view/dark.rs` `Doorway`, `figures/folk/station.rs`, `view/signs.rs`, the library's `Action::Serve`) are made first, with nothing changed in the picture; then the five run at once.

| Packet | What | Owns | Done when | State |
|---|---|---|---|---|
| LA | silhouettes, opened crowns, the board as a solid | `app-game/src/view/{stage,project,pick,flat}.rs`, `beasts.rs`, `setting/src/lib.rs` | the player is seen behind a house, under an oak and behind furniture; the board is picked and read | merged: `74987fb8` |
| LB | two in talk turned to each other | `faces/src/folk*`, `app-game/src/figures/folk.rs`, `figures/folk/pairs.rs`, library `pair.rs` | feet stay within 2 cm, nothing jumps at the start or the end | merged: `fa6fcf40` |
| LC | clothes of one who sits, arms of one who sleeps | library `drape.rs`, `sit.rs`, `plight.rs`, `build.rs`, `checks/looks.rs` | no fault in 1,728 pictures | merged: no fault in 1,728 pictures of who sits; the arms of who sleeps lie, caps cover the ears |
| LD | hands of whoever serves at a counter | library `bodies.rs`, `work.rs`, `motion.rs`, `checks/moving.rs`; `figures/folk/station.rs`, `setting/src/rest.rs` | hands on the counter, not in it nor in the goods | merged: `2947888b` |
| LE | signs clear of heads, the door in the dark, the developer's panels | `app-game/src/view/{signs,dark}.rs`, `hover.rs`, `devview.rs`, `minimap.rs`, `hints.rs` | one behind the other: both heads seen; each house shows its own door | merged: `07422afe` |

## 13. Review of the game on the picture of solids · 2026-12-25

The owner's word: the game on the new picture is unplayable, so the whole of it is reviewed and then worked through in rounds, speed first; language is left out for now. Six readers (the smaller model, read-only, on `a80d696e`) took one part each: the frame's path in the game, the interface drawn every frame, `setting`, `solid`, `scenery` with `faces`, and the structure of the game and the new core. The coordinator measured. A finding below is a reader's claim from the code unless it says **measured**; a time it names is an estimate until a round measures it. A round takes rows from 13.3, measures before and after with the frame bench, and strikes the rows it closed.

### 13.1 Measured (release, 1920x1080, world picture 1152x918, seed 1, noon, Windows, once or twice each)

| What | Time a frame |
|---|---|
| A step of the simulation | 0.015 ms |
| Drawing a frame in the street, residents talking nearby | median 100 to 162 ms, 95th percentile 295 to 328 ms (budget 33 ms) |
| The same in the tavern | median 26 to 30 ms, 95th percentile 164 ms |
| `bubbles::draw_talks` (all of it `bubbles::layout`) | 27 to 102 ms |
| `side::draw` | 28 to 103 ms; its models and widgets together under 4 ms, the rest unmeasured, and it rises and falls with the bubbles |
| `Stage::paint` | 27 ms: `Folk::solids` 10, `Setting::draw` 16 |
| `flat::draw` | 4 ms |
| `compose::finish` | 4 ms |
| `tell`, `work`, minimap, pointer, hover | under 0.3 ms together |

The walk of `setting` alone (`examples/walk`, twelve threads): `draw` in the street 3.4 ms median, 6.5 ms at the 99th percentile; in rooms 6.8 ms median, 13 ms at the 99th, 128 ms worst. So the picture of solids is not what makes the street slow: what the interface asks of the picture is. Not measured: the second caller of the bubble layout apart from the rest of the side, a walk, a night, a long game (the book and the chat grow), more than about six people in view.

Fixed before the review (`a46ef575`): the first picture of a street never became whole, because pieces were laid only by `draw` and the game does not draw in the dark.

### 13.2 What the review found, in short

1. **The interface scans the whole picture.** Every bubble, dot and talk asks for the outline of its speaker (`Speaker::of` → `project::runs` → `runs_on`), which walks every point of the picture, and the whole layout is built twice a frame. Measured as the largest cost.
2. **The game's clock is the drawing.** One step a turn of the loop with no catching up: at 160 ms a frame the world goes about six steps a second, and the keys are read as rarely. A dark of a passage, a change of size and a change of the map stop the world until a picture is whole.
3. **Nothing is kept between frames in the interface.** The book's seven pages, the chat, the map, the layout table, the hint strip, the list of things to do are built anew each frame.
4. **People are built again and again.** Poses seldom recur (32 steps of standing, the doing before in the key, a key from a `Debug` string), the painter's threads have no memory of their own, and there is one fineness for every distance.
5. **The street's live draw does whole-screen work for a few people.** No crowd light on the street (`few`), a shadow map cleared and drawn every frame, every leaf swayed, the whole screen composed on one thread and copied twice.
6. **Rules of the game live in the application.** Doors, hatches, felling, intrusion and the player's walking are in `app-game`; residents and the headless tools do not see them. `Game` has about 75 fields.
7. **The seam between game and picture is unwritten.** The order of `size`, `watch`, `work`, `ready`, `draw` and the queries is implicit; a budget under 16 ms means nothing; tests wait in a way the game never does.
8. **Translation leftovers.** Over 2,000 lines of the mock-up's rooms and scenes in `scenery`, the old lighting in `present`, three calls of `setting` the game never makes.

### 13.3 Findings

Severity: **H** stops play or is a fault seen, **M** costs time or risk, **L** tidiness. Paths are under `crates/`.

#### A. Speed of a frame: what the interface asks of the picture

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| A1 | H | `app-game/src/bubbles/pop.rs:41`, `view/project.rs:390`, `setting/src/street/ask.rs:32`, `setting/src/frame.rs:72` | **Measured.** The outline of a speaker scans every point of the picture, with a closure and a hash lookup a point, after rebuilding a map of all laid pieces; it is used only for how wide the figure is beside the bubble. | Scan only the box of the thing, keep the runs for one picture and one pick; the bubble takes the box of the person. |
| A2 | H | `app-game/src/bubbles.rs:375,415,423`, `hints.rs:410` | **Measured in part.** The layout of all bubbles is built in `draw_talks` and again in `rects` for the hint cards. | Build it once a frame and hand it to both. |
| A3 | M | `app-game/src/bubbles/paint.rs:18` | A talk refused for overlap has already paid for its outline. | Ask for the rows after the place is found. |
| A4 | M | `app-game/src/view/flat.rs:30`, `view/project.rs:274` | **Measured 4 ms.** For the board and each beast, `before` is asked for every point of a square of 2t by 2t, each time with `flat_box`, `floor_at` and a projection. | Find box and foot once a sprite and ask the picture for one mask. |
| A5 | M | `app-game/src/hints.rs:455`, `bubbles.rs:355`, `view/project.rs:123` | `person_box` and `crown` run for everybody "with" the player (out of doors the whole town), each over all laid pieces (`extent_on`), several times a frame for the same person. | The boxes of the people on screen once a picture, shared. |
| A6 | M | `app-game/src/view/flat.rs:49,56`, `sim/src/contact.rs:89` | Signs cover the whole town out of doors; indoors each `with_player` walks all bodies, so signs, heads and boxes grow with the square of the people. | The set of who is seen, once a frame. |
| A7 | L | `app-game/src/bubbles/paint.rs:47` | Every fading bubble takes a whole frame of scratch (about 2 MB) and draws twice. | A scratch of the bubble's size, or dither while painting. |
| A8 | L | `setting/src/street/ask.rs:32-103`, `setting/src/frame.rs:72-159` | Runs, extent, level and before are written twice, for the street and for rooms, with rules that drift. | One scanner behind a small trait of questions to a picture. |

#### B. Speed of a frame: the interface itself

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| B1 | H | `app-game/src/side/mod.rs:60`, `side/book.rs:61` | All seven pages of the book are built every frame, whichever is open and even with the side hidden: beliefs cloned and sorted twice, every entry worded and wrapped. Grows with play. | Build the open page only, kept until the state it reads changes. |
| B2 | H | `app-game/src/side/chat.rs:367` | The chat sorts and clones all held beliefs, walks the day's lines, searches claims line by line and clones lines into threads each frame; forty are drawn. | Keep the model until lines or beliefs change; build the tail that shows. |
| B3 | M | `app-game/src/side/mod.rs:209,260` | `chat.clone()` copies every thread and portrait a frame to open one thread; while typing `chat_rect` builds the model again. | Open the thread in the model. |
| B4 | M | `pane/src/widgets/chat_view.rs` | Up to forty lines wrapped and measured each frame, twice while typing; `Input::of` built three times. | Keep wrapped lines by line and width; pass one `Input`. |
| B5 | M | `app-game/src/side/book.rs`, `board_screen.rs:172`, `minimap.rs` | `g.opportunities()` rebuilds and sorts the whole list several times a frame while a paper is followed. | Once a step. |
| B6 | M | `app-game/src/minimap.rs:52` | While shown, the streets (size squared tiles) and names are rebuilt and redrawn each frame. | Keep the still layer by town. |
| B7 | M | `app-game/src/figures.rs:188-196` | Each portrait formats a `Debug` string as key and clones its pixels each frame; a miss paints on the game's thread (about 10 ms) with four built models kept. | A hashed key, shared pixels, misses on a budget. |
| B8 | L | `app-game/src/screen.rs:116` | The layout table is parsed on every draw, card, click and wheel. | Keep the solved layout in `Screen`. |
| B9 | L | `app-game/src/hints.rs` | `target()` and `offers()` with their `allowed()` checks run several times a frame. | Once a frame. |
| B10 | L | `app-game/src/side/book.rs` (`hit`, `rows`, `row_pixel`) | A click draws the book into a new frame; `row_pixel` does so a row. | Hit-test from the layout. |
| B11 | L | `side/mod.rs:45`, `minimap.rs:164`, `audible.rs`, `hints.rs`, `windows.rs`, `side/research.rs` | Palette copy, `Theme::generate`, font and pointer set up in each; the winter register drawn twice (`view.rs:90`, `side/mod.rs:106`). | One context of the frame; draw the register once. |

#### C. Speed of a frame: people

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| C1 | H | `faces/src/folk/drawing.rs:58`, `solid/src/crew.rs:26` | The cache of drawings is `thread_local` and the painter's helpers are new threads at every call: a helper that paints a textured person builds the whole figure (`spec.scene()`) and parses the style file again, every frame. Outside the 10 ms measured. Unverified: count `spec.scene()` first. | Drawing data that can be sent with the pose, or threads that live on. |
| C2 | H | `faces/src/folk/pose.rs:150-160` | A standing pose is keyed by the clock's step modulo 32, a person and a doing: 32 meshes of about 4 ms before one recurs. | A loop of four to eight steps, or a still body with parts turned. |
| C3 | H | `faces/src/folk/pose.rs:184` | The doing before, in sixteen shares, is in the key: each change of doing makes poses that seldom return. | Two to four shares, or blend two kept meshes. |
| C4 | H | `faces/src/folk.rs:47` | `mark` hashes `format!("{who:?}")`: a mood, a load or a wound orphans every pose of the person. | Key on what changes the mesh; keep body apart from face. |
| C5 | M | `app-game/src/figures/folk.rs:19,242` | The budget of new poses counts poses, not time, knows no distance, and builds on the game's thread; everybody in view is made a world of solids again each frame. | A budget of milliseconds or a worker; skip who has not changed. |
| C6 | M | `faces/src/folk/pose.rs:17` | One fineness (`FINE` 0.8) at any distance; `Crowd::folk` transforms every corner and clones materials and names each frame. | A coarse level by distance; keep the world of one who stands. |
| C7 | L | `faces/src/folk.rs` (`With`), `pose.rs` (`Pair`) | Two in talk are paired since LB (`figures/folk/pairs.rs`). | Done. |

#### D. Speed of a frame: the street's and the rooms' live picture

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| D1 | H | `setting/src/street/glass.rs:50`, `solid/src/view/pictures.rs:60`, `view/pane.rs:90` | The street never sets `View::few` (rooms do): every point of a body loops every lamp and reads nine samples of a texture where two would do. | `few = Some(3)` on the glass, as part of `Styles` so that it cannot be forgotten. |
| D2 | H | `solid/src/view/moving.rs:103` | The map of what those who move shade (512 squared) is cleared and drawn each frame over the box of all movers, flames and door leaves among them. | Only lumps that move and stand in the sun, fitted to their box. |
| D3 | H | `solid/src/view/moving.rs:210-245` | Lamps are chosen by the half diagonal of the box of all movers, so people apart defeat it; up to six maps are drawn one after another. | Test lamp against lump, draw maps side by side, keep a map while neither moved. |
| D4 | H | `solid/src/view/pane.rs:266`, `setting/src/street/scene.rs:156`, `app-game/src/view/stage.rs:297`, `view/compose.rs:70` | The whole screen (about 1.06 million points) is composed on one thread each draw, then turned point by point into `Vec<u32>`, then copied into the frame. | Compose the boxes that changed, in bands, straight into 0x00RRGGBB. |
| D5 | H | `setting/src/street/glass.rs:12,50`, `solid/src/paint.rs:172`, `view/moving.rs:89` | `WIND = 0.5`: every leaf point of the pane, margin included, takes three sines each frame with nobody moving. | A table of phases at 10 to 15 times a second, on screen only. |
| D6 | H | `setting/src/street/glass.rs:55`, `solid/src/view/pane.rs:104-143` | While walking, each step of four points shifts every buffer of the pane on one thread and rescans the leaves. | A glass wider than the screen by a margin, aimed again when the margin is used. |
| D7 | H | `setting/src/inside/level.rs:353-394` | In a room `live()` clones each thing's description, runs `parts_of` and writes a string key under a lock, each frame. | Resolve parts when a state changes; key by numbers. |
| D8 | M | `setting/src/inside.rs:135-147`, `inside/rooms.rs:29`, `inside/level.rs:276` | `name()` clones what lies there and builds string keys at each `ready`, `best`, `looking` and `draw`. | Keep the name until what lies, a state or the stand changes. |
| D9 | M | `setting/src/inside/level.rs:304`, `scenery/src/scene.rs:39-47` | The mesh cache is emptied whole at 400 (first in, first out in `scenery`); a miss builds on the game's thread. May be the 128 ms worst frame (unverified). | Least recently used, misses counted, door steps made by the painter. |
| D10 | M | `setting/src/street.rs:362-389`, `street/scene.rs:56`, `scenery/src/scene.rs:53-63` | A door once moved stays among the moving parts for ever and is built anew for each angle (`solid_of` with an angle not stepped), though only the leaf turns. | Build the leaf shut and turn it in `Take.turn`; return shut doors to the still picture. |
| D11 | M | `solid/src/paint/painter.rs:166-300`, `surface.rs:77`, `lit.rs:220` | A point of a body: 24 numbers widened to f64, roots, a `dyn` call for the texture, powers and noise, a vote of materials, then every lamp with four to nine taps. | Edges and normal once a triangle a frame, f32, two samples for live points. |
| D12 | M | `solid/src/paint/painter.rs` (`less`), `lit.rs:38,70` | The first shadow on a point allocates two boxes; each point of contact loops all feet and all lamps. | A flat store a layer; feet by area. |
| D13 | M | `solid/src/view/pane.rs:221` | `load` clears twice and divides in f64 a point, on one thread. | Multiply by the inverse, clear once, in bands. |
| D14 | M | `solid/src/paint.rs:142` | `shade_point` works out points that `body_point` then overwrites. | Skip them where the layer is live. |
| D15 | L | `solid/src/crew.rs:28` | Threads are started six or seven times a street frame; the cost on Windows is not measured. | Measure; then threads that live on. |
| D16 | L | `setting/src/lib.rs:356` | `idle` can read true just after a wish was posted, so draw and painter both take all threads. | `idle = false` in `post()`. |

#### E. Speed of still pictures and of changes

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| E1 | H | `app-game/src/view/stage.rs:186-193`, `setting/src/lib.rs:412` | A change of the map (a tree felled, a gate) builds a new `Setting` on the game's thread: the painter joined, every picture lost, the dark again. `Setting::change` exists for it and is never called. | Call `change()`; rebuild only when it says no. |
| E2 | M | `setting/src/street.rs:249-252` | Indoors `key` is `None`, so any change of the street sets `oldest = version` and the whole street is drawn again on leaving. | Keep the last key and record the change by its place. |
| E3 | M | `setting/src/street.rs:322`, `street/maker.rs:292-300` | After a change near the view the light job builds a second world of all that is around, beside the painter's own. | Rebuild the light only when shadows or lamps change, on the same geometry. |
| E4 | M | `setting/src/street/maker.rs:132-143,236` | The painter's world is kept by the light's key too, so each quarter of an hour builds the same geometry again. | Key the world by version and region; light it apart. |
| E5 | M | `solid/src/fill.rs:146,246`, `fill.rs:64-110` | Every band of rows walks every triangle; the scan divides twice a row a triangle in f64. | Triangles by band at `place`; stepped slopes in f32 (gives up bit equality with the mock-up: the owner's word needed). |
| E6 | M | `solid/src/shade.rs`, `lit.rs:78` | A still point takes 13 taps of sky and 12 of sun, 12 more a lamp. | Stop early where the corners agree, or a coarser sky. |
| E7 | L | `setting/src/street/maker.rs:238-260` | One step of the painter draws up to thirty pieces and cannot be broken off. | Fewer pieces a step. |
| E8 | L | `scenery/src/ground/strew.rs`, `solid/src/view/areas.rs:33`, `fill/place.rs:217` | `look.floors` twice a point; all pairs of sixteen places over every row; a whole-world `Vec<bool>` filled on one thread. | Once; a hull; in the jobs. |
| E9 | L | `app-game/src/objects.rs:294,332,354` | Felling, a chest and a table clone the whole `World` (gates and felling the `Terrain` too) to get past the borrow. | Borrow the fields apart. |
| E10 | L | `app-game/src/objects.rs:90`, `sim/src/contact.rs:89-99`, `sim/src/floors.rs` | `thing_of` lists every thing a fixture; `together` walks all bodies a door cell; fields of distance are never let go. | An index by place and level; doorways once a pass; a bound. |

#### F. The loop, time and the seam between game and picture

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| F1 | H | `app-game/src/main.rs:465-511` | One step a turn of the loop and no catching up: a slow frame slows the world and the keys alike. | Gather time and step several times a frame, with a cap. |
| F2 | H | `app-game/src/view/stage.rs:199-205,272`, `main.rs:465` | Every change of size (a step of zoom, the side folded) empties all pictures, darkens the screen and stops the world until the new picture is whole. | Show the old picture, scaled, while the new one is painted. |
| F3 | M | `app-game/src/main.rs:465`, `view/stage.rs:272` | Whether the world steps hangs on the picture and on 250 ms of the wall clock: the count of steps differs by machine. | A fixed number of steps for a passage, or keep stepping. |
| F4 | M | `app-game/src/pointer/route.rs:27,323` | A click is read from the last painted picture: it does nothing before the first picture and in the dark, and depends on the painter's progress. | Read picks from the world's geometry, or write the rule down and test it. |
| F5 | M | `setting/src/lib.rs:331-345` | The order `size`, `watch`, `work`, `ready`, `draw`, questions is nowhere said; a budget of 16 ms or less is ignored, a longer one changes both waiting and laying. `SPARE` and `DARK` in the game do nothing. | `pump()` and `wait_until_ready(timeout)`; the order in the documentation. |
| F6 | M | `solid/src/view/pane.rs:165`, `setting/src/street.rs:346` | Laying a piece calls `restore()`, which wipes those who move: a question after `work` and before the next `draw` can miss people. Since `a46ef575` pieces are laid in `take`; the game asks after `draw` within a frame, and before `work` in the step. | Lay inside `draw` and count arrived pieces in `ready`, or keep the movers through a lay; a test for a pick after `work`. |
| F7 | M | `app-game/src/game/stepping.rs:7-40` | The world's step reads the interface (`busy()`) and runs hints, places learnt and the chat's pulse. | A step without interface, given a rule for time; the interface reads its events. |
| F8 | L | `app-game/src/bench.rs` | The bench is not the loop: two steps a frame, no waiting, no pointer; no times by part. | Drive the loop's own body with a script; give times by part; a budget asserted. |

#### G. Faults

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| G1 | H | `setting/src/inside.rs:268-275,311` | `leave()` drops pictures but keeps `asked`: leaving a room and coming back at the same cell and light posts no wish, and `ready()` stays 0. Not observed. | `asked = None` where pictures go; a test of leaving and coming back. |
| G2 | M | `app-game/src/figures/folk.rs:285` | `rests` is keyed by person, x and y with no floor or fixture, is never emptied and outlives the stage: a seat's height of another fixture, and a `None` for ever. | Key by place, level, fixture and spot; empty with a new setting. |
| G3 | M | `app-game/src/objects.rs:26` (`Used`) | Shut doors and open hatches are known to the application only: residents walk through a door the player shut, and sight in `sim` ignores it. | Door and hatch state in `sim`. |
| G4 | M | `app-game/src/side/mod.rs` (`g.side.see`) | Lines are marked seen when the chat rests and is not drawn. | Mark when `draw_chat` ran. |
| G5 | M | `app-game/src/side/book.rs:126-134` | The cache of routes is keyed by seed, start and goal, yet walks paths that road work changes; it also outlives the session. | The terrain's revision in the key, or the cache in the view's state. |
| G6 | M | `app-game/src/game/space.rs:226-240` | A link's stairs or hatch is guessed as the nearest such fixture on either level. Not observed. | Store the fixture in `world::built::Link`. |
| G7 | M | `genesis/src/built.rs:263` | When all forty tries fail the best building is kept with links to ways that were cut. Not observed. | Leave cut ways out of `links`; a test fails on a cut that takes access. |
| G8 | M | `solid/src/world.rs:160-163,199-200` | Numbers of materials and parts are cast to `u16` and wrap past 65,535; every `take` adds its materials again. Whether a real world reaches it is unknown. | `u32`, or assert and merge materials. |
| G9 | L | `setting/src/lib.rs:381-390` | The tools' calls (`cameras`, `level_world`, `named`) fill the game's own store of rooms and can push out a room the painter will not send again. | A store of their own. |
| G10 | L | `setting/src/street/maker.rs:269-277` | Palettes are kept by the light's key alone and outlive a change of the map or of `detail`. | Add the version. |
| G11 | L | `app-game/src/game/query.rs:22` | `target()` takes the first indoor place whose entry is within one of the player; a neighbour's door can hide the right one. | Look for `building.step == here` first. |
| G12 | L | `app-game/src/game/stepping.rs:143` | `Game::hash` is written by hand and leaves out `climbed`, `took` and `chain`. | Each state hashes itself, taken apart in full. |
| G13 | L | `app-game/src/view/compose.rs:82` | Rows above the world give a negative number cast to `usize` (overflow in debug) if a layout puts the world lower. Unverified. | Compute for open rows only. |
| G14 | L | `app-game/src/main_options.rs:73,217` | `--seed abc` becomes 0 without a word. | Parse once with errors. |

#### H. Architecture

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| H1 | H | `app-game/src/doors.rs:114,153`, `objects.rs:234-375`, `combat.rs`, `wild.rs`, `game/space.rs:121` | Rules (intrusion, waking after a fall, felling, doors, hatches, the player's walking and collision, a private `Floors`) live in the application and change minds, rumours, purses and terrain: the headless tools cannot run or replay them (project rule 6 gives outcomes to the engine). | Commands of the player in `town` or `sim` that return outcomes; the application words them. |
| H2 | M | `app-game/src/game.rs:167`, `view/stage.rs`, `minimap.rs:20`, `view/signs.rs:33`, `figures.rs:126`, `side/book.rs:124`, `board_screen.rs:232`, `beasts.rs:98`, `item_rows` | The renderer with its thread lives in `Game`; the rest of the view's state is in thread-locals, shared between games and tests on a thread. | One `View` owned by the loop. |
| H3 | M | `app-game/src/side/mod.rs` (`show`, `anchor`, `see`, `scroll.set`), `side/chat.rs` | Drawing changes the view's state through `Cell` and `RefCell` on `&Game`: skipping or keeping a draw changes what the game does. | Move it to a step with `&mut`. |
| H4 | M | `scripts/check_layers.py:44-66` | The layer check ranks the new crates but would let `world` depend on `solid`, `scenery` or `present`; only `lingua` and `sim` are held. The readers found no float, hash iteration, clock or thread in `world`, `genesis`, `sim`, `town` outside tests. | Forbid `solid`, `scenery`, `setting`, `faces`, `art`, `present` under `kernel`, `world`, `genesis`, `sim`, `town`. |
| H5 | M | `scenery/src/extra.rs:54`, `setting/src/things.rs:10` | `scenery` knows the game's kinds as strings (`format!("Kind::{:?}")`); an unknown one becomes a crate without a word. | The mapping in `setting`, as a `match` that is whole. |
| H6 | M | `scenery/src/usable.rs:40`, `check.rs:9-15`, `extra.rs:54`, `kinds.rs:40,44` | What a kind does is spread over string matches and lists; a new kind means several files and a miss is silent; `make` takes an untyped `Val` whose mistyped key reads as 0. | `use`, `budget` and a group on `Kind`; clamp to the declared range. |
| H7 | M | `solid/src/view.rs:116`, `layer.rs:36` | `View` is a renderer of a whole picture, of a window and a compositor of a pane, switched by options; every buffer is public and `setting` reaches into them. | A still renderer, a pane and a shared live layer; private buffers, questions and a config. |
| H8 | M | `app-game/src/side/mod.rs:43,106` | The side draws the world's windows, and the register twice. | One ordered list of layers in the frame. |
| H9 | L | `setting/src/lib.rs:167-211` | The trait `Scene` mixes setting up, the painter's protocol, drawing and nine questions. | Three traits: update, paint, ask. |
| H10 | L | `app-game/src/main_options.rs:73,217`, `game.rs:297-420` | Arguments are parsed again by many callers through a global; `start_on` also composes world, society, language and the start. | Parse once into `Options`; build a session in one place and hand it in. |

#### I. One job for one thing

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| I1 | H | `app-game/src/game.rs:127` | `Game`: about 75 fields (simulation, rules, input, view, developer tools, chat, journal, the winter demo) and `impl` blocks in over thirty files. | A session without interface, a view's state, a developer's state; rules take the session only. |
| I2 | M | `app-game/src/side/mod.rs:42` | `draw` solves the layout, builds five models and draws windows, bar, book, composer, chat, register, sound buttons, strip, research panel and the dragged thing. | Build models, then draw; world overlays from `view::frame`. |
| I3 | M | `app-game/src/view/project.rs` | Mapping of places, hit-testing with rules of the game, rings and outlines in one file. | Project, pick and marks. |
| I4 | M | `app-game/src/game/space.rs` (455 lines), `main.rs` (523 lines), `side/book.rs` | Movement, doors, stairs, reach and messages; module list, palette, sound, shots and the loop; models, mouse, keys and path search. | Split by job. |
| I5 | M | `setting/src/street.rs:72-399`, `lib.rs:499` | `Street` (about thirty fields) keeps changes, schedules, lays, gathers movers and answers; `lib.rs` holds furniture geometry. | `Changes`, `Scheduler`, `Movers`; `rest_of` beside the furnishing. |
| I6 | M | `scenery/src/nature/trees.rs` (`broad` about 230 lines, `pine` about 170) | Skeleton, leaves, snow, fruit and detail in one function each. | Skeleton, then dress. |
| I7 | L | `setting/src/street/build.rs`, `app-game/src/figures/folk.rs` (`solids`) | Choosing, state, placing and meshing together. | Gather, track, show. |

#### J. The same thing written twice

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| J1 | M | `setting/src/lib.rs:54-65`, `sim` (`Floor`), `world` things (`Stand`), `app-game` (`Dropped`, `Fix`, tuples) | A place on a floor has at least four shapes with conversions by hand. | `Floor` and `Spot` in `world`. |
| J2 | M | `app-game/src/pointer/route.rs`, `side/book.rs:131`, `sim/src/path.rs`; `probe/walk.rs`, `probe/mouse.rs:29`, `objects.rs` | Three searches of the street with different rules; goal to tile three times; only the probe can walk from one building into another. | One search in `sim` with a rule of what can be walked; one goal to tile. |
| J3 | M | `sim/src/way.rs:90`, `app-game/src/game/space.rs:191`, `town/src/sight.rs`, `sim/src/spots.rs` | The nearest free cell and the walk over a rectangle's cells, four times. | `Rect::cells()` and `Lattice::nearest` in `world::built`. |
| J4 | M | `scenery/src/furniture/parts.rs`, `street/parts.rs`, `extra.rs:150-204` | Materials (wood, rough, iron), flame and light in two or three copies. | One module of materials and one flame. |
| J5 | L | `scenery`: `disc`, `tri`, snow, "seed, else 1" (five places), the kit-and-make build (three), season lists (three, in different order) | Helpers written by several workers. | A module of shapes; `Kind::mesh(&Val)`; one list of seasons. |
| J6 | L | `solid/src/view.rs`, `view/pane.rs`, `shade.rs`, `lens.rs`, `fill/place.rs`, `whole` | Two composers of the two layers; the turn in `Shade` twice; world to view in three files; two sets of `round` and `floor`. | One composer, one transform. |
| J7 | L | `app-game`: `minimap.rs` and `side/book.rs` (the map), `view.rs` and `side/focus.rs` (titles), `book.rs` and `side/status.rs` (health words), `view/stage.rs:73` and `view/compose.rs:20` (weather, season) | Each twice. | One function each. |

#### K. Tests

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| K1 | H | the gate on `a80d696e`, 2026-12-25 | **Measured.** The full gate fails in 21 test binaries and in `lingua-bench --check` and `solid check`; which are recorded values to record again and which are faults is not yet read. | Read them one by one (the round before any other). |
| K2 | M | `setting/src/street/tests.rs:189`, `tests/marks.rs:34` | Tests wait with `work(1000)`, the patient path the game never takes (so the dark of `a46ef575` passed them), in loops that hang. | Budgets of 5 and 12 ms with an end. |
| K3 | M | `setting/src/lib.rs:412-438` | No test reaches `change`, `board`, `door_of`, `detail`, a street door's `part`, the overflow of `CHANGES`, a change of size while running. | A picture after `change` or `part` against that of a fresh `Setting`. |
| K4 | M | `solid/src/view` | Nothing in the crate tests the pane (`lay`, `aim`, `compose_part`), `few`, or the same picture on one and on twelve threads there. | A pane against a whole draw, at 1 and 12 threads, with `few`, walking. |
| K5 | M | `faces`, `app-game/src/figures` | No test bounds the poses built a second for a crowd that stands or walks; none reaches `Folk`. | A count over some hundreds of frames, and of scenes built when painting on threads. |
| K6 | L | `solid/src/crew.rs:37`, `sim/src/step.rs:74`, `app-game/src/main.rs:56-68` | `cfg!(test)` changes how jobs are split; a comment says its tests were never run; test modules named `stage3` to `stage6e`. | A threshold handed in; run them; names by subject. |
| K7 | L | `app-game` | No test counts calls of `runs` or builds of the book and the chat a frame. | Counters with a bound. |

#### L. Dead code

| # | Sev | Where | Finding | Change |
|---|---|---|---|---|
| L1 | M | `scenery/src/rooms*`, `town*`, `scene.rs:153-282` | The game uses `covered`, `eye_of`, `net_of`, `Block`, `Eye`; the mock-up's furnisher, ready scenes, `world_of`, `movers_at`, `burning` (over 2,000 lines) are called by examples and tests only and repeat `setting/src/inside`. | A crate or feature for development, or delete. |
| L2 | M | `setting/src/lib.rs:404,421,428` | `mark`, `board` and `door_of` are called since LA and LE. | Done. |
| L3 | L | `present/src/lighting.rs` (but `rgb32`), `present/src/sprite.rs`, `world/src/joint.rs:5-7` | Left from the old drawing; a comment names `present::tiles`, which is gone. | Delete; mend the comment. |
| L4 | L | `solid/src/paint/marks.rs:89`, `fixtures`; `app-game/src/hover.rs` (alt marks), `view/stage.rs:22-23`, `side/chat.rs` (unread counts) | Used by comparisons with the mock-up only; a flag nothing sets; budgets with no effect; counts for a row that is hidden. | Behind a feature, or remove. |
| L5 | L | `solid/src/view/part.rs`, `view/parts.rs` | One is held windows, the other drawing in steps. | `window.rs`, `steps.rs`. |

### 13.4 Rounds

Each round ends with the frame bench before and after (street at noon, tavern, a walk; 1920x1080; three runs) and the gate. A round touches one lane's files where it can.

| Round | Rows | Aim |
|---|---|---|
| 0 | K1, F8 | The gate read and green or its recorded values recorded again; a bench that gives times by part, so that every later round is measured the same way. |
| 1 | A1, A2, A3, A5, A6, A4 | What the interface asks of the picture: expected to take the street from over 100 ms to about 40 (an estimate: the bubbles and the side fall away, `paint` stays). |
| 2 | F1, F2, F3, E1 | The world keeps its pace whatever a frame costs; no dark for a zoom, a fold or a felled tree. |
| 3 | D1, D2, D3, D4, D5, D6 | The street's live draw. |
| 4 | C1, C2, C3, C4, C5, C6 | People: poses that recur, nothing built on the painter's threads. |
| 5 | B1 to B11, A7 | The interface keeps what it built. |
| 6 | D7 to D16, E2 to E10 | Rooms, changes, still pictures. |
| 7 | G1 to G14, F4, F5, F6, K2 to K7 | Faults and the tests that would have found them; the seam written down. |
| 8 | H1, G3, I1, H2, H3, F7, J1, J2, J3 | Rules out of the application, `Game` split, one place on a floor. |
| 9 | H4 to H10, I2 to I7, J4 to J7, L1 to L5 | Layers held by the check, the rest of the tidying, dead code out. |

## 14. The walk of people · 2026-12-25

The owner's word: people walk strangely fast and stiffly, and who stands has few pictures; the time scale of the world is a parameter and all else follows from it. Mechanism: [gameplay.md](gameplay.md) section 11. Five workers write at once, each in its own files, against the interfaces named here; nobody but the owner compiles, and tests run when the owner has accepted the look.

| Packet | What | Owns | Seen in the game | State |
|---|---|---|---|---|
| GA1 | `world::Tempo`, `Params.tempo`, `Sim::hurries`; the simulation asks `tile_seconds` | `world/src/{lib,tempo}.rs`, `sim/src/{lib,walk,step,tests}.rs`, `sim/src/tests/indoors.rs`, who builds `Params` outside the game | townsfolk at 1.9 m/s, children and the old slower | in `main`, tests not run |
| GA2 | the clock from the parameter, the player's walk, two keys, `--time-scale` | `app-game/src/{game,wild,figures,main_session,pin}.rs`, `game/stepping.rs`, `game/space/walk.rs`, the options | the player at 2.25 m/s, running at 4.5; a longer day with the same walk | in `main`, tests not run |
| GB | `Grain`, `Watch.near`, steps as `n` of `of`, poses ahead, `tally()` | `faces/src/folk.rs`, `folk/{pose,grain}.rs`, their tests | a smooth walk near the player, people at rest alive | in `main`, tests not run |
| GC | `Glide`, the turn by degrees | `app-game/src/figures/folk.rs`, `figures/folk/{glide,pairs}.rs` | setting out and stopping by degrees, bends, the face the way of the walk | in `main`, tests not run |
| GD | two threads for poses, the counters shown | `faces/src/folk/worker.rs`, `app-game/src/devview.rs` | with `--dev`: poses kept, waiting, stale | in `main`, tests not run |
| GE | one beat for figures: `Grain { fps, stride, rounds, planted }`, the crowd shows everybody as on the last beat, a cycle in place is a whole number of beats (decision 483; replaces the near and far grain of GB) | `faces/src/folk.rs`, `folk/{grain,pose}.rs`, their tests | idle, talk, work, walk and turn all at 8 pictures a second | in `main`, tests not run |

The game was built and seen by the owner, who asked for a walk a third faster (decision 484; the game was not built again since). No test has been compiled or run. Open: the tests of `world`, `sim`, `faces`, `genesis`, `app-game` and `app-headless`; recorded hashes and pins, which move (the walk is slower and the clock is in the hash); saves written before the tempo lines; whether 600 kept poses are enough for a full tavern; frame time; whether people are in time for meals and work; sitting down and getting up is still a jump.
