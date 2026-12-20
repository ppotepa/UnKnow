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
| 57 | A developer tool for talking with villagers (`talk`, 2026-12-17, asked and decided by the owner): the screen in `tools/talk-tui` uses the external crate `ratatui` (an exception to decisions 23 and 24 for this tool only), in a workspace of its own; the game binary and the workspace under `crates/` take no dependency. The engine is a module of `app-headless` without one. | in force; [lingua.md](lingua.md) 17 |
| 58 | A villager's memory of events has one format (2026-12-17, asked and decided by the owner): a record is a kind, a fingerprint, the day, the first and last minute, a count, strength, clarity, how it was known and from whom, and the meaning as an MCL message; written as one versioned text line (`UK-MEM-1`, lingua.md 19). Every event verb a record holds has a source in the world (a deed, a speech act, a state); a verb with none is only a word and is never seen or remembered as done. Each kind has its fingerprint (what makes two happenings the same: a person seen once a day at a place is one record with first and last minute). How much a person notices and how vividly and long it keeps each kind comes from their character and attributes. The core holds memory in RAM; the programs write it to a file per person per session; no size limit for now beyond a measured report. |
| 59 | `Remember`, `Ask`, `Tell` and `Talk` may hold an entity in their topic as `Know` does (decision 55; 2026-12-17): one remembers a person ("Do you remember me?"), asks or talks about a thing ("Did I ask you about apples?"). "We" as the doer of a talk or a meeting between the two who speak is read as the speaker with the addressee in the other role ("Did we talk yesterday?" is `Talk(agent: speaker, recipient: addressee)`). |
| 60 | A language is described as data (2026-12-17, direction set by the owner): a graph of dictionaries (forms, lexicon, legend), valency and function words that give and expect slots, and constructions as the shapes of whole graphs with their meaning; one description serves reading (a chart parser) and writing, in files of the language compiled into the game (`include_str!`, no file read at run time). The present readers stay until the chart reader matches them on every measure. docs/lingua.md section 20 |
| 61 | The first build of the language as data (2026-12-17): a new core crate `grammar` holds the engine and nothing of any language (a compiler of the description and an Earley chart, integer penalties, no dependency); the files of a language are in `languages/<code>/` and compiled in; the chart reader is asked only where no other reader gives a whole reading; every line has a verdict (correct, slip, broken, unread), a line cut short is asked about by its open slot, and intention is a table of rules over the literal message (`crates/town/data/intentions.txt`); the question and the rules apply to the player's lines only; switches `grammar` and `intent`. docs/lingua.md 20.7 |
| 62 | Reach (2026-12-17): the talk is measured by how many wordings of each thing the world can do reach it (`docs/dialogs/reach.txt`), and a gap is closed where it belongs: other words for the same line in the paraphrase table of the language, a meaning that depends on the world in the intention rules (their `when` takes `sells` and `lends`, each negatable, and `from` several modalities), the shape of a sentence in the grammar file (a construction may vouch for a shape and leave the meaning to the older readers), the answer or the deed in the reply. "Do you have bread?" from the player is answered by one who sells it with the count and the price, and the price is the open offer; coins offered while a price is open are an offer for the thing, not a promise. docs/lingua.md 20.8 |
| 63 | Completing a construction across turns (2026-12-17, implementation of G5, first part). When a resident asks the player about a single unknown word or an open slot, keep one repair in that conversation for the next turn. Lingua checks the fragment and reads the completed construction. The original words stay in the transcript. No silent spelling correction or new authority to act. See lingua.md 20.9. |
| 64 | Follow-up speech (2026-12-17). A grammar clarification is an invitation for the next turn only. It does not schedule another question after a change of topic. A stock count already given with a price counts as the day's extra stock remark for that listener and item. Only an offer of coins without an explicit time may settle a current sale. See lingua.md 20.9. |
| 65 | Shared context and delivery (2026-12-17, refines 64). Record a stock count after clear delivery and compare the actual quantity, including across turns. Resolve question timers for the listener who heard the turn, using that listener's interpretation. Leave closed working memory behind. Use active topics and recent shared events as evidence of relevance in player conversation. See lingua.md 20.10. |
| 66 | Repeating an answer (2026-12-17). A different request or statement may elicit the same fact or refusal. In the current conversation remember the last such answer delivered to the player. Acknowledge a repetition in the wording, leaving the decision and deed intact. See lingua.md 20.10. |
| 67 | Stock limits (2026-12-17). In a refusal to sell, the speaker's unqualified count of what they have is a limit on supply. English words that construction as "I only have eight." The town still decides whether the sale takes place. See lingua.md 20.8. |
| 68 | A question and its reply (2026-12-17). In a live conversation, link a resident's own substantive answer to the remembered question or request that prompted it. When that same question is recalled, the next request for the answer can report it. Reporting performs no deed and issues no new offer. See lingua.md 20.10. |
| 69 | Selective listening (2026-12-17). In a player conversation, one pressing need can divert attention from a familiar subject or make its remedy salient. A specific outstanding exchange and a recent personally significant event can matter more than familiarity. Use the listener's own records and the meaning of the turn, with the strongest cue only. This affects attention, never the truth of a claim or the authority to act. See lingua.md 20.11 and overmind.md 8. |
| 70 | An answer must concern the request it closes (2026-12-17). A category can refer back to a single compatible recent request. A change of subject leaves the original request open. Use the same match for attention and for the answer record (lingua.md 20.11). |
| 71 | A delivery survives consumption (2026-12-17). A visitor's handover to a resident keeps the item identity at transfer. Count successful transfers in the ledger, the handling rules and the inventory operations towards the same spoken promise. Do not infer a delivery from words or from the current stock. See lingua.md 20.11. |
| 72 | Remember a successful inventory gift (2026-12-18). Use the same social event and intensity as the engine for a direct gift. A rejected operation, an ordinary purchase or a claim about a gift creates no emotional reminder. See lingua.md 20.11. |
| 73 | A promise to bring a category can be fulfilled with a compatible item (2026-12-18). Keep its category distinct from a concrete reminder. Do not penalise a person for a promise whose delivery the engine cannot recognise (lingua.md 20.11). |
| 74 | A stock report addressed to someone else can inform a bystander without closing their request (2026-12-18). A repeated denial cannot produce another outcome for a settled request. A quote cannot revive a previous day's request. See lingua.md 20.11. |
| 75 | For an unqualified request to recall a question, prefer the current exchange among equally strong memories (2026-12-18). Preserve explicit time and topic cues and the ordinary confidence calculation. Acknowledging a promise counts even when the item delivery mechanism cannot settle it. See lingua.md 20.11. |
| 76 | Resolve an organic player turn against the listener's conversation before it can teach facts or produce a deed (2026-12-18). A construction can suggest an implicit role, a follow-up or a change of topic. Resolve it from the exchange, with explicit words taking priority. An accusation is a question about a claim and a trade invitation opens discussion only. See lingua.md 20.12. |
| 77 | Judge the language changes on fifty fixed conversations of five to ten player turns and their replies (2026-12-18). Audit each defective turn from the resident's decision down to the local construction, its parts and the lexicon. Keep the first attempts and check the same conversations again after changes. See lingua.md 20.13. |
| 78 | Describe a conversational turn by its construction, named parts and the constraints on what a listener can fill from an exchange (2026-12-18). Keep the article, amount, direction and time of a proposed exchange separate from the record of an actual transfer. Explanations of a refusal must have grounds in the decision. See lingua.md 20.13. |
| 79 | Treat the subject of conversation and what the listener can infer as distinct (2026-12-18). Resolve family, work, places and requests for more news against the resident's knowledge. Preserve the difference between a follow-up, a new subject and an attempt to conclude the exchange. See lingua.md 20.13. |
| 80 | Keep the grounds for a delivered refusal separate from the listener's next question (2026-12-18). Record the reason when the decision is made. A question about it uses the roles of the current speaker and addressee. A courtesy owed on departure counts as a reply until delivered or cancelled. See lingua.md 20.13. |
| 81 | A person's job, responsibility for the premises, ownership and current activity are separate facts (2026-12-18). Resolve each question from the relevant facts. Report an individual's routine when it is the only evidence for opening hours. Check the chosen meanings as well as what was said in the dialogue suite. See lingua.md 20.13. |
| 82 | A direct quotation of the latest answer in a conversation must preserve its spoken words (2026-12-18). Keep them alongside its meaning only while that exchange is available. The quotation can report a past price without making another offer. See lingua.md 20.13. |
| 83 | A local construction records the arguments it contributes, the slots it still expects, and which older reading can supply its meaning (2026-12-18). Restrict such a reading by the construction. When equally good parses disagree on the meaning, keep the uncertainty. See lingua.md 20.13. |
| 84 | When recalling trade, apply explicit quantities to the day's total for that pair, item and direction before ranking records (2026-12-18). Do not combine a purchase and a sale. Distinguish an omitted participant from a participant the reader failed to resolve. A negative answer about relatives can correct a presupposition but supplies no group of people. See lingua.md 20.13. |
| 85 | A correction must be predicted by a role in the current construction. Only a delivered suggestion can give a short confirmation its meaning, and the suggestion may recover a question about the listener only (2026-12-18). See lingua.md 20.13. |
| 86 | An open offer may outlive the topic, but a commitment must identify it. A change of subject interrupts implicit assent. Apply the same check at delivery for all readings, including direct readings (2026-12-18). See lingua.md 20.13. |
| 87 | A loan becomes an event for both people on successful handover only. Preserve its direction, item and day independently of gifts and purchases. A negative question still asks about the occurrence of that event (2026-12-18). See lingua.md 20.13. |
| 88 | Name the buyer, seller, goods and amount at the offer stage. The speaker may offer to buy without reporting a payment. A question asking for a reason needs the current claim or refusal, even if an older refusal is more memorable (2026-12-18). See lingua.md 20.13. |
| 89 | A claim available for challenge is independent of the topic supplying the next pronoun. Retain the speakers and truth status of the delivered assertion through a reminder or a single interruption. Neither gives a listener authority to act on an old price (2026-12-18). See lingua.md 20.13. |
| 90 | A pledge justifies a stated need for a particular tool only when it is required by the actual next project step. A revised lot must fit the selected stack before quoting. Buyer lists must obey the same amount restrictions as individual trade questions (2026-12-18). See lingua.md 20.13. |
| 91 | Preserve the subject and time of a question about condition and distinguish asking how someone is, confirming a state and comparing with an earlier one. Answer from what is known of the resident, including where family members live and how long the resident has lived in town (2026-12-18). See lingua.md 20.13. |
| 92 | Resolve event time and participants before choosing a response about a possible trade. A proposal to deliver or pay tomorrow has no authority today. A refusal naming one commodity discharges only its own offers (2026-12-18). See lingua.md 20.13. |
| 93 | A reminder sustains a challenge only for the question behind that claim. Bind named participants to the same pair at recognition, recall and recording (2026-12-18). See lingua.md 20.13. |
| 94 | A destination supplied to a route retains its definiteness in both the sentence and the conversation graph (2026-12-18). See lingua.md 20.13. |
| 95 | Give a delivered factual response a proposition shared with the rest of the dialogue. A change of wording alone never makes a bid, a sale or a debt (2026-12-18). See lingua.md 20.13. |
| 96 | A family name can disambiguate a participant in an event. Repetition points at the last delivered words without issuing a new offer (2026-12-18). See lingua.md 20.13. |
| 97 | Check delivery and payment against actual visitor state independently of the words, plan and memory (2026-12-18). See lingua.md 20.13. |
| 98 | Use each event's signature when binding the source and amount of a loan and the grounds for a price (2026-12-18). See lingua.md 20.13. |
| 99 | An ownership noun relates an owner to an asset. Apply that relation in the sentence chart as well as a turn (2026-12-18). See lingua.md 20.13. |
| 100 | A remembered transfer or question retains the roles of the event in the answer, including its past tense (2026-12-18). See lingua.md 20.13. |
| 101 | Closed speakers no longer supply attention or focus. One new, understood and self-contained request may receive a parting refusal (2026-12-18). See lingua.md 20.13. |
| 102 | A clarification can keep focus on the same quoted lot, a place can fill a question about hours, and repeating a factual answer marks it as earlier speech (2026-12-18). See lingua.md 20.13. |
| 103 | Empty goods and unmet needs use a negated predicate on the relevant class. Questions about work ask for knowledge of a job (2026-12-18). See lingua.md 20.13. |
| 104 | A heard group of compatible assertions can be recalled as one conjunction, distinct from its executable main plan (2026-12-18). See lingua.md 20.13. |
| 105 | Use the same known-person resolver for referrals as for identity, place and opinion. A surname must survive every step of the search (2026-12-18). See lingua.md 20.13. |
| 106 | A worksite identifies neither its owner nor another site. Retain the place referenced in a question about ownership or hours for the next local question (2026-12-18). See lingua.md 20.13. |
| 107 | Combine statements only after resolving their local name tables, including the speaker, listener and reported source (2026-12-18). See lingua.md 20.13. |
| 108 | A question about paying a particular sum can elicit a revised quote but cannot consummate the sale. Requests for paid work consult job reports (2026-12-18). See lingua.md 20.13. |
| 109 | A relation defined by a known lexical construction may fill a gap left by the word reader when its required complement and event validate (2026-12-18). See lingua.md 20.13. |
| 110 | Use one criterion for the delivery of a direct answer to episode memory and to recall, regardless of which language component worded its plan (2026-12-18). See lingua.md 20.13. |
| 111 | Bind here and there to a specific place when asking about residence or requesting access. Preserve the subject and source of a question about local origin (2026-12-18). See lingua.md 20.13. |
| 112 | A remembered quotation identifies one lot. Recheck the seller’s access to that lot and its quantity before quoting, restoring, bargaining and delivering (2026-12-18). See lingua.md 20.13. |
| 113 | Specific paid employment and a general need for work have different fallbacks. Keep the identity of a reported location even when its label is outside the MCL name grammar. Mark the absence of further news or trouble as a limit of the speaker’s information (2026-12-18). See lingua.md 20.13. |
| 114 | Use the same public schedule for a place in conversation and at the door. A direction carries the actual location forward to an hours question (2026-12-18). See lingua.md 20.13. |
| 115 | A possession and a lot that can be delivered are distinct. Quote only a lot the existing Take validator permits, including the keeper exception (2026-12-18). See lingua.md 20.13. |
| 116 | A denial of lying is a negated Lie event about a delivered assertion. Carry the proposition and its original parties through a qualified challenge, without carrying forward authority to act (2026-12-18). See lingua.md 20.13. |
| 117 | A three-word site label is a noun constituent only when its whole span passes the place-name rule. A job advertised to one person cannot be offered to someone else (2026-12-18). See lingua.md 20.13. |
| 118 | Refresh only the four town speech fixtures affected by the new vocabulary, the graph projections and the changed answers. Preserve unrelated world, society, profile and game digests (2026-12-18). See lingua.md 20.13. |
| 119 | An explicit site in a meal question and a time in a lodging question belong in its graph. Withholding a name is a refusal to disclose it (2026-12-18). See lingua.md 20.13. |
| 120 | A farewell can end an exchange after a single deferral. It cannot itself be followed by another deferral or restore attention (2026-12-18). See lingua.md 20.13. |
| 121 | Named opening hours use an exact known site. A manager is a work role, not an owner. Knowing a person does not establish a dated meeting (2026-12-18). See lingua.md 20.13. |
| 122 | Retain the particular night across the sleep question, the place lookup and the offer. Give a site-bound meal a theme. Neither answer reserves a bed or spends money (2026-12-18). See lingua.md 20.13. |
| 123 | Share the public-name constituent across opening times, managers and owners. Use the same single known site for a follow-up (2026-12-18). See lingua.md 20.13. |
| 124 | Check dated meetings with a named resident against talks with that person. A sighting or a talk with the visitor cannot stand in for the encounter (2026-12-18). See lingua.md 20.13. |
| 125 | Observe the other side of a sale and spoken obligations separately from the visitor inventory in the chat lab (2026-12-18). See lingua.md 20.13. |
| 126 | Carry the recalled transfer as the proposition of a yes answer when the resident actually states it. Keep the historical tense and the original participants (2026-12-18). See lingua.md 20.13. |
| 127 | A meeting requires a prior conversation with both people in the participant roles. A topic that happens to be a person is not a participant (2026-12-18). See lingua.md 20.13. |
| 128 | Exercise the conversation checker independently of the engine, including deliberately corrupted replies and state changes (2026-12-18). See lingua.md 20.13. |
| 129 | Ask which workplace the visitor means when a coworker question has no current site (2026-12-18). See lingua.md 20.13. |
| 130 | Let a turn contain local constructions. Keep the span, role and embedding of each question, and expose the path from an active construction to an expected word on demand. Check fifty additional complex inputs separately from the fifty conversations (2026-12-18). See lingua.md 20.14. |
| 131 | Resolve coordinated questions against the same prior exchange. Keep both questions for recall, focus the final one and allow no deed from an earlier question. Preserve an unspecified later payment separately from tomorrow (2026-12-18). See lingua.md 20.14. |
| 132 | A place explicitly mentioned in a question can supply the site of a linked pronoun. A request for information cannot execute a deed. Count years as a personal age only with the right subject (2026-12-18). See lingua.md 20.14. |
| 133 | For a delivered answer to two questions, link both retained question records to the exchange. Its words may be quoted while the exchange is current. Do not infer missing facts from a quotation (2026-12-18). See lingua.md 20.14. |
| 134 | Keep a speaker's stated age available to quotation without introducing a person into pronoun resolution. Apply this at mention collection, including linked clauses (2026-12-18). See lingua.md 20.14. |

