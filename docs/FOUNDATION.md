# Foundation

Status: rewritten 2026-12-15 on the owner's order. It replaces the earlier foundation and about fifty other documents, which stay in the git history (last commit that has them: `cde4004`). A comment in the code that names a document no longer here refers to that history.

This document wins over any other document here.

## 1. The project on one page

**What it is.** A small top-down 2D role-playing game for Windows, written in Rust with no outside code or assets, in which the people of one town feel, remember, talk and decide for themselves, and the player is one more person among them who types what they say.

**Why it exists.** Two aims, in this order:

1. **A living town.** Each person is a small mind with needs, feelings, memory and beliefs that may be wrong. Together, through talk, they form the town's own intelligence, the Overmind, which can also be wrong. A leader decides for the town on what people report.
2. **A game worth looking at and playing.** The world dominates the screen, reads clearly, moves, and answers the mouse and the keyboard.

**The three briefs.** Everything planned comes from three documents the owner gave. Each is kept here in condensed form with the state of its implementation:

| Document | What it holds |
|---|---|
| [overmind.md](overmind.md) | The minds, the town as an intelligence, the leader, MCL and GoLingua: what is wanted, what exists, what is missing |
| [lingua.md](lingua.md) | The language compiler and its intermediate language: what is wanted, a review of what exists, research, and a proposal |
| [gameplay.md](gameplay.md) | The world, graphics, interface and controls: the requirements, the order of work, and what exists |
| [chat-english-analysis.md](chat-english-analysis.md) | The typed chat measured on 120 sentences, and a graph of fixes for talking at B2/C1 level |

**The plan.** [masterplan.md](masterplan.md) turns the briefs and the decisions into one graph of packets in nine stages, three lanes to a stage (language, society, game), with a table showing which packets carry each requirement. It says what is built next and in what order; the briefs say what is wanted and what exists.

Kept beside them because tools need them: [probe.md](probe.md) (driving the game as text), [ui-baseline](ui-baseline/README.md) (pictures and digests to compare against), [art-study](art-study/README.md) (sprite sizes compared), [music-knowledge.md](music-knowledge.md) (the rules of the score). What was done, day by day, is in [LOG.md](../LOG.md).

**Where the work stands (2026-12-15).** Most of the code is the simulation of people, their knowledge and their speech; the part the player sees is the thinnest. The pieces of the living town exist but are not joined: the small neural minds and the model of feelings are built and switched off in ordinary play, where hand-written rules decide. Both status documents end with what to do first.

## 2. The parts and where they live

| Part | Responsibility | Crates |
|---|---|---|
| World engine | The objective state: terrain, places, things, people, time; nothing here believes anything | `world`, `sim`, `genesis`, `kernel` |
| Person's mind | Needs, feelings, memory, beliefs, intents of one person | `know`, `mind`, `town` (drives, intents, motives) |
| Overmind | The town as a network of minds: relations, standing, mood, shared knowledge, decisions | `overmind`, `town` |
| MCL | The typed notation of meaning and of decisions | `lingua` (the frame), `overmind` (decision records) |
| Lingua | Compiling text to MCL and MCL to text; English is its first language | `lingua::english`, `phrase`, `voice`, `talk` |
| Collective memory | What the town keeps: chronicle, board, records | `chronicle`, `town` (board, ledger) |
| Governance | The leader, orders, town projects | `overmind` (office), `town` (projects) |
| Player | One more person; sees only what they have seen, heard or read | `app-game` |
| Presentation | Pixels, sprites made by code, interface, sound | `art`, `present`, `pane`, `audio`, `platform`, `platform-win32` |
| Tools | Runs without a window, traces, experiments | `app-headless`, `app-trace` |

## 3. Rules in force

The rules for agents are in [AGENTS.md](../AGENTS.md). The ones that shape the design:

