# Living world: how to run and play

A guide from the code as it is on 2026-12-14. Commands are PowerShell, run from the repository root (`D:\Git\uknown`). Anything not checked against the code is marked **not verified**.

## 1. What is there now

The living world is built and tested in parts: residents who talk, hear each other by distance and room, and answer or not; a chat line in the game where the player types English; real things (tables, tools, food, coins) with a ledger that reconciles; mutable terrain with trees; an opt-in affect model and learned minds (`--will`, `--learn`); a save and resume with replay; and two scenarios, the ordinary town and *The Road to Somewhere*. Road building is decided at run time by the residents, not authored. The measured results are modest and partly negative; section 5 lists them with their sources. Nothing here has been checked by a playtest beyond the scripted and probe sessions named in the documents.

## 2. Build and run

Set the target folder on D: first (C: is nearly full). Every build below uses it.

```powershell
$env:CARGO_TARGET_DIR = 'D:\Temp\uknown-play'
```

**Headless (no window).** Bulk build, then run:

```powershell
cargo build --locked --profile bulk -p app-headless
cargo run --profile bulk -p app-headless -- --help
cargo run --profile bulk -p app-headless -- --seed 1 --days 7
```

The built program is `D:\Temp\uknown-play\bulk\uknown-headless.exe`. Options (from `--help` and the parser in `crates/app-headless/src/main.rs`):

| Option | Default | What it does |
|---|---|---|
| `--seed N` | 1 | World seed |
| `--size N` | 96 (`Params::default`; the help text gives no default) | World size, clamped to 32 to 128 |
| `--people N` | 30 | Town population, clamped to 1 to 200 |
| `--days N` | 7 | Days to simulate, 1 to 10000 |
| `--log PATH` | off | Write the chronicle |
| `--record PATH` | off | Legacy choice records (new file only) |
| `--record-run PATH` | off | Strict replayable run record. Carries `--will`, `--learn`, `--affect`, `--living`, `--culture`, `--script`, `--scenario road` and `--without` (a run with options is written as `TOWN-RUN-3`, a plain run as `TOWN-RUN-2`); `--verify-run` re-runs with them |
| `--group-conversations` | off | Opt-in group conversations |
| `--will rules\|net\|compare` | rules | Who chooses intents: rule policies, the learned net, or rules acting while the net's choice is recorded |
| `--learn off\|bandit` | off | Whether minds learn from outcomes. Ignored unless `--will` is `net` or `compare` (with `rules` no minds are made) |
| `--affect off\|on` | off | Affect model: appraisal of promises, gifts, insults, losses; recovery; effects on talk |
| `--scenario town\|road` | town | `road` is *The Road to Somewhere* and turns `--living` on |
| `--culture off\|on` | off | Learned social expectations, slowly moved by what people live; recorded in saves |
| `--probe` | off | With `--scenario road` only: matched probes of the expectations (section 4) |
| `--swap-starts` | off | With `--probe`: swaps the two localities' start values |
| `--living off\|on` | off | Real things, mutable terrain, ledger with daily work and meals |
| `--without LIST` | none | Paired control: removes `axe`, `spade`, `food`, `wood` at day 0 (comma separated). Needs a living run |
| `--script FILE` | none | Runs a chat script with a visitor in the town; turns `--living` on (section 4) |
| `--save-at DAY:HH:MM PATH` | off | Saves at that game time (day 0 is the first day, from 06:00) and stops. The path must be new |
| `--resume PATH` | none | Resumes a save; its options come from the save. `--days N` runs on to the end of day N |
| `--retain-log` | off | Keeps written log lines in memory (a benchmark option) |
| `--verify-record PATH` / `--verify-run PATH` | none | Verify a decision record / strictly verify and replay a run record. These run alone |

Example runs:

```powershell
cargo run --profile bulk -p app-headless -- --scenario road --days 30 --seed 1
cargo run --profile bulk -p app-headless -- --living on --days 10 --seed 3 --log D:\Temp\uknown-play\town.log
```

