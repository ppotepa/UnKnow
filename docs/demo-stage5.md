# Demo, stage 5: a chronicle of every run

**Status: plan, not started.** Written 2026-12-14 at the owner's request.

**What the owner asked for.** Not a save to load. A full record of every run that says what happened, when, to whom, in what state the world was, and why, so that any change in the town can be traced back to what caused it. The game is already deterministic, so the same seed and keys replay a run; the chronicle is for reading and analysis, and later for training the network behind `Policy`.

**What exists today.** Nothing is written by default. `--record PATH` writes the decisions of talks and trades only. `--dev` prints operations to the console. Events of the simulation, the board, the hunt, the keys, the state over time and the links between cause and effect are kept nowhere.

The rules for all packets in [demo-stage1.md](demo-stage1.md) apply unchanged, with these build folders: `target-C`, `target-S`, `target-J`.

## The chronicle in one page

- **One file per run, always, with no option needed:** `logs/<date>_<time>_seed<N>.log` (the folder is already ignored by git). `--no-log` turns it off, and tests and `--shot` runs do not write unless `--log PATH` is given.
- **One event per line.** Each event has a number, the game time, the place, a kind, its fields, and the numbers of the events that caused it.
- **Wall-clock time appears only in the file name.** The content of the file is the same for the same seed and keys.
- **The set of kinds is closed**, like the set of operations.

```
#0    d60 12:00 -   RUN seed:1 size:44 people:16 board:6 build:<hash of the world>
#1    d60 12:00 -   SNAP mood:26/31/22 stores:140 trouble:boar(sev2) top:yora,bedre,fas,malin,elna office:wila
#57   d60 12:03 sq  KEY Z
#58   d60 12:03 sq  MOVE you vad tell plain did(you hunt boar p4 d60) because:#57
#59   d60 12:03 sq  HEARD bedre because:#58
#60   d60 12:03 sq  SIT vad warmth:50 tension:16/28/19 ... because:#58
#61   d60 12:03 sq  OP BELIEVE vad did(you hunt boar p4 d60) +20 because:#60
#62   d60 12:03 sq  OP REL vad you trust +3 [0>3] because:#60
#140  d60 15:40 p7  MOVE bedre edda tell plain did(you hunt boar p4 d60) because:#59
#141  d60 15:40 p7  REFUTED edda did(you hunt boar p4 d60) liar:you because:#140,#33
#142  d60 15:40 p7  OP REL edda you trust -12 [0>-12] because:#141
#300  d61 07:00 -   WORLD stores 140>136 because:#12
#301  d61 07:00 sq  BOARD 1 trouble(boar) because:#12
#999  d61 12:00 -   END hash:700fd087671dcf58 events:999
```

**Kinds:**

| Kind | What it records | Its cause |
|---|---|---|
| `RUN`, `END` | Seed, options and the hash of the world; the final state hash | none (roots) |
| `KEY` | A key the player pressed | none (root) |
| `SNAP` | The state of the town: mood, strain, stores, the trouble, the top of the ranking, the office holder; then one `SNAP` line per person (place, tension, health, coins, count of beliefs) and per pair whose relation is not a stranger's. Written at the start and every morning | none (root) |
| `WORLD` | What the simulation did on its own: an incident, a relief, the trouble starting or ending, stores moving, a shock, the day turning | the earlier event it follows from, or none |
| `GO` | A person entering or leaving a place (not every step) | the routine, or the `KEY` for the player |
| `MOVE` | A move in a talk or a trade, by the player or by anyone else | the `KEY`, or the event that gave the speaker the claim |
| `HEARD` | A bystander who overheard a move | the `MOVE` |
| `SIT` | The situation a mind was given, as `Situation::spell` writes it | the `MOVE` |
| `OP` | One operation applied, with the value before and after where there is one | the `SIT` |
| `DEED`, `SEEN` | A deed done (a kill, a gift, walking into a home); each witness of it | the `OP` or `KEY`; the `DEED` |
| `LEARNT`, `REFUTED` | A person gaining a belief; a person finding a claim false | the `MOVE`, `SEEN` or `BOARD` that brought it, plus the event that contradicts it |
| `BOARD` | An entry written on the board in the morning; `READ` when someone reads it | the event the entry reports |

Two rules make it a graph and not a list:

1. **Every event except the roots names at least one cause.** A check fails the build if one does not.
2. **The chronicle remembers where each person got each claim** (the number of the event that gave it to them), so a claim passed on names the event the teller learnt it from. That is what links Edda's lost trust to Vad's telling, to Bedre's overhearing, to the player's lie.

## The graph of the work

```
  K  contract: the types, the line grammar, the list of kinds          coordinator, before anything
  |
  +--> C  the chronicle crate and the reader tool      mid-size model  \
  |                                                                     |
  +--> S  the sources: what the core crates report     mid-size model   >  at the same time
  |                                                                     |
  +--> J  the journal: every change through one door   larger model    /   (uses C and S as they appear)
                |
                v
  V  checks on real logs, size, cost, log entry, commit                coordinator
```

