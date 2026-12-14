# Living-world performance (rule W9): measured cost

Measured for [docs/living-world-implementation.md](living-world-implementation.md), rule W9, with [scripts/lw-perf.ps1](../scripts/lw-perf.ps1). Run 2 added `--timing` to `uknown-headless` (app-headless only). Raw per-run rows: `D:\Temp\lw-perf\runs.csv`; generated table: `D:\Temp\lw-perf\table.md`.

## Revision and machine

- `git rev-parse HEAD`: `95124ffef4647db0be764178e223242d6ea7c17e` (main).
- **The working tree has uncommitted changes**: 222 entries in `git status --short` (221 before this work, plus the new `scripts/lw-perf.ps1`), from other sessions and this packet. The numbers describe the working tree as it stood during the run.
- CPU: Intel Core i5-12600K (`Get-CimInstance Win32_Processor`), 10 cores, 16 logical processors.
- RAM: 127.8 GB.
- Build: `cargo build --profile bulk -p app-headless` into `D:\Temp\lw-perf`. The first build attempt succeeded; no retries were needed.

## What was run

- `scripts/lw-perf.ps1`, run **once**, in one session, in the background, with a 20-minute timeout per run (no run timed out).
- Each run: `uknown-headless --seed S --size Z --people P --days D` plus the configuration's options. No `--log`, `--record`, `--record-run` or save options, so no output files were written; stdout and stderr were read into memory and discarded.
- Seeds 1, 2, 3; 3 repetitions each; 9 runs per cell. Wall clock of the process only (Stopwatch around process start to exit).
- 16 people at size 44 and 30 people at size 96, 30 days, for A to G. 100 and 200 people at size 128, 10 days, for A and G only.
- Configuration E: the one-day preflight with `--culture on --living on` was accepted, so E is `--culture on --living on`, not the road fallback.
- Cells report the median and minimum over the 9 runs. "ms per sim day" is median / days; "ms per person-day" is median / (days × people).
- All 162 timed runs exited with code 0 (9 of 9 in every cell).

## Results (second run, with per-tick timing)

Rerun with `--timing` and sampled memory (W9). Same matrix as before, 3 seeds x 3 repetitions, all 153 runs exited 0. Revision and machine as above (224 uncommitted entries this time). The road rows show people as n/a: `--scenario road` always runs 32 people, so F and G are listed by size only and have no per-person figure or ratio against A; G at 100 and 200 people was dropped and G runs once at size 128.

| Config | People | Size | Days | Runs ok | Median ms | Min ms | Median ms per sim day | Median ms per person-day | Tick p50 us | Tick p95 us | Tick max us | Morning p50 us | Peak MB sampled (max) | Median vs A |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A default | 16 | 44 | 30 | 9/9 | 59.4 | 57.1 | 1.98 | 0.124 | 0 | 2 | 116 | 308 | 6.5 | 1.00x |
| A default | 30 | 96 | 30 | 9/9 | 118.1 | 111.0 | 3.94 | 0.131 | 0 | 7 | 185 | 638 | 6.1 | 1.00x |
| B net+bandit | 16 | 44 | 30 | 9/9 | 58.9 | 56.9 | 1.96 | 0.123 | 0 | 2 | 288 | 340 | 6.6 | 0.99x |
| B net+bandit | 30 | 96 | 30 | 9/9 | 121.2 | 112.0 | 4.04 | 0.135 | 0 | 6 | 2,147 | 653 | 6.4 | 1.03x |
| C affect | 16 | 44 | 30 | 9/9 | 67.2 | 56.6 | 2.24 | 0.140 | 0 | 2 | 174 | 353 | 6.2 | 1.13x |
| C affect | 30 | 96 | 30 | 9/9 | 126.0 | 112.9 | 4.20 | 0.140 | 0 | 8 | 430 | 667 | 6.0 | 1.07x |
| D living | 16 | 44 | 30 | 9/9 | 85.5 | 62.8 | 2.85 | 0.178 | 0 | 2 | 177 | 571 | 6.9 | 1.44x |
| D living | 30 | 96 | 30 | 9/9 | 138.6 | 128.0 | 4.62 | 0.154 | 0 | 6 | 155 | 1,228 | 6.6 | 1.17x |
| E culture+living | 16 | 44 | 30 | 9/9 | 64.7 | 63.2 | 2.16 | 0.135 | 0 | 2 | 110 | 470 | 6.8 | 1.09x |
| E culture+living | 30 | 96 | 30 | 9/9 | 136.8 | 127.4 | 4.56 | 0.152 | 0 | 6 | 451 | 1,199 | 6.9 | 1.16x |
| F road | n/a | 44 | 30 | 9/9 | 97.5 | 92.1 | 3.25 | n/a | 0 | 2 | 269 | 790 | 6.5 | n/a |
| F road | n/a | 96 | 30 | 9/9 | 156.8 | 153.7 | 5.23 | n/a | 1 | 9 | 177 | 1,324 | 6.7 | n/a |
| G all | n/a | 44 | 30 | 9/9 | 105.1 | 100.6 | 3.50 | n/a | 0 | 3 | 209 | 879 | 6.7 | n/a |
| G all | n/a | 96 | 30 | 9/9 | 174.5 | 171.9 | 5.82 | n/a | 1 | 10 | 499 | 1,598 | 7.0 | n/a |
| A default | 100 | 128 | 10 | 9/9 | 255.3 | 236.2 | 25.53 | 0.255 | 4 | 60 | 1,123 | 3,086 | 8.2 | 1.00x |
| A default | 200 | 128 | 10 | 9/9 | 791.6 | 762.2 | 79.16 | 0.396 | 14 | 199 | 1,936 | 11,858 | 14.7 | 1.00x |
| G all | n/a | 128 | 10 | 9/9 | 91.2 | 76.4 | 9.12 | n/a | 1 | 13 | 183 | 2,070 | 6.3 | n/a |

