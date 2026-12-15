# Organic speech — implementation plan

Status: started 2026-12-14 on the owner's word ("iterate the whole until done").
Source: the specification *UnKnow — Organic Speech, Adaptive Minds & Living Society* (revision OS-01), handed over by the owner in conversation, and the brainstorm [brief](organic-speech-brief.md). This plan is how the coordinator (Opus) carries it out with Sonnet workers at medium effort and Haiku workers at high effort. Section and test IDs (§n, T01–T42) are the specification's; the essentials are restated here so that a worker needs only this file, its packet and [AGENTS.md](../AGENTS.md).

## 1. Where we start (verified 2026-12-14, local checkout)

The specification was written against an older public tree. The local checkout is newer and is the baseline. Verified: `main` at `e60abf4` (Living world, interface layout, demo stages and tooling); the living-world work is committed; one untracked file (`docs/organic-speech-brief.md`).

| Specification anchor | Local state |
|---|---|
| `crates/mind`, ten modules, `speak_score` | present: `crates/mind`, `town/src/minds.rs` (`speak_score`, `Mode`) |
| `Chat`, `Conv`, deliveries | present: `town/src/speech.rs` (`Chat`, `Conv`, `Utter`, `Volume`, `say` → `Vec<Delivery>`), `Life::say` in `town/src/lib.rs` |
| legacy NPC talk | present: `town/src/conversation.rs`, `happen.rs`; `app-game/src/game.rs` (`line`, `say`, `say_line`, `chat`, `repeat`, `room_to_speak`); `app-game/src/converse.rs`, `group_conversation.rs` |
| `RuleVoice` template lines | present: `crates/voice`, used from `app-game/src/game.rs` |
| hearing | present: `overmind/src/society.rs` (`hears`), `overmind/src/group.rs` (`group_catch`), `know` (`reach`), `town/src/handle.rs` |
| `Policy`, `Will` | present: `overmind/src/lib.rs`, `town/src/intent.rs` |
| `Frame`, modes | present: `lingua/src/frame.rs` |
| bubbles | `app-game/src/bubbles.rs` exists (legacy contract, not the organic one) |
| `winter_finished`, `busy` | present: `app-game/src/ending.rs`, `game.rs`, `main.rs`, probe |
| character input | present: `platform-win32`, `app-game/src/side/say.rs` |
| `domain_hash` | present: `town/src/state.rs`, used by game and headless |
| `HeardSpeech`, `--speech` | **missing** — to be added |

Numbers to keep (last full run): workspace 1014 tests pass; `--features probe` 272; `docs/ui-baseline/check.ps1` all rows the same; town golden hashes for seeds 1–3 in `app-headless/src/probe.rs`; roads 16 of 16.

## 2. Rules for every packet

Carried from the living-world plan (W1–W9) and AGENTS.md, plus the specification's own:

- **S1 Old stays exact.** `--speech old|organic`, default `old`, one central flag recorded in saves and run records. With `old` every golden hash, the ui baseline and all existing tests are unchanged. Promotion of `organic` to default is a separate owner decision after the release gate (§17).
- **S2 One speech path.** In `organic` every line — player, resident, group, self, call, gossip — is one `SpeechEmission` with one `SpeechId` through `town`; views (bubble, transcript, journal, probe) are projections and never create speech. `voice` templates, `happen`/`conversation` talk and `game.rs` passing lines do not speak in `organic`.
- **S3 No leakage.** A listener gets only its own `HeardSpeech` (perceived surface, clarity, perceived speaker and address), never the speaker's intent, frame, motive or audit tag. Research views are separate and do not change the digest.
- **S4 Truth is not knowledge.** World state, a resident's belief, the semantic mode of what is said, the private intent and the audit verdict are kept apart (§4). A sincere false statement is an honest error, not a lie. The audit never feeds a runtime update.
- **S5 Facts are rules, decisions are the net.** Checked operations (`overmind::apply`, ledger) alone change the world; heads only rank legal candidates. Silence is always a candidate.
- **S6 Determinism.** `kernel::rng` with keys like `(seed, SpeechId, listener, index)`; stable ordering; snapshot-then-commit; fixed point; no clock, threads, files, floats or hash-map iteration in core crates.
- **S7 Bounded.** Caps on group size (6), candidates, context, other-person models (16–32 people × 8–16 estimates), histories, input length; eviction recorded.
- **S8 Evidence, not pictures.** Behaviour is checked by tests, the headless driver and the probe (`docs/probe.md`); pictures only when the layout changed. Reports state what ran, on what, and what was not checked; null results are kept.
- **S9 Workers** edit only the files their packet names, never commit, push, stash, reset or clean, build only into `D:\Temp\os-<packet>`, never leave a process running, never delete files they did not create, and report in at most 150 words.

## 3. Roles and routing