| 135 | Preserve the cheapest complete grammatical reading independently of the diagnostic path budget. Check both balances before a transfer. Escape ambiguous chronicle payloads. Keep both main answers when rendering a pair of questions (2026-12-18). See masterplan.md section 8. |

| 136 | A customer can accept a price only after receiving the part that states it. Multiple open offers require a named selection. End the mutable window state borrow before requesting or releasing mouse capture (2026-12-18). |

| 137 | The English adapter words clarification, including articles, pronouns and partly heard phrases. Town chooses when to try clarification and whether the question concerns stock (2026-12-18). |

| 138 | Assign each remaining architecture packet to Luna or Sol and record its dependencies in masterplan section 8.4. Run compilation, tests and benchmarks after the coding and integration work, with one heavy job at a time (2026-12-18). |

| 139 | Keep each reply plan, its prepared wording and its position together before realisation. The realiser returns text and the price candidates attached to the parts it actually worded. Town owns delivery and action validation (2026-12-18). |

| 140 | The language port returns MCL readings with source ranges, confidence and explicit gaps. The application supplies the adapter. Keep grammar diagnostics and language-specific syntax outside the port (2026-12-18). |

| 141 | Expectation diagnostics distinguish a complete search from one limited by depth, visits or output count. The console reports search limits separately from the number of paths it displays (2026-12-18). |

