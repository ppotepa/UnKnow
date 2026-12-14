# Verified batch runs

A batch runs one deterministic town per process. Increase the number of processes to run more worlds together. Each world keeps one clock, a fixed order of decisions and its own files. The [engineering decisions](FOUNDATION.md#195-batch-integrity-and-throughput--2026-12-14) and [repair graph](repair-plan.md#order-of-work) describe the design.

## Build and run

These commands run in PowerShell from the repository root with Rust and Python 3.9 or later. Use a fresh output name each time. The `bulk` profile optimizes the two offline tools for speed. The game still uses the size-oriented `release` profile.

```powershell
cargo build --locked --profile bulk -p app-headless -p app-trace
$exe = "target/bulk/uknown-headless.exe"
python -B scripts/bulk.py --exe $exe --out target/season-01 --first 1 --count 16 --days 28 --people 30 --size 96 --jobs 4 --logs --records
python -B scripts/bulk.py --check target/season-01
```

Choose the number of workers from the measurements below. The runner refills free slots as soon as any seed finishes. It writes one receipt per seed and only assembles the manifest in seed order at the end. An early slow seed no longer holds the other workers idle. All flags affecting a world are saved in `batch.json`.

| Flags | What is checked before completion |
|---|---|
| No export flags | Exit status, world, seed and final state from the headless process |
| `--logs` | Adds a complete chronicle, event links, run parameters, elapsed days, event count and agreement of state hashes |
| `--logs --records` | Adds a replay of the entire simulation. Each ordered choice must match the generated input, replay through the stated policy and agree with the sealed export and final state. |

`--records` requires `--logs`. The two lighter modes are useful for diagnostics. A successful batch with fewer checks is marked with those exact settings.

## Read and recover a batch

Read `data/` through `summary.jsonl` after `COMPLETE.json` appears. The completion file names the schema and hashes of the metadata and manifest. Each manifest row names a seed, its parameters, state, validation results, tool hashes and SHA-256 digests of the files. `--check` checks the stored data, receipts and digests offline. It executes no programs named in the stored metadata. Protect the original checksums separately if the files could be deliberately rewritten.

A stopped run may leave `staging/` and completed receipts. A rejected batch keeps `quarantine/` and a diagnostic manifest. A valid seed from either, or from a completed batch, can be reused. Keep the original directory intact and give the new batch a different name.

```powershell
python -B scripts/bulk.py --exe $exe --out target/season-02 --reuse-from target/season-01 --first 1 --count 16 --days 28 --people 30 --size 96 --jobs 4 --logs --records
python -B scripts/bulk.py --check target/season-02
```

The previous directory must use the same schema, tool hashes, export modes, map size, population and day count. Seed range and worker count may change. The runner checks each previous receipt against its files, copies eligible inputs and runs the requested checks again. Missing, damaged and failed seeds are regenerated. A source change during copying fails that attempt. Reuse saves generation work. Full replay still costs a second simulation for each reused seed. Use `--check` alone when the goal is to check an already accepted directory.

## Archive for storage

```powershell
python -B scripts/archive_batch.py pack target/season-01 target/season-01.zip
python -B scripts/archive_batch.py unpack target/season-01.zip target/season-restored
python -B scripts/bulk.py --check target/season-restored
```

Packing checks the completed batch, compresses its artifacts and validates the stored bytes. Restore checks the member names, unpacks into a separate temporary directory, verifies the batch and then publishes it. Both commands require an existing parent directory and a fresh destination. The source stays in place. Allow space for both the original and the extracted files.

## Inspect one run

```powershell
target/bulk/trace.exe complete target/season-01/data/seed-1.log
target/bulk/uknown-headless.exe --verify-run target/season-01/data/seed-1.choices
target/bulk/trace.exe why target/season-01/data/seed-1.log "#142"
```

`trace complete` streams the file and retains indexes for shocks, conversations and names. It keeps at most 256 diagnostic messages and counts further faults. A single physical record can be at most 1 MiB, including its line terminator. `trace check` accepts a live prefix. The interactive query commands still build a full event graph.

Current runs use the v2 domain digest with evidence origins, open avoidance reasons, recalled stories and scheduled farm coverage. The offline integrity check still accepts v1 archives with their matching trailers. Use the original executable for a full replay of a v1 run. New exports and strict replay share one domain version.

The `TOWN-RUN-2` header identifies the seed, size, population, days, generated world and policy. The body consists of the existing `TOWN-CHOICE-1` rows. The `TOWN-END-2` trailer carries their count, ordered digest and terminal state. The engine digest uses `Hash64` over the header and rows including LF, followed by the terminal state as a little-endian u64. The batch wraps each file in its own SHA-256 check. The strict verifier regenerates the world and decisions. A legitimate zero-choice run still has a header and trailer.

Legacy `--record` and `--verify-record` continue to work for raw choice files and earlier conversation exports. A legacy choice stream cannot establish completeness. The previous verifier accepted a truncated 869-row file, a reordered 870-row file and a 871-row file with a duplicate from the same 870-row run. Batch v2 requires the new format. Keep older directories for diagnosis and regenerate them when full replay is needed. The checks establish reproducibility. A separate review is still needed for the quality of training examples.

## Compare implementations

To compare live code with the slower reference implementations, build both tool pairs in separate folders. The reference keeps the original second-by-second stepping, breadth-first path search, dense standing calculation and retained log text. Use the same profile to isolate algorithm changes.

```powershell
cargo build --locked --profile bulk -p app-headless -p app-trace --features sim/reference-step,overmind/reference-standing --target-dir target/reference
python -B scripts/compare_runs.py --reference target/reference/bulk/uknown-headless.exe --candidate $exe --out target/comparison --first 1 --count 16 --days 28 --people 30 --size 96 --jobs 4 --repeat 3
```

The comparison tool uses the raw choice format supported by both generations of binaries. It checks each chronicle and decision stream, reports the first byte difference, saves all runs, alternates build order, and separates export time from validation. Use a scenario with decisions. Each repetition keeps both sets of files.

## Measurements on 2026-12-14

All runs used Windows x86-64 on an Intel Core i5-12600K with 16 logical processors and Rust 1.99.0. Other work was running on the same machine. The timings are observations from this desktop. The baseline was the actual release executable saved at the start of this iteration. It already had movement batching. The candidate used the new bulk profile and optimized algorithms. The current reference-feature build above serves a different purpose and produces a different executable.

| Comparison, size 96 | Earlier release | New bulk build | Agreement |
|---|---:|---:|---|
| Seeds 1–16, 30 residents, 28 days, eight processes | 2.450 s | 0.976 s | 14,976 choices per batch |
| Seeds 1–3, 200 residents, two days, three processes | 53.463 s | 0.404 s | 11,172 choices per batch |

These are median simulation and raw export times over three paired batches. All 114 exported worlds passed validation. Logs, raw choices, daily output and state hashes agreed byte for byte within each pair and across repetitions. The 200-person reference samples were 43.672, 118.216 and 53.463 seconds under variable background load. Avoid extrapolating a fixed speedup from them.

### Where the time went

Single-world measurements used seed 1 with a streamed chronicle at size 96. Each cell gives median wall time over three runs. Intermediate builds isolate the new profile, sparse standing, path reuse and lazy rank lookup. The runs were collected in waves on the same shared desktop. Small differences between columns are sensitive to load.

| Population and duration | Prior release | Profile alone | Sparse trust | Reused paths | Lazy lookup | Cached standing |
|---|---:|---:|---:|---:|---:|---:|
| 30, 28 days | 0.795 s | 0.507 s | 0.419 s | 0.330 s | 0.384 s | 0.361 s |
| 100, 7 days | 7.271 s | 5.829 s | 1.066 s | 0.998 s | 0.746 s | 0.377 s |
| 200, 2 days | 32.597 s | 24.875 s | 3.375 s | 3.438 s | 3.033 s | 0.547 s |

All six stages agreed on log SHA-256, output and final state per workload. The largest gains for bigger populations came from evaluating existing trust edges and reusing scores until effective trust changes. In a separate simulator-only profile at size 128 over seven days on seeds 1–3, scanning pairs for proximity represented about 1–5 percent of simulation time for 30, 100 and 200 residents. The scan was left alone. Reusing the breadth-first search buffers preserved route order in 19,683 comparisons.

### Memory and storage

A chronicle from seed 1 at size 96 with 30 residents over 112 days contained 75,179 events. The two versions generated identical 6,180,739-byte logs. Across three checks per binary, the median peak working set of `trace complete` went from 26,578,944 to 4,251,648 bytes. The time went from 0.117 to 0.037 seconds. These are validator measurements. The writer and independent simulation processes have their own memory footprints.

One 16-world batch with full replay contained 115 files and 27,850,019 bytes. Its verified ZIP held 4,194,685 bytes. Restored files matched the originals. In a separate restored copy, one choice file lost a row, another had two swapped, a third gained a duplicate and a fourth was replaced by a file from a different seed. Twelve seeds were reused, four regenerated, and all 96 data files matched the originals.

### Full verification at different worker counts

The following timings include the v2 batch runner, log validation, a second simulation, decision comparison, hashing and publication. They exclude the separate offline audit. Each run covered seeds 1–16, size 96, 30 residents, 28 days, both export flags enabled. The three sweeps changed the worker-count order. Some trials overlapped other builds. All 192 exported worlds and all per-seed artifact hashes matched the initial verified batch. The separate offline check took a median of 0.394 seconds over 12 invocations.

| Workers | First (s) | Second (s) | Third (s) | Median (s) |
|---:|---:|---:|---:|---:|
| 1 | 9.731 | 10.674 | 92.041 | 10.674 |
| 4 | 2.793 | 3.098 | 3.359 | 3.098 |
| 8 | 3.074 | 15.587 | 8.615 | 8.615 |
| 16 | 3.268 | 2.764 | 12.668 | 3.268 |

Start with **four** workers for full verification on this machine. Explicit `--jobs` overrides the runner's default of eight. Repeat under the intended load before changing the default for other machines. The slowest samples are included.

The same-profile reference command in this guide was also exercised for three paired batches. Median raw export time was 1.735 seconds with reference features and 0.877 seconds with the default algorithms. All 96 exports agreed in their respective pairs. These comparisons use a different reference and worker count from the earlier-release table.

### Build identification

The [measurement samples](batch-measurements.csv) record individual trials. The executable digests below identify the snapshots used in the comparison with the earlier release and in the full worker-count sweep. A fresh build can have a different file hash even when it produces identical data. Keep the executable and sibling validator for a series that may need recovery.

| Snapshot | SHA-256 |
|---|---|
| Earlier release headless | `c01d61d38a1dc6e8eafc8636f267c25d49af4ae0ba1fb94a434daab41c44dd77` |
| Earlier release trace | `01fe740040578888af384995f93b6f677d3770bbefed0879509cd10b1e4764d9` |
| New bulk headless | `8749236fa38ebb762037af375c44fed3ed3395ac2275d2947fedec26cfc1296c` |
| New bulk trace | `15b97999bea3babdf5dba20f57f5e5f7db529646d8a6c36560d5016c25556726` |

This comparison covers the available Windows build, scripted sessions and the listed seeds. It does not measure manual window and audio behavior, uncontrolled power loss or replay on another operating system.