| Who | Does |
|---|---|
| Coordinator (Opus) | contracts and shared types (`docs/organic-speech-contracts.md`, the `SpeechMode` flag, ids), packets, joining code (mod lines, Cargo edges, hooks in `town/src/lib.rs`, flags in drivers), review, the full test run, the probe sessions, docs, commits by path when the owner agrees |
| Sonnet, medium | implementation packets: one crate area, one clear contract, tests with it |
| Haiku, high | measurement scripts, fixture tables, sweeps, reports, probe lines, docs that follow code |

At most three workers at once. Two packets never own the same file at the same time; `town/src/lib.rs` and `town/src/speech.rs` are the bottleneck and are scheduled one owner at a time. A packet that fails its gate twice comes back to the coordinator, who either narrows it or does it.

## 4. Waves and packets

Order (§15): O00 → O01 → O02 → O03 → O05 → O06 → O07 → O08 → O10 → O11, with O04 (interface) from O00 onwards in parallel, O09 (language) after O05, and replay/performance checked throughout. Each wave ends with the wave gate (§5).

### Wave O00 — baseline and contracts

| Packet | Model | Owns | Gate |
|---|---|---|---|
| B0 baseline report | Haiku | `docs/organic-speech-baseline.md`, `scripts/os-baseline.ps1` | toolchain, commit, `cargo metadata` DAG, test counts per crate, the golden values, the feature inventory with statuses verified-present / reported-only / missing / blocked against §1's table; uncontaminated seed sets chosen (development and reserved) after checking which seeds earlier experiments used |
| B1 speech metrics | Sonnet | `app-headless/src/metrics.rs` (new), its lines in `main.rs` | `--speech-metrics` prints per run: lines per resident per day, exact-repeat rate per speaker per week, share of questions answered with content vs clarify, lines with no traceable motive (all legacy lines count here), deliveries per emission; numbers recorded for `old` on development seeds |
| C0 contracts | coordinator | `docs/organic-speech-contracts.md`, `SpeechMode` flag in drivers and saves, id types | `--speech old` changes nothing (hashes); `--speech organic` accepted and recorded, still behaving as `old` until O02 |

### Wave O01 — epistemics (§4)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| E1 time-scoped belief | Sonnet | `know/src/{lib,evidence,episode}.rs` | observed-at and reference time on beliefs; stale vs current; duplicated roots give no independent credit; an independent witness does; conflicting evidence triggers reconsideration only where justified — T01–T05 |
| E2 admission and audit | Sonnet | `lingua/src/frame.rs` (modes only), `town/src/admit.rs` (new), `chronicle` audit kind | a speech plan is admitted only if supported by the speaker's `BeliefView`, a licensed inference, or an explicit deception act with motive; audit tags `unsupported_assertion`, `honest_error`, `stale_belief`, `intentional_deception`, `truth_status` are independent and research-only; questions, wishes, opinions and figures never become asserted facts — T06, T07; the "missing flour at 13:00" fixture of §4.3 |

### Wave O02 — one channel (§5.1–5.2)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| D1 emission and delivery | Sonnet | `town/src/speech.rs`, `town/src/delivery.rs` (new) | `SpeechEmission` and `HeardSpeech`; clarity from volume, distance, walls and doors, noise, sensitivity (fixed point; whisper 1–2, say 3–6, call 7–12 tiles as starting values, monotonic); seeded word loss gives omissions, never new facts; one delivery decision per listener — T08–T12 |
| D2 legacy routing | Sonnet | `town/src/{conversation,happen}.rs`, `app-game/src/game.rs` (talk methods only), `voice` call sites | in `organic` the legacy paths emit through D1 or are off; their validated operations and evidence logic stay; in `old` nothing changes (hashes, ui baseline) |
| D3 trace and validator | Haiku | `chronicle` event kinds, `app-trace` check | events `SpeechProposed/Scheduled/Cancelled/Emitted`, `SpeechDelivery`, `Interpreted`; validator: one emission per id, one delivery per listener, no transcript-only speech — T13 |

### Wave O04 — interface (parallel from O00, integrated after O02; §10)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| U1 composer and clock | Sonnet | `app-game/src/side/{say,composer,mod}.rs`, `focus.rs`, `game.rs` (`step`/`busy` only), `ending.rs` | always-visible compact composer; typing does not move, movement does not type; Esc cancels; unsent drafts are not speech; the world does not freeze while composing; finishing an optional event does not end free play — T17, T18, T37 |
| U2 bubbles | Sonnet | `app-game/src/bubbles.rs`, `side/chat.rs`, `lines.rs` | bubbles and transcript are projections of the player's own `HeardSpeech` and own emissions with the same `SpeechId`; seen-but-not-heard shows a talking marker only; off-screen speech goes to the transcript unnamed; whisper styling not by colour alone; no duplicate, no loss at the bubble cap — T13 with the view toggled |
| U3 probe lines | Haiku | `app-game/src/probe.rs`, `docs/probe.md` | `speech`, `delivery`, `conv`, `bubble` lines; player view by default, internals only with `--research` |

