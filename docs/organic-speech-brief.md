# Organic speech — a brief for the next agent

Status: brainstorm result, 2026-12-14. Nothing here is built. The owner will say when the brainstorm is finished; until then this is the picture to hold, not a work order. Read [AGENTS.md](../AGENTS.md) first, then [living-world-implementation.md](living-world-implementation.md) (what exists) and [probe.md](probe.md) (how to look at the game without pictures).

## 1. The picture in one scene

You walk into the inn at noon. Three residents stand near the counter. One of them, the keeper, has been muttering "Nobody brings me flour anymore" to nobody; a speech bubble the size of a thumbnail floats over their head and fades. A second resident, who likes the keeper and is carrying flour, drifts over without being asked, because she overheard the mutter. The third is a stranger to both; a small "…" hangs over his head: he wants to speak and is waiting for a pause. When the keeper turns toward the newcomer to greet him, the first two lower their voices, and the bubbles above them shrink and dim: a whisper only the two of them (and you, if you stand close enough) can read. You step closer. Your own line sits in a small chat window at the bottom of the screen, always there, with a cursor: you type "Is there bread?" and press Enter, and the same words appear in a bubble over your character.

Nothing the residents say comes from a list of lines. Each sentence exists because a person had a reason to speak — hunger, a favour owed, a grudge, curiosity about what two people were saying — knew something they were willing to say, picked a way to say it that fits who they are and who is listening, and could be misunderstood, interrupted, doubted, or repeated wrongly by the next person. A lie costs something because the world can contradict it. A gift can win a heart or raise suspicion, depending on the person.

That is the target: **speech as the visible surface of minds that have motives, memories, tastes and suspicions**, in a world where every claim can be checked against a state.

## 2. What the owner decided (and did not)

Decided:
- All speech is written text. No synthesised voice carrying meaning.
- The chat window is small and always visible; in the world, speech shows as bubbles over heads. The player types into the chat line.
- Communication must be organic: it comes from the speaker's state, not from tables of lines.
- More than two people can talk at once: they may talk over each other, spread information, manipulate, talk to themselves or to the air, overhear, approach groups.
- The residents' neural models must grow to cover tastes, suspicion, trust, and a light model of the other person.

Open (ask the owner before building the part that depends on it):
1. Does "written speech" also mean residents write things in the world (notes, boards, letters, ledgers) with literacy as a resource?
2. Is the chat window always shown, or can it collapse to one line?
3. Are residents' bubbles to each other shown only within a few tiles of the player, or everywhere on screen?
4. Does the player's own line also appear as a bubble above the player?

## 3. Principles that must hold

1. **Facts are rules, decisions are the net.** Hearing range, noise, the ledger, and the truth of a claim are deterministic rules. The residents' own minds (`crates/mind`) decide whether to speak, what to say, whom to trust, whether to join. If a net cannot be masked and change behaviour, it is decoration.
2. **Every claim is checkable.** A resident never asserts a fact about the world that contradicts the state, unless they are lying on purpose and the lie is recorded as one. The 17 faults of the first playtest ([playtest-1.md](playtest-1.md)) include exactly this kind of wrongness.
3. **Organic is not random.** All variation comes from state and `kernel::rng`. Same seed, same run, same digests. No clock, no hash-map iteration, no threads, no floats in core crates.
4. **New mechanisms sit behind options that are off by default** (rule W5). Add `--speech old|organic`, default `old`; the *One More Bowl* baseline and its golden hashes must stay exact.
5. **Only what a person perceived reaches them.** A resident learns about another only by seeing, hearing, or being told. A line the player did not hear never reaches the chat window or a bubble.
6. **Silence is a valid outcome.** Fewer, better-motivated lines beat constant chatter.
7. **Verify by state, not pictures** (see the project memory and [probe.md](probe.md)). Pictures only for layout.

## 4. What exists today (verified in code, 2026-12-14)

