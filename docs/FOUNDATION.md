# Foundation

This document wins over every other document here. Earlier text, superseded decisions and the history of the work are in git under tag `pre-cleanup-2026-12-20`.

## Project

A small top-down 2D role-playing game for Windows, written in Rust with no outside code or assets. The people of one town feel, remember, talk and decide for themselves; the player is one more person among them and types what they say.

Aims, in this order:

1. **A living town.** Each person is a small mind with needs, feelings, memory and beliefs that may be wrong. Through talk they form the town's own intelligence, the Overmind, which can also be wrong. A leader decides for the town on what people report.
2. **A game worth looking at and playing.** The world dominates the screen, reads clearly, moves, and answers the mouse and the keyboard.

## Documents

| File | Holds |
|---|---|
| `docs/FOUNDATION.md` | the project, rules, decisions, open questions, words |
| `docs/lingua.md` | language: MCL, reading, composing, language data, the turn path |
| `docs/overmind.md` | minds and the town: memory, belief, feelings, relations, the leader, how residents talk |
| `docs/gameplay.md` | world, graphics, interface, input, sound; acceptance checks |
| `docs/music-knowledge.md` | rules of the score |
| `docs/plan.md` | lanes, how a packet runs, open work |
| `docs/tools.md` | gate, probe, profiles, scripts |
| `docs/packets.tsv` | the packets: id, stage, lane, needs, model, status, optional, title, files, done-when |
| `world/FORMAT.md` | format of the world data |
| `LOG.md` | what was done, newest first |
| `AGENTS.md` | rules for agents |

Data read by code lives in `golden/` (recorded outputs), `fixtures/` (test inputs) and `languages/` (language data), not in `docs/` (except `docs/packets.tsv`).

## Parts

| Part | Responsibility | Crates |
|---|---|---|
| World engine | objective state: terrain, places, things, people, time; believes nothing | `kernel`, `world`, `genesis`, `sim`, `worldgraph` |
| Mind | needs, feelings, memory, beliefs and intents of one person | `know`, `mind`, `town` |
| Overmind | the town as a network of minds: relations, standing, mood, shared knowledge, decisions | `overmind`, `town` |
| Language | MCL; text to MCL and back, English first | `lingua`, `grammar`, `phrase`, `voice`, `talk` |
| Collective memory | chronicle, board, records | `chronicle`, `town` |
| Governance | leader, orders, projects | `overmind`, `town` |
| Game | the player, one more person, sees only what they saw, heard or read | `app-game` |
| Presentation | pixels, sprites drawn by code, interface, sound | `art`, `present`, `pane`, `audio`, `platform`, `platform-win32` |
| Tools | runs without a window, traces, benches, recorded values | `app-headless`, `app-trace`, `lingua-bench`, `golden`, `tools/talk-tui`, `tools/peel-probe` |

## Rules

- **Deterministic core.** No floating point, no iteration over hash maps, no wall clock, no threads, no files, no network in the core crates. The same seed and inputs give the same world; random draws are pure functions of the seed.
- **Nothing from outside.** Pixels, font, tiles, sound and words are the project's own (decision 24; one exception, 57).
- **Knowing is not being.** What exists, what a person believes and what the player has learnt are separate; the interface shows only the last.
- **A mind proposes, the engine disposes.** A mind, rules or network, chooses among actions; the engine checks and carries them out. Collisions, ownership, trade arithmetic and permissions are never a mind's.
- **The model never decides.** A language model words a plan or reads a typed line. Outcomes, facts and memory belong to the engine.
- **Ports and adapters.** Core crates define ports, adapters implement them; `unsafe` only in the platform adapter.
- **Measure, and say what was not checked.**
- **Documents** hold the current state and are edited in place (decision 300).

## Decisions

Numbers are permanent; code and skills cite them. A number missing here was superseded, is done, or is one of the rules of talk below; its text is under the tag. A decision is the owner's.