**Game (window).** `cargo run --release -p app-game -- [OPTIONS]` builds and runs `D:\Temp\uknown-play\release\uknown.exe`. Options from `parse_options` in `crates/app-game/src/main.rs`:

| Option | Default | What it does |
|---|---|---|
| `--seed N` | 1 | World seed |
| `--size N` | 44 | Map side in tiles, 40 to 128 |
| `--size WxH` | 960x540 | Frame size in pixels (not tiles) |
| `--people N` | 16 | People in the locality, 1 to 200 (ignored by `--scenario road`, which has 32) |
| `--scale N` | 2 | Pixel scale, 1 to 8 |
| `--tile N` | 32 | Tile size, 16 to 64 (rounded to even) |
| `--board N` | `board::DEFAULT_SIZE` | Entries on the notice board, 1 to `MAX_SIZE` |
| `--frames N` | 0 | Stop after N frames (0 runs until closed) |
| `--warp N` | 0 | Game minutes that pass before the session starts (max 100000) |
| `--palette N` | follows the hour | Fixed palette index; omit to follow the hour |
| `--mute 1` | off | Plays no sound |
| `--at PLACE` | square | Start place: `lair`, `board`, a building kind, or `x,y` in tiles |
| `--shot PATH` | none | Writes one frame to a file and exits, without a window |
| `--keys SPEC` | none | Key presses fed in before the window (section 3) |
| `--log PATH` | default in windowed runs | Chronicle file; `--no-log` writes none |
| `--record PATH` | off | Decision record (`--log` and `--record` need separate files) |
| `--demo evening\|week` | off | Demo spans |
| `--scenario town\|road` | town | `road` turns living on. Any other value is read as a demo script name |
| `--living on\|off` | on with organic speech (the default); off with `--speech old` and under `--demo`; on for `road` | Real things, terrain and the free chat line |
| `--speech old\|organic` | organic; old under `--demo` | Which speech runs. `--speech old --living off` is the game as it was before the chat became the default |
| `--research` | off | Research panel: affect, module bars, decision explanation, deliveries, ledger, CPU time. GPU shows "unavailable" |
| `--will`, `--learn`, `--affect` | rules, off, off | As in headless; they apply with `--research` as well |
| `--group-conversations` | off | Player-facing group conversation actions |
| `--dev`, `--no-trial`, `--no-window`, `--windowed`, `--layout split\|FILE` | off | Developer overlay; trial off; probe-only no-window; windowed mode; layout table |

`--culture` is not an option of the game (**checked: absent from both parsers**).

Examples:

```powershell
cargo run --release -p app-game -- --living on --seed 1
cargo run --release -p app-game -- --scenario road --research --will net --learn bandit --affect on
```

**Probe.** The development probe (a text server in the game over TCP, built with the `probe` feature) is documented in [probe.md](probe.md) with the client [scripts/probe.ps1](../scripts/probe.ps1). `--probe-port N` and `--no-window` exist only in that build.

## 3. Playing

**Movement and world keys.**

| Key | Effect |
|---|---|
| W A S D | Walk up, left, down, right (while the world, book or chat has the keys) |
| Arrows | Move the side's cursor; from the world they give the side the keys. They never walk |
| E | Act on what is in reach |
| T | With living on (the default): open the box to type in (below). With living off: open a talk with the nearest person (the menu composer) |
| Tab | Move the keys: world, book, chat, world again |
| Esc | Step back; in the box, close it and drop the draft |
| Enter | Confirm the selected row; with nobody in reach next to a table, counter or shelf, examines it |
| Shift | Held with Enter in the box, calls the line out |
| C I P R J | Book pages: C self, I things, P people, R requests, J journal |
| H | Show or hide hints |

Mouse: a left click on a table, counter or shelf examines it; a click on the side is handled by the side (`--keys` accepts `Click:X:Y`, `RClick`, `Wheel:N`, `Move:X:Y`).

