# Stage 6 repair plan

**Engineering proposal · 2026-12-14 · baseline `cd34eb7` (wave C and D1)**

Keep the single-threaded Rust simulation and the shared `town::Life`. Put control of simulated time in one place. Preserve evidence from the original occurrence through perception, memory, decisions and their effects. Let the interface and the files consume those results. Run independent worlds concurrently for diagnosis now. Admit a run to a training set only after the checks at G.

## Second iteration

The [batch guide](batch-runs.md) covers the current v2 protocol, faster offline build, recovery, verified archives and performance checks. The trust calculation, routing and validator have all changed since the first integration. The measurements below are historical.

## Working tree results

The graph below records the original proposal against `cd34eb7`. The following results cover the integrated 2026-12-14 working tree including ongoing stage 6 changes. They supersede the failure examples for the cases actually exercised.

| Branch | Implementation and evidence |
|---|---|
| T and O | Both drivers use [one timeline](../crates/town/src/timeline.rs). Time splits preserve the order of effects. The journal indexes board incidents in both drivers and links news to the original shock. `trace check` accepts a live prefix. `trace complete` requires the full run and checks incident and conversation links. |
| K, S and X | Minds retain sources for fragments. Direct observation can confirm hearsay. Either person can speak, and hearing happens before bubble selection. Exchanges validate funds, goods, capacity and interference before committing transfers. |
| R and G | Session and domain digests cover different state. `uknown-headless --verify-record FILE` replays typed conversation proposals (`P1`) or town choices (`TOWN-CHOICE-1`). Use one family per file. Inspect the chronicle separately for actual effects. A funded request in seed 2 must descend from the attack. |
| B and P | [Batch runner](../scripts/bulk.py) uses a bounded process pool. Each world stays single-threaded. Simulation steps stop at observable boundaries. The headless writer checks for 256 accumulated events each minute and releases text after successful output. Lookup indexes can still grow with the run. |
| Q and D | Compared two release binaries below. Acceptance applies to the tested inputs. The checks do not certify every possible fact, prove the quality of labels, or admit historical samples for training. |

### Reproduce the checks

Use a fresh directory for each batch. Run from the repository root on Windows with Python and Rust installed.

```powershell
cargo test --workspace --locked
cargo build --release --workspace --locked
cargo build --release --locked -p app-headless -p app-trace --features sim/reference-step --target-dir target/reference
python -B -m unittest discover -s scripts -p test_bulk.py
python scripts/compare_drivers.py --bin target/release
python scripts/bulk.py --exe target/release/uknown-headless.exe --out target/season-01 --first 1 --count 16 --days 28 --size 96 --people 30 --jobs 8 --logs --records
target/reference/release/uknown-headless.exe --seed 1 --days 28 --size 96 --people 30 --retain-log --log target/seed-1-reference.log --record target/seed-1-reference.choices
```

To compare seed 1 in the current format use `--record-run` in place of the earlier `--record` flag. Compare both files with their counterparts under `target/season-01/data`. Use `--jobs 1` for serial diagnostics. A batch publishes its completion marker only after every requested check passes. Check the manifest and metadata digests in `COMPLETE.json`, the enabled flags in `batch.json` and the file digests in `summary.jsonl`. Failed batches keep a quarantine manifest. A batch without log or record flags validates fewer properties.

### Integrated release checks

Windows x86-64, Intel Core i5-12600K, 16 logical processors, Rust 1.99.0. On the final pair the retained per-second and streamed optimized versions produced **identical log bytes, choice files and daily output** on seeds 1–16, size 96, 30 people and 28 days, one run per version per seed. The 16 optimized runs contained 293,483 events and 14,976 replayed town decisions. All 16 final state hashes differed across seeds. Daily town mood ranged from 21 to 42 percent, with 13–20 groups at the end. Two separate 30-day optimized runs of seed 1 agreed on all output and state `b0a44867dd834b80`.