- `crates/mind`: a recurrent net per resident with ten modules (Sensory, Attention, Association, Working, Emotion, Social, Prediction, Motivation, Executive, Language); the feature vector holds at most 32 inputs, 7 of them affect; `speak_score` already gives the net a small say in whether to answer and with what delay (it changed 6 of 24 delays in a test, never an answer; masked Executive: 0 of 24).
- `crates/overmind`: sixteen affect channels, relations, appraisal, patience, willingness to talk.
- `crates/know`: beliefs, episodes, provenance, contexts and reconsideration.
- `crates/lingua::english`: native English analysis and realization over 115 concepts, acts, certainty and register; negated refusals and times of day work.
- `crates/town`: `Chat` with `Conv` objects that already hold a member list, pending replies, noticing (the nearest listener who understood a greeting or a second-person question answers), whisper/say/call volumes and addressees; the ledger, living economy, projects, culture first pass.
- `crates/voice`: **fixed template lines** ("Hmph. The cook's work is thankless.") — the source of the repeated, ungrounded ambient chatter. `town::happen` and `town::conversation` still drive resident-to-resident talk through the old path. These are what must be replaced.
- `crates/app-game`: a side chat panel, a free text line (Enter says, Shift+Enter calls, slash commands `/w /c /s /to`), a research panel; no bubbles yet.
- Probe: `help state look inventory walk goto face act examine close key type say call whisper wait step research shot quit`; `state` prints project and terrain lines.
- Options: `--will rules|net|compare`, `--learn off|bandit`, `--affect`, `--living`, `--culture`, `--scenario town|road`, `--without LIST`, `--research`, `--script FILE` (`+N HH:MM` lines), `--timing`, `--record-run`/`--verify-run`, `--save-at`, `--resume`.
- Numbers to beat or keep: 1014 workspace tests pass; ui baseline all rows the same; roads finish in 16 of 16 seeds; the 90-day culture test found no divergence between settlements (so culture needs a visible channel — language — to diverge).

## 5. The mechanics the brainstorm produced

Group them as follows; each group is one cluster of the residents' minds plus the rules around it.

1. **Perception and attention** — who hears what (distance, volume, noise from weather, crowd, work), who notices a line addressed to someone else, a visible "I want to speak" marker.
2. **Needs and tastes** — durable likes and weaknesses (sweets, praise, company), not only momentary hunger.
3. **Affect** — the sixteen channels, extended with appraisals for being lied to, flattered, ignored, bribed.
4. **Trust and suspicion** — separate from liking; trust in the person *and* in the source; grows with kept promises, falls with detected lies, spreads through the network; "too nice" can itself raise suspicion.
5. **Model of the other person** — what I think they know, want, can be moved by (bounded entries).
6. **Memory of conversations** — episodes with topic, participants, mood; provenance chains that degrade when retold.
7. **Language: understanding and production** — motive → content → speech plan → wording; style and idiolect; indirect requests ("It's cold in here"); new acts: gossip with source, request to the air, oath, offer/counter-offer, flattery, warning.
8. **Executive** — choosing to speak, bidding for the floor, interrupting, joining, leaving.
9. **Group and standing** — conversation as an object (topic, mood, roles: addressee, side participant, witness, eavesdropper), prestige, accommodation (people shift style toward whom they respect).
10. **Exchange and joint work** — haggling, loans, calls to work, refusals, public oaths with witnesses.
11. **Culture (slow loop)** — dialect, nicknames, sayings, shared stories, learnt from aggregates of many conversations.

The residents' nets get **separate small heads** per decision (trust, join, floor bid, gift acceptance, interpretation weight), each with its own input layout and ablation test. Do not stuff everything into the one 32-slot vector.

## 6. A hundred seeds of behaviour (sample)

Use these as scenario ideas; turn about thirty into automated checks (script, start state, expected facts).

