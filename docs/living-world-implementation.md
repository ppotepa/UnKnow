# Living world · implementation graph

**A plan, 2026-12-14. Nothing in it is built yet.** It turns the owner's mandate *UnKnow — Living World & Autonomous Cognitive Architecture* (received 2026-12-14, milestones F00 to F14, first playable scenario *The Road to Somewhere*) into packets that one coordinator hands to Sonnet and Haiku workers, in an order given by a graph. The rules for packets in [demo-stage1.md](demo-stage1.md) and the [packet skill](../.claude/skills/packet/SKILL.md) apply. Decisions this plan needs are proposed in [Foundation §19.8](FOUNDATION.md#198-living-world-mandate--proposed-2026-12-14); no packet that depends on one starts before the owner confirms it.

**What the mandate asks, in one line.** The world is the source of experience; each person's own small recurrent mind is the source of intention; English is the interface; validated actions are the source of change.

**First result — TALK (F07 + minimal F08).** The player types English in a chat that is always open, a resident hears it in space, understands what it can, answers (or not) after a delay that depends on its state, and the player can ask about one real object on the inn table. Rule policies still decide; the network runs in `compare` mode.

**Full result — ROAD (F12).** *The Road to Somewhere* runs with and without the player: residents learn from observed outcomes, use real wood, tools, food and coins, clear forest and build or fail to build a road for reasons the chronicle shows; the run saves, resumes and replays to the same digest.

## Progress