**The chat dock and the box to type in** (`crates/app-game/src/side/say.rs`). The chat is a dock along the foot of the window, 15 % of its height and its full width. The line to type in is a box that exists only with living on and only while you type: **T** opens it over the foot of the dock, **Enter** sends and closes it, **Esc** closes it and drops the draft (nothing is sent). While it is open, W A S D, E, T and the other keys are letters, not commands, and the player stands; the world goes on. A draft that is not sent is never speech.

- Type English (Unicode and emoji included). Nothing typed is a command: it is perception, heard by people by distance, room and attention.
- **Enter** says the line into space. **Shift+Enter** calls it out (a louder volume). Empty lines are not sent.
- **Esc** cancels. **Tab** closes the box (draft dropped) and moves the keys to the book. A line that cannot go (an unknown command, nobody near by that name) stays in the open box.
- Left and Right move the cursor by one character cluster; Home and End go to the start and end; Backspace and Delete remove one cluster (an emoji with modifiers counts as one); **Ctrl+V** pastes the clipboard text, cut at a cluster boundary.
- A line holds at most **200 characters** (code points); control characters are not kept.
- The thread shows what you said, who turned to look, and the replies that reached you. Characters the font lacks are drawn as `?`; the text keeps what you typed.

**What a reply may be.** A reply is a planned speech act with a certainty mark, or no reply at all (`crates/town/src/reply.rs`, `None` is silence). Acts include answering (an assertion), clarifying, refusing, and accepting; certainty is one of Sure, Think, Heard, Guess, DontKnow. Silence is a real outcome: a line with no listener who attends to it gets no answer. Wording is not verified beyond the examples in the progress table.

**Examine a table.** Stand within one step of a table, counter or shelf and press Enter, or click it. The thread lists what is on it, for example "On the table: bowl x2, notebook." (`side/say.rs`, `examine`). Closed containers hide their contents.

**The menu composer.** With living on, E next to a person opens the ring's offers and Talk opens the talk (T is the box, above); with living off T opens it as before. It is laid over the foot of the side while the talk is open. The composer shows the talk's current choices as chips: Arrows choose, E say, Esc back, Tab to the chat. Choosing costs game time as the talk defines it (`converse.rs`).

**Research mode** (`--research`, game). The panel shows the model state (section 2). Its toggle key is **not verified**; with `--research` it is on from the start.

## 4. Scenarios, controls and scripts

**One More Bowl (default town).** `--scenario town` is the default in both programs, and the README calls it One More Bowl with `--demo week` or `--demo evening`. Its authored content is in [demo-one-more-bowl.md](demo-one-more-bowl.md), which was **not read for this guide** (not verified).

**The Road to Somewhere (`--scenario road`).** Details in [demo-road.md](demo-road.md).

- *Authored:* the geography (a market town in the west, a hamlet in the east, a band of mature trees between them with one two-tile trail along the top or bottom edge), households and jobs, and the seeded things of the living world.
- *Not authored:* no road, no project, no outcome. Whether residents propose, staff and build a road is decided at run time by `town/src/project.rs`, from the walks between home and work.
- Paired control: `--without axe,wood` (headless) removes tools or materials at day 0 so the same run can be compared with its absence.

**Probe culture mode (headless).**

```powershell
cargo run --profile bulk -p app-headless -- --scenario road --probe --days 30 --culture on
cargo run --profile bulk -p app-headless -- --scenario road --probe --days 30 --culture on --swap-starts
```

Each adult resident is probed on a rebuild of the same run (a stranger visitor says the same lines to them alone). The reported run is not changed. `--probe` needs `--scenario road`.

**Saves.**

```powershell
cargo run --profile bulk -p app-headless -- --scenario road --seed 1 --save-at 2:12:00 D:\Temp\uknown-play\road-day2.save
cargo run --profile bulk -p app-headless -- --resume D:\Temp\uknown-play\road-day2.save --days 30
```

