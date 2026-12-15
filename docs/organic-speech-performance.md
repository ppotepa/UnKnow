# Organic speech performance (packet R1)

Measured for [docs/organic-speech-implementation.md](organic-speech-implementation.md), section "Throughout — replay and performance", with [scripts/lw-perf.ps1](../scripts/lw-perf.ps1) extended by `-Speech`. The living-world numbers stay in [docs/living-world-perf.md](living-world-perf.md).

## What was run

- Machine: 10 cores and 16 logical processors, one Windows machine. Other sessions were active on the machine, so absolute times carry noise; the ratios are what to read. Affinity and priority were not pinned.
- Revision `e60abf4` with uncommitted changes in the working tree (115 entries in `git status --porcelain` when the table was made).
- Binary: `uknown-headless` built once in release from the current tree into `D:\Temp\os-r1` (1,172,992 bytes). Not built into the repository's target folder.
- Matrix: `--living on` with `--will rules` and `--will net`; population 30 (size 96), 100 and 200 (size 128). `--people` accepts 1 to 200, so these are the sizes requested; no size is missing.
- Speech: `--speech old` and `--speech organic`, alternated per repetition (repetition 1 old then organic, repetition 2 organic then old, repetition 3 old then organic).
- Seeds 1, 2, 3, 3 repetitions each: 9 runs per cell, 108 runs in all. All 108 exited with status ok.
- Days: **5 simulated days per run, not 10**. Organic at 200 people took about 3 s per simulated day in a pilot run, so 10 days would have pushed the matrix past the 25-minute limit. The old-speech rows use the same 5 days.
- Learning (`--learn`) was left at its default (off) for all runs; the learning on/off comparison was not part of this packet.
- Per-tick times: `--timing` prints p50, p95, p99 and max per game-minute tick, so tick percentiles are reported. Per-run values are the median over runs of each run's percentile; the max column is the largest over all runs.
- Wall time is the process's wall clock, from start to exit, including startup and output.
- State bytes per person: **not measured**. The headless driver prints no state size (no `--stats` option exists), and this packet does not write save files to measure them.

## Commands

```powershell
# Build once, into the target folder (retry on a mid-edit failure).
$env:CARGO_TARGET_DIR = "D:\Temp\os-r1"
cargo build --release -p app-headless

# The speech matrix: old and organic, alternated; 5 days per run; no rebuild.
scripts\lw-perf.ps1 -Speech both -Profile release -Base D:\Temp\os-r1 -NoBuild -SpeechDays 5
```

Output: `D:\Temp\os-r1\table.md` and `D:\Temp\os-r1\runs.csv`. Each single run is one `uknown-headless.exe --seed S --size Z --people P --days 5 --timing --living on --will W --speech M`.

The default invocation, `scripts\lw-perf.ps1` with no speech argument, runs the existing configurations A to G unchanged; `-Speech old` is the same. The table gained one column, Tick p99, and the summary column header now reads "Median vs A, or organic vs old".

## Results

Median over 9 runs of each cell. "ms per sim day" is the median run time divided by 5. The ratio column is organic over old, same configuration and size.

| Config | People | Size | Speech | Median ms | Median ms per sim day | Tick p50 us | Tick p95 us | Tick p99 us | Tick max us | Peak MB (sampled) | Ratio organic / old |
|---|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| living, rules | 30 | 96 | old | 55.6 | 11.12 | 1 | 15 | 39 | 215 | 4.6 | ref |
| living, rules | 30 | 96 | organic | 500.0 | 100.00 | 67 | 143 | 207 | 1,674 | 5.9 | 8.99x |
| living, rules | 100 | 128 | old | 275.1 | 55.02 | 7 | 121 | 212 | 781 | 8.7 | ref |
| living, rules | 100 | 128 | organic | 4,297.5 | 859.50 | 606 | 972 | 1,279 | 21,197 | 9.7 | 15.62x |
| living, rules | 200 | 128 | old | 808.7 | 161.74 | 22 | 415 | 633 | 3,457 | 14.7 | ref |
| living, rules | 200 | 128 | organic | 14,568.8 | 2,913.76 | 2,086 | 2,961 | 3,591 | 28,138 | 17.2 | 18.02x |
| living, net | 30 | 96 | old | 52.1 | 10.42 | 1 | 14 | 38 | 130 | 2.5 | ref |
| living, net | 30 | 96 | organic | 493.1 | 98.62 | 66 | 132 | 199 | 859 | 6.0 | 9.46x |
| living, net | 100 | 128 | old | 265.6 | 53.12 | 7 | 117 | 195 | 828 | 8.8 | ref |
| living, net | 100 | 128 | organic | 4,236.4 | 847.28 | 601 | 956 | 1,202 | 2,378 | 10.0 | 15.95x |
| living, net | 200 | 128 | old | 886.2 | 177.24 | 22 | 465 | 759 | 2,086 | 15.5 | ref |
| living, net | 200 | 128 | organic | 14,921.0 | 2,984.20 | 2,134 | 3,074 | 3,728 | 7,753 | 17.8 | 16.84x |

