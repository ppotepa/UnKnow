# One More Bowl · implementation graph

**First playable build, 2026-12-14.** The [play guide and verification report](demo-play.md) maps the implemented parts and the remaining work. Both lengths can reach dinner and the following morning. See [the design and recorded cases](demo-one-more-bowl.md) and [Foundation §19](FOUNDATION.md#19-decisions). The graph retains the original packet boundaries and their full acceptance targets. **New** identifies files proposed at the planning stage. The play guide lists the paths that shipped in this iteration.

**First playable result — EVE.** Start at noon with a bowl and one evening to secure a place. Two households can make different offers. A rumour can keep a worker away. A conversation can change that decision. The player can also ignore the story. At the bell, show the selected table or the public bench.

**Full demo — WEEK and QA.** Give the same town seven days. Let people recall local accounts, seek the player out and retell something they actually learned about the newcomer. The ending still works in silence. A job, drink, specific legend or creature is never a condition for finishing.

## 1. Build order

An arrow means the upstream contract and its tests must be available to integrate the downstream packet. Parallel branches can start from agreed interfaces. Dotted arrows describe an optional extension and its additional checks. This graph orders development. A character can revisit the same decision many times during play.

```mermaid
flowchart TD
    BASE["BASE · Capture two failing cases"]
    API["API · Contracts, IDs, replay versions"]
    REF["REF · Safe loss of detail"]
    MEM["MEM · Evidence and belief changes"]
    REVIEW["REVIEW · Reconsider open actions"]
    TALK["TALK · Ask, challenge, corroborate"]
    TIME["TIME · Clock and closing bell"]
    PACT["PACT · Commitments and resources"]
    HOME["HOME · Host offers and reservations"]
    PLAY["PLAY · Script the real player"]
    EVE["EVE · One playable evening"]
    TALE["TALE · Past, cues and retellings"]
    INIT["INIT · Residents approach the player"]
    WEEK["WEEK · Seven days and an epilogue"]
    JOB["JOB · Optional paid substitution"]
    QA["QA · Replay, reachability and balance"]
    BASE --> API
    API --> REF
    API --> TIME
    API --> PACT
    API --> PLAY
    REF --> MEM
    MEM --> REVIEW
    MEM --> TALK
    MEM --> TALE
    TIME --> HOME
    PACT --> HOME
    REVIEW --> EVE
    TALK --> EVE
    HOME --> EVE
    PLAY --> EVE
    REVIEW --> INIT
    TALK --> INIT
    TALE --> INIT
    EVE --> WEEK
    INIT --> WEEK
    WEEK --> QA
    EVE -.-> JOB
    JOB -.-> QA
```

| Integration point | What can run in parallel | What must be demonstrated |
|---|---|---|
| [Baseline and contracts](#2-baseline-and-contracts) | Capture both incidents independently, then agree on identities and record shapes | A test can distinguish an incorrect accusation from a stale decision. |
| [Information](#3-information-and-decisions) | REF then MEM, followed by REVIEW and TALK | Two versions of one incident can change a future action without inventing evidence. |
| [Time and agreements](#4-time-and-agreements) | TIME and PACT, followed by HOME | Time can advance safely. Two people cannot spend the same resources. |
| [Player and first evening](#5-player-and-first-evening) | PLAY can start as soon as API is agreed | One seed, two reachable tables, one bench outcome, all through ordinary actions. |
| [Living town](#6-living-town) | TALE can start after MEM. INIT can proceed alongside EVE. JOB can proceed alongside WEEK. | Remembering, believing and repeating an account can produce three different outcomes. |
| [Verification](#7-verification) | Each packet adds its own tests. QA combines them. | Outcomes reproduce and the game remains completable with optional systems off. |

## 2. Baseline and contracts

### BASE

**Where** — [lingua tests](../crates/lingua/src/tests.rs), [town tests](../crates/town/src/tests.rs), [headless integration](../crates/app-headless/src/stage.rs), [existing batch commands](demo-one-more-bowl.md#second-reading-of-the-same-128-chronicles).

Capture the smallest deterministic fixtures before editing the rules. Retain the old logs and tool hashes externally to the shipped game. Keep reviewed expected facts, participants and causes in the tests. Event numbers below locate the original observations only.

| Case | Recorded sequence | Independent regression test |
|---|---|---|
| Gavin, seed 127 | #3089 → #3102 → #3103 → #3191. A boar became “someone” during a retelling and reached the board. | Force the patient role to blur. No human victim, accusation, penalty or automatic reward for an unidentified animal. A later exact account can settle the right request once. |
| Kana, seed 1 | #1791 → #1803 → #2121 → #2124 → #2343. A second path #1791 → #1942 → #1983 → #2158 reached Kana before the vacancy was posted. | Inject an ambiguous danger report and then credible contrary evidence. Repeat with a weak source and with two independent reasons to stay away. |

**Acceptance** — Both regressions can be reproduced without depending on random order in a full week. Fixing Gavin may remove the original trigger in Kana's seed. Keep the second test independently runnable with a plausible warning. Recheck the original worlds for invariants, not identical event numbers.

### API

**Where** — [kernel IDs](../crates/kernel/src/lib.rs), [world social types](../crates/world/src/social.rs), [town reports](../crates/town/src/report.rs), [town state digest](../crates/town/src/state.rs), [timeline](../crates/town/src/timeline.rs).

| Proposed contract | Owner | Invariant |
|---|---|---|
| `AccountId`, `SourceId`, `CommitmentId` | `kernel` defines typed IDs. The owning core allocates them in deterministic order. | Independent of logging, frame rate and UI. Two identical sentences need not describe the same occurrence. |
| `Account` and `Support` | `world` stores the shared shape. `know` keeps each holder's versions. | One account can have several origins. Two independent witnesses of the same event count separately. A circular retelling has one origin. |
| `BeliefChange` | `know` returns the holder, local memory key, old and new supported view and the reason. | Include meaningful changes in certainty or evidence even when the words did not change. |
| `Reason` and `ReviewResult` | `town` links pending actions to a local belief or agreement. | Keep, replace or withdraw one action with a cause. No global cancellation. |
| `Commitment`, `Reservation`, `DemoPhase` | `town::Life` owns the active records. | Resource ownership is unique. The clock closes each session once. |
| `PlayerAction` and visible results | Core validates actions. `app-game` maps keys, clicks and scripts to the same entry points. | Only known topics and reachable targets. A refusal has an observable reason when the person discloses it. |

Preserve the current dependency direction. `lingua` depends on `kernel`. `world` exposes the meaning types. `know`, `sim` and `genesis` use `world`. `overmind` applies conversation policy. `town` coordinates these systems through `Life` and `Ctx`. Drivers serialize events and draw the result. No dependency from `know`, `sim` or `overmind` back to `town`.

**Acceptance** — Freeze public shapes, append stable enum tags and define the replay migration below before adding variants. A no-op path leaves state unchanged. Logging on and off yields the same domain state.

## 3. Information and decisions

### REF

**Where** — [Ref](../crates/lingua/src/parts.rs), [blur](../crates/lingua/src/blur.rs), [comparison](../crates/lingua/src/compare.rs), [parser](../crates/lingua/src/parse.rs), [spelling](../crates/lingua/src/spell.rs), [English sentences](../crates/phrase/src/sentence.rs), [social judgements](../crates/world/src/social.rs), [threat](../crates/town/src/weigh.rs), [request matching](../crates/town/src/request.rs).

- Separate an absent role, a required participant of unknown type, an unidentified beast, and an unidentified person. Preserve known categories when blurring. Reserve a neutral wildcard for genuinely undetermined roles. Audit every existing use of `Ref::Someone`, including generic job takers and questions.
- Make `rank`, `covers`, `merge`, contradictions, validity, hashing, decoding and human wording agree. Audit `About::wrong`, `is_hunt`, `threat`, `Request::deed_by` and `does`. A generic beast can indicate a hunt without proving which beast was involved.

**Acceptance** — Exhaustively test role degradation and serialization. Blurring never creates specificity. Human and animal fragments cannot be merged. Unknown targets cannot authorize payment. Confirmed harms to people still trigger concern.

### MEM

**Where** — [Minds and Memory](../crates/know/src/lib.rs), **new** `crates/know/src/evidence.rs`, [conversation effects](../crates/overmind/src/apply.rs), [exchange](../crates/overmind/src/society.rs), [event handling](../crates/town/src/happen.rs), [telling](../crates/town/src/talk.rs), [board readers](../crates/town/src/board.rs), [hunt](../crates/town/src/hunt.rs).

- Extend the existing bounded role sources. Retain the observation origin and immediate parent for each supported detail. Trace IDs stay in the adapters. A resident sees only the source and detail they acquired. An internal shared origin can prevent duplicate credit without revealing that origin to a resident.
- Route `learn`, `absorb`, `tell_reported`, `witness_reported`, doubt, refutation, fading and removal through one comparison of the supported view before and after the operation. Coalesce deltas by holder and local memory within one completed exchange. Preserve `Told::new_belief` for its existing meaning. It is insufficient as the sole trigger for review.
- Return the relevant deltas with applied operations, including overhearers. Route observations, board reads and resident exchanges to the same town handler. Update the player's knowledge without choosing actions for them. Do not equate compatible wording with a common incident.

**Acceptance** — A→B→C→A adds no independent support. Two witnesses can corroborate a detail. A witnessed place plus a reported name never becomes a witnessed name. Two similar events on the same day stay separate. A changed source can trigger a review even when the frame stays equal.

### REVIEW

**Where** — [Life::weigh and start](../crates/town/src/lib.rs), **new** `crates/town/src/review.rs`, [choices](../crates/town/src/intent.rs), [options](../crates/town/src/weigh.rs), [execution](../crates/town/src/act.rs), [avoidance](../crates/sim/src/errand.rs), [board](../crates/town/src/board.rs).

- Start with `Intent::Avoid`. It currently executes immediately, outside the queue of ordinary `Plan` values. Keep its active reasons in `Life` by resident and place. Derive a single effective expiry for `Sim`. Add a way to shorten or clear that restriction and resume the proper routine without stealing an unrelated errand.
- Reconsider only open decisions affected by a delta. Use the holder's own evidence, remaining risks and drives. Let the existing `Will` choose among permitted responses. When reasons change, refresh `Source::Hands` notices through the existing board reconciliation. Extend to unfinished warnings, offers and requests after avoidance works.
- Process changes in stable order at the end of the current event or exchange, before the next dependent action. Deduplicate unchanged revisions. Defer any fresh chain of decisions to a scheduled tick. Do not recursively replay conversations or undo completed transfers.

**Acceptance** — Kana may return, ask for more evidence or keep away for another reason. A cancelled absence removes a stale notice, without restoring yesterday's lost stores. A repeated report cannot create a loop or duplicate shift.

### TALK

**Where** — [move vocabulary](../crates/talk/src/lib.rs), [Rules](../crates/overmind/src/rules.rs), [validated operations](../crates/overmind/src/apply.rs), [conversation](../crates/app-game/src/converse.rs), [journal of known people](../crates/app-game/src/known.rs), [book](../crates/app-game/src/book.rs), [bubbles](../crates/app-game/src/bubbles.rs), [phrase](../crates/phrase/src/lib.rs).

- Start with `Ask`, `Tell`, `Confirm`, `Deny` and `Vouch`. Give the player specific choices to ask for a source, offer a known observation, question a detail or keep a confidence. Add an act only where existing ones cannot carry the distinction. Separate a speaker's deliberate fabrication from a mistaken report or missing role.
- In `Game::exchange_with`, forward committed deltas to the town after recording the exchange and before settling dependent requests. Show consequences through a reply, changed route, notice or later encounter. Reuse the same information for the current book and any future [side panel](ui-feeds.md).

**Acceptance** — A player without the detail cannot cite it. A bystander hears only the reachable portion. A good explanation can change a plan without erasing a true deed. No private motive, unknown name or engine-only incident identifier appears in normal play.

## 4. Time and agreements

### TIME

**Where** — **new** `crates/town/src/demo.rs`, [town::advance](../crates/town/src/timeline.rs), [Sim](../crates/sim/src/lib.rs), [Game::step and catch_up_town](../crates/app-game/src/game.rs), [Game::fall](../crates/app-game/src/room.rs), [session](../crates/app-game/src/main.rs).

- Add an optional demo clock with `Arrival → Open → Dinner → Morning → Finished`. Derive the bell from the arrival calendar day plus the scenario length minus one, at 20:00. First use one day, then seven. In the current calendar the full demo runs from day 60 at noon to the bell on day 66. The 06:00 setup is outside the player's observations. Disable outside tidings through `Sim::set_tidings` in the sealed scenario.
- Add wait until a known time. Stop advancement at the earliest applicable deadline, visible interruption or bell. Preserve the existing order of simulation effects, due intents and morning work. At the bell, apply due effects, settle existing terms, freeze the outcome and then reject new agreements. The epilogue may advance to morning without awarding a second outcome.
- Return a stop reason from the shared advance path. Handle it before applying post-skip fees, healing, movement or dialogue. In particular `fall` currently continues after advancing to the next morning. A sleeping or absent player learns nothing from skipped conversations. Leave ordinary headless day runs unbounded by this scenario.

**Acceptance** — Walk, wait, warp or recover across the same bell. Check 19:59:59, 20:00:00 and 20:00:01. Exactly one decision is made, with no extra action after closing. Reading menus remains free.

### PACT

**Where** — **new** `crates/town/src/commitment.rs`, [requests](../crates/town/src/request.rs), [goods](../crates/world/src/items.rs), [validated exchanges](../crates/overmind/src/apply.rs), [society](../crates/overmind/src/society.rs).

- Represent the parties, issuer, concrete deliverable, deadline, reserved assets, allowed substitution, outcome and relevant evidence. Use `Offered → Accepted → Fulfilled → Settled` with explicit refusal, expiry and breach transitions. Distinguish an act performed from a payer recognising it. Record any later discovery of a false claim separately.
- Build one reservation and settlement path for new agreements. Move committed assets out of the spendable balance into a named holding on acceptance. Commit all transfers together after checking balances, owner, capacity and current terms. Reject or release the whole operation on failure. Never fund a promise by creating money.
- Reuse negotiation where it fits. Existing `Request::deed_by`, `does` and `known_done` are too narrow for timed work. `pay` can transfer only the payer's remaining funds. Keep existing hunt rules covered and do not silently apply that partial payment rule to guaranteed rent or wages.

**Acceptance** — Competing acceptances, duplicate completion, an empty purse, a full inventory and withdrawal all preserve total assets. A lapsed offer frees its reservation once. One witnessed delivery cannot be credited to two different shifts.

### HOME

**Where** — [household generation](../crates/genesis/src/folk.rs), [places and people](../crates/world/src/lib.rs), **new** `crates/town/src/household.rs`, [Life::new](../crates/town/src/lib.rs), [room access](../crates/app-game/src/room.rs).

- Derive households from existing home IDs. Assign authority over spare winter places, available provisions and terms from local resources and relationships. Make two feasible offers from different hosts in the demo fixture. Verify that generated demo openings have routes that can actually be reached. Do not silently add an emergency bed during play.
- One agreement reserves a place and its provision together. A prepaid bed is secure. A conditional offer states the exact remaining obligation and deadline. Switching hosts must succeed before releasing the old place. Allow rent, an in-kind contribution or a sponsor with the means to share. A normal visit through `Game::invited` grants no winter reservation.

**Acceptance** — A friendly but full household can decline. Two applicants cannot reserve the same bed. A common meal, a rumour and repeated praise cannot individually create a reservation. The player can succeed without being hired.

## 5. Player and first evening

### PLAY

**Where** — [app-game session, feed and try_play](../crates/app-game/src/main.rs), [input and Game::hash](../crates/app-game/src/game.rs), [pointer](../crates/app-game/src/pointer.rs), **new** `crates/app-game/src/scenario.rs`, [app-headless](../crates/app-headless/src/main.rs).

- Reuse the windowless game path for scripted player actions. Record the seed, mode, ordered timed inputs and final digest. Start with a Rust test helper and a strict script reader for acceptance tests. The current developer key parser skips unknown inputs and permits teleportation. Reject both in acceptance runs.
- Feed ordinary movement, conversation, reading, waiting and accepting through the live game handlers. Script choices can use only exposed options. Assert visible results separately from developer-only checks on the chronicle. Keep the existing town-only runner as the control group. Its `nobody()` slot differs from the real player's persona, goods, presence and perception.

**Acceptance** — The same input sequence twice gives identical ordered effects and session digest. A missing target fails the script. Logging, screen layout and a full bubble queue never decide what the character knows.

### EVE

**Where** — [Game::offers and step](../crates/app-game/src/game.rs), [conversation](../crates/app-game/src/converse.rs), [offer UI](../crates/app-game/src/request.rs), [book](../crates/app-game/src/book.rs), [view](../crates/app-game/src/view.rs), **new** `crates/app-game/src/ending.rs` and `crates/app-game/src/demo_tests.rs`.

Connect the four branches in one fixed, playable town. At noon the player learns when the room closes, sees a household need and hears conflicting accounts. A host can explain an offer. The book displays only learnt terms, obligations, time and the accepted place. A contribution can secure one table. A neighbour can sponsor another. At 20:00 display where the bowl ended up and one observable consequence. Keep this compatible with the [existing interface and proposed layout](ui-layout.md). A layout migration is independent work.

| Same seed, changed input | Required result |
|---|---|
| Share credible evidence, approach a willing sponsor and accept | The worker can return and the host reserves a place. A bare correction awards no place. |
| Ignore the story and agree to contribute supplies elsewhere | Different household and resource transfer, no investigation required. |
| Decline all offers and wait | Bench outcome, complete chronicle, normal end of session. |
| Make a conditional agreement, then miss its stated deadline | The consequence matches the disclosed terms. Other accepted agreements are unaffected. |

**Acceptance** — Demonstrate the first three paths through normal input and test the fourth as a failure case. The player can explain the result from visible evidence. This is the first build to put in front of a player.

## 6. Living town

### TALE

**Where** — [generated past](../crates/overmind/src/past.rs), [minds](../crates/know/src/lib.rs), **new** `crates/town/src/recall.rs`, [casual talk](../crates/town/src/talk.rs), [encounters](../crates/town/src/happen.rs), [board notices](../crates/town/src/board.rs), [frame modes](../crates/lingua/src/frame.rs).

- Seed an ordinary memory, a private account and a family custom. Store the source of the telling even if its subject is unverified. Keep observable conditions in the generated world. A story alone cannot create a physical cause. Use existing uncertainty and question modes where suitable.
- Keep the one-day freshness and relay limits of ordinary `tellable_with_rank`. Add a bounded recall candidate when a known person, place, object or current incident supplies a cue. Rank it alongside other conversation choices for both speakers. Track audience and last telling. Do not refresh original observation time or grant a free verification on repeat.
- A teller may entertain, warn, speculate, protect a confidence, deliberately invent or remain silent. A listener can pass a custom on while doubting its literal claim. The board may report an attributed account without turning it into an established event. Let unimportant stories die out.

**Acceptance** — Run the [three knocks](demo-one-more-bowl.md#three-knocks-one-evening) with a witness, a sceptic and a teller with an interest. Test observed, mistaken, unresolved and private accounts. Reproducing a sound can change a route while the custom survives. The player never has to discover the story.

### INIT

**Where** — [drives](../crates/town/src/drive.rs), [Scene::options](../crates/town/src/weigh.rs), [Will and Intent](../crates/town/src/intent.rs), [execution and meet](../crates/town/src/act.rs), [errands](../crates/sim/src/errand.rs), [game encounters](../crates/app-game/src/bubbles.rs).

Add a resident-initiated approach with a subject, intended listener, reason, expiry and response to refusal. Reuse visits, requests and offers. The player occupies a society slot beyond the resident bodies. Give the town an explicit player-presence target. Never index the bodies array with the player ID. Check distance, room, availability and whether the resident could know where to look. Wait until conversation is possible, expire stale approaches and prevent repeated interruptions.

**Acceptance** — A resident with a reason can find a reachable player. Nobody walks to an absent player, interrupts a closed session or starts the same exchange every tick. A refusal, vanished need and changed belief each allow the resident to move on.

### WEEK

**Where** — `town/src/demo.rs` and `app-game/src/ending.rs` from TIME and EVE, [morning and notices](../crates/app-game/src/board.rs), [knowledge](../crates/app-game/src/known.rs), [language](../crates/phrase/src/sentence.rs).

Set seven days in the demo configuration. Vary hosts, surplus, debts, family accounts, relationships and the location of a practical need. Give early success a safe way to advance to dinner. Choose an eligible person present at the table using only accounts they actually hold about the player. Express uncertainty and attribution. If no one has a story, allow silence. Show the next morning once. Keep housing success separate from the state of the settlement.

**Acceptance** — On the same seed, two players can secure the same bed and hear different accounts of themselves. With identical choices, a changed source can change a listener's action. An entire week without an investigation or a job can finish. No hidden event is revealed by the epilogue.

### JOB

**Optional.** **Where** — [work_drafts](../crates/town/src/board.rs), [requests](../crates/town/src/request.rs), [unworked](../crates/sim/src/errand.rs), [daily stores](../crates/sim/src/lib.rs), **new** `crates/town/src/shift.rs`, [terms UI](../crates/app-game/src/request.rs).

Use one paid replacement shift as a trial. Bind the vacancy to one place, worker slot, due time, deliverable and payer. Residents can take it too. Resolve the real output once. The existing 07:00 loss for avoided farms must account for covered shifts. For work due later, defer only that slot's output decision to its deadline. Close obsolete notices when the regular worker returns and honour pay already earned. A good performance can support a reference.

**Acceptance** — Helping the worker return can end future work for the player. A covered shift avoids one loss. Repeating an offer or delivering twice cannot create a second wage. Run WEEK and QA with this branch disabled as well.

## 7. Verification

### QA

**Where** — [batch tooling](../scripts/bulk.py), [batch metadata](../scripts/batch_files.py), [driver comparison](../scripts/compare_drivers.py), [replay guide](batch-runs.md), **new** `scripts/demo_runs.py` for repeated windowless game scripts. Keep files, wall-clock measurements and job scheduling outside the core.

| Test group | Inputs | Required result |
|---|---|---|
| Local invariants | Fixtures from BASE and each packet | Category-safe blur, independent sources, changing one belief affects only related decisions, no duplicated assets or payment. |
| One evening | Same seed, four EVE scripts, two repetitions each | Both tables and the bench are reachable. Visible terms agree with the recorded result. Repeated inputs give the same digest. |
| Passive town | Seeds 1–128, 44 × 44, 16 residents, seven days, logs and records | Complete chronicle and verified decision replay per seed. Compare causes and outcomes to the [old observations](demo-one-more-bowl.md#what-the-current-town-did-without-a-player). Expect intentional differences after changing the rules. |
| Active player | Same 128 seeds with separate strategies for ignoring stories, offering goods, asking for evidence and seeking sponsorship | Log actual success, refusals, empty opportunities, time to first actionable choice and unexplained outcomes. Investigate every seed with no demonstrated success. Script failure alone does not prove a world is impossible. |
| Matched pairs | Change only witness access, speaker, listener, correction, time or spare capacity | Record the first different decision and trace the later consequence. A hidden change that no one observes cannot alter their testimony. |
| Failure paths | Missing script input, duplicate reservation, recovery at the bell, retired record version, corrupted trailer | Reject invalid data explicitly. No silent fallthrough, double close or accidental acceptance of old results. |
| Human play | First-time player, no debug overlay | Can explain who offered a place, what it cost, and why at least one resident acted differently. Measure waiting and total duration against the proposed 25–40 minute target. |

Group results by host, terms, material consequence and who knows the player's story. Do not count changes in spelling or personal names as new gameplay. Keep the original runs. Use a new directory for changed rules. Initial verification includes workspace tests, all-feature tests, Clippy, Python tests, script replays, strict trace checks and the game size report. The temporary size allowance remains in force.

**Acceptance** — A complete run has one outcome, a valid ending and consistent causes. Separate verified passive runs, scripted play and human play in reports. Optional mechanics may add routes but cannot become the only way to finish.

## 8. Required integration work in every packet

The coordinator owns cross-crate changes, public interfaces, replay compatibility and integration checks. Assign a worker only one module at a time. Two packets touching the same file can prepare separate modules in parallel. Merge shared entry points in dependency order.

| Change | Update in the same packet |
|---|---|
| New facts or role variants | [lingua](../crates/lingua/src/lib.rs) and [world](../crates/world/src/lib.rs) exports, text and numeric encodings, append-only tags, comparisons, hash and round trips. Audit exhaustive matches in all downstream crates. |
| Changes with future effects | [Minds::hash](../crates/know/src/lib.rs), [Sim digest](../crates/sim/src/digest.rs), [Life::hash](../crates/town/src/lib.rs), [domain_hash](../crates/town/src/state.rs) and [Game::hash](../crates/app-game/src/game.rs) as applicable. Include pending reviews, expiry, reserved resources, phase and outcome. Exclude derived caches. |
| New reason or outcome | [Cause and What](../crates/town/src/report.rs), [scribe](../crates/app-game/src/scribe.rs), [journal](../crates/app-game/src/journal.rs), [player events](../crates/app-game/src/jot.rs), [chronicle](../crates/chronicle/src/lib.rs) and [semantic validation](../crates/app-trace/src/semantic.rs). Both drivers share the journal and scribe. Link a review to the old decision and fresh evidence. For more than two causes use intermediate reports. Keep the structural [completion check](../crates/chronicle/src/complete.rs) streaming. The dinner outcome is distinct from the final log trailer. |
| New decisions or changed policy | Update [town choices](../crates/town/src/record.rs), [conversation writer](../crates/overmind/src/record.rs), [conversation reader](../crates/overmind/src/replay.rs), [run envelope](../crates/app-headless/src/run_record.rs), [verifier](../crates/app-headless/src/verify.rs) and batch metadata together. Version policy changes separately from encoding changes. Preserve compatible reads, reject unsupported replay explicitly and never reinterpret an old run under new rules. |
| New input or presentation | Keep controls and observation rules shared with PLAY. Never reconstruct game state from displayed lines. Recheck keyboard, pointer, absent player, hidden names and the [interface feeds](ui-feeds.md). |

## 9. Execution sequence

These are the earliest groups available from the graph. They express dependencies, with no estimate of calendar duration. A slow parallel branch blocks only the packets connected to it.

| Group | Packets | Handoff |
|---|---|---|
| 1 | [BASE](#base) | Capture Gavin and Kana separately, including the contrary evidence. |
| 2 | [API](#api) | Coordinator defines types, merge points, replay compatibility and acceptance fixtures. |
| 3 | [REF](#ref), [TIME](#time), [PACT](#pact), [PLAY](#play) | Start in `lingua`, the demo clock and commitment modules. Coordinator prepares the windowless game scripts. |
| 4 | [MEM](#mem), [HOME](#home) | Bind provenance to memories and funded commitments to households. |
| 5 | [REVIEW](#review), [TALK](#talk), [TALE](#tale) | Join new evidence to pending actions, player dialogue and local recall. |
| 6 | [EVE](#eve), [INIT](#init) | Let a person play the first evening while resident approaches are tested separately. EVE does not wait for TALE or INIT. |
| 7 | [WEEK](#week), optional [JOB](#job) | Extend the same scenario and separately try one paid shift. |
| 8 | [QA](#qa) | Check complete runs, matched pairs, human play and the build report. |

Merge edits to `town/src/lib.rs`, `state.rs`, `report.rs` and driver entry points through the coordinator. Keep new domain logic in the named modules so independently prepared work can be integrated without competing edits.
