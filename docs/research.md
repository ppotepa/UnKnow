# Research notes

The evidence behind [FOUNDATION.md](FOUNDATION.md). State on 2026-12-13.

Each item says where it comes from: **measured** here, **read** in a sibling project's files, **searched** on the web during this pass (the link was returned by a search, and only the summary was read, not the full paper), or **recalled** from general knowledge and not re-checked. Recalled items should be verified before anything is built on their details.

## 1. Measurements

| What | Result | Source |
|---|---|---|
| Rust program with the game's whole platform surface, size-tuned nightly build | 94,208 bytes | measured, [size probe](../spikes/size-probe/README.md) |
| The same, stable toolchain | 263,168 bytes | measured |
| Go 1.27, a window and a framebuffer only, stripped | 1,300,480 bytes | measured in a scratch folder, not kept |
| Rust without a window: collections, threads, child process, formatting | 230,912 bytes | measured in a scratch folder, not kept |

The Go figure rules Go out for a 500 KB package. The gap between the two Rust figures is almost all standard-library code that the size-tuned build drops: panic messages, formatting and backtrace support.

## 2. What is taken from the sibling projects

All three were read on disk on 2026-12-13.

### 2.1 The social RPG prototype (a browser game about a manipulator in a small town)

| Taken | Where it lands |
|---|---|
| Four roles: the engine owns state and rules, the Overmind decides, the language model only voices, time decides when | sections 2.2 and 10 |
| `decide(state, event) -> plan`, with rules first and a small network later, switchable and comparable | section 10 |
| A network of 25,291 weights trained on the rules: agreement 0.88 (reaction) to 0.99 on unseen casts, 26 of 26 golden scenarios | section 10.2 |
| No person id among the features, so the network learns about kinds of people | section 10.1 |
| A line-oriented context language with validated answer operations | section 11.3 |
| The model's output is validated and then re-checked by engine rules; a rejected line costs nothing | section 11.3 |
| Every model call recorded with its verdict, as training data | sections 12 and 15.3 |
| CLI adapters for two subscription tools, with their safety rules | section 11.4 |
| Local model timings on the owner's machine: about 1.2 s per reply for a 9B model, 5 to 9 s for a 35B model | sections 11.4 and 15.3 |
| The circle as a thing that knows; four levels of knowledge; "no telepathy" | section 5.3 |
| The trait matrix, levers and susceptibility, the contest as a hidden check | sections 3.3 and 5.1 |
| Organic models: continuous state, logistic outcomes, seeded hidden chance, graded results, momentum, decay | sections 3.3 and 6 |
| Level of detail; people minted on demand; a ledger for small facts that come into being | section 8.3 |
| Frozen plans: the decision is fixed when made, the words are written only when shown; a skip runs the same events fast and stops at interrupts | section 9 |
| "Every surprise has a findable cause" | section 14.1 |

**Not taken:** the villain's economy (reputation as prey, the prophet, hooks, mask strain), the catalogue of accusations, the fifty-three manipulation tactics, the 2006 desktop, Polish text, the fixed cast and town. They are content of that game, not of the model.

### 2.2 Model Context Language

| Finding | Use here |
|---|---|
| Three layers: L0 instruction and legend, L1 task data, L2 the model's answer. A string in L1 never grants authority. | WCL's layers |
| Paired cases: change one fact and the answer must change. A single case cannot reveal a source-selection error. | the benchmark's pairs |
| Numeric row positions failed on both small models tested; one always answered `1`, the other answered out of range 8 times in 10. Asking for an id visible in the data gave a usable answer in 20 of 20 follow-up calls. | ids, never positions |
| Returning a record id instead of full fields: one model went from 4 to 30 exact answers out of 40 and used 15% fewer tokens; the other stayed at 10 of 40 in both. | the notation is a hypothesis per model |
| Bundling two reads of one history into one request: exact on both models, 109.83 down to 66.50 input tokens per job. | bundled requests |
| A compact spelling can lose accuracy: a compact graph-traversal form fell from 6 of 6 to 3 of 6 on both models while saving tokens. | keep a notation only where it is measured to hold |
| Method: freeze protocol and cases first, archive first attempts including failures, replay offline, count all tokens including failed calls, state model, cases, scoring rule and denominator. | section 12.3 |

These are small local pilots on synthetic records. The MCL reports say so themselves, and the same caution applies to anything measured here.

### 2.3 The language engine prototype

About 147,000 lines of Go, aimed at Polish and English morphology and at translating a narrow set of sentence routes. Its realization covers only a few verbs in the third person, so it cannot be used as a library here.