| File | SHA-256 |
|---|---|
| Optimized headless executable | `c01d61d38a1dc6e8eafc8636f267c25d49af4ae0ba1fb94a434daab41c44dd77` |
| Reference headless executable | `2571fd06deee0ba8720e145fbc04c35e16e970fe4b4e09701fde4dd30dc16c63` |
| Seed 1, 30 days, chronicle | `78e56846149c9c9164f26e5bbc85a167ee4b23fbe9223d7df2d8f4dbb783650d` |

[Driver comparison](../scripts/compare_drivers.py) matched 10,868 shared events and their causes on seeds 1–8 at size 44 and 16 people through noon on day 63. It omits presentation text, player-only fields and run envelopes, then renumbers causal links. The original seed-1 comparison found three incorrect notice parents in headless mode. The shared incident index fixed all three.

### Performance measurements during integration

An earlier release pair ran three batches per cell on the same machine and 16-world workload. The table gives median elapsed seconds. Processes ran below normal priority on a shared desktop. Background builds affected timings. These figures predate the final board-source correction and exclude record export and verification.

| Processes | Per-second, no log | Batched, no log | Per-second, retained log | Batched, streamed log |
|---:|---:|---:|---:|---:|
| 1 | 14.100 | 10.782 | 15.168 | 11.728 |
| 4 | 3.957 | 2.872 | 3.957 | 3.206 |
| 8 | 4.578 | 3.047 | 3.858 | 3.095 |
| 16 | 3.789 | 2.947 | 3.867 | 3.101 |

For seed 1 over 112 days, three runs per mode on that optimized build gave median peak working sets of 20,746,240 bytes retained and 6,615,040 bytes streamed. The six logs matched. A later integration pair repeated the memory check at 20,062,208 and 6,266,880 bytes. Its unlogged eight-process median was 2.775 s, versus 3.705 s at sixteen processes. The second pair also completed all 48 timing batches without a mismatch. At 1, 4, 8 and 16 processes its streamed medians with logging were 12.452, 3.219, 3.382 and 3.220 seconds. Corresponding retained reference times were 15.197, 4.094, 4.044 and 3.926 seconds. One four-process unlogged batch took 60.680 seconds during compilation. All samples were retained. Start with four to eight processes here and measure under the intended load.

## Order of work

Arrows show prerequisites for acceptance. Work on separate branches can proceed together. The dashed branch can already run against a pinned build.

```mermaid
flowchart TD
    R0["R0 · Capture failing cases and agree on IDs"] --> T["T · One clock and exact causes"]
    R0 --> K["K · Evidence for each detail"]
    R0 --> X["X · Atomic exchange"]
    R0 --> O["O · Reliable output"]
    R0 -.-> B["B · Parallel diagnostics"]
    T --> S["S · Who spoke, who perceived what"]
    K --> S
    S --> R["R · Replay state and decisions"]
    X --> R
    O --> G{"G · History and replay verified?"}
    R --> G
    G -->|Pass| D["D · Admit reference data"]
    G -->|Pass| P["P · Test movement and log batching separately"]
    P --> Q{"Q · Same history and measurable gain?"}
    Q -->|Pass| F["F · Enable verified optimizations"]
```

If G fails, preserve the first failing seed and the shortest input that reproduces the divergence. Fix the earliest incorrect step. If Q fails, keep the reference path available and disable only the failing optimization. Audio and artwork can proceed independently. D2 and D3 have narrower dependencies below.

## R0 · First change to make

Start with the three-day jump at seed 1. Capture the talk, the later board reading and the resulting telling as one failing test. For each telling, assert that the speaker already held the information by the time of the talk. Add a check that each intervening morning ran exactly once. This is the first test for T.

Pin the build, schema, parameters, initial player presence and timed inputs. Add the failing scenarios below to the relevant crate tests before changing behaviour. Match semantic events by their participants and sources. Line numbers in these examples identify evidence in one run and will change as repairs land.

Agree on three different identities across module boundaries.

| Identity | Owned by | Survives |
|---|---|---|
| An occurrence in the world, including the existing shock ID | `sim` or the originating game rule | Delayed reporting, similar incidents, logging disabled |
| A particular observation, retelling or decision and its parent references | `know`, `town` or `overmind` | Blurring, merging, multiple witnesses, a change of wording |
| The line for a recorded event | `chronicle` | Batch flushes and removal of already written text |

