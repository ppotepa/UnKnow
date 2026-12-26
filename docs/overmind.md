# Overmind: the minds of the town, and where the code stands

Status: 2026-12-15. The owner's brief on the Overmind, MCL and GoLingua, condensed, with the state of implementation of each part. The state was read from the code on that day; nothing was run for this document unless it says so. Update the state with the work.

States used: **built** (in the code and used in ordinary play), **built, off** (in the code, not used unless a switch is given), **partial**, **missing**, **not checked**.

## 1. The idea

A planned reply carries an ordered collection of Said records. A record keeps its compatibility plan and MCL operation together, so renderer positions, conversation context and delivered meanings refer back to the same decision. The transaction still checks the exact priced lot against the current world, even if the resident's admitted stock belief is stale.

News about a witnessed deed is selected from the listener's held claims. The event memory separately retains the occurrence and the holder's relationship to it. A controlled dialogue test restores the pre-event evidence after a greeting and compares the answer to the same question with the evidence retained.

A quotation can deliver a Report of that answer while preserving the original occurrence and witness counts. The listener may receive the report as speech. The original deed remains the source of firsthand evidence. The witnessed-news fixture checks both delivery and the absence of another applied deed.

With conversation memory enabled, the next news item uses the permitted held row's occurrence, claim and supported witnesses. The local comparison ignores whether a descriptor was already given. Roles, date, polarity and nested content remain significant. A second occurrence, changed evidence or a new independent witness can make a further report eligible. Keep at most eight admitted identities per conversation. Record an identity when its part is delivered in full, including a secondary part, and use the exact report key for attribution.

A pending request can survive an unrelated turn. In the paired wood-request fixture the same bread statement leaves engagement equal with and without a pending request. The subsequent answer about wood raises engagement when the request is pending and closes that request as NoStock. This checks attention across turns without altering the physical stock or treating every intervening line as relevant.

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
| A frame as bytes | missing | a frame is written as a text token (`Frame::encode`, `decode`); there is no byte form |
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
| Manipulative | lie, conceal, exaggerate | admission (`town::admit`) knows a deceiving intent and records it as one, but nothing in play ever chooses to deceive; not in typed speech |

**Exists.** Typing is the default way to talk (decision 42). The reader knows 115 concepts and 16 acts. Measured on 2026-12-15 with 120 sentences a B2/C1 writer would type: 45 are read, 32 are answered, about 10 percent are answered adequately.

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
| Attention | partial | A busy person hears less. Each listener weighs a player turn against their own needs, unfinished business and recent experiences (lingua.md 20.10–20.11). |
| Working memory | partial | the context of a conversation: six referents, ten minutes; kept four times over in the chat, to become one "focus" (lingua.md 16.4) |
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

**Specified for 5S5 and 5S6 (packet 1S3, 2026-12-15).** Sixteen traits, each 0 to 100 from the seed: the five that exist and curiosity, patience, risk, honesty, empathy, ambition, loyalty, suspicion, independence, gossip, need for control. Each weighs named choices: curiosity raises Ask and approach to strangers; patience lengthens waiting and lowers interrupting; risk lowers the weight of the safety drive against gain; honesty raises the bar for a lie (a lie needs honesty under 40); empathy raises Comfort and Aid toward the troubled; ambition raises Propose, Offer and pledges; loyalty raises the weight of own family and friends; suspicion lowers trust gained from a telling; independence lowers following orders and advice; gossip raises Report of hearsay; need for control raises Order, Correct and refusing to delegate. Neuroticism in full: an event of unclear cause is read as one step worse on the ladder of danger; it raises asking to confirm (AskIf, Report heard); stress rises by the event's force times (50 + neuroticism) / 100 and falls with a half-life that grows with neuroticism.

**Needs (eight).** Food, rest, warmth, safety, belonging, regard, curiosity, wealth: the five drives and three more. Each 0 to 100, rising by its own rate and falling when met (a meal, sleep, a fire, company, praise, news, coins).

## 7. Feelings as a moving state

**Wanted.** Happiness, fear, anger, sadness, stress, curiosity, confidence, loneliness, frustration, changing with events: stress decays toward rest, rises by the event's force times the person's sensitivity, falls with rest and company. Feelings change behaviour and the way a person speaks: the same observation said calmly, in fear, or unsure.

**Exists.**

| Part | State |
|---|---|
| Tension in three parts (anxiety, irritability, suspicion) that decays, jumps with events and spreads | built, on |
| Sixteen channels with mood, arousal and control; willingness to talk, patience, readiness to interrupt | built, off (`--affect on`) |
| Tension changes behaviour | partial: it weights the drives and raises a keeper's price |
| Feelings change what is said and how | missing: the same words whatever the speaker feels; only certainty ("I think", "I heard") varies |

### 7.1 How feelings shape speech (packet 1S2, specified 2026-12-15)

Decision 41 asks that tension and feelings shape what is said (content) and how (manner). The rules below are what 2S3, 4S8 and 4S10 build; the network later learns to move the same choices. Each row is a cause read from the context (lingua.md section 7.4); "high" means 60 or more of 100, "low" 25 or less. Effects add up; the engine checks every result (a lie needs a contrary belief, decision 41 and `town::admit`).

| Cause | Reveal | Conceal | Refuse | Lie | Approach | Manner |
|---|---|---|---|---|---|---|
| Trust in the listener high | tells memories of sureness 40 or more, and things about own people | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | starts talk more readily | warm |
| Trust low, or suspicion high | tells only what is public (the board, prices) | hides own stores, own people, what was told in confidence | declines requests to lend or give | may lie about own stores when gain is at stake | avoids | curt; shorter |
| Liking high | adds a personal remark | none in code; 4S8 | none in code; 4S8 | covers for the listener's faults (Correct is not used against them) | greets, asks after them | warm |
| Resentment or contempt high | tells what harms the listener's standing | none in code; 4S8 | refuses favours | may lie to harm (motive mischief) when also low in trust | none in code; 4S9 | curt, may Insult |
| Obligation to the listener high | answers fully, even when tired | none in code; 4S8 | does not refuse | does not lie | offers help | polite |
| Fear of the listener high | answers, says what pleases | hides what could anger them | does not refuse openly; postpones | lies to protect self | avoids; leaves sooner | polite; broken when also anxious |
| Anxiety high | speaks of the danger first (Warn) | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | seeks company; asks for confirmation | short; sentences broken at 80 or more |
| Irritability high | none in code; 4S8 | none in code; 4S8 | refuses small requests | none in code; 4S8 | none in code; 4S9 | curt; cuts the other off (does not wait for the turn) |
| Fear (feeling) high | warns; asks | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | approaches the trusted, avoids the cause | broken; brief |
| Anger high | accuses the cause | none in code; 4S8 | refuses the cause | none in code; 4S8 | approaches the cause to quarrel | curt; may Insult or Threaten |
| Sadness high | speaks of the loss | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | fewer lines | short; slow (longer delay) |
| Joy or relief high | tells good news | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | more lines; greets | warm |
| Shame or guilt high | none in code; 4S8 | conceals the act it is about | none in code; 4S8 | lies about that act when trust in the listener is low | avoids those it wronged | short |
| Gratitude high toward the listener | none in code; 4S8 | none in code; 4S8 | does not refuse | none in code; 4S8 | thanks, offers | warm |
| Hope or interest high | asks questions | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | approaches, asks | whole sentences |
| Boredom high | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | approaches anyone near | plain |
| Frustration high | complains | none in code; 4S8 | refuses new requests | none in code; 4S8 | none in code; 4S9 | curt |
| Surprise high | asks Clarify or AskIf on the surprising thing | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | none in code; 4S9 | exclaims |
| Pride high | tells own deeds | none in code; 4S8 | none in code; 4S8 | exaggerates own deeds (amounts up one step of the ladder) | none in code; 4S9 | plain |
| Hunger or fatigue high | says it wants to eat when hunger is over 70, if asked how it is (`reply.rs:how_i_am`) | none in code; 4S8 | refuses long talk | none in code; 4S8 | fewer lines | short |
| Familiarity high (60 or more) | none in code; 4S3 names trust, not familiarity | none in code; 4S8 | none in code; 4S8 | none in code; 4S8 | greets: a known person of familiarity 20 or more and liking 0 or more gets a greeting candidate (`motive.rs:Life::candidates`) | warm at 40 or more with liking 10 or more and willingness 60 or more; polite under 15 (`reply.rs:base_register`) |
| Respect high (60 or more) | none in code; no packet names it | none in code; no packet names it | none in code; no packet names it | none in code; no packet names it | none in code; no packet names it | none in code; no packet names it |
| Reliability low (25 or less) | none in code; no packet names it | none in code; no packet names it | none in code (`reply.rs:borrow` reads trust in promises, `reply.rs:promise_trust`, not reliability); section 11 of this file says a failed order lowers reliability, and no decision reads it | none in code; no packet names it | none in code; no packet names it | none in code; no packet names it |

