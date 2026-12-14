# Living-world baseline (packet B0)

Measured on 2026-12-14 for [docs/living-world-implementation.md](living-world-implementation.md), wave 0. The game and the headless tool were not changed. The script is [scripts/lw-baseline.ps1](../scripts/lw-baseline.ps1).

## Revision

- `git rev-parse HEAD`: `95124ffef4647db0be764178e223242d6ea7c17e` (main)
- **The working tree has uncommitted changes**: 188 entries in `git status --short`, from other sessions. The digests describe the working tree as it stood when the script ran, not the commit. Other workers were editing crates during the work; by the test run, `lingua` no longer compiled (see Workspace tests).

## What was run

- Script `scripts/lw-baseline.ps1`, run **twice** in a row. Each run builds `cargo build --profile bulk -p app-headless -p app-trace` into `D:\Temp\lw-baseline`, then for seeds 1 to 32 runs the headless town and strictly replays its record:
  - `uknown-headless --seed N --size 96 --people 30 --days 7 --log chronicle.log --record-run decisions.run`
  - `uknown-headless --verify-run decisions.run`
- The headless tool has no One More Bowl mode. The week here is its town for seven days, with the size and population used in [docs/batch-runs.md](batch-runs.md).
- Result of both runs: **32 of 32 replays ok in each run**. The digest columns (final domain digest, decision trace digest, choice count) were identical row by row between the two runs; only the millisecond columns differ. The table below is from the second run.
- Column meaning: *final domain digest* is the `state hash` line; *decision trace digest* is the digest in the `recorded run` line, which is the run record's trailer.

## Digest table (second run)

| Seed | Final domain digest | Decision trace digest | Choices | Run ms | Verify ms | Replay |
|---:|---|---|---:|---:|---:|---|
| 1 | afee96efa9cc8042 | c0214c700cb5940a | 223 | 59 | 35 | ok |
| 2 | 9db276820646e904 | dd4280628f0c1c55 | 358 | 52 | 37 | ok |
| 3 | 876eb1cf2d2160d9 | fad30052942f19a2 | 281 | 37 | 32 | ok |
| 4 | 36431c1c55af76e9 | db6ad86adfa87309 | 304 | 38 | 33 | ok |
| 5 | 30b8f05b8f5b5fa7 | 139680a0b7405cfc | 237 | 54 | 49 | ok |
| 6 | e7cddd0bd0487a86 | ed8eed63d9cc7b4e | 259 | 52 | 37 | ok |
| 7 | ce34c2a5ea71b3e6 | ab29ec91684df915 | 352 | 41 | 35 | ok |
| 8 | aea83759101e379d | 85b7e11ad0c44bfd | 251 | 58 | 53 | ok |
| 9 | 86fe825a07bee74d | 6c00998992367253 | 277 | 48 | 34 | ok |
| 10 | 967b501666b2ec22 | 369698b3bdc3296b | 254 | 50 | 34 | ok |
| 11 | 73ec58cb1f55c808 | a2ffe8d0e872516d | 304 | 59 | 54 | ok |
| 12 | 8874622ddb59a5dd | 65e39f30089d9640 | 250 | 46 | 32 | ok |
| 13 | 7821f0d3cbcfeacb | 415435bb488c2434 | 341 | 46 | 37 | ok |
| 14 | 321f5d700cbb4956 | d6d2bbb0681f7f37 | 210 | 43 | 32 | ok |
| 15 | ee760ce24ef386a6 | b4d6caa2e4a236a1 | 237 | 37 | 31 | ok |
| 16 | 28f5eb9860f7432c | 0978279a1154ea4f | 169 | 43 | 31 | ok |
| 17 | 35a908459c9e0c67 | 82bde77175ef9705 | 222 | 49 | 32 | ok |
| 18 | 04529be71023ee03 | 437b772a41223e1f | 237 | 47 | 32 | ok |
| 19 | 619b81d846498e5c | ca2cb9f7220e5df3 | 360 | 63 | 58 | ok |
| 20 | 522cd2791b058bb4 | 2ab224f6aefafd61 | 353 | 48 | 37 | ok |
| 21 | e88ccae57e7beafd | a83fc362be82b6d9 | 139 | 33 | 30 | ok |
| 22 | ed3c1bab47eb1e6c | 0b7dcc423824d9da | 237 | 60 | 50 | ok |
| 23 | e1757163c5ec5d36 | 18b60103b9d93b81 | 188 | 34 | 32 | ok |
| 24 | 07677b74982ad84a | 849024b1cdb0d00a | 227 | 34 | 29 | ok |
| 25 | 9ef1d8f80fd90368 | 11558716202ca3a1 | 246 | 59 | 51 | ok |
| 26 | 77be317fcde8882c | e9e6a33947e69ecc | 297 | 42 | 31 | ok |
| 27 | be8b3fd21ad0c4cc | a3c910127fa075f5 | 306 | 44 | 34 | ok |
| 28 | 3896d76cda9b293b | 2be431f7f47be88c | 345 | 40 | 38 | ok |
| 29 | 00bae1a623cbe6b7 | 11b02bbc13a708d3 | 230 | 49 | 35 | ok |
| 30 | b753c8de4264a5ea | 9bc35ad191f82e1e | 258 | 56 | 51 | ok |
| 31 | ea30b27156a48d2d | aae444a19e2ec60c | 277 | 62 | 56 | ok |
| 32 | 0dc7c8934b60bcd2 | 6c8edbd630de4518 | 461 | 49 | 43 | ok |