Use the existing typed `Timed`, `Frame`, `Belief`, `Report` and `Cause` where possible. A frame describes content. Two occurrences can have the same content. Allocate semantic IDs independently of file output. Keep facts from the generated past as explicit initial sources. A missing runtime source is a validation failure. When a record would exceed the two-parent limit, use a linked series of merge records or version the format to retain every parent.

## Four parallel repairs

### T · One clock and exact causes

**Owners** [sim](../crates/sim/src/lib.rs), [town](../crates/town/src/act.rs), [game](../crates/app-game/src/game.rs), [headless](../crates/app-headless/src/main.rs).

- Make a shared advance operation in `town` over `Ctx`. Start with a simple reference that advances to each due instant. At a tie, process due simulation events and movement in their defined order, resolve observations and immediate social effects, run due intents, then take the morning snapshot and update the board. Give simultaneous events a stable phase and sequence. Resolve each observation while the positions, rooms, light and knowledge it uses are valid.
- Route initialization, ordinary steps, `--warp`, recovery in [room.rs](../crates/app-game/src/room.rs) and the headless driver through it. Define when the player enters and when they can observe. Process each due 06:00 once. Advance the five-minute intent schedule from its previous deadline. Preserve the remainder of partial minutes. The driver owns no wall clock, I/O or threads.
- Carry the existing incident ID from `Sim::shock` through `gossip` and `Happening::News` into [journal.rs](../crates/app-game/src/journal.rs). Resolve that ID to the right recorded shock. Audit [scribe.rs](../crates/app-game/src/scribe.rs) for fallback links to the latest matching frame or snapshot. Record exact game seconds and ordering in the machine-readable format. The current text drops seconds.

**Pass when** one elapsed day, 24 one-hour calls and irregular splits at midnight, 06:00, movement and intent deadlines yield the same ordered domain events, beliefs, sources and state with identical inputs. Compare the shared town in equivalent player configurations across binaries. Raw interface logs can differ. The two-news case must link to two different shocks.

### K · Preserve what each person actually knows

**Owners** [world](../crates/world/src/social.rs) and [know](../crates/know/src/lib.rs).

Keep the witnessed fragment and the reported detail separately, or keep per-role evidence with the same information. Retain the source, teller, hops, confidence and time for each contribution. Build a combined view for questions. Base a contradiction, trust change, fading or later upgrade on the disputed detail. A name supplied by someone else cannot inherit the certainty of an eyewitness to the incident.

**Pass when** observing an unknown actor and then hearing a name leaves the name reported. A conflicting name alone cannot trigger the eyewitness penalty. In the reverse order, directly seeing the actor upgrades that detail and its retention. Cover both orders, overlapping events and a faded source.

### X · Apply a trade as one transaction

**Owner** [overmind](../crates/overmind/src/apply.rs).

Validate the participants, stock, balances and capacity before committing both transfers. Reject an invalid deal consistently in the reply and applied operations. Test the public `Society::exchange` entry point independently of the shop menu.

**Pass when** zero coins, insufficient stock or an invalid destination leave both inventories and balances unchanged. A valid deal transfers goods and coins exactly once and conserves both totals.

### O · Make output failures visible

**Owners** [game output](../crates/app-game/src/main.rs), [journal](../crates/app-game/src/journal.rs), [chronicle](../crates/chronicle/src/lib.rs) and [trace](../crates/app-trace/src/lib.rs).

Report open, write and flush failures for both logs and decision records. Require a failed export to be visible to its caller. Keep live prefix inspection available. Add a strict completed-run check for one header, contiguous IDs, valid parent links, one terminal `END`, the event count and agreement with the run manifest. Handle a failed or partial write without publishing the run or appending it twice.

**Pass when** an invalid path, injected short write, failed flush, missing trailer, duplicate ID and altered count each fail closed for ingestion. A growing file remains readable for diagnosis.

## S · Resolve communication before drawing it

**Requires T and K.** [town contacts](../crates/town/src/happen.rs), [telling](../crates/town/src/talk.rs), [game](../crates/app-game/src/game.rs), [names](../crates/app-game/src/known.rs) and [book](../crates/app-game/src/book.rs).