| Idea taken | Use here |
|---|---|
| A meaning representation independent of language | the utterance |
| A content planner that picks a dialogue goal (answer yes or no, answer a wh-question, clarify, refuse, explain) and builds only from supplied facts | utterance planning |
| Facts carried with their source and evidence through to the answer | evidentiality in every utterance |
| "Never create a claim or a referent that is not in the input" | the voice contract |
| The pipeline: plan, construction, morphology, word order | the rule voice |

Its English word lists come from third-party data with their own licences. The game needs only a short table of irregular forms, written afresh.

### 2.4 The procedural characters project

Seeded faces and four-direction pixel walkers already exist there. Its idea of one shared appearance model with several renderers is the same door this project leaves open. Nothing is imported now.

## 3. Lessons from failed conversations

The earlier prototype audited two real conversations that went wrong. The causes are general, so each became a rule in section 3.3 of the foundation.

| What went wrong | Cause found | Rule here |
|---|---|---|
| A character asked the same question eight times and never gave way | the answer format had no way to say yes | giving, agreeing, promising and ending are outcomes the engine understands |
| The model, not the character, was cautious | no plan was given; the model decided the stance | the plan decides; the voice only words it |
| The stance hardened every turn | the model wrote its own memory, and wrote an instruction to itself | memory records events, never standing orders |
| A desperate man ignored a job offer | his situation was not in the input | needs, mood and recent events are part of every situation |
| The talk never ended | nothing limited stalling | a talk that changes nothing ends by itself |
| A character opened a talk and then asked "need something?" | the input did not say who opened it or why | an opener has a recorded reason |
| Two lines three days apart read as one evening | no dates on past lines | every remembered line carries its day |

## 4. Prior art and what each source gives

### 4.1 Social simulation in games