Tick percentiles are in microseconds of wall clock per game minute. Peak memory is the working set sampled every 50 ms, so it is a lower bound. Full columns (minimum run time, per person-day, morning tick) are in `D:\Temp\os-r1\table.md`.

## Reading the numbers

- Organic speech is roughly 9 times the old wall time at 30 people and 16 to 18 times at 100 and 200 people, with rules or net. The ratio grows with population, so the cost is not flat per person.
- The organic p50 tick is about 60 times the old p50 at 30 people, and the p99 tick is 5 to 6 times the old one at every size. At 200 people the organic p99 is about 3.6 to 3.7 ms, which is the figure to watch for regressions.
- The old path's p50 tick is near zero at 30 people (1 us), so its ratio is not meaningful; the absolute organic cost is.
- Peak working set rises by 1.3 to 3.5 MB at 30 people and by 2.3 to 2.5 MB at 200 people; the sampled peak is a lower bound.
- `--will net` and `--will rules` give nearly the same times in both speech modes: the cost is in speech, not in the decision maker.

## Not checked

- State bytes per person (no size is printed by the driver).
- Learning on, 1000 residents, and 10-day runs.
- Runs on an idle machine: other sessions were editing the tree during the work, and whether other load ran during the timed runs was not recorded.
- Whether the old-speech numbers here match the earlier `lw-perf` runs in [docs/living-world-perf.md](living-world-perf.md); those used the bulk profile and a different matrix, so they were not compared.

## After R1b

Same matrix and settings as above (`scripts\lw-perf.ps1 -Speech both -Profile release -SpeechDays 5`, seeds 1 to 3, 3 repetitions, 5 days, binary built into `D:\Temp\os-r1b`). Machine noise is still present, so read the ratios.

Hot spots found (3 days, 200 people, organic):

- `drive::pressure` inside every snapshot: it scans every relation of the resident (200 lookups), and the motive turn built that snapshot for every resident every minute although it never reads the pressures. About 60 percent of the motive time.
- `admit::world_stock` called six times per resident per minute, each call walking every thing in the world.
- Smaller: the list of all jobs built per resident, who stands near found by scanning everybody, the heard-log scanned in full per resident.

Fixes (results unchanged): the snapshot built for the motive rules is left without the pressures and gets them when the will reads it; one pass over the things per minute gives the stock of the three perceived kinds per holder; stands are indexed by place and column; the jobs list is built only for tavern staff; the heard log is read from the newest back to the first old line.

| Config | People | Organic ms before | Organic ms after | Ratio before | Ratio after | p99 tick us after |
|---|---:|---:|---:|---:|---:|---:|
| rules | 30 | 500 | 212 | 8.99x | 4.00x | 125 |
| rules | 100 | 4,298 | 1,141 | 15.62x | 4.19x | 626 |
| rules | 200 | 14,569 | 3,455 | 18.02x | 3.77x | 1,718 |
| net | 30 | 493 | 289 | 9.46x | 4.23x | 177 |
| net | 100 | 4,236 | 1,546 | 15.95x | 4.37x | 914 |
| net | 200 | 14,921 | 3,323 | 16.84x | 3.56x | 1,663 |

The growth is now close to linear (ratio flat across sizes). The goal of 3x at 200 people is not yet met: what remains is the per-resident greeting check (two relation-map lookups per person within hearing) and the nearby scan. Identity: for seeds 201 and 202 (30 people, 3 days) and a 100-person run, `--speech-log` files are byte-identical and the final hashes equal before and after; the flour fixture is identical to the same tree without the R1b changes.

## After S4

The greeting check's relation lookups now read a per-holder sorted row inside `know` (binary search over a contiguous row; the relation map stays for hashing and standing; public API unchanged). Same settings as R1b but 200 people only (`-SpeechDays 5`, seeds 1 to 3, 3 repetitions, release, same machine and noise caveats).

| Config | People | Organic ms | Old ms | Ratio after S4 (R1b) | p99 tick us |
|---|---:|---:|---:|---:|---:|
| rules | 200 | 2,804 | 816 | 3.44x (3.77x) | 1,519 |
| net | 200 | 3,094 | 901 | 3.43x (3.56x) | 1,666 |

Identity: `--speech-log` files for seeds 201 and 202 (3 days) are byte-identical before and after; the final hash differs on purpose (tastes and suspicion are now in the organic hash). The 3x goal is close but not met.