Owner decision (2026-12-14), for now: the chat moves from the right-hand panel into a dock along the bottom, 15 % of the window's height; the line to type in is a box that opens only while typing — `T` opens it, `Enter` sends, `Esc` cancels. The rest of the interface is refined later. Until then the §2.2 defaults hold for bubbles (only what the player heard; a talking marker when only seen; the player's line as a bubble). This is an owner-approved layout change: the ui-baseline pictures are retaken once, reviewed, and the domain hashes stay the same.

### Wave O03 — motivated speech (§5.3–5.5, §6)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| M1 candidates and motives | Sonnet | `town/src/motive.rs` (new), `drive.rs`, `weigh.rs`, `intent.rs` | candidates from what the resident knows: answer, ask for a missing role, volunteer, express a need, suggest, negotiate, withhold, greet, wait, keep working, leave; silence always present; a real shortage motivates a request, a stocked control does not — T14, T16 |
| M2 heads and scheduler | Sonnet | `mind/src/heads.rs` (new), `town/src/minds.rs`, `town/src/scheduler.rs` (new) | heads `speech_motive`, `topic`, `recipient`, `disclosure`, `floor`, `inhibit` over a shared state and per-candidate features (feature registry with source and unknown bit); pending lifecycle Proposed → Scheduled → Revalidated → Emitted/Cancelled/Replanned with a reason; the tick order of §5.5; one paired case where masking a head changes the **semantic act or action**, not only the delay — T15, T19–T21 |
| M3 bridge | coordinator | `overmind` `Policy` adapter, `town::Will` adapter, `town/src/lib.rs` hooks | `Policy` and `Will` read the same per-resident snapshot; the rule arm stays as control |

### Wave O05 — the Missing Flour slice (§11)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| F1 fixture | Sonnet | `genesis` fixture builder or `town/src/fixtures.rs`, item catalog if flour is missing (owner approval to add it, else an existing material) | the six-person fixture of §11.1 seeded as observed history, no injected omniscient beliefs; a lawful path exists but is not guaranteed |
| F2 English for the slice | Sonnet | `lingua/src/english/**` | stock, quantity, price, offers and counter-offers, negation, desire vs question, pronoun follow-ups, unknown words → repair — T22–T24, T31, T32 (meaning, not strings) |
| F3 scripts and paired branches | Haiku | `scripts/os-flour.ps1`, `docs/organic-speech-flour.md` | the paired branches of §11.3, with and without the player; causal trace from shortage to updated behaviour; resource integrity — T33–T35 |
| F4 playtest | coordinator | probe session report | a real probe session in the native game with typed English; world keeps living after the need is met or not |

### Wave O06 — learning (§7)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| L1 predictions | Sonnet | `mind/src/predict.rs` (new), `town/src/minds.rs`, `commitment.rs` | `Prediction` records; resolution `observed_success/failure`, `unknown/censored`, `cancelled`; only observed labels train; prequential Brier before update; dedup by outcome id; individual deltas only — T26–T28 |
| L2 persistence | Sonnet | `app-headless/src/{save,verify}.rs` | save/resume mid pending reply and mid unresolved loan gives exactly one outcome and one update — T36; same inputs twice give the same trace and digest — T35 |
| L3 adaptive vs frozen | Haiku | `scripts/os-learn.ps1`, `docs/organic-speech-learning.md` | preregistered: the borrowed-tool fixture (§7.5); Brier and calibration bins, adaptive vs frozen vs rules, reserved seeds; head ablation in a relevant and an irrelevant fixture — T39; a null result is reported as such |

### Wave O07 — tastes, trust, other minds (§8)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| S1 tastes and appraisal | Sonnet | `overmind/src/taste.rs` (new), `affect.rs` (appraisals) | tastes per person; a gift appraised by the receiver's belief about the giver; greetings never reward trust; repeated evidence has no repeated effect — T25, T27 |
| S2 trust and OtherView | Sonnet | `know/src/other.rs` (new), `overmind` relation fields | directed, domain-specific trust with count and uncertainty; first-order bounded estimates of another's knowledge, needs, tastes; no access to the real other mind — T29, T30 |

### Wave O08 — groups (§5.3)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| G1 floor | Sonnet | `town/src/{speech,scheduler}.rs`, `talk` acts | one audible turn per local group, bounded fairness credit, cooldown for low-value lines, explicit urgent interruption, join and leave with reasons, roles addressee / side participant / bystander — T38, T39 |

### Wave O09 — language (§9)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| V1 repertoire and repair | Sonnet | `lingua/src/english/**`, `town/src/speech.rs` (vocabulary hooks) | receptive vs productive vocabulary per resident; grounded acquisition only; unknown-word repair; working context with grounding states — T41 |
| V2 coverage suite | Haiku | `lingua/src/english/coverage.rs` (tests), `docs/organic-speech-english.md` | the coverage matrix of §9.6 with paraphrases; development and reserved expressions kept apart; a sheet for a human review of English quality |