Reading the table. "none in code; 4S8" means that no decision reads this cause for this effect; 4S8 (feelings shape what is said: reveal, conceal, refuse, lie, exaggerate) is the packet that builds it, and "none in code; 4S9" is the same for starting a line (4S9, and 2S5 for the choice of started lines). "no packet names it" marks a cell that neither the code nor a packet covers. In the code, feelings reach speech only as willingness, patience and the cut-in (`overmind/src/affect.rs`: `Affect::willing_to_talk`, `patience`, `interrupt_threshold`), as heat (anger or fear of 60 or more: a curt answer, `town/src/reply.rs:stance`), as a grudge (the relation's resentment or hostility: a refusal of requests, `reply.rs:stance`), and as network input (`minds.rs:speak_input`). A lie is admitted only as `Intent::Deceive` (`town/src/admit.rs`), which no decision makes outside the tests. The manner in code is the register (`reply.rs:register_for`, `base_register`) and the pace (`reply.rs:pace`); brevity, broken and cut-off are fixed at 0, false and false (`answer.rs:Said::of`), so the manner cells "short", "broken" and "cut off" have no code beyond "curt".

The relation parts. Familiarity, liking and trust are stored always, in `know/src/lib.rs:Minds` (`Minds::relation`, `Minds::adjust`). Respect, obligation, reliability, resentment, fear, hostility, dependency, shared events and the last meeting are stored only while the affect model is on, in `overmind/src/affect.rs:AffectStore` (`Extra`, read by `AffectStore::view`, updated by `AffectStore::feel` from social events). The context record carries all of them (`town/src/context.rs:Input::of_ground`), but no decision reads respect or reliability; the decisions read resentment, hostility, fear, obligation, liking, dependency and shared events through `reply.rs:relation_shift`, `patience_toward`, `pace` and `stance`.

What is recorded (3S9): for each speech decision, the context's fingerprint and the answer, so that a line can be traced to the feeling that shaped it; a deception is also recorded by admission with its motive. Done (3S9, 2026-12-15): a run record of version `TOWN-RUN-4` carries, after each day's choice rows, one `TOWN-SAID-1` row for each reply and each self-started line (the context's fingerprint, the answer: to, manner, the message's bytes, how it was worded and what the conversion lost, and the fingerprint of the words); `--verify-run` re-runs the town and refuses a row that differs, at its line, naming the context, the answer or the words. A `TOWN-RUN-3` record still verifies. `Op::say_record` keeps beside the operation what the reverse of `Op::say_operation` loses (`Vouch`, `AskToJoin`, `Sly`, a `Maybe` under `DontKnow`). The replay of a speaker's own `P1` react record no longer ties `heard_by` to a list it never carries, so every record replays.

### 7.2 The relation between two people: fear, hostility, dependency, shared events, last meeting (packet 2S6, specified 2026-12-15)

The relation one person holds toward another (`overmind::affect::Relation`) gains five parts. Each moves only on its own events and has its own decay. Since packet 2S2 (below) they are stored, saved, hashed and read by speech.

| Part | Moves on (percent of the change, before damping and temperament) | Half-life |
|---|---|---|
| `fear` (of the other) | Threat 60, Attack 70 | 240 minutes (4 hours) |
| `hostility` | Insult 40, Theft 50, Broken promise 30, Attack 50 | 10,080 minutes (7 days) |
| `dependency` (on the other for food, work or coin) | Gift 30, Provision 40 (a meal bought, a wage, a loan) | 1,440 minutes (1 day, the pace of the food need, which rises 25 points a day) |
| `shared` (events lived together, saturating) | +1 for every social event that is done toward a known other | never |
| `last_met` (game minute; 0 = never) | the minute of that event; the later minute is kept | a time, not a level: never decays |

Rules:
* Attack, Theft and Provision are new kinds of social event, since no existing kind fitted: an Attack is a blow struck by a named person, a Theft something taken by a named other, a Provision food, work or coin the person relies on. Each has a standard reading of its own, as the others do.
* The new changes use the same scaling as the older relation parts: the intensity of the event, the damping of old bonds, the gain by temperament, and the resentment already held.
* `Relation::recover(minutes)` moves fear, hostility and dependency toward zero, each by its half-life, never past zero; a remainder under 64 of 65,535 snaps to zero, as the channels do.
* The new parts are in no digest, save or decision. `Relation::digest` hashes the parts it hashed before, and `AffectStore` saves only the older four side fields. The running town does not keep the new parts yet: `view` reads them as zero, and the social reading passes no minute (`social_appraisal` dates an event at 0), so no meeting is dated in play until a later packet gives the side store and the event clock these parts.

### 7.3 The relation in speech (packets 2S2 and 2S3, 2026-12-15)

**Stored.** `AffectStore` keeps all parts per pair; the relation's digest hashes them; the save format is version 2 (a leading marker `0xFFFFFF02`), and a version 1 save loads with the new parts at rest. Social events are dated by a clock the store holds, set by `apply` and by kept exchanges.

**Willingness** (`town::reply`, 0 to 100, per 100 points of a part): liking +20, dependency +15, shared events +10 (full at 20 events); fear -25, hostility -40, resentment -30. **Patience**: liking and obligation +15 each; hostility -30, resentment -25, fear -10; it moves the delay before an answer by up to 2 seconds either way, and fear adds up to 4 seconds. **Cutting in** on a line of six words or more when readiness is under 45; hostility lowers readiness by 20, resentment by 15, fear raises it by 30. An addressed person ignores the speaker only when their own willingness is under 10.

**Refusing and curtness.** A grudge is resentment 60 or more, hostility 50 or more, or suspicion 60 or more; heat is anger or fear 60 or more. A grudge refuses a request, an offer or a proposal with a curt refusal, a keeper's included. A grudge or heat makes every answer curt. An unwilling or heated listener answers an understood statement with a curt acknowledgement, never with silence.

**What it changed.** Seeds 1 to 5, 30 days: talks 46.6 a day, quarrels 7.2 and mood 33.9 % as before; curt answers 22 to 50; refusals 25 as before. With events staged on seed 1, a feuding pair spoke 18 lines and a pair of friends 63 (both about 65 unstaged). **Found:** the town on its own never raises fear, hostility or dependency: no insult, attack, theft or provision event happens there, and the quarrels of `happen.rs` do not reach the relation. Feeding them, with the clock set every hour, is the next step of lane S.

## 8. Memory

**Conversation and attention (2026-12-17, lingua.md 20.10–20.11).** A listener can notice that someone answered even with gaps in the words. A directed telling needs a clear and complete reading to teach the fact. The same attention score governs admission of a clearly understood player message and engagement on that turn. Weigh the turn before it can close a request. A concrete topic in focus or a shared trade or deed can raise attention by eight points. An outstanding exchange with the speaker or an emotional response to a recent outcome can matter more. Hunger, the late hour and anxiety direct attention to relevant concepts and can divert it from an unrelated topic. Only the strongest cue applies, before fatigue and smoothing. It supplies no new facts.

**Wanted.** Sensory, working, episodic, semantic, procedural, social, spatial, emotional and prospective memory. A memory has an owner, an event, content, time, importance, confidence, emotional weight, source, recall count and tags. Memories fade at different rates; the weightier ones more slowly. A person may keep a fact and forget who told them, which is what makes rumour.

**Proposed (2026-12-17, lingua.md section 16).** Memory holds meaning, never words; a claim may hold any message of the legend (today the town's gist limits it to 20 verbs and 10 items); a dictionary of concepts links kinds, units, makers, sellers, places, uses and needs, so memory is found through related concepts and answers can join memories; listening scales what is kept.

**Exists.** Episodes with recall; state memory with the time it was held and the time it was learnt; sources (saw, heard, told by whom); fading (`know::Faded`, `Frame::blur`). Fading is weighted by importance and by source (read 2026-12-15): an episode of salience 128 or more never blurs, others lose one role a day from the third day (`know::episode`); what was only heard blurs from the fourth day and is dropped after twelve, after three when held weakly, what concerns oneself or one's own people wears far more slowly, and what was seen or done stays (`know::fade`). Feeling does not weigh in. **Missing:** a recall count; emotional weight on a memory; a fact kept after its source is forgotten: a belief is dropped together with its last source, so a rumour without a source cannot arise.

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

**Specified for 6S3 to 6S7 (packet 1S3, 2026-12-15).**

- **The town's state**, true and believed, each 0 to 100: food security (days of bread and grain per person), economic stability (coins moving, prices against their usual), public trust (mean trust in the office holder), felt safety (mean anxiety, inverted), cohesion (mean liking within groups), known threats (a list), public needs (a list of unmet needs reported). The true value is computed from the world; the leader's picture is built only from what reached the leader: reports, what they saw, the board. The two are kept apart so that a hidden shortage is absent from the picture.
- **Powers**, each an operation of the answer (lingua.md section 7.4) checked by the engine: `post` a notice; `task` (below); `hire` a person for a task at a wage from the common stores; `order` a person (an Order message: the receiver's own mind answers Accept, Refuse, bargain with an Offer, postpone with a time, or Deny that it can be done); `store` from or to the common stores; `tax` (a share of coins per day, 0 to 10 percent, posted); `repair` (a task for a broken thing); `rule` (a local rule: a forbidden act at a place or time, posted; breaking it lowers standing); `warn` the town; `delegate` a power to a person for a number of days.
- **The protocol of an order.** The leader says an Order to the receiver. The receiver's decision gets the order as a `heard` record and its relation to the leader; it answers with one of the five. Accepting creates an `open` record (a commitment with a deadline); failing it lowers reliability as seen by the leader.

## 12. Tasks that arise

**Wanted.** A quest is not a basic object. It is the consequence of an unmet need, a problem or an intent of a particular person: the woodcutter falls ill, less wood arrives, the baker cannot work, bread runs short, people report it, the leader publishes a task, the player or another person takes it. A task has a cause, an author, a receiver, a budget, a deadline, consequences and conditions under which it lapses. The world does not wait for the player.

**Exists: partial.** Requests and notices on the board have authors and come from the simulation; the town carries on without the player (the headless runs). Two worked chains exist: missing flour, and a road. **Missing:** a general chain from any shortage to a task; budget and deadline as fields; lapse when the cause is gone exists for road projects only (`project::Why::NotNeeded`), and commitments expire (`commitment::expire`).

**The fields of a task (specified, packet 1S3).** Id; cause (a proposition: the unmet need or problem, with the record it came from); author (the leader or a person); receiver (anyone, a trade, or a person); what is to be done (a proposition: bring, make, repair, find, guard); budget (coins and goods from the common stores or the author); deadline (a day); consequences (what changes if done, and if not); lapse (the cause is gone, the deadline passed, or the author withdrew it); state (open, taken, done, failed, lapsed). A task is posted on the board and is a record of the context of anyone who reads it.

**Since R5 (2026-12-20, tests added 2026-12-21; code not compiled and tested as a whole).** A partial delivery closes the task at the quantity moved, and the moved part is never asked again (D-R5-2); the chain keeps who issued the task and a receipt only after the ledger paid, so "Who asked you?", "Did you bring it?", "Were you paid?" and "What happened to the bread?" are answered from what the asker took part in, and a bystander does not know. Read from code, not run: trust moves only by a verification the listener received (once per listener, source, day and place); `Minds::witnesses` counts independent origins and echoes add none (`know/chain_tests.rs`); a coined local name keeps its origin and a second sense makes it disputed (`repertoire/dispute_tests.rs`). Not verified: a variant word spreading only through a line heard and understood, the caps and eviction order of novel forms, and every answer of "Who asked you?" (a town test of the `Ask` arm does not exist; the reader's frame for it is unproven).

**Goods of an errand from a store reading (2026-12-20).** A task the leader makes from the board's stores notice has no reporter who named a want, so no lack was recorded for it and its errand carried nothing: the task finished and the stores stayed at 0 (audit v2, D-04). A `Bring` errand of the Food measure with no recorded lack carries the default lack of food: grain, to the first tavern, quantity 8, the same lack the hungry-share report records. Other measures and the `Make` and `Repair` errands are unchanged. The delivery rules of packet 6S11 apply as before: the goods come from a home or farm that can spare them, and the errand waits when none can.

**A told shortage reaches the leader (design, 2026-12-20).** The leader is a resident, so a line the player types that says a ware is gone ("There is no bread in the town.") is held by the leader like any told claim (`Evidence::Told`, the player the teller). Until now nothing read it: the picture of the leader took only the board's own notices (`picture.rs`, audit v2 D-05). The rule: once a day, before the chain reads the town, `Chain::day` reads the claims the leader holds; a claim that says a thing of the Food measure (grain, flour, loaf, stew) is gone or has a count of zero becomes a Food report with `Evidence::Told`, at a lower weight than the hungry-share report, so that one told line may start a task but never outweighs a measured shortage. A claim of any other measure, a negated shortage ("There is bread."), a claim the leader holds with `Evidence::Hearsay` of less than 50 confidence and a claim older than three days make no report. The report is made again each day while the claim is held; `Picture::take` replaces it by measure, evidence and day, so it does not pile up. The board's own notice of that day does not replace a lower report of the same measure, evidence and day (`Picture::holds_worse`, decision 369): before, the morning's stores notice erased every told shortage of the day, and the leader never acted on one. The leader's errands then follow section 12 as for any Food task. The closing test of the audit: the same shortage line typed to a resident, with and without the leader switched on, and a line that names no shortage as the control.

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

### 13.1 What a mind is given and returns today (packet 1S1, 2026-12-15)

Read from the code. Four kinds of decision exist; each is given its inputs in its own shape, which is what the context of MCL (lingua.md section 7.4) replaces with one.

| Decision | Where | Given | Returns |
|---|---|---|---|
| Weighing what to do | `town::weigh`, `town::minds` (`FEATURES` = 39) | the frame that prompted it; how it presses on each of the five drives; how hard each drive presses now and the person's own weight of each; whether it names the person or their own; which of the 8 intent kinds are options; the frame's verb; a seeded roll; with feelings on, valence, arousal, control and the two strongest of 16 channels | one intent of 8 kinds (tell, warn, avoid, ask, post, request, offer, nothing), chosen by the rules; the network adds at most 20 points to each option |
| Whether and how to answer a line | `town::reply::respond`, `Minds::speak_score` (12 inputs) | the reader's analysis of the line (readings with confidence, unknown words, missing and unsupported parts, an unresolved reference); the asker; the rules' willingness; familiarity, liking and trust in the asker; suspicion (0 to 100); whether the line was addressed, a greeting, a question, a request or offer; arousal; hunger; open price quotes; whether the answerer keeps a shop the asker stands in | a speech plan (act and content, certainty, register), an optional deed (sell, lend, promise, support, leave) and a delay in game seconds; or silence. The network shifts willingness and delay |
| Starting a line | `town::motive`, the heads of `mind::heads` (18 inputs, 5 heads) | candidates by motive (shortage, hunger, a need heard, a question, a greeting), each with kind, urgency, relevance and cost; liking, familiarity, trust and the competence believed of the target; whether the target is free and near; hunger and fatigue; valence; silence since the last line; cooldown | a candidate, its topic and listener, a hold of at most a minute, or silence (heads: motive, topic, recipient, floor, inhibit) |
| What follows from an event | `overmind::rules` | the event as a frame, the people it touches, the society's state | a list of up to 12 operations of 15 kinds (say, tell, believe, relate, tense, rumour, remember, end, give, pay, use, practise, wound, take, store) |

What none of them is given: the memories recalled for the moment, other than through the frame that prompted the weighing; the open promises and pledges; the parts of a relation beyond liking, familiarity and trust; the person's feelings, except one valence and two channels.

### 13.2 Every input and output, with its place (packet 1S1)

Paths are under `crates/`; `Type::fn` is the function in its `impl`, and a bare name is a free function. Each place was checked on 2026-12-15 to exist under that name. Names are the present ones: the weighing and the reply take claims (`*_claim`), and the old frame functions are kept only for the tests. "in" lists what a decision is given; "out" what it returns or changes.

**Weighing** (`town/src/lib.rs:Life::weigh_claim`, which calls `Minds::weigh`; called from `board.rs:Life::sightings`, `board.rs:Life::readers`, `talk.rs:Life::tell_claim`, `conversation.rs:Life::group_turn` and `happen.rs:Life::attacked`)

| | Input or output | Place |
|---|---|---|
| in | the frame (claim) that prompted it | `lib.rs:Life::weigh_claim` |
| in | press: how the frame bears on each of the five drives | `weigh.rs:press_claim` |
| in | pressure: how hard each drive presses now | `snapshot.rs:Life::snap` (`Snapshot.pressure`); `drive.rs:pressure` when no snapshot is taken |
| in | the person's weights and bias | `drive.rs:Vector`, held in `lib.rs:Life` (`vectors`) |
| in | the options: the intent kinds that fit, `Nothing` always | `weigh.rs:Scene::options_claim`, over the postings of `lib.rs:Life::on_board` |
| in | the frame names the person or their own | `know/src/rules.rs:Minds::concerns` |
| in | the seeded roll | `kernel/src/rng.rs:draw`, in `lib.rs:Life::weigh_claim` |
| in | feelings, when the affect model is on: valence, arousal, control, two strongest channels | `overmind/src/society.rs:Society::affect_of`, then `minds.rs:feel_features`, set by `minds.rs:Minds::set_feel` |
| in | the 39 network inputs | `minds.rs:features_with` (`FEATURES` = 39) |
| out | the rule score of each option, and the drive that gave most of it | `intent.rs:Rules::score` |
| out | the chosen intents: at most two, or three when about the person; score 0 to 100; drive | `intent.rs:Rules::choose` (`Will`); selected in `minds.rs:select` |
| out | the network's points on each score | `minds.rs:Minds::weigh` (capped by `net_max`) |
| out | the decision id, for its later outcome | `minds.rs:Minds::weigh` (`Option<u64>`) |
| out | each intent started, with its cause | `lib.rs:Life::start` |
| out | the record of the weighing | `record.rs:ChoiceRecord` (when recording) |

**Reply** (`speech.rs:Chat::engage`, called from `Chat::route`; the answer is `reply.rs:respond`, and silence is `None`)

| | Input or output | Place |
|---|---|---|
| in | the line as read: readings, unknown words, missing and unsupported parts, an ambiguous reference | `lingua/src/english/mod.rs:Engine::analyze` (`analyze.rs:analyze`); passed in by `Chat::route` |
| in | the asker, and whether the line is addressed to me | `speech.rs:Utter` (`speaker`, `to`), read in `Chat::engage` |
| in | the conversation the line is in, and its asker as owner | `know/src/context.rs:Context` (`owner`), built in `Chat::engage` |
| in | the rules' willingness (60 when the affect model is off) | `reply.rs:willing`, from `overmind/src/society.rs:Society::willing_to_talk` and `affect.rs:Affect::willing_to_talk` |
| in | willingness toward the asker: the relation's shift | `reply.rs:willing_toward`, `reply.rs:relation_shift`, over `Society::relation_view` |
| in | liking, familiarity and trust of the asker | `know/src/lib.rs:Minds::relation` (in `Chat::engage`, `reply.rs:register_for`, `reply.rs:respond_one`) |
| in | respect, obligation and reliability of the asker | `overmind/src/affect.rs:AffectStore::view` (affect on); read only into the context record, `context.rs:Input::of_ground`; no decision reads them |
| in | suspicion of the asker | `motive.rs:Motives::suspicion`, as `reply.rs:Trade.suspicion` |
| in | the prices open between them, and the quote of the talk | `Chat` (`convs`, `open`, `quote`), as `reply.rs:Trade.open` and `speech.rs:Ground.quote` |
| in | the asker stands in the listener's own shop | `reply.rs:workplace` over `handle.rs:Stand`, in `respond_one` |
| in | a grudge and heat | `reply.rs:stance` (resentment, hostility, suspicion; anger, fear) |
| in | work pressing: pledged to a project | `reply.rs:pledged` |
| in | the kind of line: greeting, question, request, other | `Chat::engage`, from `Reading.utt.act`, as `minds.rs:LineKind` |
| in | arousal | `Chat::engage`, from `Society::affect_of` |
| in | hunger | `Chat::engage`, from `living.rs:Living::hunger` |
| in | silence since the last turn with this person | `Chat::engage` (`since`) |
| in | the network's willingness points and delay | `minds.rs:Minds::speak_decision` (`speak_input`, 12 inputs), giving `Speak` |
| in | the world as it stands: sim, society, living, projects, stands | `speech.rs:Ground` |
| in | the time | the `now` argument of `Chat::engage` and `reply.rs:respond` |
| out | silence | `reply.rs:respond` returns `None` |
| out | the plans (act, content, certainty, register), up to three | `lingua/src/english/mod.rs:SpeechPlan`, built in `reply.rs:respond_one`, `reply.rs:react`, `reply.rs:welcome`, `reply.rs:forgive`, `reply.rs:how_i_am` and the other plan builders |
| out | the plan that carries the reply | `reply.rs:Turn.main` |
| out | the deed: sell, lend, promise, support, leave | `reply.rs:Deed`, carried out by `Chat::apply`, called from `Chat::speak` |
| out | the latency in game seconds, and whether to cut in | `reply.rs:Turn.latency`, `reply.rs:pace` (`Pace.delay`, `Pace.cut_in`), `Speak.delay_secs` in `Chat::engage` |
| out | the answer of each plan, as an MCL operation | `answer.rs:Said::of` |
| out | the context's fingerprint and the record of the turn | `reply.rs:respond` (`Turn.print`, `context.rs:decide`); `said_record.rs:SaidRecord` |

**Self-started line** (`motive.rs:Life::resident_turn`; candidates from `Life::candidates`; heads from `minds.rs:Minds::head_scores`)

| | Input or output | Place |
|---|---|---|
| in | the resident's picture: tension, pressure, hunger, affect, asleep, busy, working | `snapshot.rs:Life::snap` |
| in | who stands near, and where | `handle.rs:Stand`; `motive.rs:Grid::build`, `motive.rs:within`, `motive.rs:tile_gap` |
| in | a believed shortage at the workplace, from what the resident has seen | `motive.rs:perceive`, `motive.rs:Stock::count`, `motive.rs:shortages`; a candidate in `Life::candidates` (`Motive::Shortage`) |
| in | hunger | `Life::candidates` (`Motive::Hunger`), from `living.rs:Living::hunger` |
| in | a need heard from someone the resident likes | `motive.rs:Life::learn_heard`, `motive.rs:Motives::note_heard` (`Motive::HeardNeed`) |
| in | a question or line heard and understood | `Motive::Question`, set by the chat's reply path |
| in | a greeting not yet given today | `motive.rs:Motives::may_greet`, `motive.rs:Motives::greeted_yesterday` |
| in | liking, familiarity and trust of the target | `know/src/lib.rs:Minds::relation`; trust in stock reports `Minds::trust`; in `Life::features` |
| in | competence believed of the target | `motive.rs:believed`; in `Life::features` |
| in | availability of the target: awake, not on an errand | `lib.rs:asleep` and the sim's errand; in `Life::features` |
| in | nearness of the target | `motive.rs:within`, `motive.rs:tile_gap`; in `Life::features` |
| in | silence since the last line; hours awake; valence | `motive.rs:Motives` (`last_said`) as `ScoreState.silent_for`; `now.hour()` and `affect.rs:Affect.valence`, in `Life::features` |
| in | cooldown left and repeats | `motive.rs:cooldown_of`, `motive.rs:Motives::repeat_state`, `ScoreState.since_motive` |
| in | urgency, relevance and expected cost of each candidate | `motive.rs:Life::candidates`, `motive.rs:Life::murmur_candidates`, `motive.rs:Life::volunteer_candidates` |
| in | the rules' score of each candidate | `motive.rs:score` |
| in | the 18 head inputs, in the registry's order | `mind/src/heads.rs:REGISTRY`, filled by `motive.rs:Life::features` |
| out | one candidate: kind, target, motive, plan, message, intent | `motive.rs:Candidate` |
| out | the five head scores: speech motive, topic, recipient, floor, inhibit | `minds.rs:Minds::head_scores`; `mind/src/heads.rs:Head`, `mind/src/heads.rs:scores` |
| out | the chosen candidate | `motive.rs:chosen`, `motive.rs:scores_order` |
| out | silence, or a hold | silence: `CandKind::Wait` in `motive.rs:Life::resident_turn`; a hold: `scheduler.rs:Scheduler::propose` |
| out | the line admitted: its claim and certainty | `admit.rs:admit`, `admit.rs:held_certainty` |
| out | the words | `speech.rs:Chat::words`, `speech.rs:Chat::vary`, `answer.rs:Said::of`; sent by `lib.rs:Life::say` from `motive.rs:Life::say_candidate` |
| out | the motive recorded with the line | `speech.rs:Chat::set_next_motive`, `motive.rs:Motives::said` |

**The rules** (`overmind/src/rules.rs:Rules::decide`, the `Policy` trait of `overmind/src/lib.rs:Policy::decide`; `Policy::react` uses `rules.rs:aftermath`)

| | Input or output | Place |
|---|---|---|
| in | the mind's own sheet, temperament, tension and mood | `society.rs:Situation` (`sheet`, `temperament`, `tension`, `mood`), built by `society.rs:Society::situation` and `Society::situation_of` |
| in | how I stand toward the speaker; whether we have met; the town's view of the speaker | `society.rs:Situation` (`toward`, `met`, `view`) |
| in | the move, its reading, its weight and its outcome | `society.rs:Situation` (`mv`, `reading`, `weight`, `outcome`) |
| in | the person the move is about, and the beliefs that bear on it | `society.rs:Situation` (`about`, `bears`) |
| in | earshot, overhearing and what of the topic was heard | `society.rs:Situation` (`earshot`, `overheard`, `heard`) |
| in | the place and the day; the deal, the speaker's stock, wants, purse and rank; whether the speaker kept me waiting | `society.rs:Situation` (`place`, `today`, `deal`, `stock`, `wants`, `purse`, `rank`, kept waiting) |
| out | a list of operations, of the fifteen kinds | `op.rs:Op`, from `rules.rs:Rules::decide`; applied by `apply.rs:apply` |

**Rule-scored decisions outside the minds.** Checked for 1S1: `weigh_taker` and `weigh_pledge` are town rules, not minds. They use no `Will` and no heads, so they are not in the table of 13.1 as decisions of a mind; they are listed here so that the inputs and outputs are placed.

| Decision | Input or output | Place |
|---|---|---|
| whether the one asked takes a taker's offer (`request.rs:Life::weigh_taker`, used by `Life::answer`) | in: trust and liking of the taker (`know/src/lib.rs:Minds::relation`), a lie by the taker (`Minds::beliefs`), the weapon held (`cx.soc.goods`), Body (`cx.soc.people`), health (`cx.soc.health`), standing (`cx.soc.standing_of`), a seeded draw (`kernel/src/rng.rs:draw_below`). out: a score, or none for a refusal; `Life::answer` returns Decline, Agree or a counter | `request.rs:Life::weigh_taker`, `request.rs:Life::answer` |
| whether a worker pledges to a project (`project.rs:weigh_pledge`, used by `Projects::work`) | in: walks, hunger, strain, a tool in hand, a gap in the tools, busy, a jitter, liking of the proposer and of the pledged workers, the shared need, the culture's lean (`project.rs:Lean`, built in `Projects::work`). out: a score; a large negative value is a refusal | `project.rs:weigh_pledge`, `project.rs:Projects::work` |

## 14. People need not think all the time

**Wanted.** Levels of cognitive detail by distance from the player: in a talk 5 to 10 times a second; near the player 2 to 5; the rest of the town once or twice a second or less; far places by events only. An important event wakes anyone at once. History stays continuous.

**Exists: missing as levels.** Time is driven by events and people act on their own schedules; a town runs without a window. There is no thinking rate that depends on distance from the player.

## 15. Learning

**Wanted.** Reinforcement learning with many agents, over many runs of the same town. A reward per person (health, safety, needs met, goals reached, relations, less the cost of acting) with weights from character; a reward for the town (food, economic stability, safety, well-being, quality of information). Not the town's reward alone, or people become one collective without interests of their own: the conflict between the one and the many must stay.

**Exists: missing.** There is no reward function and no training outside play. What exists is the small correction in play (section 13) and the chronicle, written always, as the data to learn from (decision 33). The world is sealed: learning uses only what happened in the simulation (decision 26).

**The two rewards (specified for 7S2 and 7S3, packet 1S3).** A person's reward per day, in thousandths: health, safety (100 minus anxiety), needs met (mean of the eight), goals reached (intents carried out over intents formed), relations (mean liking and trust of those near), less the cost of acting (lines and errands); each term weighted by the person's traits (sociability weighs relations, ambition goals, neuroticism safety). The town's reward per day: food security, economic stability, felt safety, cohesion, and quality of information (the share of beliefs about the town's state that match the truth). Both are written to the chronicle each morning. *As built for 7S3 (2026-12-16):* the town's well-being (6S3's fifth measure) stands in the cohesion slot until the town has a cohesion measure of its own; the weights 30, 20, 20, 15, 15 are first guesses, to be settled by 7S4; the information term counts only the measures the truth holds.

## 16. Experiments

The dialogue lab can compare selected deeds and their arguments, delivered meanings, both parties' holdings and changes in obligations. A deed selected by the reply engine is traced even if a later check suppresses it or no words are delivered. The trace is observational and does not enter the town hash.

| # | Experiment | What is measured | Tooling today |
|---|---|---|---|
| E01 | A town with no leader | self-organisation | partial: the office holder has no powers, so every run is in effect a town without a leader; no run compares the two |
| E02 | One leader | how well centralisation works | needs section 11 |
| E03 | A council | group decisions | missing |
| E04 | A highly neurotic leader | stability of decisions | needs section 11 |
| E05 | A rumour spreading | speed and distortion | partial: reports pass and are logged (`--speech-log`) |
| E06 | False information | ability to verify | partial: trust per domain, reports resolved against what is seen |
| E07 | Food shortage | economic adaptation | partial: the flour chain |
| E08 | Loss of an important person | social resilience | partial: `--without` removes goods (axe, spade, food, wood) at day 0, not a person |
| E09 | No communication | dependence on language | partial: two speech modes can be switched; none turns talk off |
| E10 | Limited memory | quality of decisions | missing: the capacities are constants (64 recent and 32 kept episodes, 128 states), with no switch to lower them |
| E11 | Different characters | variety of behaviour | built: `--swap-starts`, seeds |
| E12 | No player for 100 days | autonomy | built: `--days` |
| E13 | Change of leader | continuity | needs section 11 |
| E14 | A newcomer | integration | partial: the player is one |
| E15 | Two towns | relations between communities | missing: one town is the whole world |
| E16 | Network against rules | the real value of the Overmind | built: `--will rules`, `net`, `compare` |

E16 is the one to keep running. If the network does not improve behaviour, adaptation or speed over simpler means, the project must know why and where it is worth having.

**First measurement (packet 0S3, 2026-12-15).** "Turn it on and look" (section 18, step 1): 30 days, seeds 1 to 5, living world on, organic speech, 30 people, every combination of the will (rules, net, compare), feelings (off, on) and learning (off, bandit). The headless tool now prints what the decision heads counted (`minds decisions ... net-vs-rules ...`; read-only, not in the hash). Sums over the five seeds:

| Will | Feelings | Learning | Talks a day | Quarrels a day | Mood level | Loaves eaten | Lines said | Ledger balances | Speech decisions | Net's choice differs from the rules' |
|---|---|---|---|---|---|---|---|---|---|---|
| rules | off | off | 43.3 | 6.8 | 33.8 % | 652 | 67,857 | 5 of 5 | | |
| rules | on | off | 43.3 | 6.8 | 33.8 % | 652 | 67,855 | 5 of 5 | | |
| net | off | off | 43.9 | 6.8 | 33.8 % | 653 | 65,768 | 5 of 5 | 2,526,291 | 3,413 (1 per mille) |
| net | off | bandit | 43.7 | 6.9 | 33.8 % | 652 | 65,275 | 5 of 5 | 2,536,365 | 39,740 (15 per mille) |
| net | on | off | 44.1 | 7.0 | 33.8 % | 655 | 66,190 | 5 of 5 | 2,529,236 | 3,613 (1 per mille) |
| net | on | bandit | 43.9 | 6.9 | 33.7 % | 654 | 65,262 | 5 of 5 | 2,537,818 | 38,528 (15 per mille) |
| compare | off | off or bandit | 43.3 | 6.8 | 33.8 % | 652 | 67,857 | 5 of 5 | 2,543,621 | 7,252 (2 per mille) |
| compare | on | off or bandit | 43.3 | 6.8 | 33.8 % | 652 | 67,855 | 5 of 5 | 2,543,625 | 7,400 (2 per mille) |

What it shows. Nothing breaks: the town eats, trades and talks the same in every arm, and the ledger balances. The cost is that almost nothing changes either. Feelings on, with the rules deciding, change two lines in 68,000: the feelings model moves almost nothing that people do or say, which is the gap decision 41 names. The untrained network departs from the rules in 1 decision of 1,000; learning in play raises that to 15, and the net says about 3 percent fewer lines. Compare mode records what the net would prefer and changes nothing, so learning there has no effect. So turning both on (2S1) is safe, and by itself worth little: the work is in giving feelings a say (2S2 to 2S5, 4S8 to 4S10) and the network inputs worth reading (5S1 to 5S3).

**Baselines of the experiments the tools allow (packet 0S4, 2026-12-15).** Living world on, organic speech, 30 people.

| Experiment | Run | Result |
|---|---|---|
| E12, 100 days without a player | seeds 1 to 3 | runs to the end, the ledger balances; talks 38 to 55 a day, quarrels 7 to 9, mood level 31 to 40 percent. **Fault found:** bread stops. On seed 1, 134 loaves are baked by day 30 and 152 by day 40, then none: flour is milled 19 times in 40 days and never again, while grain grows from 330 to 906. Every seed ends with exactly 152 loaves eaten. Nobody complains or acts on hunger: the day's measures do not move |
| E07 and E08, goods removed at day 0 | `--without food`, `wood`, `axe,spade`, seeds 1 to 3, 30 days | food removed: 15 fewer loaves eaten; axe and spade removed: 20 fewer; wood removed: no difference in 30 days. Talk, quarrels and mood do not change in any arm. A shortage is not felt |
| E11, different characters | road scenario, 20 days, seeds 1 and 2, with and without `--swap-starts` | with culture off the swap does nothing (same run hash); with culture on the two localities differ (seed 1: trust +9, reciprocity +8, cooperation -7 between them) |
| E05, a rumour | | not measured: the speech log records lines heard, but no tool follows one report through its retellings; 0S4 leaves it to 5S8, where a fact may outlive its source |
| E01, no leader | | every run is one, since the office holder has no powers (section 16) |

The cause of the bread fault: the carpenter saws all wood into planks that nothing uses (402 planks by day 100 on seed 1, none used), so the oven has no wood, and wood comes in at 256 in the first 30 days and only 32 in the next 70. It and the unfelt shortage are packets 2S7 and 2S8 of the master plan.

**The town fed (packet 2S9, 2026-12-15).** The hunger of 2S8 had five causes beyond the arithmetic: everyone eats every day (a meal is due at hunger 25 and the day adds 25), so 30 people need 30 meals, not 15; the closed farm chest refused the harvest; stews did not stack and filled the counter; coins pooled at the inn's host and people were broke from day 9; the only axe wore out on day 34. Repaired: the cook fires the oven up to half the population a day, loaves and stews in turn, until the counter holds two days of meals; grain per person per month, with a third more for margin, sizes each farmer's yield and the first stock; people with coins to spare buy bread for home; the forester fells up to four trees a day while the town's wood is low; a worn axe is replaced by a recorded import. The coins: the inn keeps a till and shares the rest of each day's takings among everyone, which stands in for wages until there is one purse (3S10). Since the S lane (2026-12-15) the whole of the takings is paid out, not `takings / 29` rounded down: a day's takings under 29 coins used to stay with the host, who held 690 of 706 coins by day 60 so that the town starved at day 45 to 66 on four seeds of five (docs/measures/2S9.md, "Why it starves"); 100 days now leave 0 of 30 hungry on seeds 1 to 5. Seeds 1 to 5, 30 days: hungry on a median day 0 (was about 25 of 30); loaves eaten about 592 and stews about 310 (was 130 and 0); talks 46.6 a day, quarrels 7.2, mood 33.9 %, ledger 5 of 5.

## 17. The first prototype, wanted and present

| Parameter | Wanted | Present |
|---|---|---|
| Towns | 1 | 1 |
| Leaders | 1 | an office holder without powers |
| People | 32 | 16 in the game by default; up to 200 without a window; 32 in the setting (`--people 32`, seeds 1 to 5; [7S6](measures/7S6.md), test `setting::the_setting_of_seeds_one_to_five…`) |
| Families | 8 | 17 households on seed 1 with 32 people (13 to 18 on seeds 1 to 5): households of 1 to 4 drawn from the seed, 2.3 people on average, so 8 would need 4 each (7S6, section 1) |
| Trades | 10 | 11 trade words in use on seed 1 (11 to 13 on seeds 1 to 5) of the 16 codes (`world::social::TRADES`), one of them "newcomer" (7S6, section 1) |
| Buildings | 16 | 22 places people go inside on seed 1 with 32 people (26 places in all, 8 kinds; 18 to 23 inside on seeds 1 to 5) (7S6, section 1) |
| Basic resources | 12 | 12 by the count of 7S6: 7 goods (loaf, stew, grain, flour, seed, wood, plank), 4 tools (axe, saw, hammer, spade) and coins; 5 of the 7 goods are in stock at day 0 (7S6, section 1) |
| Kinds of feeling | 8 | 16, off; 3 parts of tension, on |
| Traits of character | 16 | 5 |
| Basic needs | 8 | 5 drives |
| Communicative intents | 32 | 16 speech acts (23 slots with the eight question words); the 100-day runs of seeds 1 to 5 use 8 kinds (greet, thank, assert, request, accept, refuse, clarify, exclaim); the 8 never used (farewell, apologize, questions, ask if, offer, promise, propose, warn) and why (7S6, section 3) |
| Physical actions | 32 | 14 named kinds: 8 kinds of intent and 6 deeds on objects; 15 overmind ops and 13 report acts exist besides; the 100-day runs use 4 intents, no deed and no op for a resident (7S6, section 4) |
| Episodic memory per person | 256 entries | 96: a recent ring of 64 and a kept store of 32 |
| Network | 1 shared | 1 shared layout, a state per person, off |
| Language | GoLingua | `lingua::english`, 115 concepts |
| Context notation | MCL | the frame, and a second flat form for typed English |
| A mode with no graphics | yes | yes |
| A deterministic seed | yes | yes |
| A register of events | yes | yes, the chronicle |
| Replay of a run | yes | yes, record and verify |

**One purse (packet 3S10, 2026-12-15).** With the living world on, coins live in the town's ledger (`town::ledger`) and nowhere else that is kept. `overmind` cannot see the ledger (the dependency runs from `town` to `overmind`), so `Holdings::coins` stays as a mirror that `apply`, the window and a few town rules move, and `Life::one_purse` turns each change of the mirror into ledger entries and writes the ledger's balance back. It is called at the start and end of every tick, morning, happening, say and request settling, and straight after the window's exchange, a request reward, the rescue fee, a trial shift's pay and a winter bed's payments. Wages, meals and sales in talk go through the ledger and reach the mirror the same way. Every change is one `Pay` between two people with its own reason (window, reward, fee, shift, bed); `one_purse` pairs exact amounts first, then the largest loss with the largest gain. The first settling adopts the holdings' coins into the ledger once (the player saw them, so they win over the ledger's starting sums); after that, coins that appear or vanish with no counterpart are a fault, written as `Mint` or `Sink` with the reasons `WHY_GAINED` and `WHY_LOST` so that a test can find them, and no caller does it. A trial shift's wage moves payer to hand in one step when the hour is done; the rent of a winter bed, which an agreement holds until the bell, is paid into and out of `Account::Pledged`. Who reads: every reader in the game takes the player's coins from `Life::coins(soc, person)` (the window, the book, the status, the probe, the hints, the journal); it reads the ledger when the living world is on and the holdings when it is off. Other items stay in `soc.goods`; moving them to the living world's things is a later packet. With `--living off` there is no ledger and the holdings are the one purse. Saves are headless replays (`app-headless/src/save.rs`), so a save rebuilds the purse from the start and no old save needs a migration; the living bytes carry version 3 (the adoption flag and the settled counts) and still decode versions 1 and 2, which adopt on first use, only because a test keeps that path honest. The sum of all coins equals what was minted (opening sums included) less what was destroyed, checked every day over 30 days on five seeds, and a window purchase, a request reward, a trial shift and a winter bed through a real game write no unmatched entry.

Scheduled deeds with a world event ID pass it through Know's witness result. Town records that occurrence once per participant or observer. The participant gets the deed's meaning and the observer gets the detail they could see. Retelling still changes a belief through Know's evidence rules and does not add a direct occurrence to the hearer's episodic memory.

## 18. What to do first


In this order, each one measurable by the probe or a run without a window:

1. **Turn it on and look.** Run the town with the network, feelings and learning on, beside the rules (E16), for 30 days on five seeds. Report where they differ and whether the town still works. Nothing is built before this is known.
2. **One notation.** The reader of typed English produces frames; memory, decision and the writer of English use the same frames.
3. **Feelings in speech.** Content first (reveal, refuse, lie, approach), then form.
4. **The network decides**, to the extent the owner sets (question a).
5. **A leader with powers** and their own, possibly wrong, picture of the town; then E02, E04 and E13.
6. **Training** with the two rewards, inside the sealed world.

## 19. Coherence: what a resident says and writes (contract, 2026-12-23)

The owner's measure of the town's speech (decision 390). Whatever a resident says or writes agrees with four things: who they are (character and present state), what they remember, how they stand to the world (bonds, duties, what they know and from whom) and the world itself. Lingua is the model that lets all of it be asked about, told and referred to in a talk; it carries meaning and supplies none (rule 6). The contract holds for a talk with the visitor and for talk between residents alike.

**What there is to speak from.** Eight sources. A line that rests on none of them is a defect.

| # | Source | Holds | In the code | Asked as |
|---|---|---|---|---|
| S1 | Self | name, age, trade, home, kin, traits, body, feelings, likes, skills | `world::Person`, `answers/selfmodel.rs`, `overmind::affect`, `living` | "Are you hungry?", "What do you like?" |
| S2 | Own past | what it did, got, saw and heard, with day, hour and place | `town::memory` (`Mem`), `know::episode` | "What did you do yesterday?", "Have you ever been attacked?" |
| S3 | Talks | what was said, asked and promised in this talk and in earlier ones, and how they ended | the focus, `episodes.rs`, `player_facts.rs`, memory kinds `Talk` and `Move` | "What did I ask you?", "What did we talk about yesterday?" |
| S4 | Others, as believed | claims about people and the town, with confidence, evidence and teller | `know::Held` | "Where does Malin live?", "What did Elna tell you about me?" |
| S5 | Bonds | familiarity, liking and trust toward each person; debts, promises, duties | `world::social::Relation`, `norms.rs`, `commitment.rs`, the ledger | "Do you like me?", "Who owes you money?" |
| S6 | The world at hand | where it stands, who is near, stock and prices of its workplace, hour, weather, the board | `Ground`, `answers/townmodel.rs` | "What do you sell?", "What does the board say?" |
| S7 | The wider world | beliefs of the canon, tales, forebears | `world::canon`, `lore_seed.rs` | "Who is the king?", "Tell me a legend." |
| S8 | Intentions | needs, wants, plans, routine, requests posted or taken, the reasons of decisions | `motive`, `intent.rs`, `answers/plans.rs`, memory kind `Decision` | "What will you do tomorrow?", "Why did you refuse?" |

**The rules.** Each is checked in the chat lab, and the trace (`/why`) must show the step that decided.

| # | Rule | Check |
|---|---|---|
| C1 | **Grounded.** Every stated part rests on one source and names it as its basis (decision 278). Nothing is taken from the true state of the world that the resident could not know (decision 56). | No part without a basis; a fact the resident does not hold is never said. |
| C2 | **Reach.** What a resident holds and may tell can be asked for and is said: whether, who, what, where, when, why, how much, how often; of now, of before and of what is to come, where the source has it. "I don't know" is said only when no source answers. | Questions made from the resident's own records, one for each role; the reply holds the value. |
| C3 | **Four ways of not answering, never mixed.** Not known (it names what is not known); not told (a refusal with its reason, kept); a word not understood (it asks about the word); a line not followed (it asks back toward the nearest intent). A bare "I see." answers only a statement that changes nothing for the listener: never a question, a request, an offer, a threat, an accusation or news of someone it knows. | Each non-answer has its cause in the trace, and the wording is that cause's. |
| C4 | **Constant.** The same question gets the same fact in other words, on another day and from another asker, unless the source changed; then the change is said. No two lines of one resident contradict. | One fact asked three ways and a day later; a talk scanned for a fact said and denied. |
| C5 | **Kept.** A line that is understood changes what the listener holds: a fact told is held with its teller, a promise becomes a duty, an insult, a threat, a gift, help and a lie found out move the bond and the feeling, and the memory keeps the line. A later talk shows it. | Told, then asked; done, then the bond, the greeting and the willingness of the next day. |
| C6 | **As sure as it is.** Seen, told by a named person, "they say", a legend, a guess: the wording follows the confidence and the evidence, and a retelling keeps its teller and wears by rule. | One fact held five ways gives five wordings. |
| C7 | **Telling is a decision.** What is kept back (its own wrong, another's debt, kin, a confidence) is decided by trust, character and the matter, and is said as a refusal (C3). A lie is a decision with a motive, recorded as the basis; it is never an accident of wording. | Where the rule of telling says no, the reply is a refusal, never "I don't know". |
| C8 | **Character and state shape how, never what.** Temperament, character, feeling, hunger, the hour, attention and the bond decide whether it answers, how long, how warmly, how much it adds, and whether it asks back or gossips. They change no fact. The state can be asked about and is told truly. | Two residents of opposite traits and the same question: the same fact, another line. |
| C9 | **On the question.** The role asked is the role answered (decision 70), of the person and the time asked. A reference word (it, that, there, she, "your notice") means the thing in focus; when two fit, the resident asks which. | The asked role of the question against the message of the reply. |
| C10 | **One meaning, any channel.** A spoken line and a written notice are two forms of one message. A notice (MISSING, LOOKING FOR WORK, WANTED, FOR SALE, WARNING) comes from an intention of its author (S8), is worded by the language in the form of a notice, and its reader holds it as read, from that author; a talk may refer to it. | Later: a notice and its author's answer about it carry the same message. |
| C11 | **The language carries everything and decides nothing.** For every kind of content of S1 to S8 there is a reading (line to message) and a wording (message to line). A kind with neither is a gap of the language and is listed; it is not patched in the answer code. A reading adds nothing that was not said, and a wording drops no role and no doubt. | The concepts the stores can hold against the constructions that read and say them. |

**One path.** Every reply goes the same way, and each step leaves its mark in the trace: read the line (`speech/interpret`: the message, its references bound), ask the sources in a fixed order (`answers/query.rs`), decide what may be told (`query/held.rs`, `answers/people.rs`), choose (an answer, a refusal, a not-known or a question back, and what to add), set the manner from character and state, word it, and keep it on both sides (`memory`, `episodes.rs`, `player_facts.rs`, `hear.rs`). An answer that skips a step, as an arm of `reply/respond` that matches a concept by name and never asks the stores does, is a defect of this contract.

**Mechanisms (decisions 391 to 398 and 407 to 409; written 2026-12-23 and 2026-12-24).**

| Rule | Mechanism | Where |
|---|---|---|
| C5 | An affront or a kindness is recognised from the message, moves feeling and bond by one table, and an insult or a threat becomes an own belief | `town/src/slight.rs` |
| C5, C7 | A threat ends the talk and turns the resident away for a day or until an apology; a grudge greets "You again." | `turns.rs` (`shun`), `reply/mood.rs` (`cold_toward`) |
| C3 | Four non-answers with their own constructors and basis marks; the kind of each reply | `answers/nonanswer.rs`, `trace.rs` (`reply_kind`) |
| C8 | Bearing from character and bond; the short answer of one who says little | `idiolect.rs`, `speech/short.rs` |
| C1, C2, C7 | Held states of third persons answer present questions; an own wrong is admitted or refused | `answers/query/held.rs` |
| C4 | One store for the visitor's name and what they told of their own | `player_facts.rs` |
| C2, C6 | Tales and a life story in the canon, told in parts | `world/src/canon.rs`, `answers/canon.rs`, `answers/telling.rs` |
| C5 | A first-hand claim is told to another resident as a spoken line | `motive/news.rs` |
| C1, C2 | An unmet need of a good is the work a resident has for a visitor, said with what it would pay (decision 407) | `answers/news/need.rs` |
| C1, C8 | An invitation or a proposal is decided from the routine and refused with its reason | `answers/company.rs` |
| C2, C10 | Questions about the board and its notices are answered from the request book | `answers/posted.rs`, `answers/takeup.rs` |
| C1 | Kin, faith, ties and the resident's own life are asked of its own stores | `answers/selfmodel/` (`ties.rs`, `faith.rs`, `asked_life.rs`) |
| C9 | A hook takes only its own line (decision 408); the question before is carried by a short line, a new topic or a correction (decision 409, being built) | `know/src/context/amend.rs`, `speech/interpret/further.rs` |

**State (2026-12-24, after the repair iteration).** Measured in the chat lab on a release engine of the tree frozen at 08:42: profile `full`, seed 1; the same scripts as before the wave plus 475 lines of new thread sets, graded by the coordinator. The game itself was driven through its probe: eight sessions on a build older than the repairs, two on the committed tree. Tests of the frozen tree: lingua 1,427 passed and 1 failed, town 1,860 and 4, the game 709 and 2, the lab 348 and 9; what the last repair round left red is listed in LOG (2026-12-24).

| Measure | Before the wave | First end round | Now |
|---|---|---|---|
| Of 97 everyday lines, the shopkeeper's reply graded good or usable | 46 | 65 | 89 |
| 391 lines of the thread sets x1 to x4 (talk between lines, trades, feelings, requests) | not measured | 202 on the second repair engine | 336 |
| 84 lines of the set x5 (follow-ups, corrections, short lines, numbers) | not measured | 55 at its first run | 77 |
| 84 lines of talk with the host, smith, warden and acolyte about their trade | not measured | 23 | 48 |
| One example of each of 1,127 constructions: bare not-known, "I see." or a question back | 328 | 320 | 266 |
| Ten control lines, a cold curt shopkeeper against a warm talkative one: lines that differ | 0 | 9 | not measured again |
| The suite `docs/dialogs/coherence.txt`: expectations met | no suite | 22 of 25 | 98 of 98 |

| Source or rule | Holds | Broken |
|---|---|---|
| S1 self | trade, home, kin, likes, hunger; born where, years in town and at work; a life in parts; "I don't pray." | "What was your worst day?" is not known |
| S2 own past | yesterday's work and talks; "Did I threaten you?"; a day with nothing to tell is "Nothing much." | |
| S3 talks | the name by either question; what was told is said back ("You like fish."); "What did we talk about yesterday?"; on the second day of the game "Good to see you again, Paul." | |
| S4 others | a neighbour's home, trade and wares from what is held, with its doubt; a theft told of a third person is met with "May I ask who told you that?" | "Have you ever lived at the forge?" is confirmed |
| S5 bonds | an insult gets "No." and the resident turns away; an apology ends it, said to them or aloud to nobody; "Are you angry with me?" from the feeling | the apology aloud gets no spoken answer |
| S6 at hand | who leads, the smith, the inn, a drink; houses, shops and people counted; the notice on the board with its author, backers and pay | "Do you sell quuxes?" is "I don't have quuxes."; "Who runs this town?" is not known though "Who is the mayor?" is answered |
| S7 wider world | a tale in parts, each resident with its own share and ending | the canon holds nothing of the shrine's god |
| S8 intentions | tomorrow's work; an unmet need is the work a resident has for a visitor, with its pay; an offer to do the board's deed is sent to its author | the pay of a typed job is not followed to its end in the game |
| C3 | "Did you insult Wiric?" is "I won't say."; a debt is refused to a stranger; a not-known keeps the question asked ("I do not know who the miller is.") | |
| C8 | the short answer and the bearing are heard; the wording audit of 618 distinct replies is applied but for contractions (decision 410) | "Who was hurt?" is "I don't know what was hurt." |
| C10 | requests and notices have authors and come from the simulation | no resident goes to the board to write |
| C11 | the general clause reads statements, questions, degree, complement clauses and joined clauses by valency | about thirty tests of a word left in the general clause's code; 31 examples of the constructions not read |

**The game and the lab.** Every number above is the lab's. The lab fixes what the game does not: the addressee of every line, distance and hearing, movement, the running clock, which names the player has learnt, attention, the visitor's goods and the typed-trade route. Found by driving the game: no resident knew the mayor on the first day, an apology said to nobody never reached the one who had turned away, the notice about the boar could be quoted and not talked about, a purchase stated in one sentence was only quoted a price; the first three are repaired, the fourth is open (its test is ignored with the cause). Replayed in the game on the committed tree: the mayor is known on the first day; an apology in a talk is taken ("Never mind.") and the talk goes on; the notice is talked about ("Alta Garr posted a notice. Win Haskley pays. Kana Brantham pays.", "You should ask Alta Garr. The job pays 28 coins."). There "How much does the job pay?" gets "Which job do you mean?", where the lab names the pay. The game's typed path has pins of its own (`app-game/src/organic_tests.rs`), and the full gate compiles the game with its probe.

Not checked: the apology aloud in the game, the pay of a typed job in the game, lies, speed, other seeds line by line (bare replies on seeds 2, 3 and 7 were counted once: 16, 14 and 13 of 97 against 14 on seed 1), pictures.

## Remembering and telling a day (proposal, 2026-12-19)

A first capture hook can use a resident's own arrival. The simulation event supplies the actor, place and time, including when a batch is drained after the event. Give the memory a deterministic occurrence key from that event. Journal configuration cannot determine what a resident remembers. Do not equate arrival with completion of the planned activity. Treat arrivals as first-person memories until witness access has an explicit perception rule.

The first daily answer selects arrivals made by the respondent on the requested day. Resolve the day when the request is heard, so midnight does not move the lookup. It reveals public destinations only. Exclude synthetic placements and future plans. Order the selected events by their recorded time and say that evidence is unavailable when no eligible recollection remains. Interruptible delivery and returning to an earlier story event require their own tests.

A question about a recorded deed can likewise constrain its day. Bind a supported date in the question's own event at listening time. Read the day of the occurrence even if the listener learned about it later. Reuse the bound day when a story continues. An unsupported date needs clarification or an explicit unknown. Absence of an eligible claim supplies neither a report nor a denial that the event happened.

A delivered, truthful statement about going to work can give a subsequent location question a destination. Bind this evidence to the speaker and addressee, retain it for the next turn of that pair, and check that the destination still matches the respondent's workplace before answering. A different listener's line cannot supply this binding.

Verified controls cover an arrival with the journal off, duplicate observations, the retention bound, an unrelated speaker, private places and the midnight boundary. In a release replay the requested resident named two actual destinations from yesterday. The daily account uses only self-arrivals. Wider actions, witnessed stories and suspended narratives still need implementation.

## Actions, methods and evidence as a graph (proposal, 2026-12-19)

Use the same action types for describing events, asking about them and searching for a possible method. Keep the typed world operations as the authority that can change the simulation. The action graph describes what those operations require and produce, and which actions can be combined to meet a goal.

| Record | Content | Example |
|---|---|---|
| Action type | Stable concept and typed roles with required and optional slots | Sell has seller, buyer, goods, quantity and consideration. |
| Method | Required state, guards, resources, ordered or independent steps, time and effects | Sell one's own stock and sell a workplace lot share a purpose. They check different authority and settle to different accounts. |
| World fact | Entity identities, value, world tick or interval, source and current validity | Lot 17 contains two loaves and belongs to the inn. |
| Action occurrence | Bound roles, start and finish, attempt status, cited cause and actual effects | An offer expired, or a particular transfer completed. |
| Knowledge | Resident, proposition, source, confidence, scope, validity and audience limits | The farmer heard at noon that bread was for sale. |
| Goal or commitment | Desired state, actor, addressee, authorization, deadline and current status | The farmer wants to obtain an axe, or promised to return one tomorrow. |

Keep the distinction between an action type, a method and a specific occurrence. A graph may contain one method for direct use of a tool and several methods for acquiring it. An event planned or promised has no completed effects. A resident may know a common method without knowing that it is possible here and now. A commitment, a refusal, a failed attempt and a completed action each have their own status. Later evidence can invalidate an offer without erasing that the offer once existed.

### Inventory of existing sources and handlers

The following inventory assigns the present engine surfaces to graph families. A schedule or task title can represent an intention even when there is no corresponding public execution command. Some outcomes below are only observations and should be projected into evidence, with no executable method of their own.

| Family | Present engine surface | Roles, constraints or evidence to carry |
|---|---|---|
| Movement and routines | Paths and errands in Sim, a destination of place or person, sleep, home, work, meal, social time, errand and worship. Arrived, Departed and Shunned are happenings. | Actor, origin, destination, route, start and time limit, obstruction, arrival status. A schedule says what was intended. |
| Perception and reach | Looking and examining, sight and remembered observation, the stand and reach checks in Town. | Observer, object, location, distance, occlusion, reach, fields actually seen. Hearing of a thing does not give access to its container. |
| Object interaction | World capability actions Look, Fell, Pick, Open, Close, Sleep, Sit, Drink, Warm, Put and Take. Town's handle deeds Examine, Take, Put, Open, Close and Give. | Actor, object, current location, reach, ownership, access, duration, changed object state. Preserve observation-only results as such. |
| Inventory and equipment | World item operations Drop, Place, Give, Store, Equip, Use, Consume and Take. | Actor, lot, count, owner, holder, source and destination, container access, compatibility. Where an item is held and who owns it are distinct. |
| Gathering and production | Harvest, work and recipes in Town Living and Ledger, felling and food conversion. | Actor, inputs, tools, workplace, season or time, yield, consumed quantities, output. Project only effects reported by the handler. |
| Food, rest and care | Eat and consume, drinking and sleeping interactions, work or attention displaced by needs, gathering relief. | Actor, resource, amount, place, affected need, duration and evidence. A reported need is a motive and does not prove a meal or sleep. |
| Commerce and transfers | Personal sale, sale from a workplace, purchase views, explicit item gifts, ledger charge and counteroffer. | Distinct actor, buyer, seller, lot, price, permission, accounts, authorization, delivery and receipt. Quote, assent and transfer are separate records. |
| Loans, payments and obligations | Speech loan, promise and commitment paths, project tool loans and returns. | Lender, borrower, lot, original owner, expiry, return evidence, debt or obligation when actually created. |
| Physical work and public projects | Road projects and their proposal, pledge, refusal, work, stall, resumption, completion, abandonment and broken pledge records. | Sponsor, worker, project, section, tool, capacity, progress, compensation and blocker. A pledge alone is not progress. |
| Civic work and assignments | Leader errands Bring, Make, Repair, Find and Guard, publication and expiry, offer for a task, acceptance, counter, postponement, failure and completion. | Author, receiver, requested result, wage, eligibility, deadline and recorded outcome. Task titles remain distinct from proven production or delivery. |
| Speech and organization | Talk, ask, tell, warn, post, request, offer, promises and project support. Seek a person or the board where appropriate. | Speaker, addressee, performance conditions, graph of the message, delivered portion and hearers. Quoting an instruction does not execute it. |
| Avoidance, waiting and departure | Avoid intent, expired errands, silence or hold proposals, ending a conversation or departing a place. | Actor, avoided place or interlocutor, reason and expiry. Silence can be an outcome without a newly performed deed. |
| Incidents and automatic changes | Incident, Shock, Hit, Startle, Attacked, changes to Strain, Tidings and stores, day turnover, gathering Relief and Eased. | Affected people and places, event identity, ticks and supported causes. An incident need not be an action by a resident. |
| Belief, attention and relations | Overmind's proposal operations for Belief, Doubt, Remember, Relate, Feel and Intend, and the actual evidence and state updates. | Holder, proposition or relationship, source, modifier, certainty and admissibility. A proposed change is not a new world fact. |

Start with a checked inventory of the source variants and their projection into these families. Introduce a stable action ID only for a supported handler or an explicitly marked capability or proposal. Each method refers to a validator already responsible for the operation. Missing coverage remains visible in the registry. Aliases do not add handlers or permissions, and a relation in the concept dictionary does not establish an individual fact.

Keep the dependency direction. World and Sim retain their native IDs, operations and reasons. A domain adapter projects those values to action roles and evidence. The English adapter maps words to the same roles without reaching into the ledger or directly selecting an executor. Expose a named guard and its reasons from the authority that already checks it. Avoid copying a predicate into a language construction and a second copy into the planner. Begin with a projection of checked facts, then move repeated rules to shared data when a parity test covers the existing behavior.

Recipes are data. Each `recipe` line of `world/packs/core/game.txt` gives an activity, its inputs and outputs, an optional tool, minutes, wear and an oven flag. `worldgraph` generates them as one table in file order, and a recipe is identified by its activity, not by its output. The first four rows are the core inventory, Saw, Mill, Bake and Stew, at indexes 0 to 3; a saved make stores its index, so later pack text may only append. The cook tries the activities of the `cook` lines in their numbered order. Sawing turns two wood into three planks with a saw. Milling turns two grain into one flour. Baking uses one flour and one fuel wood at an oven to produce three loaves. Stew uses one grain and one wood for two portions. Read durations, wear and quantities from RecipeInfo and the existing guards at execution. The planner needs their links and checks, with no second source of recipe constants.

The Overmind operation records also cover saying, telling, believing, relation and tension changes, rumour strength, remembering, ending talk, giving, paying, using, practising, wounding, taking and storing. Map them by effect layer. A relation adjustment, for example, describes a change within a mind. It cannot authorize a trade. A wound recorded by the world may justify a belief or a request for help, with different roles and audiences on the subsequent speech event.

### What the deducer does

Use a bounded, typed rule interpreter over a read-only snapshot. Reuse MCL concept relationships and Know's evidence handling. Run finite candidate rules in a fixed order, with stable IDs for ties in presentation and no arbitrary resolution of a meaningful ambiguity. Every answer or plan includes the bindings and supporting facts, which guards were checked, and which are unknown or unsatisfied. Store time and source alongside the facts. Use separate indices for actions by resulting goal, occurrences by event identity and position, and claims by who knows them.

There are three distinct searches. An answer search fills a requested role from accessible facts and occurrences. A method search works backward from a desired effect, chooses possible methods, and expands unsatisfied prerequisites into a small graph in which alternative methods are choices and each method's requirements must all hold. A consequence search works forward from a validated hypothetical step and propagates only its declared effects. A suggestion may rank by effort, safety, urgency, reliability and the person's needs. Applying an effect always goes through the real executor. A possible outcome in a planning branch never becomes a memory.

Memoize a subgoal by its bound roles, resident, relevant state revision and time scope. Mark active subgoals so a rule that leads back to the same goal terminates. Limit depth, expanded states and alternative proofs by deterministic counts. An exhausted budget has its own result, distinct from a refuted query. The adapter can measure wall time without feeding it into the decision. Order rules and candidate IDs consistently for repeatable traces. Keep the highest ranked unresolved alternatives visible when the search cannot justify a unique answer. Test a cyclic route to obtaining an item and a stale proof after its owner or location changes.

For acquiring bread, possible methods include buying an authorized lot, receiving a gift, and baking with the available inputs and equipment. Buying expands into finding a willing seller with a usable lot, agreeing on that lot and its price, checking both parties and funds, and accepting while the offer and access are still valid. The transaction then transfers the goods and debits or credits the right accounts together. If the bread sold to another customer during the conversation, the offer becomes stale. A path through “Ask the host” can be proposed as a way to find out what is sold. It proves neither stock nor willingness. A third party's belief that the inn sells bread must keep its source and may be out of date.

Example checks should ask “Who can sell bread now?” with a farmer's surplus, an empty trader inventory and workplace stock the employee cannot access. Follow with “Who sold you bread yesterday?”, “Where did they sell it?” and “How would I get there?” Do not derive a past sale from a standing offer. A request to buy bread, a report of a purchase, and a direct authorized acceptance require different outcomes. Test plans after leaving a shop, expiration, an intervening sale, an unknown alias, and a correction of the place.

Deduction is open to missing evidence. “Unknown” and “known false” need different outcomes. Contradictions remain attributed, and a witnessed or authorized fact has a different basis from a profession, a schedule or a rumour. A public place the resident can name can be linked over several turns, while their knowledge of a private location does not authorize disclosure. Temporal succession is useful for sequencing and never establishes cause by itself. A reason answer cites an explicit guard failure, attributed motive or causal evidence. Tests cover ambiguous attachments, incompatible evidence and privacy across listeners.

Use the existing episode, event and retelling stores. Select from the speaker's accessible recollections by time, participation, evidence, emotional weight, intentions, trust, relevance and time available. Preserve source, uncertainty and event identity through retelling. Distinguish an observed act, a reported claim, a plan and a conjecture. A schedule alone cannot prove yesterday's activity.

Keep a bounded plan per conversation with a current event, delivered references, remaining events and suspended questions. A side question can temporarily change focus. Resume only if the thread is still available and the listener asks or the exchange permits it. On interruption, record only what each listener received. Recheck disclosure, memory and current needs before continuing. Hearing the same rumour twice through a loop adds no independent witness.

### Graph migration contract v1 (2026-12-20)

One listener selects one TurnReadings interpretation, including repair and profile checks. Observation cannot authorize action. Bind expectations to both participants and expire them before use. Frame predicates and outcomes are typed at ingestion. Only the engine can commit a matching authorized deed after checking current feasibility.

A speech deed consumes its source line for the actor and addressee, even on rejection or suppression. Replay reconstructs the receipt. Delivery of the resulting words is recorded separately and never retries a deed. A prompt has an immutable close deadline. An aside cannot renew it and only a matching topic or a direct answer settles the interrupted question.

For a sale the planner supplies the resident's decision and a comprehended acceptance or purchase request. Evaluate the trade frame against the live stock and buyer balance. Require the exact reciprocal goods and price transfers before asking the ledger to settle them atomically. Unknown or additional terms are not executable.

An unread work question can bind a WorldGraph activity at hearing. Its delayed answer uses that binding against the current world, without parsing the words again. A learned correction invalidates the old binding.

Implemented in part. Town uses the trade evaluator for a selected sale. The ledger can still refuse a sale after evaluation. Other deeds retain their individual engine checks. A receipt records suppression, rejection or application separately from understanding. It is kept in memory for the lifetime of the chat and reconstructed by deterministic replay. No pruning policy is implemented. A partially audible reply clears the silence prompt, fills no role and leaves one bounded return to the question; only an understood move can settle or retarget it. Topic changes defer a question once for at most five minutes.

### Graph migration v2 (2026-12-20)

Keep accusations as attributed claims. Neither a typical purse nor the item's value, surveillance or a suspicion establishes a theft. Bind an operation to the session, source utterance, actor and addressee. The current single deed per reply uses ordinal zero. The game adapter must report whether a queued gift moved before its receipt can say applied. Delivery is independent. A loan retains its owner and a gift cannot count as a second sale.

The partial-hearing regression checks the bounded return and its original topic, then checks that a clear answer settles it. A completed noun fragment can answer an open item question without authorizing a sale.

The ledger returns the delivered lot for gifts, including a split. Only a sale carries a payment entry, even when its agreed price is zero. A gift records only the movement.

A fragment can consume one unique compatible open role only after the rebound message validates and the listener can form a plan. Invalid fragments and ties leave all live questions available. Multiple asked roles require explicit resolution and cannot take the first matching value.

Headless checkpoint migration (2026-12-20). The input log replays once. New saves mark the engine as headless-3. A headless-2 save must match the reconstructed domain with its original vocabulary layout, or the full current digest for builds that already contained Steal. The old layout omits only the constant native Steal entry in both vocabulary lists. Learned entries, reports, operation keys and all other state remain checked. A changed history requires the matching engine and original save.

## Facts about a visitor (design, 2026-12-20)

A resident keeps what a visitor says of themselves as facts (`town::player_facts`), told first-hand, 70 per cent moved by trust. The kinds are name, trade, origin, need and promise, and since decision 307 arrival, state, purpose, kin, friend, age, skill and plan. A new name, trade, origin or age replaces the old one of the same kind; a state replaces the old state and lapses after a day; the other kinds add up.

What the resident does with a fact is decided by the engine from the world (FOUNDATION rule 6), in a fixed order, the first rule that holds:
- a name is answered "Nice to meet you", with the resident's own name when the visitor does not know it ("I am Bedre."); the same name told again is acknowledged ("I know you."); a different name is asked about ("Is your name Tomas?") and replaces the first;
- a trade names who in town has it or what the town lacks; an origin, whether the place is known; an arrival, where to sleep; hunger, the inn and the price of bread; tiredness, where to sleep; a purpose, the work, the bed or the person sought; a friend or kin, where that person is; a skill, a job that needs it; a plan, a farewell or a room;
- with nothing to say of it, the resident asks once a day for a fact it lacks ("Where are you from?", "What do you do?", "What are you looking for?", "How old are you?"); a question "why" cannot be built yet.

Asked "What is my name?", "What do I do?", "Where am I from?", "Why am I here?" or "How old am I?", the resident answers from the held fact or says it does not know; when someone else in the talk heard the fact, that one answers.

## The town before the game (measured 2026-12-24, decision 418)

The game's first day is to follow sixty days the town lived without the player (decision 418). Today the game starts on day 60 with a drawn past (`overmind::past`: feelings, debts and six old deeds for 16 people) and with homes, trades and lore dealt on the first morning. `scripts/town_life.py` lets the game's town live on the headless build and reports what its people did, learnt, said and kept; the lab's `/time +N HH:MM` puts a visitor's first line after N lived days.

**Measured**, three seeds, 16 people, 60 days, the headless build of 2026-12-24:

- **What happens.** 16 to 18 talks a day, 2 to 7 quarrels, a nameless incident (fright, insult or theft) on most days, and the boar, which is killed early, late or never. There is one trouble. An incident has a place and no doer, no one it is done to and no thing; a quarrel has two names and no cause. Nothing is born, dies, falls ill, marries, moves, changes trade, arrives or leaves; no season's work, feast, fire, theft with a thief, debt, promise, gift or help with work happens while the town runs.
- **What a mind takes in.** Eight kinds of fact (fields ruined, a feeling, an attack, a quarrel, a theft, a fright, a wish, an offer). 82 to 97 in a hundred come from the board, which prints the day's quarrels and incidents by itself and is read by everyone each morning; 1 to 4 in a hundred are told by a person. The same store keeper learnt 87 things in sixty days, each from the board.
- **What stays.** A person holds 110 to 150 beliefs from the second morning to the sixtieth, most of them dealt on the first. No count limits a mind; time does (`know::fading`): hearsay blurs from the fourth day and is dropped after twelve, what touches oneself or one's own after forty, what was seen or done stays. A town forgot 1,600 to 2,200 beliefs in sixty days.
- **What is said.** 40 to 44 lines a day in the whole town: greetings 38 to 44 in a hundred, the weather 18 to 23, stock ("I do not have flour.") 13 to 20, sleep 12 to 15, the boar at most 3. A town has 170 to 200 sentence patterns and hears most of them in its first ten days. Nobody speaks of another person.
- **Bonds.** A deed moved a bond 4 to 11 times in sixty days. A quarrel is felt as an insult by each of the two (`town::life_setup::feel_quarrel`) and nothing in a day raises liking: the store keeper's mean liking of the people she knows fell from +17 to -11, of her housemate from 40 to -86.
- **What a visitor meets.** The store keeper of seed 1, asked the 97 everyday lines on the first day and after sixty lived days: 56 replies are the same and about 10 carry something lived (where the boar attacked, that the village is not safe, the reward grown from 28 to 72 coins, a townswoman now known). The others differ in wording only, and colder ("I lost my brother in the war." gets "Too bad."). She still does not know where that townswoman lives.
- **Cost.** About five seconds a lived day on one thread, so sixty days take five minutes. The headless save is a replay, not a state: a lived town cannot be loaded yet.

**Missing, in this order:** events with a doer, one they are done to, a thing, a cause and a consequence in the world and in bonds; news that goes from mouth to mouth and not through the board, so that people know different things; a memory that keeps the weighty past longer than twelve days; then the start of the game from a lived town.

## The town that lives (design, 2026-12-24, decisions 422 to 433)

Goal: a resident says what it has lived, and the game starts in a town that has lived sixty days. Rules 1 to 5 are about the talk with the player, 6 to 11 about the town, 12 about the start.

1. **What a resident keeps to itself (422).** Three matters: *plain* (age, home, trade, years in the town, marriage, children, birthplace, likings, pastime), *feeling* (mood, fears, troubles), *people* (friends, dislikes, debts, trust). Plain matters are told to everyone, by a reserved resident in few words. The other two keep the gate of reserve, familiarity and trust. One function decides: `answers::me::Me::keeps`.
2. **Everybody knows everybody (423).** In a town of up to 40 people each resident knows of each other one their name, trade, workplace, home and household. How close they are is drawn from kinship, work and shared years. Someone who came this year is unknown until met.
3. **A line is weighed first (424).** "I did not know that." is said only when no belief, memory or notice covers the line. A part of the line that was left open ("around here") does not keep a belief from covering it. What is held beyond the line is added: "I know. It ruined the fields yesterday."
4. **What a word points at (425).** One order for a ware: the one with an open price, the last one named, the only one on the counter. With several and none named the resident gives their prices and does not ask which.
5. **A life of one's own (426).** Everybody has a pastime, from trade and character. The time of day is told as people tell it. A promise not to tell is kept: the claim is not passed on. "What do you mean by that?" gets who or what was meant.
6. **A deed has a doer (427).** `sim` says that something happened at a place and an hour. The town picks the deed, the doer, the one done to, the thing and the cause from what the minds and the ledger hold (hunger, an empty purse, a grudge, a broken tool), and carries it out: goods move, a bond changes, the one done to and the witnesses remember. A doer nobody saw stays unknown to all but the doer. An insult is drawn only when somebody else is awake indoors or within eight steps, so that the nearest place with two people at hand can have it (437).
7. **News goes by mouth (428).** A resident passes on what it did, saw or was told, up to five mouths; hearsay is said as hearsay. The board prints what somebody who knows of it reported, and requests, work and goods. A quarrel is not on the board. Two accounts are rivals, and the refuted one a lie of its teller, only where one deed can have been done once: not a lie, an insult, a threat, a broken promise, help or a gift met from two people on one day, and not two hunters of one beast (436). A line heard with words lost is asked about as heard ("Pardon?"), and a bystander keeps of it only who did what to whom, where and when (438).
8. **Residents speak of people and deeds (429).** Beside need, body and stock, a resident tells one it is not at odds with what it knows of a third person, and the other answers as it answers the player.
9. **A bond goes both ways (430).** An ordinary talk brings two people a little closer, once a day; so do a shared shift and a meal in company. Two who quarrelled make up when they meet calm again, sooner in one household.
10. **More than an inn (431).** Food is sold at the store and the stall too. Tools wear out and are bought from who makes them. A hunt takes evenings, each one surer than the last, and a wound puts it off.
11. **Memory by weight (432).** The weight of a claim (its gravity, its feeling, whether it touches oneself or one's own) sets how long it stays. What everybody sees daily of a townsman (home, trade) does not fade.
12. **The start (433).** A new game lets the town live sixty days in the quiet mode: people meet, act, pass news on and forget as in the game, and no sentence is worded. The player's first day is day 1. The calendar is set back so that the player still comes on Friday, the 5th of autumn (`--lived DAYS`, 60 in the full profile, 0 elsewhere). Every day shown is counted from there (`Sim::day_number`); a resident names a past day "yesterday", "three days ago" or "earlier", a coming one by its weekday, never by a number.

**Numbers** (one place in code for each row):

| What | Value |
|---|---|
| Familiarity of two townspeople, before kinship and work | 28 + 2 for each shared year, at most 50 |
| Calm talk, once a day for a pair | familiarity +1, liking +1; +2 when both are warm |
| Shift or meal together, once a day | familiarity +1, liking +1 |
| Making up, at a calm meeting | from the next day in one household or workplace, from the third day for others; gives back half of what the quarrel took |
| Weight under 20 (weather, stock) | forgotten after 4 days |
| Weight 20 to 39 (an insult, a quarrel, a feeling) | 12 days |
| Weight 40 to 69 (a theft, a loss, a debt) | 60 days, source kept |
| Weight 70 and more (an attack, a death) | kept |
| Touches oneself or one's own | weight +20 |
| Finding the beast on an evening | 1 in 4, 2 in 4, 3 in 4, then sure |

**How it is judged** (`scripts/town_check.py`: three seeds, sixty days, and the 97 everyday lines in the game's town):

| Measure | After the repairs of 2026-12-24 | Wanted |
|---|---|---|
| Residents who refuse a plain question | 0 of 16 | 0 |
| Empty replies in the 97 lines | 12 on the first day, 13 after sixty days | 10 or fewer |
| Replies that fit in the 97 lines | 84 on the first day, 80 after sixty days (1 and 4 not graded) | 75 or more |
| Replies that fit in 595 lines no repair was written for (64 talks, all sixteen residents, after sixty days) | 37 %; 21 % empty, 30 % not understood, 12 % wrong | not set |
| Incidents no deed came of | 0 on each seed | 0 |
| Lines a resident did not understand, among residents | 0.1 to 0.5 % | 1 % or fewer |
| Knowledge that came from a person | 59 to 81 % | 40 % or more |
| Lines about people and deeds | 41 to 48 % | 25 % or more |
| Change of the mean liking over 60 days (the whole town) | 3.1 to 4.8 points | within 5 |
| Sales by the one who sells most | 24 to 27 % | 60 % or less |
| Start of a new game | 4.2 s on the build of the first wave, not measured since | 10 s or less |

The 97 lines are the ones the repairs were made against, so they overstate the talk; the 595 new ones say what a player meets.

Open: three in ten new lines of a player are not understood; the residents of a lived town kill the boar before the player's first day, which leaves the first day without its work; a thief can be the recorded teller of their own theft; haggling changes nothing.

## Answers by rule (2026-12-25, decisions 458 to 460)

Of 595 fresh lines 124 got an answer that says nothing (87 questions, 54 of them about the resident) and 74 a wrong one. The answers were arms written for one sentence each; these are rules over the typed message. Written and read, not compiled and not tested.

- **Own deeds** (`answers/deeds.rs`). A question of a past deed done by the resident or to it, with nothing held that confirms it, is denied: "No.", or nobody in the asked role. Daily doings and states are not denied; "When did you ...?" stays unknown.
- **A wrong told** (`answers/statement/heeds.rs`). A word for it, then the question for the first part not told (who, what was taken, where, when); with all told a guard promises to see to it and anyone else names the guard. A guard is a trade the dictionary says eases the want of safety. A want told to one who sells the thing gets the offer; help held out is taken by one who needs it; a death or a loss gets sympathy.
- **An order** (`answers/restated.rs::order`). A ware asked of one whose trade sells it ("I'll have ...", "Can I get ...", "Give me ...") is the request to buy.
- **What a trade does** (`answers/selfmodel/by_trade.rs`). "What do you hunt / gather / make?" is answered from the relation of the world's files that bears the deed's name, for every trade.
- **How the two stand** (`answers/selfmodel/standing.rs`). Trust, liking and friendship with the asker or a named person, from the relation the town keeps; a stranger is told so.
- **A refusal says why** (`answers/own/refusal.rs::why_not`): a dislike, not knowing the asker, or no wish to talk of it. What one likes is told to anyone.
- **Days.** A day of a record is said by its distance ("three days ago") and the deed in the past.
- **Roles beside the ones a path needs** (`answers/extra.rs::core`). A path counts the roles that make the line what it is; with whom, with what, for whom, what for and why stand beside them unless one of them is asked.
- **The deed behind a feeling.** An answer about the bond adds the latest deed held between the two; "Who did you go with?" is answered from a held deed with its company (`selfmodel/fellows_held.rs`).
- **Statements** (decision 462, `answers/statement/mine.rs`). A wrong owned up to is called bad, and one who sells the thing asks to be paid; a hunt or a fight planned is warned of with what is posted; a way to be gone is agreed to; a harmless plan gets a wish of luck from one who likes the speaker. A line that filled an open part of the wrong told last (`Trade::filled`, set by `hear/fill.rs`) gets the question for the next part, and a witness named will be asked.
- **Silence** (decision 463). `reply/respond/manner.rs::silence_promised` promises or refuses; `speech/engage.rs::keep_secret` keeps the claim only after the promise; `motive/news.rs` (`news_sayable`, `fact_hushed`) holds it back from news, gossip and what is said of the visitor; `answers/hush.rs` hides it from every answer for one reply (`Trade::hushed`, a scoped switch like the one of `projection.rs`).
- **A confession** (decision 464, `deeds.rs::owned_up`). Felt once, before the claim is learnt, through `wrong_felt`.
- **Short moves and corrections** (decision 461). `speech/interpret/taken.rs` gives "Yes.", "No." and "All right." what they take up; `speech/aftermath.rs` lets a corrected request replace the newest quote of the pair; `hear/fill.rs` joins the parts of a wrong told over several lines into the one claim, under the certainty each line gives.
- **Personal properties** (decision 540). A yes-or-no question about a grounded person and a named quality keeps both through answer selection. A different person, an unrelated quality or a place alone cannot establish that property. Keep the polarity of a supported answer. Check an alternative source against the original question after it is restated.
- **What the world lacks.** No wage, no years at a trade, no aim in life beyond character, no taste in music, no former home: such questions keep the honest not-known until the world holds them.

## Natural talk (2026-12-25, decisions 488 to 494, 514 to 517)

A recent unnamed relative belongs to the directed pair that heard the description. An unambiguous pronoun in a direct assertion may use it for the answer. Keep the cue through brief asides, clear it at a clear topic change or after five minutes, and ask which relative when several fit. A reconstructed mention contributes conversation context without creating a named resident or a new witness. (Decision 547.)

The laboratory observes affect changes after a city event. It records the affected resident, the event, whether affect was enabled and the values before and after the appraisal. A later motive is recorded on its own evidence. The sequence alone cannot establish that the appraisal caused that decision.

**Recall evidence.** The laboratory distinguishes weighted recall, the scan of prior speech and story lookup. It records why a candidate entered or left the path and which source was used. For quoted speech, a person mentioned inside a line is distinct from its actual speaker. A hidden or unattributed record leaves only an abstract explanation. Dates remain unknown if the stored record supplies none.

A response to a disclosed feeling checks the person who has it and the scope where it was asserted. A clear negative state can receive sympathy. A clear positive state can receive a glad response if the cause is compatible. Mixed or unknown states leave the direction open. A reported or imagined feeling belongs to the event or person in its own scope. Sympathy for someone's experience gives no approval to a separate harmful deed.

A farewell closes the exchange when a complete reading addresses the listener with a departure. A farewell cited in a report, offered as a quotation or combined with a still unresolved request supplies no close. Declining a trade and saying goodbye are separate acts. A departure can end the conversation while a promise or other existing obligation remains in force.

A resident's answer about hunger or tiredness reads their present needs from the same state as the resident's choices. Hunger distinguishes a meal becoming due from a pressing shortage. Tiredness uses the stored accumulation of wakefulness and recovery. The resident's schedule establishes when their day ends. An unavailable need sample yields an unknown answer.

A story request for continuation resumes the active tale of this narrator and listener after an unrelated turn. A request for another tale selects another known story. A delivered, complete episode updates the tale's cursor. A missing episode remains open for later telling. An explicit request for news uses the news route. If there are no eligible episodes or tales, the narrator says so.

**Initiative evidence.** An observed opportunity can end in silence, a nominated choice that loses, a scheduled line or a line that reaches one or more listeners. Record where a choice entered the ranking, and whether an intended listener actually heard it. A clipped trace leaves some alternatives unknown. Compare repeated wording and repeated facts only when their respective identities were observed.

What a resident does between reading a line and wording its reply. Each part has its switch in `features::Organic`; the reading side is [lingua.md](lingua.md) 22.27.

- **Leaving** (`turns`, decision 488). One who is hungry, late or wanted at work says so once, with where it goes ("I am going to the inn."), and still gives a visitor up to four curt replies (`turns/pressed.rs`, `PRESSED_LINES`), then "Goodbye.". Only a grudge ends a talk in which something is open: a price named, terms, a question that waits, a wrong told today. Nobody takes leave to go where it stands. After it has gone it turns down one line ("Another time, perhaps.") and is then silent, but answers thanks and farewells; an apology or the telling of a wrong calls it back.
- **Manner on a budget** (`idiolect`). An opener ("Hm, ...") in at most one reply of three to one listener (`idiolect/budget.rs`), a stammer in about a third of the replies of one who is upset and never twice running, no part said twice in a turn, no part of the last reply said again beside something new (save the greeting that returns the greeting of this line) (`reply/compose.rs::settle_manner`). A sentence that says what a named person is keeps its verb.
- **One exit** (`reply/compose.rs`). A planned reply passes three steps: does it answer the question, may the resident add one thing, is a wrong met with more than "I see.".
- **The answer covers the question** (`basis`, decision 490, `reply/covering.rs`). Of a question the core roles that are filled (who, what, of what quality, to whom) are looked for in the answer: the same one with "I" and "you" swapped, a kind of it, or one of its class; a thing known to the two is not met by its bare kind ("those apples", "apples"). An answer that meets none, or of the same event leaves one out, gives way to the ladder. No event and no concept is named in the rule. Another person in the same role is an answer ("The baker sells bread."); advice, abilities and refusals are not checked; nor is a question about something that happens ("Is there any trouble?"), nor a place read as how one is; one named answers whether there is one, and a day may be told by its name. A question the job told is asked (where it begins, when, what it pays, how one gets it) takes that job, the matter of the talk, for its subject, so an answer from the offer is not checked against the words of the question, which need not name it. What the answer takes from what was told covers a question of whether it happened, by whatever names it is held.
- **Appraisal** (`appraise`, decision 491, `appraise.rs`). A line heard is weighed once: an affront or a kindness, a wrong told with who did it to whom and how grave, whether the hearer answers for such things by its trade, whether it is new, how far it interests. What a deed amounts to is data (`data/deeds.txt`, read by `wrongdoing.rs`): "I took two coins from the shop." is a theft for the bond, the reply and the memory alike.
- **One move of its own** (`initiative`, decision 492, `reply/own_move.rs`). After its answer a resident may add at most one thing, the first that gives: a question about the open part of a told deed, the visitor's question asked back, its tie to the one spoken of, something it holds on the matter, a need of its own when the talk is of work: once in a talk, and never beside a denial, a need or a job just told, or a price that waits. A question back is asked in the first talk of the two, and one that the visitor let pass is not followed by another. Questions come from the curious, the rest by `Bearing::adds`; the terse, the cold, the curt and one who must go add nothing.
- **Trade and life** (`worldgraph`). What a trade makes, uses and works on is read from the activities of the world's files, not from a table of who sells what (`answers/frames_q/own.rs`, `selfmodel/craft.rs::wares`); who buys is told from remembered sales only. `world::Bio` holds the years in the trade and the kin it was learnt from, drawn by genesis.
- **One order** (`orders`, decision 493, `sale_order.rs`, `speech/interpret/order.rs`). A pair has at most one order: the good, its measure, the count, the price and the stage (asked, quoted, countered, agreed, paid). "Deal.", "Here are the coins." and "Make it two." are read against it. A bare number after a price is a count when the stock allows it and it is no more than half of the price, or the price itself or more; else a bid; a line that names coins ("I will give you one coin.") is always a bid. A ware of its own trade that is out of stock is denied with what it makes beside it ("I don't have barrels. I make barrels.") at the first such no of a talk; a follow-up gets the no alone, worded to what it asks (its sale, its price).
- **News** (`memory`, decision 494, `answers/news/weight.rs`). News is told by weight: how grave, how far it interests the teller, whether it touches the asker or anyone spoken of; plain helping between two others weighs least. No report is told twice in a talk. After a wrong the teller may say what it thinks of those in it.
- **One plain question** (decision 516, `answers/restated.rs`, `answers/query.rs`). Before the sources are asked, a question is put as the plainest one of the same meaning ("What kind of work do you do here?" is "What do you do?"), and the query gives every record that says something of it with the roles it covers; the best is said, not the first.
- **Before "I don't know"** (`reply/covering.rs`, `answers/fallback.rs`). In order: a record that leaves out a restriction, with that part owned up to; the no of a set held whole (stock, needs), never of a sparse one (tastes); a near fact beside what is not known; then a not-known worded by what was asked, and not twice the same.
- **Two things asked in one** (`reply/halves.rs`). "A or B?" is answered by the half that holds, by "Neither.", or by one "I don't know."; a half counts only when its answer speaks of its own event and time.
- **A line not followed** (`speech/repair.rs`, `speech/planning.rs`). The first time the resident asks about the thing it caught ("The well? What about it?"), the second time otherwise, and the third time it says so plainly with what it can speak of. The count is of the talk, and an answer clears it.
- **What a thing is made of and for** is told from the files of the world graph, and one who needs a ware hears who makes it.
- **People** (`focus`, `answers/selfmodel/view.rs`). "Is she kind?", "Do you trust him?" and "Are you two friends?" are answered from the resident's own liking, trust and kin, as an opinion, and only to one it tells such things.