| 142 | People who have left town do not accrue daily hunger or enter the town's hunger counts. The leader's report applies the same population filter to hungry residents and the denominator, retaining its existing exclusion of the leader (2026-12-18). |

| 143 | Reject an Overmind operation batch when its population tables have different lengths. Validate serialized neural state against the topology that will execute it, including the readout indices (2026-12-18). |

| 144 | The source of a dialogue interpretation is a typed value. Diagnostic wording is derived after the engine has chosen its interpretation and repair path (2026-12-18). |

| 145 | Reuse the zoom render buffer until frame dimensions change. Clear the reused pixels before drawing to preserve the existing output (2026-12-18). |

| 146 | A stated age has an agent and a measured number of years. The English adapter chooses between its short and long forms. Neither form introduces a named person (2026-12-18). |

| 147 | Record which reply parts were actually worded and whether their meaning was preserved. Shared references, claims, remembered stock and fresh prices require delivery. A worded part with a loss cannot establish the omitted meaning (2026-12-18). |

| 148 | The dialogue lab exposes a versioned choice record with the selected construction and earlier question in separate fields. Human-readable choice wording remains available for inspection (2026-12-18). |

| 149 | Terminal requests have a deadline for the complete response. Closing the terminal can cancel its owned engine child and does not wait on a stuck pipe or worker thread (2026-12-18). |

| 150 | The dialogue lab records complete reply meanings delivered to the addressed listener, with their original part indices and the triggering line ID. Recalled wording and parts with wording losses cannot appear as fresh delivered meanings (2026-12-18). |