- **Deterministic core.** No floating point, no iteration over hash maps, no wall clock, no threads, no files and no network in the core crates. The same seed and inputs give the same world.
- **Nothing from outside.** Pixels, font, tiles, sound and words are made by the project's own code.
- **Knowing is not being.** What exists in the world, what a person believes and what the player has learnt are three separate things. The interface shows only the third.
- **A mind proposes, the engine disposes.** A mind, whether rules or network, chooses among actions; the engine checks and carries them out. Collisions, ownership, trade arithmetic and permissions are never a mind's to decide.
- **Measure and say what was not checked.**

## 4. Decisions

Numbers are kept from the earlier foundation, because skills, code and the log refer to them. A decision is the owner's unless it says otherwise. New decisions are added at the end with their date.

| # | Decision | State |
|---|---|---|
| 1 | The project benchmarks MCL and builds the Overmind as a general social model | in force |
| 2 | The package is about 500 KB; the Overmind's network may be larger and is outside it | see 38 |
| 3 | Rust; small graphics code of our own, no engine | in force |
| 4 | 640×480, colours only from switchable palettes | size replaced by 40; palettes in force |
| 5 | Graphics come after the model, and nothing may block a later upgrade | in force; [gameplay.md](gameplay.md) is that upgrade |
| 6 | Sound and most content are procedural | in force |
| 7 | Ports and adapters; single responsibility | in force |
| 8 | English only | in force |
| 9 | Models through CLI, API or local llama | set aside by 23 and 26 |
| 10 | People live on their own and form localities and groups; the Overmind is a network of local minds | in force |
| 11 | The world is distances: reactions depend on group, place, time and mood | in force |
| 12 | Entities are not bound to a global tick; the Overmind produces mentions without a model | in force |
| 13 | A talk-heavy RPG with skills; its own look | in force; "no quests" replaced by tasks that arise from needs ([overmind.md](overmind.md) section 12) |
| 14 | The world has a general neurotic state | in force |
| 15 | The first build is a walkable mock | done |
| 16 | The repository stays local | in force |
| 17 | How a release is built is decided later | in force |
| 18 | Attributes, then skills | in force |
| 19 | Reputation is not tied to charisma | in force |
| 20 | Knowledge of a deed starts with witnesses and becomes a record only through an institution | in force |
| 21 | This Overmind is version 2 of the earlier prototype's model | in force |
| 22 | The tile size is an input of generation, 16 pixels at the least | in force |
| 23 | The only model in the game is our own, and it drives the neurotic network of the town's people; no outside model is called | in force |
| 24 | Nothing from outside: pixels, font, tiles, sound and words are made by our own code | in force |
| 25 | Sound is set aside | replaced by 39 |
| 26 | The world is sealed: the model knows only what exists in the game and learns only from the simulation | in force |
| 27 | A person is a small record that keeps changing; the town's Overmind is the shared source of what people say | in force |
| 28 | A decision comes out as a short list of exact operations; the notation of what a mind is given and returns is the project's own MCL; an ordinary processor, no graphics processor | in force |
| 29 | Speech is generated from meaning by rules of the language, nothing written out in advance, varied by speaker | in force |
| 30 | Hierarchy in a town is organic and follows from trade and trust | in force; a leader is added by 41 |
| 31 | Work proceeds on one small deterministic town with things to do | in force |
| 32 | A `--dev` profile makes testing quick | in force |
| 33 | Every run leaves a chronicle with causes | in force |
| 34 | Cost and size budgets are set aside; reports carry no cost figures | in force |
| 35 | Meaning is a frame: a concept with roles, held as so, not so, perhaps, wished or asked | in force; it is the MCL of [overmind.md](overmind.md) section 2 |
| 36 | A person perceives, remembers, weighs against drives, forms an intent, acts. Rules do this first; a network replaces them | changed by 41: the network is no longer an experiment beside the rules |
| 37 | The player is a newcomer and knows only what they have seen, heard or read | in force |
| 38 | The game may exceed 500,000 bytes for now; the size is still reported | in force |
| 39 | Dynamic chiptune music with leading motifs | built; no further work planned in the two briefs |
| 40 | The screen is two parts, 60 to 40 as a proportion; the game runs full screen at the screen's resolution | in force; [gameplay.md](gameplay.md) requirement 10 asks to compare it with a minimal layout |
| 41 | **People feel and live because each is a small local neural mind, and they react differently out of everything in their life: needs, tensions, feelings.** The feelings model is on in ordinary play. Tension and feelings shape what a person says (what they reveal, whether they lie, refuse or approach) and how they say it (shorter, broken, cut off when rattled). The decision to speak is written in MCL so that it can be replayed and compared with the network. (2026-12-15) | in force; not built, see [overmind.md](overmind.md) section 13 |
| 42 | The player types what they say; nothing is clicked to talk. The aim is a conversation at B2/C1 level of English, with correct spelling assumed for now. (2026-12-15) | in force; typing is built, understanding is measured at about 10 percent |
| 43 | The documents are these few. Each carries the state of implementation of what it describes and is updated with the work. (2026-12-15) | in force |
| 44 | The language layer is called lingua and is written in Rust, in this workspace. For now the work on it is the language alone. An intermediate language of meaning must exist between text and mind; the present representations do not serve as one, and a new one is designed after research, in [lingua.md](lingua.md). (2026-12-15) | in force; the design is a proposal awaiting the owner |
| 45 | MCL is what a person's mind says to the composer of sentences, and what the reader of sentences gives back. The composer is lingua's rules or a small English model of our own; which is open, and a model would have to be trained. MCL replaces the frame everywhere. Text is the source of truth between people for now, known not to be the best path: a listener gets the words and reads them again. The public MCL the owner pointed to is the model for its principles, not for its surface. (2026-12-15) | in force; a proposal for its shape is in [lingua.md](lingua.md) section 7 |
| 46 | The work follows one master plan, [masterplan.md](masterplan.md), carried out stage by stage with three agents to a stage, each in a lane of its own crates (language, society, game). A stage ends at a gate. The plan's graph of packets is corrected at every gate. (2026-12-15) | in force; no stage started |
| 47 | OD2, decided by default: the network decides among the answers the rules propose; the rules check and fall back. The owner accepted the default on 2026-12-16 (masterplan section 2). (2026-12-16) | decided by default; in force for 5S2 and 7S4 |
| 48 | OD3, decided by default: our own trainer on the processor; only integer weights are shipped and run in play. Whether training itself uses floating point is not settled by this default. The owner accepted the default on 2026-12-16. (2026-12-16) | decided by default; in force for 7S4 and 8L1 |
| 49 | OD7, decided by default: a small model's English comes only from lingua's output and from lines typed in play; no outside text. The owner accepted the default on 2026-12-16. (2026-12-16) | decided by default; in force for 7L5 to 8L1; the experiment is in [lingua.md](lingua.md) section 9.1 |
| 50 | OD8, decided by default: the experiment decides the first use of a small model (composer, reader's helper, or whichever it favours). The owner accepted the default on 2026-12-16. (2026-12-16) | decided by default; the experiment is set in [lingua.md](lingua.md) section 9.1 and runs in 8L2 |
| 51 | The game's default is the complete game: `--profile full` (living world, organic speech, feelings, net minds that learn, memory, belief about belief, a neurotic leader, attention around the player). `dev` is the behaviour from before profiles and every pin and golden runs on it; further `dev-*` profiles ease the testing of one thing each. An option given by hand always beats the profile. The game defaults to `full`, the headless tool to `dev`. The owner decided on 2026-12-16. (2026-12-16) | decided by the owner; built in the profiles packet, [profiles.md](profiles.md) |
| 52 | A language profile per person (2026-12-17): the level of understanding and of speaking, the vocabulary, the accuracy, the wordiness and the depth of embedding. The default is the full speaker and changes no line; a newcomer is B1; a non-native speaker gets A2 to C1 by openness. What a profile cannot say is simplified, not refused; its slips are made after the composition and never above its level. | in force; [lingua.md](lingua.md) 8.2 |
| 53 | MCL gains a role `until` (2026-12-17, 6L8): a time node, allowed on every event, appended to the canonical order. | in force; [lingua.md](lingua.md) 7.4 |
| 54 | MCL gains, for the B2 constructions (2026-12-17, 6L1 group b): operators `Rel` (relative clauses), `Although`, `Result` ("so ... that"), `InCase`, `AsIf`, `Wishes`, `Causes` (causative "have"), the aspect `DoneOngoing` (perfect continuous), and a tag question as `AskIf` with certainty `Guess`. All appended (operator bytes 32 to 38), so no older message changes. | in force, built but for the composer of `Rel`; [lingua.md](lingua.md) 7.4 |
| 55 | `Know` may hold an entity in its topic (2026-12-17): one knows a person or a thing as well as a fact ("Do you know the baker?", "I don't know of a road."). The topic of every other event stays a proposition (with the asked or unknown thing of `Happen` and `Talk`). | in force; [lingua.md](lingua.md) 7.4; `mcl/valid.rs` |
| 56 | Memory holds meaning (MCL concepts and world ids); words and synonyms live only at the two edges of the language, and answers come from what a person sees or holds in memory, never from ground truth they could not know. One dictionary of concepts in `lingua` (`mcl/dict.rs`) and one bridge to world kinds in `town` replace the hand tables; a claim in organic play may hold any valid legend message; a talk has one focus store (`focus`) and a listening level per listener (`listening`, 0 to 100) that gates what is kept, may voice doubt on contrary memory, and may close a talk; organic play (`--profile full`) is the primary target and sub-switches exist only to isolate fast tests. (2026-12-17) | decided by the owner; being built in stage 9, [lingua.md](lingua.md) section 16 |

## 5. Open questions for the owner

| # | Question | Where |
|---|---|---|
| a | How far the network replaces the rules: adds to them (today, at most 20 points), decides with the rules as a check, or decides alone | [overmind.md](overmind.md) section 13 |
| b | The second brief proposes floating point and a graphics processor for the network; decisions 28 and the deterministic core forbid both | [overmind.md](overmind.md) section 13 |
| c | Which comes first: the look and feel ([gameplay.md](gameplay.md), R01 to R04) or the minds ([overmind.md](overmind.md) section 18) | both |
| d | The typography brief names outside fonts; decision 24 says the font is our own | [gameplay.md](gameplay.md) requirement 22 |
| e | A permanent side panel (decision 40) or a world that fills the screen with panels on demand | [gameplay.md](gameplay.md) requirement 10 |
| f | Whether the repository gets a remote | decision 16 |
| g | Whether MCL as proposed (three channels, a context of numbered records, an answer that points at them) is right; where a small model's English may come from; whether it may be trained with outside tools; and three further questions on lingua | [lingua.md](lingua.md) section 12 |

## 6. Words

| Word | Meaning |
|---|---|
| Overmind | The town's intelligence: the network of its people's minds, their relations and what passes between them |
| MCL | Model Context Language: the typed notation of meaning, belief and decision, and lingua's intermediate language: what a mind says to the composer of sentences and what the reader gives back. In the code today its nearest thing is the frame of `lingua`, which is too small for the purpose and is to be replaced |
| Legend, context, answer | Proposed: MCL's three channels. The legend is the closed vocabulary fixed for a build; the context is the numbered records one mind is given for one decision; the answer is the operations it returns, pointing at those records |
| Composer, reader | The two halves of lingua: MCL to text, and text to MCL |
| Lingua | The language layer: a compiler from text to MCL and from MCL to text, with a language as a plugin. The second brief calls it GoLingua. In the code today it is `lingua::english` |
| Clause plan | Proposed: a language's own abstract syntax between MCL and words (a predicate word, its arguments by grammatical function, the features of the verb group) |
| Frame | One concept with its roles (who, to whom, what, where, when) and how it is held |
| Tension | A person's anxiety, irritability and suspicion; the neurotic state |
| Feelings model | Sixteen channels of feeling with mood, arousal and control (`overmind::affect`) |
| Mind | The small recurrent network each person has (`mind`), sharing one layout with everybody |
| Standing | How high a person stands in the town, from who trusts them |
| Office | The person who speaks and writes for the town; the leader |
| Probe | A text channel into the running game, for checks without pictures |