### Wave O10 — culture (§12)

| Packet | Model | Owns | Gate |
|---|---|---|---|
| K1 variant transmission | Sonnet | `town/src/culture.rs` | sparse variant preferences per person; exposure from understood speech only; reinforcement from successful coordination; travellers carry their own |
| K2 experiment | Haiku | `scripts/os-culture.ps1`, `docs/organic-speech-culture.md` | paired worlds, isolated vs migration, learning off vs on; total variation distance between vs within settlements with seed variation — T40; null allowed |

### Wave O11 — written messages (only after the owner decides, §12.1)

Notes, boards, letters, literacy, forgery — T42. Not planned further until decided.

### Throughout — replay and performance

| Packet | Model | When | Gate |
|---|---|---|---|
| R1 performance | Haiku | after O02, O03, O06 | `scripts/lw-perf.ps1` extended with `--speech old|organic`, learning on/off, 30/100/200 residents; p50/p95/p99 tick, state bytes per person; same machine, alternated order, three repetitions |
| R2 replay | Haiku | each wave | `--record-run` / `--verify-run` with the new options; truncated, reordered and foreign-seed records rejected |

## 5. Wave gate

A wave is done when all of these hold, run by the coordinator:

1. Workspace tests pass (`cargo test --workspace`), and `cargo test -p app-game --features probe`.
2. With `--speech old`: the town golden hashes, `docs/ui-baseline/check.ps1` all rows the same, save/resume and record/verify tests unchanged.
3. The wave's T-IDs pass as named tests (test names carry the ID).
4. A probe session for anything the player sees, recorded in the wave's report.
5. The progress table below and `LOG.md` updated; negative results kept.
6. Commit by path, after the owner agrees, never with `-A`.

## 6. Decisions for the owner

1. Start: when the brainstorm is closed and this plan is accepted.
2. ~~The four interface questions~~ — decided for now: bottom dock 15 %, `T` to type, `Enter` sends (see O04).
3. Written messages (O11) — yes or no.
4. Flour as a new item if the catalog has none, or an existing material for the slice.
5. Seed sets proposed by B0.
6. Later: making `organic` the default.

## 7. Acceptance fixtures (short form of §14.2)

| ID | In one line | Wave |
|---|---|---|
| T01 | stock sold after the merchant's last look: an honest stale belief, no lie tag | O01 |
| T02 | merchant sees new stock: belief updated, time kept | O01 |
| T03 | two retellings of one account: no independent credit | O01 |
| T04 | a second first-hand witness: independent support, missing roles stay unknown | O01 |
| T05 | conflicting accounts reconsider a plan only where justified | O01 |
| T06 | deliberate falsehood: private intent recorded, listener gets text only, no omniscient penalty | O01 |
| T07 | questions, wishes, opinions, figures assert no fact and cause no action | O01 |
| T08 | "Hello" into empty space: one emission, zero deliveries, no forced reply | O02 |
| T09 | near vs far listener: deterministic delivery, the far one learns nothing | O02 |
| T10 | whisper: overheard only within reach; a truly private mode is distinct | O02 |
| T11 | door open vs closed: clarity follows topology, no hidden frame passes | O02 |
| T12 | partial hearing: the missing role stays unknown or triggers repair | O02 |
| T13 | an extra bubble or transcript view: same digest and delivery count | O02/O04 |
| T14 | short vs enough flour: a request only with the real shortage | O03 |
| T15 | choice of whom to ask follows perceived competence and relation | O03 |
| T16 | busy resident may decline or defer; no forced endless reply | O03 |
| T17 | typed but unsent: no speech, no learning, the world runs | O04 |
| T18 | inspecting someone else before sending does not redirect the line | O04 |
| T19 | greeting to goodbye: engagement held, released at goodbye, work resumes | O03/O04 |
| T20 | a scheduled answer is cancelled or replanned when the speaker leaves or learns more | O03 |
| T21 | the player leaves a group; the others may go on | O03 |
| T22 | "Do you have flour?" then "How much is it?" resolves item and price | O05 |
| T23 | same follow-up after bread was the topic means bread | O05 |
| T24 | unknown word or referent: repair, uncertainty or silence; nothing invented | O05 |
| T25 | wanted vs unwanted gift: different affect and choice; no global trust reward | O07 |
| T26 | promise kept, broken, unobserved: only observed outcomes train | O06 |
| T27 | the same event twenty times: one update | O06 |
| T28 | A learns, B with the same start does not change | O06 |
| T29 | B's hidden preference changes, A never saw it: A's choice unchanged | O07 |
| T30 | A's wrong estimate of B corrected in talk; other domains unchanged | O07 |
| T31 | "I don't want bread" / "Do you have bread?" / "I want bread": negation, question, desire kept; no purchase | O05 |
| T32 | two offers and an ambiguous acceptance: ask which, no wrong transfer | O05 |
| T33 | no stock or no coins: transfer rejected atomically | O05 |
| T34 | no player: an autonomous attempt with a traceable outcome | O05 |
| T35 | same seed, inputs, mode, artefacts twice: identical trace and digest | all |
| T36 | save/resume mid reply or unresolved promise: nothing skipped or doubled | O06 |
| T37 | free play: inventory, walking, chat, an optional event; the game stays open | O04 |
| T38 | two speakers and an urgent warning: bounded competition, justified interruption | O08 |
| T39 | a masked head changes the relevant fixture and not the irrelevant one | O06/O08 |
| T40 | two towns, same priors, different experience: divergence or a reported null | O10 |
| T41 | a grounded new variant is learnt; an ambiguous one is repaired | O09/O10 |
| T42 | written note, unread note, illiterate reader | O11 |