| 151 | Compare dialogue replays by input fingerprint, selected meaning, engine deed and outcome, delivered meanings, both sets of holdings and obligations. Keep line IDs in the live diagnostics and compare the semantic parts independently of their line IDs (2026-12-18). |

| 152 | The English question grammar supplies the connector vocabulary. The composition adapter checks its boundary and child labels when loading and uses the same connector metadata for parsing and predictions (2026-12-18). |

| 153 | Clarification passes a typed request to the language port. The adapter classifies the compatibility vocabulary for unmodelled goods and supplies wording. Town decides whether a stock question warrants a denial or a request for clarification (2026-12-18). |

| 154 | Bind competing outer question constructions in the listener's context before choosing. Compare complete meanings within the preferred grammar rank and require a clear attention lead when they conflict. Keep the chosen children's original byte spans alongside their interpretations (2026-12-18). |

| 155 | A scheduled deed passes its event ID and participant IDs through the witness operation. Episodic memory receives only the direct participants and the observer-specific meanings returned by that operation. Belief propagation keeps its existing standards of evidence (2026-12-18). |

| 156 | The town and road generators share building placement primitives and the search that connects entries. Keep the four-direction traversal order, placement order and each generator's naming seed. The road generator excludes its forest band from new cuts (2026-12-18). |

| 157 | World items and physical kinds expose identity and mechanics. Their English display names, categories, instructions and count phrases live beside the Town language adapter. Preserve the existing names used by game and diagnostic output (2026-12-18). |

| 158 | The validation window builds the ordinary and reference-step headless engines separately. Compare the ordered event, speech and chronicle streams and require the final world and state digests to match. Exercise calendar and same-second arrival boundaries explicitly (2026-12-18). |

| 159 | The Win32 adapter keeps capture until the last button is released, clears held buttons on capture or focus loss, and releases only capture held by its own window. Win32 calls that can dispatch messages run outside the window-state borrow (2026-12-18). |

| 160 | Headless run arguments are parsed before setup. Numeric arguments keep their documented bounds and reject missing or malformed values. Unknown options fail before the world is built. Dialogue sampling, scenario generation and training pairs share the same sequence of random draws (2026-12-18). |

| 161 | Reply realisation accepts the language port from its caller. A native speech operation can be rendered through it when the adapter round-trips the clause plan and preserves its variation. Preserve the existing wording path for incomplete mappings (2026-12-18). |

| 162 | Fixed dialogue controls check whether a repair remains open and whether the engine attempted a deed. These checks use the addressed pair and triggering line, respectively, and accompany the existing wording and holdings checks (2026-12-18). |

| 163 | Hearth and Night share the existing eight-bar accent calculation. Each theme supplies its bar pattern, scales and overrides. The Pane spike is a historical prototype. The independent synth change is outside the score edit (2026-12-18). |

| 164 | Optional expectation diagnostics count chart positions, packed items and alternative edges. A bounded grammar fixture compares cheapest readings and equal-cost order against exhaustive enumeration (2026-12-18). |

| 165 | Living counts hunger only for residents present in town, including a returning resident from the day of return. The leader uses the same present population for the hunger report and excludes the office holder from both numerator and denominator (2026-12-18). |
| 166 | The speech log reader and writer share one codec for quoted text and optional emission motives. A record without a motive keeps its historical spelling (2026-12-18). |
| 167 | A debt can be reported without a known amount. Its canonical claim omits the optional theme in that case and preserves it when coins are known. A broken promise keeps its topic slot even when the topic is not understood (2026-12-18). |
| 168 | English clause and construction output share the same casing rules. A complete single reading has the same analysis shape whether it came from the construction chart or the recall reader. Menu and typed dialogue use the same English quantity vocabulary, with the menu keeping its existing zero and price display (2026-12-18). |
| 169 | Dialogue surfaces record the same transcript line type. Organic emissions use their original timestamp and the player's perceived text. Menu exchanges keep their selected thread and claim (2026-12-18). |
| 170 | Dialogue replay records a selected deed and its arguments at decision time, then records whether the engine applied, rejected or suppressed it. Delivery of words is tracked separately (2026-12-18). |
| 171 | Coordinated questions with the same bound meaning are answered once. The comparison includes the participants, time, and selected dialogue action. The grammar still keeps both source spans and the original information-only constraint (2026-12-18). |
| 172 | A recent understood turn can raise attention again when the same speaker returns to a concrete topic. Its influence decays over ten game minutes and is capped below active focus. A remembered turn confers no authority to reuse a reference, offer or instruction (2026-12-18). |
| 173 | The fixed conversation checker can place a bystander and verify who speaks. A quiet line, a direct address to another resident, and a return to the first resident exercise separate records of the same exchange (2026-12-18). |
| 174 | A location question projects its destination and query from classified source tokens. A parent construction can bind that result without reading reconstructed prose. The source span and the town's independent reference and access checks stay attached to the turn (2026-12-18). |
| 175 | MCL description encoding and decoding use the same code table and fallback concept for each domain. World inventory discriminants and persisted MCL description codes keep their separate existing orders (2026-12-18). |
| 176 | The game and headless application choose the adapter for migrated dialogue wording at town creation. Town sends the typed age assertion or clarification request to that adapter. The older plan pipeline keeps its existing context and variation until its own migration (2026-12-18). |
| 177 | A direct age question can enter through the selected language port. The bridge accepts one complete question about the current speaker or listener, with the amount asked in years. The town still decides whether it knows and will disclose the answer (2026-12-18). |
| 178 | A direct location question can use the selected port when its complete meaning has a concrete destination. Town uses its existing route and knowledge rules and can carry that destination into the next turn (2026-12-18). |
| 179 | Frame dimensions are clamped to at least one pixel and checked for overflow before allocation. The rendering fixtures compare fresh and reused zoom buffers, check pointer targets across sizes and probe fence arms for every neighbour mask (2026-12-18). |
| 180 | Validation compares the headless CLI's final hash and ledger after a normal run and after resuming at the same endpoint. The TUI handshake uses the actual built release engine (2026-12-18). |
| 181 | Ordinary runs and replayable headless sessions configure the same town features in the same order. Save options include the active memory, organic speech and leadership settings. Missing feature fields in older saves retain their previous defaults (2026-12-18). |
| 182 | Genesis town digests include the open gate tile at each field entrance. Replacing only those tiles with the former dirt entrances reproduces all 64 historical generator digests. The field-fence and seed reachability tests are independent checks of the intended layouts (2026-12-18). |
| 183 | The generated Overmind fixture records the open gate world hashes and omits the unspecified debt theme in the MCL trace. Reconstructing the former unknown theme in the captured call reproduces its historical trace digest with identical Society and Town hashes (2026-12-18). |
| 184 | A greeting on a mixed reply goes through typed language realisation. Contextual English rendering preserves local names and greeting variation when the selected adapter leaves the greeting to it (2026-12-18). |
| 185 | A direct or embedded occupation question uses the same MCL event and preserves its own source span and agent. Town admits a complete question about the addressee through the language port (2026-12-18). |
| 186 | Town maps world trades to stable MCL concept IDs through a shared table. A trade verdict compares those IDs and uses English concepts at its existing wording boundary (2026-12-18). |
| 187 | App-game scene pins include the generated world hash. Restoring dirt at open farm entrances reproduced all 40 historical chronicles and all four historical pin surfaces byte for byte (2026-12-18). |
| 188 | The scripted UI digests include the generated world hash. Restoring dirt at open farm entrances makes both scenario tables and the three repeated evening conversations match the historical summaries (2026-12-18). |
| 189 | Complete profession assertions and greetings use the port's contextual wording entry point. The configured English compositor retains the existing turn settings when the selected port defers (2026-12-18). |
| 190 | A simple family or child question projects the relationship as the theme of Have in both direct and embedded forms. The Town privacy and kinship policies decide the answer (2026-12-18). |
| 191 | An explicit recall of the resident's answer can be worded by the selected port from its Report graph. The delivered trace carries that graph while the action and quotation guards still treat it as a past answer (2026-12-18). |
| 192 | Gate timing records use a sibling file of the selected gate log, so a validation run keeps its measurements in the same persistent directory as its test output (2026-12-18). |
| 193 | Multi-sentence replies reserve one main part per accepted sentence before counting optional parts against the reply limit. A retained main part carries its deed at its selected index (2026-12-18). |
| 194 | The terminal cancellation fixture uses a real child with a partial response. It observes worker cleanup and checks that a new process can finish a reply (2026-12-18). |
| 195 | The headless CLI parses options, validates and selects a run mode, then dispatches execution. The ordinary and resumed paths keep the shared town configuration (2026-12-18). |
| 196 | Pane keeps children inside tiny layouts by fitting gaps to the available size. Buffer dimension arithmetic is checked before allocation, and zoom scratch reuse was measured across size and zoom changes (2026-12-18). |
| 197 | Named stock and price questions use MCL graphs for direct and embedded readings. Town still binds the goods and decides if a price can be quoted (2026-12-18). |

