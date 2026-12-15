# Overmind: the minds of the town, and where the code stands

Status: 2026-12-15. The owner's brief on the Overmind, MCL and GoLingua, condensed, with the state of implementation of each part. The state was read from the code on that day; nothing was run for this document unless it says so. Update the state with the work.

States used: **built** (in the code and used in ordinary play), **built, off** (in the code, not used unless a switch is given), **partial**, **missing**, **not checked**.

## 1. The idea

The Overmind is the distributed social intelligence of a town. GoLingua and MCL are its inner language, its picture of reality and its means of communication.

- Each person is an independent mind and, at once, a neuron of the larger structure.
- The town has its own memory, character, needs, beliefs and ways of deciding. It has one leader, who decides on what the people report.
- **The town as a whole can be wrong.** So can the leader, and so can any person.

Three levels of intelligence use the same machinery on different ranges of information:

| Level | Intelligence | Function | State |
|---|---|---|---|
| I | Individual mind | One person's reasoning | partial: rules decide; the network is built, off |
| II | Collective mind | What emerges from talk between people | partial: news and reports pass between people and change beliefs |
| III | Executive mind | The leader governs on what reaches them | missing, beyond an office holder who writes the board |

The loop: the world produces events; people perceive and interpret them, exchange what they know, decide, act, and change the world.

## 2. MCL: the notation of meaning

**Wanted.** A person does not store a sentence but its structure: who observed what, where, when, how sure, from what source. MCL is typed, compact, deterministic to read, extensible, able to hold uncertainty and contradicting beliefs, independent of English, and can be written as bytes. Its elements: entity, action, state, property, relation, location, time, quantity, intent, emotion, belief, observation, knowledge, memory, desire, obligation, prediction, confidence, source, condition, negation, causality. Beliefs nest: what William believes Arthur believes.

**Exists.**

| Element | State | In the code |
|---|---|---|
| A frame: one concept with roles (agent, patient, thing, place, time) | built | `lingua` (`Frame`, `Verb` with 20 verbs, `Ref`, `Where`, `When`, `Thing`) |
| How a frame is held: so, not so, perhaps, wished, asked | built | `lingua::frame::Mode` |
| Nesting: a frame inside a frame | missing | "wants" and "asks" are modes of one frame, so one level only; "the baker said the smith wants bread" cannot be written |
| Knowing less: the same frame with less exact roles | built | `Frame::blur` |
| One line of text per frame | built | `lingua::parse`, `spell` |
| A frame as bytes | not checked | |
| Belief with holder, source and firmness | built, outside the frame | `know` (`Told`, `Witnessed`, `Via`, evidence) |
| Contradiction between frames | built | `know::contradicts` |
| Quantity and state values ("the inn has four loaves") | built | `know::state` (`StateKey`, observed against heard) |
| Decisions as a list of exact operations | built for the older talk; missing for typed speech | `overmind::record` |
| Emotion, desire, obligation, prediction, condition, causality as elements | partial | wishes are a mode; promises live in `town::commitment`; no condition or cause in a frame |
| Confidence as a number on the frame | missing | firmness is kept with memory, not in the notation |

**Gap.** There is no single notation of meaning. The frame is used by memory of deeds and by the older talk. The reader of typed English has its own flat form (`lingua::english::Content`), which is an English clause and not a meaning; a function maps three verbs from it into a frame and nothing but tests calls it. State and stock are a third form. Until one notation carries everything, a sentence the player types does not become the same kind of thing a person remembers. The review and a proposal for one intermediate language are in [lingua.md](lingua.md) sections 4 to 7.

## 3. Lingua: the language

The owner calls this layer lingua (the brief says GoLingua); its own brief, state and plan are in [lingua.md](lingua.md).

**Wanted.** Text the player types is parsed into MCL; the mind works on MCL; the answer is MCL written out as English. Meaning is kept across the layers. The player types, and nothing is clicked to talk. A small language of its own, predictable and cheap, may come before full English. Acts of communication, far beyond ask and tell:

| Group | Acts wanted | State |
|---|---|---|
| Cognitive | ask, explain, describe, clarify | ask and clarify built; explain and describe missing |
| Informative | inform, report, warn, announce | inform and warn built; report and announce only between townspeople |
| Social | greet, introduce, thank, apologize | built to read; thanks and apology get the wrong reply |
| Economic | buy, sell, offer, negotiate | built for bread, grain and flour |
| Organisational | request, assign, delegate, cancel | request built; the rest missing |
| Commitment | promise, accept, refuse, confirm | built |
| Emotional | complain, praise, comfort | complaint between townspeople; the rest missing |
| Epistemic | doubt, believe, deny, verify | certainty (sure, think, heard, guess, don't know) built; no acts |
| Narrative | recall, retell | partial (`town::recall`) |
| Intentional | suggest, propose, recommend | propose built |
| Administrative | order, permit, forbid | missing |
| Manipulative | lie, conceal, exaggerate | the rules of the older talk mention lying (not checked in detail); not in typed speech |

**Exists.** Typing is the default way to talk (decision 42). The reader knows 115 concepts and 16 acts. Measured on 2026-12-15 with 120 sentences a B2/C1 writer would type: 45 are read, 32 are answered, about 10 percent are answered adequately. The measurement, the causes and a graph of fixes are in [chat-english-analysis.md](chat-english-analysis.md).

**Gap.** The path "text, MCL, memory, decision, MCL, text" is not closed (section 2). Answers come from a short list of hand-written rules; feelings do not shape them (section 13).

## 4. One shared model, one state per person

**Wanted.** Every person has their own cognitive state, but not their own complete network. One shared model serves hundreds of states; people differ by experience, needs, character and knowledge.

**Exists: built, off.** `mind` builds one layout shared by all, and each person owns a state: activations and a few learned corrections. The layout has ten modules (sensory, attention, association, working memory, emotion, social, prediction, motivation, executive, language) and 64, 128 or 256 units. See section 13 for what it does.

## 5. The anatomy of a mind

| Layer | State | In the code |
|---|---|---|
| Identity | built | `world` (person, name, trade, home, work) |
| Personality | built, five traits | `world::Temperament` |
| Physiology | partial | health, hunger, sleep |
| Emotions | built, off | `overmind::affect`; tension is built and on |
| Perception | built | sight and hearing by distance and walls (`know`, `town::delivery`) |
| Attention | partial | a busy person hears less; a module of the network |
| Working memory | partial | the context of a conversation: six referents, ten minutes |
| Episodic memory | built | `know::episode` with recall by cue |
| Semantic memory | built | `know::state`: what is where, who has what |
| Beliefs | built | held apart from the world's truth; sources and conflicts kept |
| Relationships | built | section 9 |
| Skills | built | attributes and skills on the sheet |
| Needs | built, five drives | `town::drive` |
| Goals and intentions | built | `town::intent`: a closed set of intents |
| Obligations | built | `town::commitment`: promises, kept or broken |
| Predictions | built, off | `mind::predict` |
| Decision making | built by rules | `town::weigh`; the network beside it, off |
| Language | partial | section 3 |
| Learning | built, off | `mind::learn`: small corrections from the person's own outcomes |

## 6. Personality and neuroticism

**Wanted.** Five broad traits and eleven more for the simulation: curiosity, patience, risk, honesty, empathy, ambition, loyalty, suspicion, independence, gossip, need for control. Neuroticism is a real trait: sensitivity to bad events, how fast stress grows, how an unclear event is read, how long calm takes to return, how often a person seeks confirmation. The same event (a boar seen near the town) brings different reactions; a high value does not mean unreason.

**Exists.** Five traits: openness, discipline, sociability, warmth, neuroticism. Neuroticism sets how hard an event hits and how slowly calm returns, and weights the drive for safety. **Missing:** the eleven further traits; reading unclear events worse; seeking confirmation.

## 7. Feelings as a moving state

**Wanted.** Happiness, fear, anger, sadness, stress, curiosity, confidence, loneliness, frustration, changing with events: stress decays toward rest, rises by the event's force times the person's sensitivity, falls with rest and company. Feelings change behaviour and the way a person speaks: the same observation said calmly, in fear, or unsure.

**Exists.**

| Part | State |
|---|---|
| Tension in three parts (anxiety, irritability, suspicion) that decays, jumps with events and spreads | built, on |
| Sixteen channels with mood, arousal and control; willingness to talk, patience, readiness to interrupt | built, off (`--affect on`) |
| Tension changes behaviour | partial: it weights the drives and raises a keeper's price |
| Feelings change what is said and how | missing: the same words whatever the speaker feels; only certainty ("I think", "I heard") varies |

## 8. Memory

**Wanted.** Sensory, working, episodic, semantic, procedural, social, spatial, emotional and prospective memory. A memory has an owner, an event, content, time, importance, confidence, emotional weight, source, recall count and tags. Memories fade at different rates; the weightier ones more slowly. A person may keep a fact and forget who told them, which is what makes rumour.

**Exists.** Episodes with recall; state memory with the time it was held and the time it was learnt; sources (saw, heard, told by whom); fading (`know::Faded`, `Frame::blur`). **Not checked:** how fading is weighted by importance or feeling; whether a source can be forgotten while the fact stays. **Missing:** a recall count; emotional weight on a memory.

## 9. Knowledge, belief and reality

**Wanted, and the first rule of the engine.** That something exists does not mean a person knows it. The world, each person, the leader, the board and the player may each hold a different account of the same thing, all at once, and none overwrites another. This is what allows rumour, misunderstanding, false accusation, lies, inquiry, checking, changing reputation and wrong decisions by the town.

**Exists: built.** `know` keeps what a person observed apart from what they were told, with the teller, the age of the evidence and open conflicts. Trust in another person is kept per domain (stock reports, promises, prices, gossip, directions). A person can hold that another knows something (`believes_knows`). The player is held to the same rule (decision 37). **Missing:** beliefs nested deeper than one level; a town-level account distinct from its people's (section 10).

## 10. Relations, and the town as an organism

**Wanted.** Every person is a node; every relation is a directed link with trust, affection, respect, familiarity, fear, hostility, dependency, shared events, last meeting. Relations are asymmetric and move. The town is an organism of a higher level: people are its neurons, relations its synapses, passed information its impulses, the economy its metabolism, the leader its deciding centre. It has its own state: food security, economic stability, public trust, felt safety, cohesion, known threats, public needs, policies, collective beliefs. What the simulation truly holds is kept apart from what the leader knows: the mayor may think there is food enough while some hide a shortage.

**Exists.**

| Part | State | In the code |
|---|---|---|
| Asymmetric relations: familiarity, liking, trust | built | `world::social::Relation` |
| Respect, resentment, obligation, reliability | built, off | `overmind::affect::Relation` |
| Standing from the web of trust | built | `overmind::standing` |
| The town's mood from everyone's tension, weighted by standing | built | `Society::mood` |
| Groups | partial | `overmind::group` |
| An economy with a ledger | built | `town::ledger`: nothing is made or lost without an entry |
| The town's own state as the leader believes it | missing | |
| Collective beliefs as a thing of their own | missing | there is the chronicle (the truth, for the developer) and the board |
| A learned network over the graph | missing | |

## 11. The leader

**Wanted.** One person per town with administrative powers: mayor, elder, warden. An ordinary mind with the same architecture, other information and other actions: publish notices, create tasks, hire, organise work, manage common stores, set taxes, order repairs, react to shortage, warn, delegate, make local rules. Every order passes through GoLingua and MCL; the receiver may accept, refuse, bargain, postpone or judge it impossible. Authority is not control. Two leaders of different character over the same town and seed should lead to different histories.

**Exists: partial.** An office holder exists: the first present of a list of trades (warden, acolyte, keeper, host, stallkeeper). They write the board and speak for the town when a threat is fresh. Town projects exist (a road, with support and pledges). **Missing:** orders, hiring, taxes, stores managed by decision, rules, the leader's own picture of the town, and any effect of the leader's character on the town.

## 12. Tasks that arise

**Wanted.** A quest is not a basic object. It is the consequence of an unmet need, a problem or an intent of a particular person: the woodcutter falls ill, less wood arrives, the baker cannot work, bread runs short, people report it, the leader publishes a task, the player or another person takes it. A task has a cause, an author, a receiver, a budget, a deadline, consequences and conditions under which it lapses. The world does not wait for the player.

**Exists: partial.** Requests and notices on the board have authors and come from the simulation; the town carries on without the player (the headless runs). Two worked chains exist: missing flour, and a road. **Missing:** a general chain from any shortage to a task; budget and deadline as fields; lapse when the cause is gone (not checked).

## 13. The network

**Wanted.** A hybrid of network and symbols, not a language model per person. Encoders of perception, of MCL, of memory, of personality and of the social graph feed a recurrent core, which gives an action policy, a prediction of intent, an update of feelings and a communication policy; the engine validates everything. The network helps choose behaviour, set priorities, predict consequences, judge how far a report can be trusted, choose whom to talk to, adapt, and choose the intent of what is said. The deterministic engine keeps collisions, physics, inventory, arithmetic, ownership, trade, permissions and the authoritative state.

Proposed first size, as a start for measurement: 128 to 256 inputs per person, a recurrent state of 128 to 256, 32 to 64 actions, 32 to 64 language intents, 100 thousand to 2 million parameters, thinking at 1 to 5 times a second, drawing at 60.

**Exists.**

| Part | State | Detail |
|---|---|---|
| A recurrent network per person on a shared layout | built, off | 64 units by default; fixed point; `--will net` |
| Inputs | built | 39 for a weighing (drives, pressure, the person's weights, the kinds of intent on offer, the verb, feelings); 12 for speech |
| What it changes | built, off | adds at most 20 points to the score the rules gave each intent; adds to the willingness to answer and up to two seconds of delay; scores who speaks and when |
| Comparison with the rules | built | `--will compare` counts where the network would have chosen otherwise |
| Weights | not trained | drawn from the seed |
| Learning in play | built, off | corrections to the readout from the person's own outcomes (`--learn bandit`) |
| The content and wording of speech | rules only | the network does not touch them |
| Decisions written in MCL | built for the older talk; missing for typed speech | |

**The gap that matters most.** In ordinary play the network and the feelings model are off; rules decide and words do not vary with feeling. Decision 41 asks for the opposite. To close it:

1. The feelings model and the network on by default.
2. The network decides, with the rules as the start and the check, not a correction of at most 20 points (open question a in the foundation).
3. Feelings and tension shape the content of speech: what is revealed, a lie, a refusal, an approach.
4. Feelings and tension shape its form: shorter, broken, cut off.
5. Every speech decision written in MCL, replayable and comparable with the network's.

**A conflict to settle.** The brief proposes floating point and a graphics processor. Decision 28 and the deterministic core forbid both; the network today is fixed point on the processor.

## 14. People need not think all the time

**Wanted.** Levels of cognitive detail by distance from the player: in a talk 5 to 10 times a second; near the player 2 to 5; the rest of the town once or twice a second or less; far places by events only. An important event wakes anyone at once. History stays continuous.

**Exists: missing as levels.** Time is driven by events and people act on their own schedules; a town runs without a window. There is no thinking rate that depends on distance from the player.

## 15. Learning

**Wanted.** Reinforcement learning with many agents, over many runs of the same town. A reward per person (health, safety, needs met, goals reached, relations, less the cost of acting) with weights from character; a reward for the town (food, economic stability, safety, well-being, quality of information). Not the town's reward alone, or people become one collective without interests of their own: the conflict between the one and the many must stay.

**Exists: missing.** There is no reward function and no training outside play. What exists is the small correction in play (section 13) and the chronicle, written always, as the data to learn from (decision 33). The world is sealed: learning uses only what happened in the simulation (decision 26).

## 16. Experiments

| # | Experiment | What is measured | Tooling today |
|---|---|---|---|
| E01 | A town with no leader | self-organisation | not checked |
| E02 | One leader | how well centralisation works | needs section 11 |
| E03 | A council | group decisions | missing |
| E04 | A highly neurotic leader | stability of decisions | needs section 11 |
| E05 | A rumour spreading | speed and distortion | partial: reports pass and are logged (`--speech-log`) |
| E06 | False information | ability to verify | partial: trust per domain, reports resolved against what is seen |
| E07 | Food shortage | economic adaptation | partial: the flour chain |
| E08 | Loss of an important person | social resilience | built: `--without` |
| E09 | No communication | dependence on language | partial: two speech modes can be switched; none turns talk off |
| E10 | Limited memory | quality of decisions | not checked |
| E11 | Different characters | variety of behaviour | built: `--swap-starts`, seeds |
| E12 | No player for 100 days | autonomy | built: `--days` |
| E13 | Change of leader | continuity | needs section 11 |
| E14 | A newcomer | integration | partial: the player is one |
| E15 | Two towns | relations between communities | missing: one town is the whole world |
| E16 | Network against rules | the real value of the Overmind | built: `--will rules`, `net`, `compare` |

E16 is the one to keep running. If the network does not improve behaviour, adaptation or speed over simpler means, the project must know why and where it is worth having.

## 17. The first prototype, wanted and present

| Parameter | Wanted | Present |
|---|---|---|
| Towns | 1 | 1 |
| Leaders | 1 | an office holder without powers |
| People | 32 | 16 in the game by default; up to 200 without a window |
| Families | 8 | households exist; count not checked |
| Trades | 10 | not checked |
| Buildings | 16 | not checked |
| Basic resources | 12 | not checked |
| Kinds of feeling | 8 | 16, off; 3 parts of tension, on |
| Traits of character | 16 | 5 |
| Basic needs | 8 | 5 drives |
| Communicative intents | 32 | 16 acts |
| Physical actions | 32 | a closed set of intents; count not checked |
| Episodic memory per person | 256 entries | not checked |
| Network | 1 shared | 1 shared layout, a state per person, off |
| Language | GoLingua | `lingua::english`, 115 concepts |
| Context notation | MCL | the frame, and a second flat form for typed English |
| A mode with no graphics | yes | yes |
| A deterministic seed | yes | yes |
| A register of events | yes | yes, the chronicle |
| Replay of a run | yes | yes, record and verify |

## 18. What to do first

The packets for all of this, in order and with their owners, are lane S of [masterplan.md](masterplan.md).

In this order, each one measurable by the probe or a run without a window:

1. **Turn it on and look.** Run the town with the network, feelings and learning on, beside the rules (E16), for 30 days on five seeds. Report where they differ and whether the town still works. Nothing is built before this is known.
2. **One notation.** The reader of typed English produces frames; memory, decision and the writer of English use the same frames.
3. **Feelings in speech.** Content first (reveal, refuse, lie, approach), then form.
4. **The network decides**, to the extent the owner sets (question a).
5. **A leader with powers** and their own, possibly wrong, picture of the town; then E02, E04 and E13.
6. **Training** with the two rewards, inside the sealed world.