| Packet | State (2026-12-14) | Checked by the coordinator |
|---|---|---|
| B0 baseline | done: `scripts/lw-baseline.ps1`, [baseline](living-world-baseline.md); 32 seeds × 7 days, strict replay 32/32, twice with identical digests | workspace tests not complete then (lingua mid-edit) |
| C1+C3+L1 `mind` | done: topology P64/P128/P256, fixed-point recurrence, module masks, bandit and TD learners, credited ids, encode/digest | 10 tests |
| C2+C4+C5+L2 minds in `town` | done: `town/src/minds.rs`; `--will rules\|net\|compare`, `--learn off\|bandit`; outcome = plan carried out (+1) or given up (−1), observed by the person | defaults keep hashes; net_max 20 changes 13 of 436 weighings (3.0 %), with Executive masked 0 of 429 |
| E1 affect | done: `overmind::affect`, Feelings in Society beside sim's tension (no channel stored twice), appraisal of promises, gifts, insults, losses; `--affect off\|on` | off equals golden hashes on seeds 1–3; held fear: 0 conversation starts against 30 |
| M1 memory, M2 provenance | done: `know::episode`, `know::context`, reconsideration; provenance tests; feelings toward one person of the same valence no longer contradict | know 51 + 6 tests. Open: Liking vs Fear still contradict as beliefs (mixed feelings live in Affect) |
| G1–G3 English | done: `lingua::english` (analysis and realization here, not in `phrase`), 115 concepts | 43 lingua tests: 209-row parse table, 2,037-plan round trip, ≥500 realizations, Unicode fuzz. Open: negated Refuse, alternate readings |
| O1, O2 things | done: `world::things`, `town::handle` (visible, reachable, examine, take, put, give; hidden owners stay hidden) | 15 + 6 tests |
| X1 terrain | done: `world::terrain` (chunk revisions, trees, regrowth), sim re-plans held routes on change | sim 63, world 21 tests |
| E2 ledger, living | done: `town::ledger` (coins, recipes, fell, sell atomic, reconcile), `town::living` (seeded things, meals, work, harvest, regrowth); `--living on` | 10 days seed 1: reconcile ok, coins 630 of 630, loaves 113 made and eaten |
| P1+P2 road project | done: `town::project`, hooked into the morning with home→work walks | 6 tests. On ordinary genesis towns no road is proposed: no barrier, no need |
| S3/R1 scenario road | done: `genesis::road` (town, hamlet, forest band; detour 3.2–4.0× straight), `--scenario road`, [demo-road](demo-road.md) | town worlds unchanged on seeds 1–32 |
| P1b project fixes | done: need summed over everyone on a route, pledges from liking and a civic term, tool loans returned at the end; ties passed from `Life` each morning | 12 tests. Sweep seeds 1–16, 30 days: a road proposed in 16, Done in 4 (seeds 1, 8, 9, 11), the rest abandoned with stated causes (mostly StalledTooLong after 0 or 5 of 5–8 tiles) |
| T1+T2+G4 chat engine | done: `town::speech`, `town::reply`; hearing by distance, rooms, volume; one listener notices an unaddressed greeting or question; grounded replies, sales, loans, promises, road support; `--script` | the eight mandate lines get grounded replies on seeds 1–3; a sale goes through `Ledger::sell`. Open: wording ("Just so you know, …"), script times only on the first day, workplace stock |
| L3 supplier experiment | done: [exp-supplier](exp-supplier.md) | H1, H3–H5 pass; H2 failed as preregistered (7 of 16 dev seeds; where the frozen mind already chose well a tie was the best possible). After reversal the adaptive mind picks the better supplier 100 % |
| S1+S2 save/resume | done: input-sourced checkpoint (L7), `--save-at`, `--resume`; tampering rejected | resumed equals uninterrupted at idle, mid-conversation, mid-project and around learning; 30-day road save resumes in 247 ms |
| T3–T5, O3 game chat | done: free English line in the side (default), menu composer on T, grapheme editing, Backspace/Delete/Home/End and Ctrl+V from the platform, repeated remarks collapsed, table examine; `--living`, `--scenario` in the game | app-game 249 tests; ui-baseline digests all the same; pictures looked at (player says "Hello 🙂", the cook turns and answers "Good day."; "On the table: bowl x2, notebook.") |
| research mode | done: `--research` panel: affect, module bars, decision explanation, deliveries, ledger, CPU time; GPU "unavailable" | picture looked at. Open: module bars show 1 for low activations (scale) |
| R2+R3 culture | first pass done: `town::culture`, `--culture`, `--probe`, `--swap-starts` | seeds 1–8, 30 days: no divergence between the settlements (4–31 lived events per run); differences follow the people's starting values when swapped. A second pass feeding everyday interactions is in work |
| PROBE | done: a text server in the game (`--features probe`, `--probe-port`, `--no-window` deterministic), [probe](probe.md), `scripts/probe.ps1`, skill `probe`; it replaces screenshots as the routine check (owner, 2026-12-14) | 260 tests with the feature; a real session walked to the inn, greeted and bought bread |
| ROOMS | done: room layout moved from the renderer to `world::rooms`; Living seeds things on that furniture and the game draws them; residents quote and sell the workplace's stock; probe client UTF-8 | found by the first probe session; checked by probe: examine lists the table, a loaf bought for 2 coins (purse 40 → 38), "Hello 🙂" intact; ui-baseline all rows same |
| CULTURE2 | done: everyday resident interactions feed culture (mapping in `culture.rs`); `--culture` recorded in saves | 2,386–3,836 lived events per 30-day run (seeds 1–8). Politeness gap between the settlements moves 3–12 points in 6 of 8 seeds; other norms 0–4; probe answers identical on and off in 7 of 8 seeds; swapped starts flip the gaps. No behavioural divergence yet. Road goldens retaken after ROOMS. Workspace: 975 tests pass |
| ROADFIX | done: causes found and fixed in `project.rs` (the axe holder was never asked or lent; one step per worker per day; a second road split the crew; a tool is now passed around the crew within a step; the last pledge place is kept for a holder of a tool the crew lacks); constants untouched | sweep seeds 1–16, 30 days: road Done in 16 of 16 (was 4). Scarcity stays: all food runs out about day 66 |
| TOWNLEARN | done: promises kept or broken, loans returned, and meals bought become outcomes for the person who observed them (stable ids, deduplicated); direct reply wording, road replies give an opinion with a reason | seeds 1–3 with the inn script: 8 broken promises settled each in 10 days where nothing was credited before. Open: greetings do not vary by time of day (needs lingua) |
| probe commands | `help`, `inventory` added; docs corrected to the game's real output | 11 probe tests |
| PERF | done: `scripts/lw-perf.ps1`, [perf](living-world-perf.md): all features on (road scenario) 1.7× the default run's time per simulated day | peak memory and p50/p95 tick latency not measured |
| iteration 2 | done: road crews finish (16 of 16), paired controls `--without`, residents' minds weigh in on answering (delay shifts on 6 of 24 lines, 0 with the Executive masked), outcomes from promises, loans and meals, negated refusals and greetings by time of day, `/w /c /s /to` in the chat line, `--timing` (tick p50/p95, sampled peak memory), run records carry the new options, probe commands `help inventory close whisper`, state lines for projects, research bars | workspace 1012 tests pass, probe feature 272, ui-baseline all rows same |
| playtest 1 | [report](playtest-1.md): 17 faults found by a probe session; 8 of the probe-side faults fixed. Open: a resident answering "How goes the road?" is tested only in the town fixture, not shown in a real session (the inn is empty at noon on seeds 1–2); questions about things the resident does not keep (sword, well, axe) still get the clarify reply; the keeper's ambient complaints repeat every 3 minutes; Who-are-you gives no role; examine duplicates (two bowls on one tile) | |
| CULTURE90 | done: [exp-culture-long](exp-culture-long.md), 72 runs of 90 days (road scenario, seeds 1–8, culture on, swapped starts, culture off) | preregistered test (a norm's gap between the settlements changes sign or grows by more than 10 points in at least 6 of 8 seeds, the same way with and without swapped starts): not met by any norm; politeness meets it only with swapped starts (5 of 8, sign changes); probe answers equal with culture on and off. No divergence driven by lived experience yet |
| later | F14; a state-image save; resident speech in the chat by the minds; road completion rate | |

## 1. Rules the whole graph keeps

| | Rule | How it is checked |
|---|---|---|
| W1 | Core crates stay integer: activations, weights, deltas and affect are `kernel::fx::Fx` or bounded integers. No float anywhere in `kernel`, `world`, `sim`, `know`, `lingua`, `phrase`, `talk`, `overmind`, `town`, `mind`. | Clippy lint `float_arithmetic` denied in those crates; a search for `f32`/`f64` finds none. |
| W2 | Every piece of new authoritative state is in the versioned domain digest and in the save from the packet that adds it, not later. Caches and presentation are not. | Each packet's tests include "digest changes when this state changes, not when a cache is rebuilt". |
| W3 | A mind proposes; the executor (`overmind::apply`, `town` errands, `sim`) validates. A mind never writes the world, another mind, or a resource. | Tests try an illegal proposal and see a logged rejection with its reason. |
| W4 | A person learns only from what it perceived. Rewards carry an outcome id; an id is credited once, also across replay and save/resume. | Unobservable-outcome control and duplicate-outcome tests in F03. |
| W5 | The rule policies stay runnable and are the control: `--will rules|net|compare` and `--learn off|on`. With `rules` and `off`, the decision trace of One More Bowl equals the baseline of wave 0. | Headless baseline digest table, run at the end of every wave. |
| W6 | Free text is perception, never a command. Nothing typed edits the map, a stock or a project directly. | Tests type `build a road` and see no terrain change. |
| W7 | The player sees what the character could know (decision 37). Research mode is a flag; ordinary NPC decisions never read it. | Widget models read only the player's own state; `--research` off gives identical digests. |
| W8 | No network, no language model, no GPU in any packet of this graph. | Dependency audit at wave end. |
| W9 | Every packet reports executable size; waves 5, 9 and 10 also report memory, p50/p95 tick latency and throughput on the bulk profile. | `scripts/` measurement, recorded in LOG. |

## 2. Who builds what

The coordinator (Opus) writes interfaces and packets, writes the **joining code** (module registration in `lib.rs`, `Cargo.toml` edges, digest version bumps, CLI wiring), reviews every diff, runs the full checks, updates documents and commits once per wave.

| Model | Takes | Examples here |
|---|---|---|
| **Sonnet** | numerics, recurrence and learning, state machines, schedulers, parsers, `unsafe` in the platform adapter, anything that changes what a decision means, save formats | C1–C4, E1, L1–L2, M1, G1, G3, G4, T1–T3, O1–O2, X1, E2, P1–P2, S1–S2, R1–R2 |
| **Haiku** | tables and catalogues, fixtures and scenario files, test-only packets against a fixed interface, scripts that run and tabulate, widgets with a given model, documents | B0, C5, L3, M2, G2, T4–T5, O3, X2, E3, P3, S3, R3 |

**Escalation.** A Haiku packet that misses its gate gets one corrected packet; a second miss goes to Sonnet with the first diff attached. A Sonnet miss is fixed by the coordinator in joining code or re-cut into two packets. No packet is re-sent unchanged.

**File ownership.** Packets that run together own disjoint files. New mechanisms go into new module files (`town/src/project.rs`, not `town/src/lib.rs`), so that parallel workers do not collide; the coordinator adds the `mod` line. Each worker builds into `D:\Temp\lw-<packet>`.

## 3. Build order

```
  0  B0 baseline (Haiku) + coordinator: commit tree, §19.8 confirmed
  |
  1  C1 mind crate: state, topology, encode, digest (Sonnet)
     C2 town lifecycle: per-person mind binding, scheduler order 1-7 (Sonnet)          F01
  |
  2  C3 recurrence + module masks (Sonnet)   C4 NetWill / NetPolicy adapters (Sonnet)
     C5 feature table, fixtures, --will flag (Haiku)                                   F02
     E1 affect, relations, appraisal, Tension as projection (Sonnet)                   F04
  |
  3  L1 learner (Sonnet)  L2 observed outcomes (Sonnet)  L3 supplier experiment (Haiku) F03
     M1 episodic memory, working context, reconsideration (Sonnet)                     F05
     M2 provenance tests (Haiku)
  |
  4  G1 English analysis (Sonnet)  G2 lexicon and corpus (Haiku)
     G3 realization (Sonnet)       G4 personal vocabulary (Sonnet)                     F06
  |
  5  T1 spatial speech (Sonnet)  T2 conversation lifecycle and deadlines (Sonnet)
     T3 Unicode text entry (Sonnet)  T4 chat widget (Haiku)  T5 headless say (Haiku)  F07
     O1 things store (Sonnet)  O2 examine and act (Sonnet)  O3 inspection UI (Haiku)  F08
     ===> first result TALK: owner plays it
  |
  6  X1 mutable terrain, route revisions, trees (Sonnet)  X2 forest fixtures (Haiku)  F09
  |
  7  E2 ledger, recipes, consumption (Sonnet)  E3 recipe tables, balance report (Haiku) F10
  |
  8  P1 projects from shared needs (Sonnet)  P2 road tasks on terrain (Sonnet)
     P3 paired fixtures and seed sweep (Haiku)                                         F11
  |
  9  S1 save and resume (Sonnet)  S2 replay equivalence (Sonnet)  S3 --scenario road (Haiku) F12
     ===> full result ROAD
  |
 10  R1 two settlements and travel (Sonnet)  R2 local norms (Sonnet)  R3 probes (Haiku) F13
  |
 11  F14 is planned only after the measurements of wave 10.
```

Waves 6 and 7 can start while wave 5 is played and reviewed: they touch `world`, `sim` and the stock code, not talk. Wave 5 waits for the interface graph's **SAY** packet ([ui-implementation.md](ui-implementation.md)); T4 replaces SAY's composer as the primary path and keeps it as an option (proposal L4). The [music graph](music-implementation.md) is independent.

## 4. The packets

Each entry gives the owner of files, the interface the coordinator will fix in the packet, and the gate. Signatures are a sketch; the packet carries the exact ones, checked against the tree on the day it is sent.

### Wave 0 · F00 baseline

**Coordinator first.** The tree holds 84 uncommitted files (+6,020 lines) from earlier work; they are reviewed and committed, or the owner says otherwise, before any packet. Then §19.8 is confirmed.

**B0 (Haiku)** — owns `docs/living-world-baseline.md`, `scripts/lw-baseline.ps1`.
Runs `cargo test --workspace --locked`, the bulk headless build, a 7-day One More Bowl sweep on seeds 1–32 with strict replay; records revision, test totals, digests per seed, binary sizes, tick latency; and a table *concept in the mandate → type that owns it today* (`Situation`, `Weighing`, `Will`, `Policy`, `Tension`, `know` evidence, `world::Map`, `sim::path::bfs`, stock and trade, commitments, conversations). Gate: the script runs twice with identical digests.

### Wave 1 · F01 a mind per person

**C1 (Sonnet)** — owns new `crates/mind` (depends on `kernel` only).
```rust
pub struct MindId(pub u32);
pub struct Topology { /* shared, immutable: units, CSR edges, module ranges, sign per edge */ }
pub struct Profile { pub units: u16, pub degree: u8 }            // 64, 128, 256 first
pub struct MindState {                                            // private, per person
    pub h: Vec<Fx>, pub focus: Option<u32>, pub delta: Vec<(u32, Fx)>,
    pub pending: Vec<Prediction>, pub trace: Vec<(u32, Fx)>, pub stream: u64, pub version: u16,
}
impl MindState { pub fn new(t: &Topology, seed: u64, who: u32) -> Self;
                 pub fn encode(&self, out: &mut Vec<u8>); pub fn decode(b: &[u8]) -> Result<Self, Bad>;
                 pub fn digest(&self, h: &mut Hash64); }
```
Gate: encode/decode round trip; two persons from one topology share no mutable buffer; same seed gives the same bytes.

**C2 (Sonnet)** — owns new `crates/town/src/mindstep.rs`.
Binds `PersonId → MindId` at genesis; runs the seven-step order of the mandate (§2.2) at each commit boundary, with stable tie-breaking by `PersonId`; minds are passive here (they receive observations, propose nothing). Domain digest v3 includes all mind states. Gate: One More Bowl's decision trace equals B0 on all 32 seeds; only the domain digest version changes.

### Wave 2 · F02 recurrence with a causal role, F04 affect

**C3 (Sonnet)** — owns `crates/mind/src/net.rs`, `mask.rs`.
`h' = sat((1 − leak)·h + leak·act(Wx·x + Wh·h + b))` in `Fx`, sparse CSR, update order fixed, saturation at ±1, explicit inhibitory edges. Modules as unit ranges: sensory, attention, association, working memory, emotion, social, prediction, motivation, executive, language plan. `Mask` disables a module (ablation) or freezes its parameters. Gate: golden activations for a fixed input; a masked module's units stay at zero; cost counter `N·d` per sweep reported.

**C4 (Sonnet)** — owns `crates/town/src/netwill.rs`, `crates/overmind/src/netpolicy.rs`.
`NetWill: Will` and `NetPolicy: Policy` encode `Weighing` / `Situation` into the input vector (layout from C5), run sweeps, read option scores from the executive range, keep rule scores as prior (`score = rule + net`, net bounded), return a bounded explanation (inputs, scores, choice). `Compare` runs rules and records the net's choice. Gate: with zero net weights, choices equal `Rules`; paired run with attention or executive masked changes a measured share of choices on fixtures (the share is reported, not fixed in advance).

**C5 (Haiku)** — owns `crates/mind/src/layout.rs` (a table), `crates/app-headless` flag `--will`, fixtures in `crates/town/tests/weighings/`.
Gate: the layout hash is stored in the mind version; fixtures load.

**E1 (Sonnet)** — owns new `crates/overmind/src/affect.rs`.
One authoritative `Affect { valence, arousal, control, channels: [Fx; 12] }` per person, directed `Relation { familiarity, trust, liking, respect, resentment, obligation, reliability }`, `appraise(event, expectation, relation, temperament) -> AffectDelta`, decay and recovery per channel. `Tension` becomes `Affect::tension()` for old consumers. Mixed feelings allowed; `know` contradiction rules audited so two compatible feelings toward one person do not contradict. Affect feeds the net's emotion range and gates willingness to talk and interruption threshold. Gate: with no new events the projection reproduces the old tension on B0's seeds within a stated bound (or the decision trace change is listed and accepted by the coordinator); a controlled affect change changes a talk decision and recovers.

### Wave 3 · F03 learning, F05 memory

**L1 (Sonnet)** — owns `crates/mind/src/learn.rs`.
```rust
pub struct Prediction { pub decision: u64, pub action: u16, pub expect: Fx, pub eligible: Vec<u32>, pub expires: u32 }
pub struct Outcome { pub id: u64, pub decision: u64, pub value: Fx }   // only what the person saw
pub enum Learner { Off, Bandit { rate: Fx }, Td { rate: Fx, gamma: Fx, lambda: Fx } }
impl MindState { pub fn expect(&mut self, p: Prediction); pub fn observe(&mut self, o: &Outcome, l: &Learner) -> Option<Update>; }
```
Bounded delta per update, clamp per weight, decay toward the prior, a set of credited outcome ids (bounded, persisted). First learner is the contextual bandit and is named so; TD comes only if the bandit is measured. Gate: frozen control changes no weight; a credited id is never credited twice; round trip with pending predictions.

**L2 (Sonnet)** — owns `crates/town/src/outcome.rs`.
Turns executed results into per-person `Outcome`s through perception: food eaten, delivery came or did not, promise kept or broken, report later confirmed or corrected. No outcome for what the person could not see. Gate: the unobservable counterpart produces no `Outcome`.

**L3 (Haiku)** — owns `crates/app-headless/src/exp_supplier.rs`, `docs/exp-supplier.md`.
Two suppliers with different reliability; reversed; unobservable. Runs rules, net frozen, net learning on seeds 1–32 (dev) and 101–132 (held out, fixed now); tabulates realized outcomes. Negative results are reported as they are.

**M1 (Sonnet)** — owns `crates/know/src/episode.rs`, `context.rs`.
Episodes (participants, place, time, frame, salience, affect, cause ids) with consolidation and bounded eviction; per-conversation working context (referents, pending questions, turn owner); retrieval by cue, recency, relevance; commitments keep their reasons, and a correction re-weighs a plan that depended on the corrected belief without undoing finished deeds. Gate: existing `know` tests unchanged; the blocked-road correction scenario from the mandate (§5).

**M2 (Haiku)** — owns `crates/know/tests/provenance.rs`.
Shared-origin reports count once; missing roles stay unknown; two events on one day stay separate; two compatible feelings toward one person coexist.

### Wave 4 · F06 English as the interface

**G1 (Sonnet)** — owns `crates/lingua/src/english/` (new folder).
```rust
pub trait LanguageEngine {
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis;      // candidates, unknown spans, missing roles
    fn realize(&self, plan: &SpeechPlan, cx: &LanguageContext) -> Realization; // text, concepts used, losses
}
pub struct Utterance { pub act: SpeechAct, pub frames: Vec<Frame>, pub referents: Vec<Referent>, pub qty: Option<Qty>, pub time: When }
```
Tokens: Unicode-safe, contractions, punctuation, emoji as cue tokens. Coverage exactly the mandate's list (§6.2): greetings, names, activities, needs, objects and owners, places, offers, prices, quantities, requests, promises, reasons, assertions, yes/no and wh-questions, negation, time, clarification, farewell, and the follow-ups *How much is it? / What about tomorrow? / Can I borrow it? / Why? / Who told you that?*. `Frame` is extended only where a test needs it. Gate: parse table of ≥ 150 inputs with expected frames; unsupported syntax gives `Analysis::Unsupported` with the span.

**G2 (Haiku)** — owns `crates/lingua/src/english/lexicon.rs` (const tables), `scripts/lw-corpus.ps1`.
Concepts, senses, forms, valency; the grounded realization corpus (≥ 500 unique) as a regression screen only.

**G3 (Sonnet)** — owns `crates/phrase/src/plan.rs`.
`SpeechPlan { intent, content, evidence, audience, register, urgency, gesture }` → English within a person's productive vocabulary; the existing rule voice stays as control. Gate: paired round trip `realize → analyze` preserves negation, roles, numbers, time, commitment and confidence on the G1 table.

**G4 (Sonnet)** — owns `crates/know/src/words.rs`.
Receptive and productive sets per person, start sets by job and history, acquisition from grounded exposure; an unknown word lowers confidence or asks for clarification. Gate: two persons with different sets understand one line differently.

### Wave 5 · F07 living chat, F08 real objects — first result TALK

**T1 (Sonnet)** — owns `crates/town/src/speech.rs`.
`SpeechEvent { id, speaker, text, volume: Whisper|Say|Call, addressee: Option<PersonId> }`; recipients by distance, room and door, attention and workload; per listener `InRange | Heard(partial) | Understood | Attentive | Responding | Ignored`. Listeners analyse what they heard through G1 with their own context. The structured transfer stays as a labelled control. Gate: public versus private; speech into empty space gets no answer; bystander hears part.

**T2 (Sonnet)** — owns `crates/town/src/lifecycle.rs`, joins `conversation.rs` with the coordinator.
Notice, engage, listen, plan, speak, yield, interrupt, close, resume; deadlines in game time from complexity, uncertainty, fatigue, arousal, urgency (greeting 0.3–1.2 s, simple query 0.8–2 s, hard 2–6 s as starting values); a pending reply is reconsidered or cancelled when its context changes; one turn owner per conversation; direct, group and autonomous talk through the same path. Gate: no reply storm with six listeners; farewell releases at once; headless gives the same decisions without sleeping.

**T3 (Sonnet)** — owns `crates/platform/src/lib.rs` (text event), `crates/platform-win32/src/lib.rs`, `crates/present/src/font.rs` (fallback glyph).
`Key::Char(char)` from UTF-16 with surrogate pairs, paste, a line editor with cursor and grapheme backspace (emoji with modifiers and ZWJ as one), a documented fallback glyph for missing emoji. Gate: a test string with Polish letters, emoji and ZWJ sequences survives typing, editing and storage byte for byte.

**T4 (Haiku)** — owns the chat widget files named by the interface graph after SAY, per the [ui-widget skill](../.claude/skills/ui-widget/SKILL.md).
Always-visible input, channel (say, whisper, call) and addressee shown separately from the inspected person, speaking and hesitation marks, research mode panel for delivery. Gate: [ui-shot](../.claude/skills/ui-shot/SKILL.md) pictures at three frame sizes pass [ui-review](../.claude/skills/ui-review/SKILL.md).

**T5 (Haiku)** — owns the script reader of `app-headless` (`say`, `whisper`, `call`, `to`, `examine`, `take`) and `scenarios/talk/*.txt`.
The headless driver goes through the same text path as the game (W6). Gate: the eight example lines of the mandate (§12.1) run as a script; tests assert grounded effects, not sentences.

**O1 (Sonnet)** — owns new `crates/world/src/things.rs`.
`ThingId`, kind, `Where { Tile, In(ThingId), On(ThingId), Held(PersonId), Room(PlaceId) }`, material, condition, quantity, owner, visibility; one authoritative contents list; no cycles, no negative or duplicated quantities. Seeded from today's room furniture. Gate: conservation and cycle tests.

**O2 (Sonnet)** — owns `crates/sim/src/reach.rs`, `crates/town/src/handle.rs`.
What is visible and reachable from where one stands; examine, take, put, open, use, each checked; residents perceive objects into `know`; *Whose notebook is this?* is answered from the listener's own evidence, or with *I don't know*. Gate: closed barrel hides contents; ownership unknown stays unknown; transfer keeps ownership.

**O3 (Haiku)** — owns the hit-test request in `app-game/src/pointer.rs` and an inspection widget.
Clicking the table lists what the character sees on it.

**Coordinator after wave 5.** Plays TALK, takes pictures, sends the owner a build and the list of what is not yet there. The owner's play notes may re-cut waves 6–10.

### Wave 6 · F09 mutable terrain

**X1 (Sonnet)** — owns `crates/world/src/terrain.rs`, `crates/sim/src/path.rs`.
Chunked runtime terrain over the seeded map with a revision per chunk; `TerrainEdit` committed by the executor; routes carry the revisions they used and are re-planned when one changes; wild indexes and occupancy updated. Trees as things with size, yield, regrowth by time and season; walkable forest floor versus dense thicket. Gate: path equals reference `bfs` on 1,000 random edits; a planned route over a felled or blocked tile is re-planned; regrowth never adds wood without elapsed time.

**X2 (Haiku)** — owns forest fixtures and map files for tests: the 96–128-tile map with the barrier and the second settlement's edge.

### Wave 7 · F10 a real economy

**E2 (Sonnet)** — owns `crates/town/src/ledger.rs`, `recipe.rs`.
One ledger of things and coins; recipes (fell: tree + axe + labour → wood + tool wear; saw: wood → planks; bake: flour + fuel → bread); consumption by need; spoilage and wear; imports only as declared events. Price logic (stock, trust, mood) kept and audited. Gate: every quantity at day end is explained by its events; no negative stock; coins conserved without a declared mint or sink.

**E3 (Haiku)** — owns recipe tables and `app-trace` balance report (sources and sinks per day).

### Wave 8 · F11 the road

**P1 (Sonnet)** — owns `crates/town/src/project.rs`.
`Project { id, kind, site, tasks, reserved, participants, causes, state }`, tasks with dependencies, reservation and escrow, commitments through `town::commitment`; a need for a road arises from measured travel cost or blocked trade, is proposed and argued through speech plans, and can stall, be revised or be abandoned. Gate: no task completes without its labour, tool and materials.

**P2 (Sonnet)** — owns `crates/town/src/build.rs`.
Road steps as checked terrain edits with time and tiredness.

**P3 (Haiku)** — owns `scenarios/road/` fixtures and the sweep.
Feasible fixture, no axe, no wood, nobody willing, with and without the player; completion and failure rates on 32 dev seeds with the causes the chronicle gives.

### Wave 9 · F12 save, resume, replay — full result ROAD

**S1 (Sonnet)** — owns `crates/town/src/save.rs` through the `platform::Storage` port.
Versioned, all canonical state (minds, learner, pending predictions and credited ids, affect, memory, things, terrain, ledger, projects, timers, conversations); policy version, catalogue hash, numeric format, seed; incompatible saves rejected with a reason.

**S2 (Sonnet)** — owns replay tests in `app-headless`.
Save at idle, mid-conversation, mid-project, before and after a learning outcome; resumed run equals uninterrupted run in digest and ordered events. Chronicle `TOWN-RUN-3`.

**S3 (Haiku)** — owns `--scenario road`, README controls, `docs/demo-road.md`.

### Wave 10 · F13 two settlements

**R1 (Sonnet)** — two localities in genesis with separate trait distributions; travel carries goods, memories, words and commitments; news moves only with people.
**R2 (Sonnet)** — local norms as slow learned expectations (help to strangers, reciprocity, politeness, trust calibration) from experienced interactions, with within-town variation.
**R3 (Haiku)** — matched probes: same priors with different histories, different priors with shared history; distributions, not anecdotes.

## 5. How the coordinator runs a wave

1. Write all packets of the wave from the current tree (packet skill), send the parallel ones in one message.
2. While workers run, write the joining code and the wave's integration test.
3. On each report: read the whole diff, then `cargo test --workspace`, clippy, the B0 control table (W5), pictures where something is drawn.
4. Escalate or re-cut per §2; never re-send a packet unchanged.
5. Update this file's progress table, §19 decisions with dates, LOG.md (no cost figures); commit once.

## 6. Not in this plan

F14 (more buildings, ecology cycles, long histories, 1,000 residents) is planned after wave 10's measurements. Weather, wildlife and seasons beyond tree regrowth come only with a causal test. A GPU path is not planned.