1. In calm conversation, evaluate both potential speakers against the same prior state. Pick one eligible speaker, with a seeded tie break if needed. Keep kin and freshness rules. Return the actual speaker, listener, frame as told and source. Keep incident gossip separate.
2. Resolve who heard which fragments and names at the time of speech. A long utterance may expose more detail as someone approaches during its game-time interval. Feed that result to the book, log and speech bubbles. Limit the number of visible bubbles only after perception. Remove English text scanning as a source of knowledge.
3. Keep a name read on the board separate from a face or trade seen in town until the player has evidence linking them. Make the same link visible in all views.

**Pass when** the only informed participant can speak on either side of the sorted pair. Swapping which participant knows the news changes the speaker. Crowding, hidden bubbles, rewording and logging on or off leave knowledge unchanged. Test a name, two unlinked faces, then an introduction.

## R · Make the next action reproducible

**Requires S and X.** The following checks can be built in parallel once the shared fields are agreed.

| Work | Required result |
|---|---|
| State comparison in [sim](../crates/sim/src/lib.rs), [town](../crates/town/src/lib.rs) and both binaries | Separate a versioned domain digest from an interactive session digest. Include pending work, exact recipients, destinations, board history, evidence and scheduled times in the relevant state. Include active choices, cursor, recognition and pending input in the session. Compare structured state and the next action as well as hashes. |
| Conversation decisions in [record.rs](../crates/overmind/src/record.rs), [rules.rs](../crates/overmind/src/rules.rs) and [converse.rs](../crates/app-game/src/converse.rs) | Version the input. Preserve actor IDs, phase, tone, levers, reply and every other field the policy reads. Keep proposed operations distinct from applied results. Replay the decoded input through the same policy version. |
| Town decisions in [intent.rs](../crates/town/src/intent.rs) | Keep `Will::choose` as a separate task from conversation policy. Capture the ordered options, pressures, vector, own flag, frame and draw in `Weighing`. Replay the ordered choices. An `INTEND` line alone records an outcome. |

**Pass when** the cursor and recipient counterexamples below are distinguished. The original, warm and refused exchanges each reproduce their own operations from the exported input. Reject an unknown schema or conflicting labels for an identical complete input and policy version.

## G · Accept a reference run

- Require all regression cases above, workspace tests and strict completion. Replay with a fixed seed and input log. Compare exact domain events, per-person knowledge, decisions, applied changes and final state. A fact used in a conversation must have been available **at the conversation**, even when the log writes its consequence later.
- Strengthen [the stage test](../crates/app-headless/src/stage.rs). Trace a specific attack through a witness, a retelling, a warning and a rewarded request in a controlled fixture. A request caused by damaged fields is valid in a different fixture. The baseline test printed `after_attack` without asserting it. Keep natural variation across seeds separate from the controlled causal test.
- Run the section 16 checks, including a 30-day repeat and ten worlds over a season. Review intentional changes to hashes and preserve the old fixtures with their build ID. Establish fresh reference outputs after the semantic fixes.
- **D** admits complete, replayable data by build, policy, schema, seed, inputs and parameters. Keep older ambiguous records for diagnosis. Regenerate affected samples from their inputs when available. Keep each decision family separate.

## B, P and Q · Use more CPU and less memory

| Work | When | How to verify |
|---|---|---|
| **B** Independent processes | Now, for diagnostics | One world per process, one writer per file, bounded concurrency and a seed-ordered manifest recording the binary digest, options, failures and hashes. Compare each complete file with its serial run. |
| **P** Movement batching | After G for acceptance | Stop at the next observable boundary, including arrivals, perception, player input, midnight, morning and intent deadlines. Compare against the simple reference with irregular time splits. |
| **P** Streaming the chronicle | Independently of movement batching | Start trials at 256 events per batch and flush the remainder. Assign absolute event IDs independently of the retained buffer. Release text only after successful output. Check links across batches, peak memory, index growth, disk bytes and error recovery. |
| **Q** Enable a fast path | For each change and their combination | On the same release build configuration, compare serial and parallel runs with 1, 4, 8 and 16 workers. Use seeds 1–16, size 96, 30 people and 28 days, three repetitions per setting. Separate logging on and off. Measure median wall time and peak memory, including a 112-day log. Require identical histories and state per seed plus a repeatable gain in the target metric. |