`J` depends on the interfaces of `C` and `S`, not on their finished behaviour. `K` exists so that all three can start at once.

## Packet K, the contract (coordinator)

Write `crates/chronicle/src/lib.rs` as signatures and doc comments only, about 80 lines: `EventId(u32)`, `Kind` (the closed set above), `Event { id, at, place, kind, text, causes: [Option<EventId>; 2] }`, `Chronicle::new()`, `push(kind, at, place, text, causes) -> EventId`, `source(who, claim) -> Option<EventId>` and `set_source(who, claim, id)`, `lines_from(n) -> &[String]`, `spell(&Event) -> String`, `parse(&str) -> Option<Event>`. Add the crate to the workspace so it compiles. Record the decision in `docs/FOUNDATION.md`: every run leaves a chronicle; it is not a save.

## Packet C, the chronicle and its reader: `crates/chronicle`, new `crates/app-trace`

- **The crate** fills in the contract: storing events, spelling a line, parsing it back, the index of where each person got each claim. No files, no clock: it is a core crate. Tests: every kind spells and parses back to the same event; ids only rise; a cause always has a lower number than its effect.
- **The reader** is a second small binary, `trace`, outside the game's package and its size budget. It reads a log file and answers:
  - `trace check FILE`: every line parses, every event that is not a root has a cause, causes point backward. Exit code 1 if not.
  - `trace why FILE #N`: the chain of causes back to the roots, as an indented tree.
  - `trace after FILE #N`: everything that followed from an event.
  - `trace who FILE NAME`: every event a person takes part in, in order.
  - `trace day FILE N`: the events of one day, and the snapshot at its start.
  - `trace graph FILE [#N]`: the whole graph, or the part around one event, as text in the DOT format for anyone who wants a picture.
- Tests of the reader on a log written by hand in the test.

## Packet S, the sources: `crates/sim`, `crates/know`, `crates/overmind`

The core crates do not write the chronicle and do not depend on it. They report what they did, and the game writes it down.

- **`sim`:** `Happening` already exists and is drained by the game. Make it complete: incidents and reliefs with who was hit, the trouble starting and ending, stores moving with the reason, shocks, the day turning, and a person entering or leaving a place. Each with the game time.
- **`know`:** `witness` already returns who saw. Make `learn` and `tell` report what changed: whether a belief is new, and for `Heard::Refuted` which held belief contradicted the claim, so the game can name it as a second cause.
- **`overmind`:** `apply` already returns a `Done` per operation. Give each `Done` the value before and after where the operation changes a number. Report talk between townspeople (news passed on without the player) as moves with their situations and operations, as the player's talks are reported.
- No behaviour changes: the state hash of `--seed 1 --days 3` and of the scripted plays of stages 3 and 4 stays the same. Tests that each report is produced.

## Packet J, the journal: `crates/app-game`, `crates/app-headless`

- **One module, `journal.rs`, is the only place that writes the chronicle,** and every change of state in the game goes through it: keys, talks and trades, what bystanders hear, the hunt, gifts and the stores, rooms and walking into a home, the board being written and read, everything `sim` drains, and the snapshots.
- **Causes:** the journal keeps the event now being handled (a key, a move, a situation), and what happens inside it names it as cause. For claims, it asks the chronicle where the speaker got the claim. For board entries, it names the event the entry reports.
- **The file:** opened at start in `logs/`, written through a buffer, flushed once a game minute and on exit. `--no-log`, `--log PATH`. `--record` stays and gives the same blocks as before.
- **`app-headless` writes the same chronicle** with `--log PATH`, so long runs without a window can be read too.
- **Budget:** the game's binary grows by at most 20 KB (469 KB today, the target is about 500 KB).
- **Tests, each a scripted play:**
  1. A plain run writes one file whose last line is `END` with the state hash.
  2. The same keys give the same file content twice.
  3. Every event that is not a root has a cause (the reader's `check` rule, run inside the test).
  4. The lie of stage 3: from the event where trust in the player falls, the chain of causes reaches both the player's telling and the event that contradicts it.
  5. The kill carried past two onlookers: next morning's `BOARD` entry leads back to the `DEED`.
  6. A snapshot is written every morning, and its stores and mood equal the simulation's.

## Packet V, the checks (coordinator)

- `cargo test --workspace`, `cargo clippy --workspace`, the release size against the budget.
- A real play of the demo by scripted keys for three game days; `trace check` passes on its log; `trace why` on a late event is read by eye and makes sense; the number of lines and bytes per game day is measured and written down.
- The cost of the stage is measured and written to `LOG.md` against the targets (at most 8 coordinator turns, at most $2.50 per 1,000 lines), with the known flaws.

## What this stage does not do

- No loading of a game from a chronicle.
- No viewer inside the game. The reader is a console tool.
- No change to how minds decide. Only reports are added.

## Expected cost

Stages 1 to 4 cost between $7.76 and $9.23 each, with the worker on the larger model about two thirds of it. This stage has the same shape, so expect about the same, and about 6 coordinator turns.