- **Unit of timing**: one game minute. `uknown-headless --timing` takes `std::time::Instant` (only in app-headless) from the end of the previous tick to the end of this minute's town tick: the simulation's advance to the minute, the happenings it resolved, and `life.tick`. There are 1440 samples per sim day. The morning (snapshot and `life.morning`) is timed apart and is not in the tick samples. The cells are the median over runs of each run's p50 and p95 (nearest rank, microseconds), and the largest max over all runs of the cell. A p50 of 0 means under one microsecond.
- **Peak memory** is the process working set sampled every 50 ms by the script (`Process.WorkingSet64`), so it is a lower bound; short runs get only a few samples. The population is small: about 6 MB at 30 people, 8 MB at 100, 15 MB at 200.
- **Reading the latency**: a tick is cheap and a day is dominated by a few heavy ticks and the morning. At 30 people (size 96) A has tick p50 below 1 us, p95 7 us, max 185 us, morning p50 638 us; G (road scenario, 32 people) has p50 1 us, p95 10 us, max 499 us, morning p50 1598 us. At 200 people the tick p95 is 199 us and the morning p50 about 12 ms. Nothing in these runs comes near a 16.7 ms frame, but the morning at 200 people is the largest single step and is the one to watch.
- **Noise**: single cells vary by 10 to 40 percent between sessions (D at 16 people read 66 ms before and 86 ms now, min 63 ms); the totals are wall time of a short process on a shared machine. Use the minima and the tick figures, not one median, for comparisons.
- The `max` columns include the one-off cost of the largest ticks (an incident, a conversation burst) and are single events.

## Relative cost against A (same people, same size)

B 0.99x to 1.03x, C 1.07x to 1.13x, D 1.17x to 1.44x (the 16-person 1.44x is noise: min 62.8 ms against A 57.1 ms), E 1.09x and 1.16x. The road scenario (F, G) is a different town, 32 people, and is not compared per person: at size 96, F is 156.8 ms and G 174.5 ms against A's 118.1 ms for 30 people, so the road configs cost about 1.3x to 1.5x for 32 people.

## Not measured

- **GPU and render FPS**: not measured; the headless build has no renderer and no window was opened.
- **1000 residents**: not measured; the tool clamps `--people` to 200.
- **The game process** (`uknown.exe`): memory and frame time while playing are not measured; only the headless driver is.
- **Road scenario at other populations**: not possible; the road town is fixed at 32 people.
- **Events per second**: not measured and not invented.
- **True peak memory**: only sampled (lower bound), not the OS peak working set.
- **Process startup versus simulation**: the total wall clock still includes process start and exit; the tick figures exclude it.
- **Tick samples beyond 200,000 per run** would be thinned (every second sample kept); the runs here have at most 43,200 and the counts, totals and maxima are exact anyway.

## Executables

- Bulk `uknown-headless.exe` (app-headless, `D:\Temp\lw-perf\bulk`): **1571840 bytes**. This is the headless tool built from the current tree, not the 919040-byte build recorded in [docs/living-world-baseline.md](living-world-baseline.md).
- Release `uknown.exe` (app-game): **1548288 bytes**, `D:\Temp\lw-probe-client\release\uknown.exe`. Its cargo fingerprint records the feature `probe` (`features: ["probe"]`), so it was built with the probe feature. Binary size only, not a runtime probe check.