| 198 | A planned reply carries an ordered collection of Said records. Each record owns its compatibility plan and MCL operation together. Composition and delivery refer to positions in that collection (2026-12-18). |
| 199 | Sentence answers and coordinated questions reserve space for each main answer before selecting extra parts. A combined stock and price answer keeps the stock when only one part fits. A coordinated pair of named lots allows four parts so both prices can be delivered and selected by name (2026-12-18). |
| 200 | Only complete parts received and understood by the addressee are eligible for a fresh quote, for shared semantic context or for a compound answer recalled later. Those consumers use the same rendered part positions and chosen meanings (2026-12-18). |
| 201 | Inventory and trade use the same English plural rules. Trade treats an explicit count unit such as a loaf of bread as countable and continues to use portions for bare mass nouns (2026-12-18). |
| 202 | Explicit response wording belongs to the reply part it expresses. Joining or dropping a part therefore carries or drops its wording together with its plan and MCL operation (2026-12-18). |
| 203 | Chat replay compares MCL messages, deed arguments and outcomes, typed holdings deltas for both sides, and obligation counter changes. The diagnostics format those same values for inspection (2026-12-18). |
| 204 | A complete family, spouse or child possession assertion can be worded by the selected language port. Town still decides what may be disclosed, and the same complete meaning is delivered through the compatibility wording when the port defers (2026-12-18). |
| 205 | The language port can read a direct question about the addressee's earlier speech. Its Say graph leaves the requested content open. Town still binds the question to the saved exchange and decides whether it can report the answer (2026-12-18). |
| 206 | Complete stock and price assertions may use the selected port's contextual wording. Town continues to bind every price to the exact lot, and only a delivered complete price can authorize a purchase (2026-12-18). |
| 207 | An operation selected for execution is attached to its main reply part. Selection retains that part with the operation, and Town validates the operation against live ground before applying it (2026-12-18). |
| 208 | A reply becomes the answer a conversation can repeat only after its main part reaches the addressee. A line emitted after a listener leaves can still enter the emission log (2026-12-18). |
| 209 | Simple greetings, thanks and farewells use the same courtesy acts in the local English reader and the language port. Closing a conversation remains a Town operation (2026-12-18). |
| 210 | Direct and embedded questions about the addressee's workplace use a Work question with an open place role. Town resolves the workplace from the resident's record (2026-12-18). |
| 211 | A typed child retains its original source slice while keeping its graph through listener binding. The same open Place role represents direct and embedded questions about where the addressee works, lives or sleeps (2026-12-18). |
| 212 | Construction alternatives compare canonical MCL graphs before deciding whether attention must resolve a disagreement. Node numbering by itself cannot create an ambiguous reading (2026-12-18). |
| 213 | English noun groups provide head inflection and indefinite articles for graph wording, inventory labels and trade wording. Each caller chooses the noun and quantity through its own domain policy before asking for words (2026-12-18). |
| 214 | A composed question carries either a projected reading or a compatibility question. Projected children keep their own surface span and need no reconstructed direct wording (2026-12-18). |
| 215 | A named availability question uses a polar Have graph, distinct from a stock quantity question. The language adapter can provide either graph, and Town applies its stock and quote rules to the distinction (2026-12-18). |
| 216 | A port can supply an ordinary question whenever the listener bridge can project its complete MCL graph and recover the same canonical meaning. Construction-specific bindings remain available for contextual and transactional questions (2026-12-18). |
| 217 | Typed quotes, their repricing and the listener's estimate of a resident's willingness to sell count the same eligible physical lots. The legacy menu presents its own holdings through the shared asking-price formula (2026-12-18). |
| 218 | When a compatibility reading loses a role during MCL conversion, construction choice keeps its original utterance in the equality check. Two unresolved participants can share an unknown placeholder without sharing a meaning (2026-12-18). |
| 219 | The English adapter owns the rank of an outer question construction and exposes whether it wraps a request for information. The listener consumes these values without inspecting the adapter's grammatical labels (2026-12-18). |
| 220 | A configured language adapter's accepted whole-turn meaning takes precedence over the English compatibility construction chart. If the adapter declines or gives incomplete evidence, the chart can still recover a construction (2026-12-18). |
| 221 | An embedded polar preference may project from the sentence graph of its exact finite clause when the role binding and MCL round-trip are complete. Commercial and policy-specific questions retain their dedicated paths (2026-12-18). |
| 222 | Refresh the default-speed oracle after the controlled replay recovered the exact historical game hash. The default retains open gates, distinct physical stock concepts and the expanded learner vocabulary (2026-12-18). |
| 223 | Project explicit-site opening-hours questions from their local construction. Keep place and time in the typed form and retain contextual handling for an unnamed site (2026-12-18). |
| 224 | Use English dictionary category metadata before guessing that an unfamiliar word is a noun in a repair question. The repair preserves the exact unknown term when the style names it (2026-12-18). |
| 225 | Represent public schedule hours as clock times in MCL. Keep the world place identifier and each distinct claim in the delivered answer, so that a later quotation preserves the exact hour and the scope of any refusal. A clock time and a calendar day have different meanings (2026-12-18). |
| 226 | Retain competing readings of a composed child question through listener binding. In a paired question the second candidate inherits the site of its own first candidate. Compare bound meanings with the existing confidence rule within the same construction rank and preserve original source ranges (2026-12-18). |
| 227 | Town chooses age disclosure and builds the exact age assertion as MCL. The speech adapter words the assertion using a separate brevity preference. The compatibility plan derives from the assertion and carries it for delivery and recall (2026-12-18). |
| 228 | Refresh the Full profile oracle for the current speaking and learning behavior. The historical seed-one controls match all simulation events, the Sim and Society digests, and the structure of every speech emission. Remaining state differences lie in the resident mind and dialogue. Each of the three production seeds must reproduce its complete output twice, reconcile its ledger, and retain zero median hunger before recording (2026-12-18). |
| 229 | Project present clock and calendar questions with a dummy subject from the child construction and share the meaning builder with the direct reader (2026-12-18). |
| 230 | Use the typed personal detail form to produce its question reading, including when a speaker confirms a corrected detail. Keep the existing confidence and the name owner's role (2026-12-18). |
| 231 | Give short and paraphrased name and occupation questions a typed alias in the English construction table. Use the same reading as the full detail question and retain the established completion surface for reply wording (2026-12-18). |
| 232 | Give the remaining fixed English paraphrases typed readings while retaining ordinary dialogue policy and completion text. A variable seller question still needs the original labelled ware and listener vocabulary (2026-12-18). |
| 233 | Replace the seller's generic sentence rewrite with a seller form that carries the labelled ware. Project ordinary known wares into the sale question, and give unusual noun readings the established recovery path (2026-12-18). |
| 234 | Project the site of a schedule state into its wide gist. When its time has no gist representation, retain the available closing clock hour from Until. The canonical message remains the full record of the state and its temporal roles (2026-12-18). |
| 235 | Project unqualified first-person questions about where to sleep with the modal and the asked place in the child meaning. Preserve the separate lodging permission path and the informational wrapper's deed guard (2026-12-18). |
| 236 | Preserve daypart and clock-time roles in wide hearing of an exact public schedule. Apply the usual source, confidence and future checks, and leave calendar-date normalisation in place for other claims (2026-12-18). |
| 237 | A heard schedule conjunction for one exact site contributes its asserted state and transition as separate claims. An inability to open is omitted from the claims. Check each component with the ordinary hearing rules and retain the whole delivered graph for quotation (2026-12-18). |
| 238 | In paired questions, resolve a contextual schedule question against the site of its own candidate's first child before language analysis. Preserve the original range and existing attention rules when the reference depends on the surrounding exchange (2026-12-19). |
| 239 | Apply the same candidate-local projection to route questions with a known route kind and a missing destination (2026-12-19). |
| 240 | Keep equally ranked contextual schedule and route forms from the labelled child chart. Preserve the existing direct-question surface when binding needs an earlier exchange, and route time questions with dummy subjects through ordinary interpretation (2026-12-19). |
| 241 | Project named proximity, modal meal and qualified sleep questions over their labelled child ranges. Preserve their established meanings, including the present-day role in the qualified sleep question (2026-12-19). |
| 242 | Project modal questions for a named loan or deferred payment with their existing participant roles. Leave unresolved loan references to contextual binding and retain the informational wrapper's deed guard (2026-12-19). |
| 243 | Normalize composed question order over classified child words for local form selection. Preserve original spans, grammar ties, and the completion surface when it affects pending conversation state. Require listener binding for world entities and earlier events (2026-12-19). |
| 244 | Plan discourse as linked meanings across turns. Town selects and attributes remembered events, Lingua composes and reads them, and only delivered content enters shared conversation history. Freeze a reproducible 1,000-conversation comparison before changing behaviour. See masterplan §9 (2026-12-19). |
| 245 | Inspect chat state with an optional read-only digest. Use actual timed simulation arrivals as first-person memory evidence, independent of the recorder. An arrival alone establishes a place and time (2026-12-19). |
| 246 | Read a possessive name question through the existing name construction. A bare location follow-up can use the completed work destination of the same speaker and addressee. Leave an unbound location question to the existing reader. A short daily account uses only recorded public destinations (2026-12-19). |
| 247 | Use the recorded action's destination role when wording an arrival. The legacy declarative realizer also respects an explicit past frame, since a completed action can have happened today (2026-12-19). |
| 248 | Refresh the full-profile state reference for the new arrival memories. Ten-day controls on seeds 1–3 match the earlier speech streams byte for byte and match ordinary output aside from each end-state hash (2026-12-19). |
| 249 | Specify a shared graph of action roles, methods, occurrences and evidence. Keep lexical attachments and aliases in the language adapter. Deduction can bind a role or propose a method, while existing world validators and executors retain authority over effects. See masterplan §10 (2026-12-19). |
| 250 | Migrate conversation one family at a time along the path in lingua §22. One route has authority at each step. An older reader is asked only when the new one does not cover the kind of line; a gap, a tie or a search cut short never falls through to it (2026-12-19). |
| 251 | A turn is a graph of moves over MCL messages. Scope, links between moves and the reason a role is open live beside the messages, so the legend, the byte form and old saves do not change. Only a move said for itself can lead to a deed (2026-12-19). |
| 252 | "Something" and "someone" are the plain description of a thing or a person, as the memory search already reads them. `Plural` marks only a plural that was said. An open good takes nothing from the talk before it (2026-12-19). |
| 253 | A resident asked whether it wants to buy answers from the shortages it believes and from its own purse. It may name a need, ask what is offered or decline. It does not state its balance, and the answer opens no offer and moves nothing (2026-12-19). |
| 254 | A waiting reply keeps the hour at which the line was heard. Day words are resolved against that hour, and stock, price and place are checked again when the reply is spoken (2026-12-19). |
| 255 | Goods left open in a question are settled as open when the line is heard. The listener does not fill them from the talk and does not ask about a gap. Goods named for sale to a resident lead to the existing bid, which states a price and moves nothing (2026-12-19). |
| 256 | "No," before a restated question turns down the last reading and nothing else. It refuses no offer, accepts none and leaves open prices as they were. "You, not me." swaps the two people of the question just answered; without one, the resident asks which question is meant (2026-12-19). |
| 257 | One question about goods may wait beside the anchor of a talk, for two replies or five minutes. Another reply about goods, a refusal or a farewell ends it. It helps to read a short answer and gives no right to act (2026-12-19). |
| 258 | A place asked for by name is bound to its id when the line is heard, and follow-up questions keep that id. A name that fits several places, or a place and a person the resident has met, is asked about (2026-12-19). |
| 259 | The search for ways to have a thing, and for what a step would change, reads one resident's knowledge and keeps its suppositions in a value of its own. Asking somebody is a step that finds out; it never counts as having the thing. Coins are enough, not enough or unknown, never a number (2026-12-19). |
| 260 | An account of a day says at most three things at a time and five in all, from what the resident did or had done to it. The talk keeps only the fingerprints of what was told; the rest is chosen again from the memory when the visitor asks to go on. Nothing is joined by "then" unless the minutes differ, and no cause is added (2026-12-19). |
| 261 | A resident remembers its own work and meals: what it made, cut and ate, at most 32 records, only with the memory of events on. Without it "What did you make today?" had no source and the answer would have been a guess (2026-12-19). |
| 262 | Questions about movement, reach, debts, making, care, common work, people and ways are answered from evidence modules under `town/src/answers`, only to the visitor and before the older answers. Questions no message can carry (a degree, a reason, a way) are forms of the talk, so no concept was added for them (2026-12-19). |
| 263 | What is private stays private without a hint. A debt between two others, a home or a farm as somebody's destination and whom a resident waits for are refused in the same words whatever the truth is. Trust in a third person is told openly to somebody the resident trusts, else not at all (2026-12-19). |
| 264 | "I was wrong about that." takes back the last claim the speaker gave the listener, when it is clear which one that is. The first correction costs no trust; saying the opposite again counts as a lie, as before. The claim stays in the memory as said once and withdrawn (2026-12-19). |
| 265 | A line is said and heard whole, so a reply is never cut inside it. A long account is told at most three things at a time, and that is where it can be interrupted and taken up again. The unregistered prototype for half-said replies was removed during P38 (2026-12-19). |
| 266 | A line that only speaks about a deed (a condition, somebody's words, a quotation) leads to none. The scope comes from the reader of turns and is the first thing it decides on the live route. Residents tell one another no news in organic speech, so a claim taken back is corrected only with the one it was told to (2026-12-19). |
| 267 | The dialogue lab can select, observe or skip each answer family. Observation records planning decisions separately from delivered parts and does not authorize an operation (2026-12-19). |
| 268 | A later start in the dialogue lab advances the simulation through the intervening days before the first line (2026-12-19). |
| 269 | While the compatibility planner lacks an authorizing move on each deed, mixed turns with protected scope are read-only. Source and conflict names follow the visitor's name permissions as well as the resident's familiarity (2026-12-19). |
| 270 | A story detail refers to a delivered part, a method requires its actual prerequisites, and a relative date is grounded at the time of its original record (2026-12-19). |
| 271 | A conflict answer uses the conflict disclosure policy and can ground a follow-up only after complete delivery to that listener (2026-12-19). |
| 272 | Dialogue numbers the first day as day one, as the game clock does. The simulation, memory and MCL keep zero-based day indices (2026-12-19). |
| 273 | Only the dialogue correction path can withdraw a teller's previous source. An ordinary autonomous retelling retains the existing contradiction and trust rules (2026-12-19). |
| 274 | A posted board request is taken up by a typed promise or offer to the resident who backs it, decided by the same engine call as the menu and the board screen, never by a language model (2026-12-19). A reading that is uncertain, or that matches no or several requests, takes up nothing. A resident's warning in organic speech that delivers no line ends as given up, not as done. Design in `docs/lingua.md` 22.14. |
| 275 | The week has seven days with the English names, day 0 is a Monday, and the week runs on through the seasons (2026-12-19). One function gives the date to the status bar and to a resident. Design in `docs/lingua.md` section 22.15. |
| 276 | The legend grows at its end by `Notice`, `Reward`, the seven weekdays and `Animal`, and the signature of `Post` is relaxed to `agent topic\|theme [place]` (2026-12-19). The 115 words of a villager stay frozen. No person gets a sex in the world data without a separate decision. |
| 277 | What lies beyond the simulation (the capital, the king, the sea, the mountains, dragons, forebears) is a canon of typed facts, a pure function of the seed, in no save and no digest (2026-12-19). Residents speak of it only from beliefs seeded from it with a source and a wear. Design in `docs/lingua.md` section 22.16. |
| 278 | Every stated part of an answer carries its basis, and a refusal carries its reason as a message that the memory keeps (2026-12-19). "Why did you refuse?" is answered from that record only. |
| 279 | A promise made in talk makes a duty with an end; a reward is still paid only by the request book, and reservations and pacts stay in `commitment.rs` (2026-12-19). |
| 280 | Residents learn words and ways of asking one by one: a word gets a known parent kind, a way of asking becomes a rule of paraphrase to a line the reader has (2026-12-19). Neither enters the legend or the grammar. |
| 281 | `Evidence::Opinion` is the weakest evidence and the last variant, so its order is written by hand (2026-12-19). |
| 282 | The owner's work order for this plan: four workers on `main` in one checkout without worktrees, each with its own files, code only; builds and tests follow on the owner's word (2026-12-19). This sets the worktree rule of `AGENTS.md` aside for the plan. |
| 283 | The concepts of the world live in files, not in code (2026-12-19): the crate `worldgraph` and the data in `world/` (manual `world/FORMAT.md`, steps C1 to C9 in `docs/lingua.md` 22.17). The code reads the files for the names of what it counts, for the prices and effects of items and the room of things, and, behind the switch `worldgraph` (off until the owner turns it on), for words the readers do not know, for the weight of a claim, for the meaning of a taught word and for questions about work. Nothing the files hold is drawn by chance or by the clock; what is saved is the `key_of` of an entry, never its place in the build. The owner ordered it with 'przepinaj' and two helper workers; builds and tests wait for their word. |
| 284 | Words of talk are taken off a line by one layer, from a list in a file (2026-12-19): `english/peel.rs` and `languages/en/peel.txt`, design in `docs/lingua.md` 22.18. It is the 23rd organic switch `peel`, off in the default. A word of talk may change how an answer is given, never what was asked; a frequency makes the event a habit, and habits are answered from the routine and the trade. The owner ordered it as a plan of eight steps (K1 to K8), and later the same day to write all the code first and measure after: the state before K5 and K6 (commit `e3ff3d5`) and the state after them are measured side by side, and either of the two is taken back if the invariance number falls. The classes of places and goods in the patterns are filled from `world/` behind the switch `worldgraph`. Builds and tests wait for the owner's word. |
| 285 | The family package declares which event concepts and grammatical constraints identify an immediate transaction inquiry. The resident still decides what it can disclose or offer, and the ledger validates execution (2026-12-19). |
| 286 | WorldGraph ancestry follows canonical identity. Pack data owns occupational inference and the requirements and outcomes of an activity. Lingua preserves the distinction between an account of fighting and an attack. A complete graph reading of a direct inquiry about unspecified goods can select the Town response before the compatibility reader (2026-12-20). |
| 287 | Resolve contextual action roles against the addressed conversation. A resolved role can permit only the matching deed after live validation. Questions about desire grant no consent to transfer goods (2026-12-20). |
| 288 | For each listener, keep the turn graph and contextual analysis together. A hypothetical purchase and delivery share their theme and grant no permission. Silence prompts stop on audible speech without inferring consent (2026-12-20). |
| 289 | Load frame requirements and predictions as typed roles. Only the engine may authorize a transaction. Test the live stock and balance and check both transfer directions. Consume each source line once per actor and addressee, independently of whether the resulting words were understood (2026-12-20). |
| 290 | Prompts expire at the original close deadline. An interruption can schedule one return without extending it. Replay includes outstanding topics, deadlines and consumed operation keys. Old saves whose state hashes include these changes may fail verification (2026-12-20). |
| 291 | Preserve Steal (MCL 40) separately from Take (9), including under denial and attribution. A claim alone authorizes no movement or verdict. Deferred gifts require a result from the physical adapter (2026-12-20). |
| 292 | A requested gift has its own deed and uses the existing settlement at zero cost. Only sales produce trade memories. A spoken acceptance addresses the latest terms from the named counterparty (2026-12-20). |
| 293 | A trace can claim agreement only for complete comparable moves in order. Missing structure has an unobserved verdict. A partial reply keeps one bounded return, while a single item can answer a delivered item clarification (2026-12-20). |
| 294 | A fragment needs a unique open role and a lossless plan before consumption. Preserve contrast in source order. Reject a split that drops an alternative or changes scope (2026-12-20). |
| 295 | Replay old checkpoints on the current engine. Check the original native vocabulary layout only for pre-Steal saves. Preserve every event, ledger and terrain check and reject divergent histories (2026-12-20). |
| 296 | Merging the g5 line into `main`: where both did the same thing, `main` stays. A queued deed is settled by its operation id (`OrderId`); a refused meat gift says why (`MeatRefusal`). The steal frame takes any object, keeps its value as a list of candidates and predicts the transfer; that prediction answers hypothetical questions and authorizes nothing (291 stands). A seen theft is worded as taking, a told one as stealing (2026-12-20). |
| 297 | Repair wave after audit v2 (2026-12-20). The audit of `39e1cff` left every gate FAIL; the wave repairs the defects with a mechanism already described in the briefs and prepares the measurement for the rest. Workers use plain copies of `main` in `F:\ukfix`, not git worktrees, and do not build or test in the first round; the coordinator compiles, tests and re-records goldens once. A line over the reader's word limit is not read in part: it gets no reading and its words past the limit are marked unsupported (`docs/lingua.md` 22.19). An errand born of a store reading carries the food lack of the tavern (`docs/overmind.md` section 12). The locked held-out set is not read while repairing, so the later measurement stays honest. |
| 298 | Repair wave 2, first part (2026-12-20). Told shortages reach the leader's picture (`docs/overmind.md` section 12). The `on`, `at`, `in` and other prepositions of a deed take their role from the table of families (`role_of`) as `for` and `against` do, before the generic place reading (`docs/lingua.md` section 21). Read-only reviewers read the whole wave-1 diff for compile errors because nothing is built yet. Data-driven professions and recipes (audit D-10, D-11) wait for a design note. |
| 299 | Professions and recipes from data (2026-12-20, audit v2 D-10 and D-11; design note of the repair wave). The trade list of the game, the workplaces and home trades of genesis, and the recipes of the ledger are generated at build time from `world/packs/core/game.txt` and the activity entries, so a pack can add a profession or a recipe without a Rust edit; `worldgraph/build.rs` stops the build on a mistake and no file is read at run time. A recipe is identified by its activity, never by its output. The core recipes keep the codes 0 to 3 and every default reproduces today's order and draws, so saves and goldens hold until a pack adds something; a pack may only append after the core, as `was:` does. A new product still needs a Rust item kind (a separate decision). Steps P1 to P6 follow the order in the design note and each leaves the game building. |
| 300 | The refactor batch from an outside review of the `concat` export (2026-12-20): 72 cards, worked by five Sonnet workers in fixed file lanes on `main` in one checkout, without worktrees; the coordinator reviews, commits by path and pushes. After the baseline `420d537` (goldens re-recorded, 3491 tests passing) the owner ordered code only: workers build and run nothing, the coordinator compiles, tests, re-records the goldens and runs the full gate once at the end. This sets the worktree rule of `AGENTS.md` aside for the batch. |
| 301 | A recipe takes at least one item and makes at least one; a list holds at most 255 items, a kind appears once, the tool is not an input; a pack has at most 256 trades and 256 recipes (2026-12-20, W02, W03, S01). One parser (`worldgraph::recipe::parse`) serves the validator and the generator; `make_with` reserves each input once. Trade codes and their MCL concepts follow the pack tables up to the first trade with no legend line; later codes ride as a counted Person (W01). |
| 302 | The state hash includes every pending scheduler line in queue order (2026-12-20, S07); an empty queue adds nothing, the save format is unchanged; the frozen headless-2 layouts leave the lines out, so old checkpoints replay as before, while a headless-3 save recorded before this change may fail verification. A save records `data=<hex>`, the digest `worldgraph::DATA_ID` of the generated tables; resume refuses another id and still reads saves without the key (W04). A save is published without replacing an existing file (H06). |
| 303 | A turn over 24 words is refused whole on every path, with `Gap::Unsupported` and `truncated`, so a valid start cannot cause a transaction (2026-12-20, L01). `LanguagePort::read_for_listener` returns a neutral `ListenerReading` (turns and hints); the English analysis sits behind `english::compat`, and the old `read_listener` bridge stays until the town call site moves (L06). |
| 304 | A quantity binds only from the words that reached the listener; a line not understood keeps `information_only`; a guess is stored only once the question is said (2026-12-20, D01 to D03). A denial is restated only when it is the plain past one; another time or more roles get "I see." (D09). A told shortage is taken back only by a claim about the same holder and place, at least half believed and no older (S04); a delivery keeps the reserve per place (S05). |
| 305 | The platform gives typed letters their own event `InputEvent::PressLetter(Key, char)` for Z, X and T, so typing is told from Enter and Esc without guessing (2026-12-20, U04). Default chronicle names are reserved with `create_new` and get a `-2`, `-3` suffix on collision (U01). |
| 306 | The 600-line rule has one source, `scripts/line_gate.py`, run report-only by `gate.ps1 -Fast` (2026-12-20, A02); `golden/*.txt`, lockfiles and docs stay over the limit for now. Motive candidates come from a fixed ordered list of sources (A07); generated rules from `scripts/rules.py` run after them and are disabled by default (A09). Answer families come from one `META` table and one `REGISTRY` (A08). |
| 307 | Lines about oneself (2026-12-20): the reader reads name, trade, origin, arrival, purpose, state, kin, friend, age, skill and plan, joined lines one reading per fact, and an unknown word after "my name is" as a name (lingua.md 22.20); such a line opens a talk as a greeting does; `player_facts` gains eight kinds, a new name, trade, origin or age replaces the old, and the engine picks the reaction (overmind.md, facts about a visitor). The facts are part of the state hash in the current layout only. The measure is the 300 lines of `docs/dialogs/v4-intro.txt`. |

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