| Source | What it gives | How known |
|---|---|---|
| McCoy, Treanor, Samuel, Wardrip-Fruin, Mateas, "Comme il Faut: A System for Authoring Playable Social Models" (2011), the system behind *Prom Week* ([listing](https://aitopics.org/doc/conferences:C64AC653)) | social exchanges chosen and answered by rules; the outcome is decided before any text | searched; details recalled |
| Ryan and colleagues, "Toward Characters Who Observe, Tell, Misremember, and Lie" (2015), the *Talk of the Town* simulation ([AAAI](https://ojs.aaai.org/index.php/AIIDE/article/view/12825)) | characters gain knowledge by observing and being told; it mutates, fades and can be false | searched |
| Kreminski, "Toward Better Gossip Simulation in Emergent Narrative Systems" (2023) ([PDF](https://mkremins.github.io/publications/Gossamer_CoG2023.pdf)) | gossip as an open problem; knowledge items that mutate and decay | searched |
| Evans and Short, "Versu: A Simulationist Storytelling System" (2014) ([PDF](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf)) | social practices only suggest actions and agents choose by utility; any role can be played by a person or by the machine | searched |
| Mateas and Stern, *Façade* (2005) | free text reduced to a small set of discourse acts | read in the sibling project's research file |
| Tarn Adams on *Dwarf Fortress* ([Game AI Pro, chapter 41](https://www.oreilly.com/library/view/game-ai-pro/9781482254792/K23980_C041.xhtml)); work on simulation level of detail ([AAAI 2019](https://ojs.aaai.org/index.php/AIIDE/article/view/5219)) | a generated world with a simulated history; spending detail where it is perceived | searched; details recalled |

### 4.2 Language models as agents

| Source | What it gives | How known |
|---|---|---|
| Park et al., "Generative Agents" (2023) ([arXiv](https://arxiv.org/abs/2304.03442)) | memory stream, reflection, plans; information spreading through a small town by itself | read in the sibling project's research file |
| "Lyfe Agents" (2023) ([arXiv](https://arxiv.org/abs/2310.02172)) | keep the model out of most decisions through a hierarchy of cheaper choices; the authors report 10 to 100 times lower cost than the generative agents design | searched; the cost figure is the authors' own |
| Altera, "Project Sid" (2024) ([arXiv](https://arxiv.org/abs/2411.00114)) | societies of 500 to 1,000 model-driven agents with roles and shared rules; a company technical report | searched |

The lesson shared by the last two and by the sibling prototype: at the scale of a society, the model cannot be in the loop of every decision. Here it is in the loop of none.

### 4.3 Models of mood, opinion and norms

| Source | What it gives | How known |
|---|---|---|
| Bosse and colleagues, the ASCRIBE model; review by van Haeringen, Gerritsen and Hindriks (2023) ([Springer](https://link.springer.com/article/10.1007/s10458-022-09589-z)) | emotion contagion on a continuous scale by absorption (moving toward others) and amplification (growing when shared) | searched |
| Gelfand's tightness–looseness theory; Roos and colleagues (2015) ([PDF](https://www.cs.umd.edu/~nau/papers/roos2015societal.pdf)); De and Nau (2017) ([arXiv](https://arxiv.org/abs/1704.04720)) | groups under threat develop stronger norms and punish deviance harder | searched |
| Surveys of opinion dynamics: Lorenz (2007) ([arXiv](https://arxiv.org/abs/0707.1762)); Noorazar and others (2019, 2020) ([arXiv](https://arxiv.org/abs/1909.12089), [arXiv](https://arxiv.org/abs/2004.05286)) | bounded confidence: people are moved only by opinions near their own; stubborn agents; clustering and polarisation | searched |
| Granovetter's threshold model (1978), Schelling's segregation model (1971), Axelrod's model of culture (1997), the Daley–Kendall rumour model (1965); overview in Castellano, Fortunato and Loreto (2009) ([PDF](https://www.stat.berkeley.edu/~aldous/260-FMIE/Papers/castellano_2009.pdf)) | joining when enough others have joined; mild preferences producing sharp sorting; local likeness producing global difference; a rumour dying when tellers keep meeting people who know it | searched as an overview; the original papers recalled |
| Rentfrow and colleagues on regional personality ([Cambridge](https://www.cam.ac.uk/research/news/the-new-geography-of-personality), [APA](https://www.apa.org/news/press/releases/2013/10/regions-personalities)) | neuroticism differs between regions, with links to hardship, which supports giving a locality a mood of its own | searched |
| Neuroticism as a Big Five trait: stronger and longer reactions to stress | the person-level parameter of the neurotic state | recalled |
| Allport and Postman's "law of rumour" (importance times ambiguity) and Rosnow's addition of anxiety | rumours travel more when people are anxious | recalled |
| Levine's truth-default theory; Park, Levine and others on how lies are really detected | people believe by default; lies come out later, through third parties | read in the sibling project's research file |

How these combine in the foundation: contagion gives section 6.2; threat tightening norms and shrinking the range of opinions one listens to gives section 6.3; thresholds and sorting give section 8.2.

**Caution.** These are models from different fields, each tested in its own setting. Putting them in one simulation is a design choice. Whether the combined society behaves plausibly is an empirical question for the soak tests, not something the literature settles.

### 4.4 Engineering

| Source | What it gives | How known |
|---|---|---|
| The *min-sized-rust* guide ([GitHub](https://github.com/johnthagen/min-sized-rust)); the Rust project's binary-size goal ([page](https://rust-lang.github.io/rust-project-goals/2026/roadmap-binary-size-reduction.html)) | rebuilding the standard library for size; aborting on panic without formatting | searched, then confirmed by the measurement in section 1 |
| Microsoft's documentation of the Universal C Runtime and the "hybrid" linking of it ([docs](https://learn.microsoft.com/en-us/cpp/porting/upgrade-your-code-to-the-universal-crt)) | linking `vcruntime` statically and taking the Universal C Runtime from the system | searched, then confirmed by the measurement |
| Salmon, Moraes, Dror and Shaw, "Parallel Random Numbers: As Easy as 1, 2, 3" (2011) ([Random123](https://github.com/DEShawResearch/random123)) | counter-based random numbers: a pure function of a key and a counter, with no state | searched |
| Claude Code's non-interactive mode ([docs](https://code.claude.com/docs/en/headless), [CLI reference](https://code.claude.com/docs/en/cli-reference)) | `-p` with JSON output; the exact flags the sibling prototype uses must be re-checked against the installed version when the adapter is written | searched; flags read in the sibling project |
| Game Boy sound hardware ([gbdev wiki](https://gbdev.gg8.se/wiki/articles/Gameboy_sound_hardware)) | four voices: two pulse, one wave, one noise | searched |
| The handheld RPG look: a 240×160 screen, graphics built from 8×8 tiles, a limited set of 16-colour palettes ([decompilation wiki](https://github-wiki-see.page/m/pret/pokeemerald/wiki/Adding-new-event-object-or-overworld-sprites-(updated-for-INCGFX))) | the scale and the palette discipline behind section 13 | searched; screen size recalled |

## 5. What was not done

- No source was read in full during this pass. Search summaries and the sibling projects' own notes were used.
- No language model was called. Nothing about model behaviour in this project is measured yet.
- The size probe ran on one machine.
- No executable packer was tried, and no alternative C runtime or target.
- The terms of the subscription tools were not read.