The save path must not exist. The resumed run takes its options from the save; `--days` is the day to run on to.

**Chat scripts (`--script FILE`).** Each line is `HH:MM say|whisper|call [to NAME] TEXT`, or `HH:MM goto PLACE`. `HH:MM` is a time on the first day; `+N HH:MM` is N days after it. Times must not go back; `#` starts a comment. The visitor obeys the same hearing rules as residents. `PLACE` names are **not verified** against the map. Example, written to a file in the scratch folder:

```powershell
@'
# A visitor on the first morning, then on the second.
08:30 say Good morning.
08:40 whisper Do you have any bread?
+1 09:00 call Hello, everyone.
'@ | Set-Content -Encoding UTF8 D:\Temp\uknown-play\visit.txt
cargo run --profile bulk -p app-headless -- --scenario road --seed 1 --script D:\Temp\uknown-play\visit.txt --days 3
```

No scenario script files were found in the repository, so write your own (the example above is one).

**Scripts folder.** `scripts/` holds: `lw-baseline.ps1` (32 seeds, strict replay, digest table under `D:\Temp\lw-baseline`); `lw-perf.ps1` (timing, `D:\Temp\lw-perf`); `probe.ps1` (probe client); `window-test.ps1` (window picture); `bulk.py`, `batch_files.py`, `archive_batch.py`, `compare_runs.py`, `compare_drivers.py`, `demo_runs.py` (batch runs and comparisons; usage not verified here); `size.sh` (release size); and the tests `test_*.py`.

## 5. Experiments and where the results are

- [living-world-baseline.md](living-world-baseline.md): B0, 32 seeds, 7 days, strict replay **32/32**, identical digests on a second run.
- [exp-supplier.md](exp-supplier.md): supplier experiment. H1 pass (16 of 16 dev seeds); H2 **failed** as preregistered (Bandit higher on 7 of 16 dev seeds, 12 needed); H3 pass: the better supplier chosen 66 % in trials 200..249 and 100 % in 300..399 (pooled, dev seeds).
- [living-world-perf.md](living-world-perf.md): cost on this machine, 3 seeds, 9 runs per cell. A default, 16 people, size 44, 30 days: median 61.4 ms; D living 66.1 ms (1.08x); 200 people, size 128, 10 days: median 898.6 ms. Peak memory, tick percentiles and 1000 residents were not measured.
- [demo-road.md](demo-road.md): road detour 3.2 to 4.0 times the straight walk (seeds 1 to 16). Its sweep table (no road built in 16 seeds) **predates** the later fixes: the progress table in [living-world-implementation.md](living-world-implementation.md) (row ROADFIX) reports the road Done in 16 of 16 seeds, "was 4". Which holds today is **not verified**.
- [living-world-implementation.md](living-world-implementation.md), progress table: affect, 0 conversation starts against 30 with held fear; net, `net_max 20` changes 13 of 436 weighings (3.0 %); culture, 2,386 to 3,836 lived events per 30-day run, no behavioural divergence yet.
- [probe.md](probe.md): the probe; "260 tests with the feature".

## 6. Known limits

Copied from the open items of the progress table in [living-world-implementation.md](living-world-implementation.md):

- Liking and Fear still contradict as beliefs (mixed feelings live in Affect).
- English: negated Refuse and alternate readings are open.
- Research panel: module bars show 1 for low activations (scale).
- Chat: wording ("Just so you know, ..."); script times only on the first day (the parser reads `+N HH:MM`; **not verified** whether this item is current); workplace stock.
- Culture: no behavioural divergence yet.
- Supplier experiment H2 failed (section 5).
- Later items: F14; a state-image save; resident speech in the chat by the minds; road completion rate.
- Measurements not made (perf document): peak memory, p50/p95 tick latency, events per second, GPU and frame rate, 1000 residents (the headless tool clamps `--people` to 200).