## Executable sizes

- Bulk `uknown-headless.exe`: **919040 bytes** (`D:\Temp\lw-baseline\bulk\uknown-headless.exe`, SHA-256 `0194db611ef3c5baa3842ebda8dfe7d44b557cd6520111c2683a3c3ce8ea26e8`)
- Release `uknown.exe` (app-game): **1078272 bytes**, from `D:\Git\uknown\target\release\uknown.exe`, last built 2026-12-14 16:30. The script does not rebuild it. This is above the 500,000-byte target in the README.

## Workspace tests

`cargo test --workspace --no-fail-fast` did not complete. The workspace failed to compile in `lingua` (lib and lib test): `crates/lingua/src/english/mod.rs` declares `analyze`, `realize` and `tests` modules whose files do not exist, and `crates/lingua/src/english/lexicon.rs:134` has an array length mismatch. This is another session's work in progress. The build was retried five times at two-minute intervals and still failed. `world` depends on `lingua`, so most crates do not build either.

Fallback: `cargo test -p <crate> --no-fail-fast` once per crate, totals of unit and doc tests (logs in `D:\Temp\lw-baseline\crate-<name>.txt`):

| Crate | Result |
|---|---|
| kernel | 27 passed, 0 failed |
| audio | 29 passed, 0 failed. The known audio-themes failure did not reproduce in this run. |
| platform | no tests |
| platform-win32 | 9 passed, 0 failed |
| present | 34 passed, 0 failed, 1 ignored |
| pane | 60 passed, 0 failed |
| mind | 10 passed, 0 failed |
| lingua, world, genesis, know, phrase, talk, overmind, sim, town, chronicle, voice, art, app-headless, app-trace, app-game | not compiled (lingua error above), not measured |

Measured: 169 passed, 0 failed in 7 crates. Not measured: 15 crates.

## Concept inventory

Where each concept of the mandate lives today. Paths are relative to the repository root.

| Concept in the mandate | Type that owns it today | File |
|---|---|---|
| Per-person decision | `overmind::Policy` (trait); `overmind::Situation` (input of each decision) | crates/overmind/src/lib.rs; crates/overmind/src/society.rs |
| Intent weighing | `town::Weighing` (input); `town::Will` (trait that chooses) | crates/town/src/intent.rs |
| Emotion | `world::Tension` | crates/world/src/lib.rs |
| Temperament | `world::Temperament` | crates/world/src/lib.rs |
| Beliefs and evidence | `world::social::Belief`, `world::social::Evidence`; `know::Minds`, `know::BeliefChange` | crates/world/src/social.rs; crates/know/src/lib.rs; crates/know/src/evidence.rs |
| Frames | `lingua::Frame` | crates/lingua/src/frame.rs |
| Sentences | `phrase::Utterance`, spoken by `phrase::say` | crates/phrase/src/lib.rs; crates/phrase/src/sentence.rs |
| Speech acts | `talk::Act` (`town::report::Act` is a second enum of the same name) | crates/talk/src/lib.rs; crates/town/src/report.rs |
| Conversations | `town::conversation::Conversation`, `Conversations` | crates/town/src/conversation.rs |
| Commitments | `town::commitment::Pact`, `Ledger` | crates/town/src/commitment.rs |
| Stock and trade | `overmind::trade::Deal` with `ask`, `bid`; stock per trade in `world::items::stock_for` | crates/overmind/src/trade.rs; crates/world/src/items.rs |
| Items and inventory | `world::Item` (enum); `world::items::Holdings` | crates/world/src/items.rs |
| Map and tiles | `world::Map`; edits in `world::terrain::Edit` | crates/world/src/lib.rs; crates/world/src/terrain.rs |
| Paths | `sim::path::bfs` (function) | crates/sim/src/path.rs |
| Chronicle and replay | `chronicle::Chronicle`; run record `RunWriter`; `verify_run` | crates/chronicle/src/lib.rs; crates/app-headless/src/run_record.rs; crates/app-headless/src/verify.rs |
| Clock | `kernel::GameTime`; port `platform::Clock` (trait) | crates/kernel/src/time.rs; crates/platform/src/lib.rs |

## Not measured

Tick latency (wave 9 onward per rule W9) and memory are not part of this baseline. The full workspace test run is outstanding until `lingua` compiles again.