| # | Decision |
|---|---|
| 1 | The project benchmarks MCL and builds the Overmind as a general social model. |
| 3 | Rust; a small graphics layer of our own, no engine. |
| 4 | Colours come only from switchable palettes. |
| 5 | Graphics come after the model; nothing may block a later upgrade. |
| 6 | Sound and most content are procedural. |
| 7 | Ports and adapters; one responsibility per part. |
| 8 | English only. |
| 10 | People live on their own and form localities and groups; the Overmind is a network of local minds. |
| 11 | Reactions depend on group, place, time and mood. |
| 12 | Entities are not bound to a global tick; the Overmind produces mentions without a model. |
| 13 | A talk-heavy RPG with skills and its own look. No quests: tasks arise from needs. |
| 14 | The world has a general neurotic state. |
| 17 | How a release is built is decided later. |
| 18 | Attributes first, then skills. |
| 19 | Reputation is not tied to charisma. |
| 20 | Knowledge of a deed starts with witnesses and becomes a record only through an institution. |
| 22 | Tile size is an input of generation, at least 16 pixels. |
| 23 | The only model in the game is our own and drives the town's neurotic network; no outside model is called. |
| 24 | Pixels, font, tiles, sound and words are made by our own code. |
| 26 | The world is sealed: the model knows only what exists in the game and learns only from the simulation. |
| 27 | A person is a small record that keeps changing; the Overmind is the shared source of what people say. |
| 28 | A decision is a short list of exact operations in MCL; an ordinary processor, no graphics processor. |
| 29 | Speech is generated from meaning by rules of the language, nothing written in advance, varied by speaker. |
| 30 | Hierarchy is organic, from trade and trust; a leader is added by 41. |
| 31 | Work proceeds on one small deterministic town with things to do. |
| 33 | Every run leaves a chronicle with causes. |
| 34 | Cost budgets are set aside; reports carry no cost figures. |
| 35 | Meaning is a concept with roles, held as so, not so, perhaps, wished or asked; MCL carries it. |
| 37 | The player is a newcomer and knows only what they have seen, heard or read. |
| 38 | The game may exceed 500,000 bytes for now; every build reports its size. |
| 39 | Dynamic chiptune music with leading motifs. |
| 40 | The screen has two parts, 60 to 40; the game runs full screen at the screen's resolution. |
| 41 | Each person is a small local neural mind and reacts out of needs, tensions and feelings. The feelings model is on in ordinary play. Tension shapes what a person says (reveal, lie, refuse, approach) and how (shorter, broken, cut off). The decision to speak is written in MCL, so it can be replayed and compared with the network. |
| 42 | The player types what they say; nothing is clicked to talk. The aim is conversation at B2/C1 English. Lower case and missing apostrophes or full stops count as correct. |
| 44 | Lingua, the language layer, is Rust in this workspace; MCL, a language of meaning, stands between text and mind. |
| 45 | MCL is what a mind gives the composer and what the reader returns. The composer is lingua's rules or a small model of our own. Between people, text is the source of truth for now: a listener gets the words and reads them again. |
| 47 | The network decides among the answers the rules propose; the rules check and fall back. |
| 48 | Our own trainer runs on the processor; only integer weights are shipped and run in play. |
| 49 | A small model's English comes only from lingua's output and from lines typed in play. |
| 50 | An experiment decides the first use of a small model. |
| 51 | Profiles: the game defaults to `--profile full`, the complete game. `dev` is the behaviour every pin and golden runs on and the headless default; `dev-*` profiles isolate one thing each. An option given by hand beats the profile. |
| 52 | Each person has a language profile: levels of understanding and speaking, vocabulary, accuracy, wordiness, depth of embedding. The default is the full speaker; a newcomer is B1; a non-native speaker A2 to C1 by openness. What a profile cannot say is simplified, not refused; slips come after composition and never above its level. |
| 53 | MCL grows only by appending roles, operators and legend entries, so no older message changes (`until`; the B2 operators of 54; `Notice`, `Reward`, the weekdays and `Animal` of 276). |
| 54 | MCL gained for the B2 constructions the operators `Rel`, `Although`, `Result`, `InCase`, `AsIf`, `Wishes`, `Causes`, the aspect `DoneOngoing` and a tag question as `AskIf` with certainty `Guess`, all appended (operator bytes 32 to 38). |
| 55 | `Know`, `Remember`, `Ask`, `Tell` and `Talk` may hold an entity in their topic (59). "We" in a talk between the two speakers is the speaker, with the addressee in the other role. |
| 56 | Memory holds meaning (MCL concepts and world ids); words live only at the two edges of the language. Answers come from what a person sees or holds in memory, never from ground truth they could not know. One dictionary of concepts (`lingua/src/mcl/dict.rs`), one bridge to world kinds in `town`. A talk has one focus store and a listening level per listener (0 to 100). Organic play is the primary target; sub-switches only isolate fast tests. |
| 57 | `tools/talk-tui` may use `ratatui`, in a workspace of its own; nothing under `crates/` depends on it. |
| 58 | A villager's memory of events has one format, `UK-MEM-1`: kind, fingerprint, day, first and last minute, count, strength, clarity, source, MCL meaning. Every remembered event verb has a source in the world. What is noticed and kept follows character and attributes. The core holds memory in RAM; programs write it per person per session. |
| 60 | A language is data: dictionaries, valency, function words and constructions, compiled in with `include_str!`; one description serves reading and writing. Older readers stay until the chart reader matches them on every measure. |
| 61 | `grammar` holds the engine only: description compiler, Earley chart, integer penalties. Language files live in `languages/<code>/`. Every line gets a verdict: correct, slip, broken, unread. Intention is a table of rules over the literal message (`crates/town/data/intentions.txt`). |
| 62 | Talk is measured by reach: how many wordings of each thing the world can do are understood. A gap is closed where it belongs: paraphrase table, intention rules, grammar file or reply. |
| 157 | Identity and mechanics of world items live in `world`; their English names, categories and count phrases live beside the town's language adapter. |
| 175 | MCL description codes and world inventory discriminants keep separate, fixed orders. |
| 244 | Discourse is planned as linked meanings across turns: the town selects and attributes remembered events, lingua composes and reads them. |
| 249 | Actions are a shared graph of roles, methods, occurrences and evidence. Lexical attachments stay in the language adapter. Deduction may bind a role or propose a method; world validators and executors keep authority over effects. |
| 250 | Conversation moves to the turn path one family at a time (`docs/lingua.md`). One route has authority at each step; an older reader is asked only for kinds of line the new one does not cover; a gap, a tie or a search cut short never falls through to it. |
| 251 | A turn is a graph of moves over MCL messages. Scope, links and the reason a role is open live beside the messages, so the legend, the byte form and saves do not change. Only a move said for itself can lead to a deed. |
| 265 | A line is said and heard whole; a reply is never cut inside a line. A long account tells at most three things at a time and five in all (260). |
| 266 | A line that only speaks about a deed (a condition, somebody's words, a quotation) leads to none. Residents tell one another no news in organic speech. |
| 272 | Dialogue counts the first day as day one, like the game clock; simulation, memory and MCL count days from zero. The week has seven English-named days; day 0 is a Monday (275). |
| 274 | A posted board request is taken up only by a typed promise or offer to its backer, through the same engine call as the menu and the board; an uncertain or ambiguous reading takes up nothing. |
| 277 | What lies beyond the simulation is a canon of typed facts, a pure function of the seed, in no save and no digest. Residents speak of it only from beliefs seeded from it. |
| 278 | Every stated part of an answer keeps its basis; a refusal keeps its reason as a message, and "why" is answered from that record only. |
| 279 | A promise made in talk makes a duty with an end; rewards are paid only by the request book. |
| 280 | Residents learn words and ways of asking one at a time; neither enters the legend or the grammar. |
| 282 | Mode of the current work: workers on `main` in one checkout, each with its own files; builds and tests only on the owner's word. It sets the worktree rule of `AGENTS.md` aside. |
| 283 | The concepts of the world live in files: crate `worldgraph`, data in `world/` (`world/FORMAT.md`). Nothing in them is drawn by chance or clock; a save keeps an entry's `key_of`, never its position. Switch `worldgraph` is on in `--organic all`, so in `full`. |
| 284 | Words of talk are peeled off a line by one layer, from `languages/en/peel.txt` (switch `peel`, on in `--organic all`). They may change how an answer is given, never what was asked; a frequency makes the event a habit. |
| 286 | Worldgraph ancestry follows canonical identity; pack data owns occupational inference and the requirements and outcomes of activities. |
| 291 | `Steal` (MCL 40) stays separate from `Take` (9). A seen theft is worded as taking, a told one as stealing. |
| 295 | Old checkpoints replay on the current engine; every event, ledger and terrain check holds, and a divergent history is rejected. |
| 297 | A line over the reader's word limit is not read in part: it gets no reading, and its words past the limit are marked unsupported. |
| 299 | Professions and recipes come from `world/packs/core/game.txt` at build time (`worldgraph/build.rs`); no file is read at run time. A recipe is identified by its activity; core recipes keep codes 0 to 3; packs only append. A new product needs a Rust item kind. |
| 300 | Documents (2026-12-20): the set above, each within its size limit, holding the current state and edited in place; no document per packet or wave; history stays in git. Code cites `docs/<name>.md#<anchor>`. `scripts/docs-check.py` checks the set, the sizes and every reference. Replaces 43 and 46. |

**Rules of talk.** The other numbers from 63 to 298 set the fine rules of reading and answering; their detail is in `docs/lingua.md` and `docs/overmind.md`. They come down to these:

- Only parts delivered to and understood by the addressee enter shared history, quotation, recall and repetition. Only a delivered, complete price can authorize a purchase.
- The town validates every deed against live state (lot, stock, balance, permission) when it is done. Words, plans, memories, quotations, questions and hypotheticals authorize nothing.
- A turn is resolved against the addressed listener's own conversation and knowledge before it can teach a fact or lead to a deed; explicit words beat context.
- The language port returns MCL readings with source ranges, confidence and explicit gaps. Language-specific syntax stays in the adapter; the town decides disclosure, stock, price and policy.
- Privacy holds without hints: a refusal to disclose reads the same whatever the truth is.
- A delivery survives consumption: an item handed over keeps its identity at transfer; successful transfers in the ledger, handling rules and inventory count towards the same promise; a delivery is inferred neither from words nor from current stock.
- Changes to talk are judged on fifty fixed conversations of five to ten turns and fifty complex inputs, with first attempts kept and a checker independent of the engine.

## Open questions for the owner

Each has a default that holds until the owner decides.

| # | Question | Default |
|---|---|---|
| a | May training use floating point? Decision 48 fixes integer weights in play only. | not settled |
| b | Outside fonts, or only our own (decision 24)? | our own, a second face drawn by code |
| c | The screen: permanent side at 60 to 40 (decision 40), an optional side, or overlays on a full-screen world? | 60 to 40; V folds the side; `--layout side\|full\|overlay` |
| d | A tiny second language as a test of independence from English? | not built |
| e | Lingua as a project of its own? | stays a crate here |
| f | The older demo and the older speech path: kept or retired? | converted and kept |
| g | Commit at each gate without asking again? | ask at each gate |
| h | How far the network replaces the rules: adds to them (at most 20 points), decides with the rules as a check, or decides alone? | decision 47: the network chooses among the rules' answers and the rules check |

## Words

| Word | Meaning |
|---|---|
| Overmind | the town's intelligence: its people's minds, their relations and what passes between them |
| MCL | Model Context Language: the typed notation of meaning, belief and decision; what a mind gives the composer and what the reader returns |
| Legend | MCL's closed vocabulary for a build (`languages/mcl-legend.tsv`) |
| Lingua | the language layer: text to MCL (reader) and MCL to text (composer), a language as a module; English is `lingua::english` |
| Port, adapter | a core interface and its implementation; the language port is implemented by the English adapter |
| Organic play | speech and life of `--profile full`, as opposed to the scripted `dev` behaviour |
| Tension | a person's anxiety, irritability and suspicion; the neurotic state |
| Feelings model | sixteen channels of feeling with mood, arousal and control (`overmind::affect`) |
| Mind | the small recurrent network each person has (`mind`), one layout for everybody |
| Standing | how high a person stands in the town, from who trusts them |
| Office | the person who speaks and writes for the town; the leader |
| Pin, golden | a recorded value a test compares against (`golden/`) |
| Probe | a text channel into the running game, for checks without pictures |
| Lane, packet | a share of the crates owned by one agent; one unit of work (`docs/plan.md`) |