- The smith adores sweets; a trader gives him some "on trial" and then asks for a discount. Another resident takes the same gift as an insult.
- A hungry man mutters "I'm starving"; someone with bread who likes him walks over unasked.
- Someone asks the air "does anyone have an axe?" and a person nobody thought of answers.
- A rumour about a sick neighbour spreads, changes shape, and returns to its author unrecognised.
- Two people whisper; a third walks closer *because* it is quiet, and is received or turned away.
- A merchant who cheated once loses the whole village, not only his victim.
- A friend of the road project spreads a story about wolves in the forest; the project stalls.
- A traveller from the other settlement uses different words and is misunderstood.
- A forged notice on the board changes behaviour until someone checks the source.
- The player is called "trustworthy" or "cunning" after two or three talks and cannot easily change it.

The full list of one hundred was in the conversation; the families are: tastes and bribes, suspicion and trust, rumour and information, speaking to the air and overhearing, groups and joining, haggling and the economy, the road and joint work, culture and travellers, and written things and roles.

## 7. Architecture notes for whoever builds it

- Crate order (dependencies go down only): `kernel` → `world`, `sim` → `genesis` → `overmind`, `know` → `mind` → `lingua`, `phrase` → `town` → `app-headless`, `app-game`.
- `genesis`: starting tastes, suspicion, literacy, idiolect. `world`: things that carry text, acoustics as a pure function. `know`: trust by person and by source, provenance degradation, belief about belief. `overmind`: taste table, new appraisals, reputation. `mind`: the new heads and their outcomes. `lingua`: new acts, pragmatics, style. `town`: group conversation object, floor bidding, motives that replace `voice` and the old `happen`/`conversation` paths, joining by walking, witnessed pacts. `app-game`: bubbles, always-on chat window, the "…" marker. `app-headless`: metrics, scenario scripts, paired runs.
- Saves are input-sourced; new state does not need new serialisation, but every new option must be recorded in the save and in the run record.
- Interfaces first: the coordinator writes types, packets and joining code; workers edit only their own files; never commit, push, stash or reset in a worker (see AGENTS.md and the packet skill).

## 8. Measures (write these first)

- **Grounding:** share of claims contradicted by the state (target 0, except flagged lies).
- **Repetition:** share of identical lines per resident over a week (the playtest showed an ambient line every three minutes).
- **Coverage:** share of understandable questions that receive a content answer instead of "Sorry, what do you mean?".
- **Repair:** share of misunderstandings that end in a clarification.
- **Spread:** reach and speed of a rumour, and its distortion.
- **Lies:** detection rate and the reputation cost to the liar.
- **Joins:** share of overheard topics that cause someone to approach.
- **Divergence:** language differences between the two settlements with the same starting priors.
- **Ablation:** each head masked changes behaviour on a stated share of decisions.
- **Cost:** `--timing` p50/p95 with 30, 100, 200 residents.

## 9. Order of work (waves)

A. Baseline: the measures above, new probe lines (`bubble`, `conv`, `trust`, `taste`), the scenario harness.
B. Data: tastes, trust and suspicion, belief about belief, reputation.
C. Group conversation, roles, floor bidding, noise, motive-driven speech behind `--speech organic`, retire `voice` as a source of meaning.
D. `lingua`: new acts, indirect speech, idiolect.
E. Net heads, outcomes, ablations.
F. Interface: bubbles, always-on chat, intention marker (can start with C, it only needs the probe lines).
G. Slow loop: accommodation, dialect, nicknames, sayings, what the town thinks of the player.
H. Written things: notes, boards, literacy, forgery.

Waves A and F can start immediately; B, C and D follow in order.

## 10. Do not

- Add a second voice next to the old one. When `organic` is on, `voice` templates and the old `happen`/`conversation` lines do not speak.
- Make speech random for variety. Variety comes from state.
- Let a resident say something about the world the state contradicts without recording it as a lie.
- Put time, files or floats into core crates.
- Change any default: every new behaviour is off unless asked for.
- Judge by screenshots. Use the probe and the tests; take a picture only when the layout itself changed.