Only profile spatial indexing if the pair scan still dominates at larger populations. Preserve the order of eligible pairs. Parallelism stays outside a world. Historical speedups from a different build are not targets for this version.

## Integration with the current stage

The working tree moved beyond the tested commit during this review. D2 already introduces board IDs, sources and backers. Reuse those fields and check whether each request keeps its identity across a board refresh. In the D3 draft, `hear_town` can skip a talk at the bubble limit before `catch_up` runs. Exercise that path as well as the existing `say_line` case. These two observations come from reading work in progress.

| Parallel work | Boundary for merging |
|---|---|
| D2, funded requests | Build on T, K and X. Use a persistent request ID and explicit cause. Merge backers of the same terms, keep separate causes distinguishable, make entries beyond the first six reachable, reserve funds and settle once. Test competing claimants and repeated completion. |
| D3 and the player's book | Use S for hearing and names. Test crowded speech, changes in distance and the same utterance in two wordings. Link words by the telling ID. |
| Window and audio | Independent. Bound submission attempts per frame, signal lack of progress and test that input polling resumes after refusal. |
| Art study and documentation | Independent. Recheck the README status and the location of decisions 33–37 in the foundation when reconciling the stage documents. |

## Evidence from the pinned build

Windows x86-64, Rust 1.99.0, debug profile. One isolated `cargo test --workspace --locked --offline` run passed 354 tests with 5 ignored. The following are observations before repairs. Additional probes ran only in the scratch copy. Each scenario ran once per variant, apart from the stage case also run by the workspace suite.

| Reproduction | Observed result |
|---|---|
| Seed 1, `--warp 4320 --frames 1` | Conversation #236 on day 60 used knowledge acquired at #1008 on day 63 through #1015. Morning snapshots skipped days 61 and 62. Structural checking reported zero faults in 1,126 events. |
| Seed 1, one frame from the normal start | Kan and Alta spoke inside at 06:50 (#194). The player outside at noon gained a sighting (#237). |
| Seed 1, size 96, `--keys F3,F3,F4,Wait:120` | Shocks #231 and #249. News #285 and #286 both refer to #249. Removing the last line still passed structural checking with 305 events. An explicit directory as the game log destination returned exit code 0. |
| Partial sighting, then a name, then a competing name | The whole became witnessed. Trust in the second source fell by 40. In the reverse-order probe a later direct sighting stayed reported and disappeared by day 13. |
| Only one person knows a fresh deed in pair (0, 1) | P0 told P1. P1 alone did not tell P0. Changing the recipient in a warning plan left the town hash unchanged. |
| Same nearby speaker, with or without a blocking bubble | Both in earshot. Only the free bubble slot led to a learnt name. A separate board-name probe displayed the name and trade together while recognition was false. |
| Seed 1, `Tab,Wait` and `Tab,Down` | Both gave session hash `a333ec877ef3d2c2`. Next `Z` used bread and raised health from 80 to 85 in one case and selected a hide in the other. |
| Public exchange and policy probes | A buyer with zero coins received bread for a price of 20. A warm question added Charm practice to a plain question's result with identical written input. A different reply also changed the reaction. |
| Stage test, seeds 1–8, ten days | Six seeds met the scenario preconditions. Only seeds 3 and 6 showed a rewarded entry linked to the selected attack. The test passed. |
| Eight independent worlds, seeds 1–8, size 44, 16 people, two days each | One serial batch and one four-process batch produced eight byte-identical pairs of complete chronicles. This checks repeatability on this sample. |
| Audio sink refusing progress | The mock counted 100 submissions during one input poll before allowing the queue to fill. No physical device failure was tested. |

The original pinned review did not measure release timing, cross-platform replay, manual gameplay or recovery from a real storage failure. Subsequent in-progress stage edits need their own run.