## 8. Risks the coordinator watches

- `town/src/speech.rs` and `town/src/lib.rs` are shared by O02, O03, O08 and O09: one owner at a time, interfaces first.
- The legacy talk in `app-game/src/game.rs` and `group_conversation.rs` is large; D2 must not change `old`.
- A head that only shifts delays is not a causal role (§14.4); M2 must show a changed act or action.
- Language coverage can turn into a reply table; F2 and V1 are reviewed for that.
- Culture may stay null; that is a result, not a failure to hide.
- Performance with 200 residents and per-listener delivery: R1 after each heavy wave.

## Progress

| Packet | Result | Checked by |
|---|---|---|
| C0 | done: `town::organic` (`SpeechMode`, `SpeechId`), `--speech old|organic` in headless (saved as `speech=organic`) and game; [contracts](organic-speech-contracts.md) | app-headless 54 → with save test; golden hashes unchanged |
| B0 | done: [baseline](organic-speech-baseline.md), `scripts/os-baseline.ps1`; seed sets development 201–216, reserved 301–332 (coordinator corrected the module count: ten network modules) | 1027 tests passed at the time, 1 failing from B1 in progress |
| B1 | done: `--speech-metrics`; [old-speech numbers](organic-speech-baseline-metrics.md) seeds 201–204, 7 days: no traceable motive 100 % (97.5 % with a visitor), chat questions 40 % content / 60 % clarify, exact repeats 4–9 % in a week | app-headless 59; hash unchanged with the option |
| U1 | done: chat in a bottom dock (15 % height, full width); `T` opens the typing box (with living on), `Enter` sends and closes, `Esc` cancels; the menu talk moved to `E` → Talk; ui baseline retaken once on the owner's decision | app-game 263, probe 279; checked by a probe session: `key T` → focus line, typed line sent, reply "I have eight loaves.", focus back to world |
| E1 | done: `know::state` — opt-in ledger of time-scoped state beliefs (held_at, learnt_at, stability, decay, root independence, conflicts) | know 64 (T01–T05 named); hashes unchanged |
| E2 | done: `town::admit` — `admit` (support from own view, told chain, inference, or declared deception) and research-only `audit` tags; chronicle kind `UtteranceAudit` | T06, T07 and the stale-merchant fixture named |
| D1 | done: `SpeechEmission`/`HeardSpeech`, `delivery.rs` (clarity by distance, walls, per-word loss keyed by speech and listener) in organic mode | town 144 (T08–T12 named); app-headless 59 (golden hashes) |
| D2 | done (choice a): in organic mode the legacy resident talk (`talk.rs` tell/pass-on, `happen.rs`, `conversation.rs`) transfers nothing and the game's passing lines are silent; facts move only through delivered chat lines | town 152, app-game 265, app-headless 59 |
| U2 | done: bubbles and the dock transcript are projections of the player's own emissions and `HeardSpeech` (gaps kept, unseen speakers unnamed, marker when seen but not heard, dotted whisper); legacy lines suppressed in organic mode | app-game 271, probe 287; T13 named; old-mode ui baseline all rows same; pictures reviewed |
| D3 | done: `--speech-log PATH`, `trace speech PATH` validator | seed 201, 2 days organic: 98 emissions, 160 deliveries, `speech-check ok`; hash unchanged with the log |
| M1 | done: `town::motive` candidates and motives (shortage, hunger, heard need, known fact, greeting), rule score, admission before speech, rate limits | seed 201, 3 days: 178 organic lines, 178 with a motive; T14, T16 named; organic save/resume equal to the straight run. Open: `Answer`/`Decline` not generated by motives (replies still come from the chat's reply path); "flour" missing from the lexicon; the metrics still count legacy talk happenings in organic mode |
| D4 | done: in organic mode `E` → Talk opens the typing box addressed to the person ("Say to NAME:"), no composer, no `soc.exchange` transfer; the ending's tale recall is skipped in organic mode | app-game 274; old-mode ui baseline all rows same |
| U3 | done: probe `state` shows `speech`/`bubble` lines in organic mode (player view), `emit`/`delivery` only with `--research`; command `speech n=N` | probe 296, app-game 274; a live organic probe session showed own lines `to=open`, replies `to=me` with perceived descriptions |
| M2 | done: `mind::heads` (feature registry with unknown bits, five heads), heads in `town::minds` for organic candidates (Rules unchanged, Compare records, Net adds bounded points), `town::scheduler` pending lifecycle with cancel reasons | mind 15, town 169, app-headless 64; T15, T19–T21 and `masked_head_changes_the_act` named. **Null result in natural play:** seeds 201–203, 3 days, `--will net`: 3,674 decisions, masking any head changes 0, the net differs from the rules in 1 — the heads are causal in the paired fixtures only; the rule score dominates until learning (O06) gives the heads weight |
| F2 | done: lingua trade readings — refusal "too much", counter-offer "how about four", stock quantity question, negative have, clarify; `OpenOffer`, `Repair`, `repair()`, `accepted_offer()`, `repair_question()`; "flour" read as wheat (no item added) | lingua 54 (T22–T24, T31, T32 named); no existing reading changed |
| M3 | done: `town::snapshot` built once per instant (drives, hunger, affect, busy, conflicts) read by `Will` (non-rules minds), motives and a `SnapPolicy` adapter (not wired in app-game yet); `review` reports `conflicts_since`; an organic `Tell` is given up, not counted done | overmind 69, town 185, app-headless 64; rules arm unchanged |
| F1 | done: `town::fixtures::flour(with_player)` (feature `fixtures`; `--fixture flour`, `flour-no-player`); item `Kind::Flour` already existed, spoken of as wheat; farmer–keeper liking set by direct adjustment (deviation) | fixtures 5 (T33 named); 1-day organic run: 44 emissions, 131 deliveries, `speech-check ok`; the shortage made a request, but the exchange looped ("Pardon?" to the answer, repeated hourly) — F5 |
| F2b | done: town replies to the trade readings — repair for ambiguous yes, unknown items asked about, quantity answered from admitted belief, bounded haggling (grain 3 coins, floor two thirds, "too much" −1/5, offers at or above the floor accepted atomically); price words added to the lexicon by the coordinator | town 185, app-headless 64, app-game 274; T22, T24, T32, T33 named |
| R1 | done: `lw-perf.ps1 -Speech old|organic|both`; `docs/organic-speech-performance.md` | 5 days, living on: organic costs about 9× the old wall time at 30 people and 16–18× at 100–200 (rules and net alike); p99 tick at 200 people 3.6 ms vs 0.6–0.8 ms. Superlinear: profile after F5 (R1b) |
| F5 | done: follow-through — an understood answer is acted on (no "Pardon?"), an answered motive does not repeat, a request from a liked person is answered with a price (3 coins a unit; a gift at liking ≥ 70, untested) and the sale moves atomically on acceptance | town 188 with fixtures; 1-day flour run: request 12:00, price 12:01, acceptance 12:02, sale; 20 emissions, `speech-check ok`. Wording left to F6 ("pieces of wheat", echoed "Yes gladly.") |
| F6 | done: grain in "measures of", "Yes, gladly.", the seller closes with "Here you are."/"Done." (organic), a refused price is "That is too much." | lingua 57, town 189, app-headless 64, app-game 274; flour run: 12:00 request, 12:01 "The two measures of wheat cost 6 coins.", 12:02 "Yes, gladly.", 12:03 "Here you are." Left: the stranger trader's vocabulary (`trade_words` in speech.rs) lacks wheat — after R1b |
| F3 | done: `scripts/os-flour.ps1`, `docs/organic-speech-flour.md` | A: request, price, hand-over within 180 s, repeats next day; D: two runs identical (T35); E: ledger reconciles, coins 115 of 115. Gaps → F7: the fixture ignores `--seed`, attaches no minds (`--will` without effect), journal empty, no far-farmer variant |
| L1 | done: `mind::predict` — predictions opened on emission (`RequestAnswered`, `SaleMade`, `OfferTaken`), resolved only from what the resident perceived, censored on deadline, deduplicated, Brier recorded before the update; learning only in Net with a learner set | mind 22, town 191, app-headless 64; T26–T28 named. Ablation per 10,000 decisions (seeds 201–203, 3-day warm-up + 3 days), no learning → learning: speech_motive 64 → 829, topic 135 → 60, recipient 0 → 109, floor 34 → 35, inhibit 0 → 0; decisions differing from the rules 8 → 2,121 of about 28,000. **Caution:** 184 of 190 labels were failures, so the heads mostly learned that requests fail; this shows causal weight, not better choices. Promise and loan outcomes not resolved yet |
| F7 | done: the fixture takes `--seed`, attaches minds (`--will net` takes effect), writes the `--log` journal with `TRADE seller buyer kind qty price` lines; variants `flour-far`, `flour-far-no-player` | app-headless 68; rerun: rules — 3 asks, 2 hand-overs, first 180 s after the first ask, two runs identical; net — first hand-over 3,840 s after; far farmer — 11 asks, no trade |
| L2 | done: saves record `fixture=…`; `--save-at` passes the fixture (coordinator); no replay defect found in town or mind | app-headless 72; T35 and three T36 cases named (pending reply, open prediction, mid-sale at four moments). Open: `--resume … --days N` and a straight fixture run count days differently on the command line (the session-level tests compare equal end times) |
| L3 | done: `scripts/os-learn.ps1`, `docs/organic-speech-learning.md` (preregistered; reserved seeds 301–316) | **No hypothesis supported.** H1 (Brier falls) not measurable: the driver prints no prediction records. H2 (adaptive above frozen): no difference, 66.1 % on every paired seed — suspicious, learning may not be reaching the headless arms. H3 (adaptive no worse than rules on the flour slice): not supported — all arms meet the need on 16 of 16 seeds, but the net arms hand over after 3,840 s against 180 s for rules → L4 |
| S2 | done: `know::other` — directed, domain-specific trust (Beta(1,1): mean (s+1)/(s+f+2), uncertainty 2/(s+f+2), halved at 200, 64 per holder), moved only by reports the holder later checked; `OtherView` from seeing, hearing or being told | know 57 (T29, T30 named); old mode unchanged. Not wired into town yet (S3) |
| S1 | done: `overmind::taste` — 2–4 tastes per person from seed and role (off: nothing stored or hashed); `receive_gift` appraises through the receiver's own view (suspicion from a pending request +40, a recent refusal +25, low trust +40/+10, an outsized gift +20/+10; ≥ 40 → suspicion only, else warmth by taste); one effect per event, repeats of a kind halve within a day; greetings never reward | overmind 72 (T25, T27 named). No sweets item: `Sweets` is a taste category only. Not wired into town yet (S3) |
| R1b | done: snapshot no longer pays for drive pressure the motive turn does not read; one pass over things per minute for perceived stock; stands indexed by place; heard log read newest first | organic/old after: rules 4.0×/4.2×/3.8×, net 4.2×/4.4×/3.6× at 30/100/200 people (was 9–18×); p99 at 200 people 1.7 ms (was 3.6); speech logs and hashes identical before/after. 3× target not met: the greeting check's relation lookups need an index in `know` |
| S3 | done: heard stock reports open trust evidence, a sale lets the buyer check and resolves it; promises seen kept or broken counted; a low-trust source's fact is held as `Certainty::Heard`; requests go first to a believed and trusted knower (also in the recipient head's features); a gift is appraised by the receiver and suspicion cools the next reply; the stranger trader names wheat (organic only) | town 198, app-headless 75, app-game 274. Left → S4: social state not in the hash; `resolve_reports` only on the sale path. Lend not treated as a gift |
| V2 | done: `lingua::english::coverage` matrix (meaning assertions, development and reserved sets apart), `docs/organic-speech-english.md` with a 50-sentence sheet for a human grade | development 93 of 116 pass, reserved 35 of 54; worst gaps: "I will sell you…"/"I will buy it" read as promises, predicate adjectives, reported speech, no warning act, "I need X" as an assertion. Twelve expectations were changed after the first run — reviewed in V1 |
| L4 | done: the net delay was a lost answer (a greeting replaced the farmer's pending reply; repeated after an hour) — small talk now yields to a line addressed to its speaker, the floor head holds a line one look at most with a recorded reason; `--will net --learn bandit` does learn in runs; `--predict-log PATH` | mind 22, town 198, app-headless 75; flour hand-over rules 12:04, net 12:05. Reserved seeds 301–316: **H1 supported** (mean Brier 0.165 days 1–3 → 0.055 days 4–6), **H2 null** (adaptive = frozen = 97.9 %: 2–3 requests per seed leave learning nothing to change), **H3 supported**. The root fix in `speech.rs` (`pending.retain`) → G1 |
| S4 | done: organic hash includes tastes and suspicion (trust and OtherView hashed through the society); `resolve_reports` after every stock observation; `know` relation lookup by a sorted per-holder row | app-headless 76, town 198; speech logs byte-identical before/after (seeds 201, 202); organic/old at 200 people 3.44× rules, 3.43× net |
| V1 | done: the five worst gaps closed (`Act::Warn`, `Content::quality`, `Content::source`; offers and acceptances no longer read as promises; "I need X" as a need); `town::repertoire` — receptive after an understood sentence, productive only after grounding, repair asked once per speaker, word and day, bounded working context mentioned → identified → confirmed | lingua 201, town 204, app-headless 76, app-game 274; development 93 → 101 of 116. **Reserved set contaminated:** the worker saw reserved lines while working and ran the set more than once (35 → 38 of 54, no reserved expectation edited) — the reserved set no longer counts as untouched; a fresh one is needed before it is used as evidence. Hash join (`repertoire::hash_all` in `Chat::hash_into`) pending until G1 leaves speech.rs |
| K1 | done (not wired): `town::variants` — sparse per-person preferences by domain (greeting, item word, price custom, saying) from seed and origin; `expose` only when understood, `reinforce` by coordination success, `choose`, `set_origin` for travellers; nothing hashed when off | town 218 (five named tests). Wiring into hearing, outcomes, `Life` and the realizer → K1b after G1 |
| G1 | done: `town::floor` — groups of 3+ within 5 tiles: no line starts over another, the addressee holds the floor 30 s, a queue in order, credit 3 per member (speak −1, others' turns +1, +1 per 20 min), small talk waits 5 min, urgency ≥ 90 breaks the floor (once per 10 min per voice); join on an overheard cared topic with a reason, leave with `TopicOver`/`WorkCalls`/`Walked`; roles addressee/side/bystander, `SpeechTarget::Group`; L4's lost-answer root fixed | town 222, app-headless 76, app-game 274; T38, T39 named. Floor state hash → K1b |
| K1b | done: variants live in `Chat` and are hashed in organic mode; hearing exposes, greetings and sales reinforce; the realizer takes a variation (greeting forms "greetings"/"hello"/"hey" beside today's, item words flour/wheat, timber/wood), every variant reads back the same; floor, repertoire and variants in the organic hash | lingua 202, town 225, app-headless 76, app-game 274. Price custom not realized yet |
| K2 | done: `scripts/os-culture.ps1`, `docs/organic-speech-culture.md` (preregistered; reserved seeds 321–332, 6 days) | H1 supported as written (between-settlement 0.74 vs within 0.03), **but** the settlements already differ by 0.71 on day 0 — seed-drawn customs, not shown drift. H2 (learning changes drift) not supported. Not run: isolated vs migration (no option). Found: the speech log loses lines past 256 emissions a day → D5 |
| D5 | done: `Chat::totals()` (all-time counts, not hashed); the speech log appends after every minute by those totals and writes `speech-log-gap` if anything was lost, which the validator rejects | app-headless 78, app-trace 27, town 226; 6-day busy run: no gap, hash unchanged |
| M4 | done: new candidate kinds `Mutter` (into the air, once per need), `Tell` (news to who is believed not to know; hearsay marked heard), `Remark`, `Thank`/complaint, ask-after; greetings once per pair per half day | town 274, app-game 229 (fixtures 229); seed 201, 3 days: 194 → 351 lines (2.2 → 3.9 per resident per day), greetings 90 % → 50 %, motive share 100 %, `trace speech` ok. **Found:** 41 % of lines repeat the speaker's text within 7 days, only 20 % distinct (old 75–83 %), and `--speech-metrics` measures only legacy lines → M5. The speechlog tests now step by minute and compare with `Chat::totals()` (coordinator) |
| M5 | done: `--speech-metrics` counts organic emissions in organic mode (with a kind breakdown); a told fact, remark or mutter is not repeated to the same listener that day; used surface forms remembered 7 days; 12 phrasings per line | lingua 203, town 230, app-headless 79, app-game 274; seed 201/202: repeats 40.7/38.0 % → 6.9/6.5 %, distinct 19.7/21.4 % → 65.1/64.6 %, motive 100 %. **Caution:** part of the gain came from stacking fillers ("Say, well, this day is good, really.") — the measure was gamed → M6 |
| M6 | done: paraphrases are rewrites read back through the analyser (forms 1–8), at most one marker (forms 9–11), none on greetings or questions | lingua 203, town 230, app-headless 79, app-game 274; seed 201/202: repeats 6.0/7.5 %, **distinct 47.3/47.0 %** (honest, down from M5's gamed 65 %), per speaker 93.9/92.4 %, marker share 14.5/11.0 %. Talk is still greeting-heavy ("Hey there.") and the analyser reads few rewrites — the next language work |
| G2 | done: no divergence — the game drives `Life` exactly as headless; the probe world is 16 people, and its afternoon is simply quiet (game = headless per two-hour window: 28, 10, 4, 5, 0; default world 58, 10, 7, 7, 6) | app-game 276 (298 with probe), two tests in `organic_tests.rs`. Open: afternoons are thin — talk clusters at waking and in the evening |
| Gate | workspace 1354 passed, 0 failed; app-game with probe 296; old-mode ui baseline all rows same | 2026-12-14 |
| F4 | done (coordinator, live probe session, `--living on --speech organic --seed 1`): typed at the inn — "Do you have flour?" → "I have ten measures of flour."; "How much is it?" → "The flour costs 3 coins."; "That is too much." → "The flour costs 2 coins."; "How about two coins?" → "Here you are." (purse 40 → 38); "Do you have zorbleberries?" → "What is a zorbleberry?". **Found:** apart from trade, residents say almost only greetings, and in 90 afternoon minutes nobody spoke → M4 | workspace 1340 passed, 0 failed (before K1b) |
