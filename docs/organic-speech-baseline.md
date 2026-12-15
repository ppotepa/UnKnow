# Organic speech baseline (packet B0, wave O00)

Read-only baseline. No Rust code was changed. Script: `scripts/os-baseline.ps1` (builds and runs only under `D:\Temp\os-b0`). Raw digest: `D:\Temp\os-b0\facts.md`.

**The tree was not frozen.** Other workers edited it while this ran (dirty entries: 3 at the start of the session, 10 when the first script run began, 23 at the start of the final run, 34 after it). The test and hash figures below describe the working tree at about 21:34 on 2026-12-14, not the commit alone.

## 1. Identity

- Commit: `e60abf4185c420e717df07bf028a1ea6d0f95d74` (`main`).
- rustc 1.99.0 (b940084d7 2026-09-28); cargo 1.99.0 (5f94df478 2026-08-27).
- Dirty entries: 23 before the final run, 34 after it. The script does not change the tree; the growth came from other workers.
- The final test build needed one retry (other workers' edits). Builds used `--locked`.

## 2. Dependency DAG (path dependencies between the 22 workspace members, 70 edges)

Normal edges unless marked `(dev)`.

- app-game -> audio, chronicle, genesis, kernel, know, mind, overmind, pane, phrase, platform, present, sim, talk, town, voice, world, platform-win32
- app-headless -> chronicle, genesis, kernel, know, overmind, sim, town, world
- app-trace -> chronicle, kernel
- art -> kernel, platform, present, world
- chronicle -> kernel, world
- genesis -> kernel, world
- know -> kernel, world
- lingua -> kernel
- mind -> kernel
- overmind -> kernel, know, talk, world, genesis (dev)
- pane -> platform, present
- phrase -> kernel, talk, world
- platform-win32 -> platform
- present -> platform
- sim -> kernel, world, genesis (dev)
- talk -> kernel, world
- town -> kernel, know, lingua, mind, overmind, phrase, sim, talk, world, genesis (dev)
- voice -> kernel, world
- world -> kernel, lingua
- kernel, platform, audio, lingua, mind: no workspace dependencies beyond those listed (audio and platform have none).

Note: `world -> lingua` and `town -> lingua` are present, so `lingua` sits below `world`.

## 3. Test counts (`cargo test --workspace --no-fail-fast --locked`)

| Crate | Passed | Failed | Ignored |
|---|---:|---:|---:|
| app-game | 263 | 0 | 5 |
| audio | 58 | 0 | 0 |
| chronicle | 12 | 0 | 0 |
| kernel | 27 | 0 | 0 |
| world | 21 | 0 | 0 |
| lingua | 47 | 0 | 0 |
| genesis | 24 | 0 | 0 |
| know | 57 | 0 | 0 |
| mind | 15 | 0 | 1 |
| overmind | 69 | 0 | 0 |
| talk | 10 | 0 | 0 |
| pane | 61 | 0 | 0 |
| platform | 0 | 0 | 0 |
| present | 34 | 0 | 1 |
| phrase | 21 | 0 | 0 |
| sim | 67 | 0 | 1 |
| town | 133 | 0 | 0 |
| voice | 7 | 0 | 0 |
| platform-win32 | 10 | 0 | 0 |
| app-headless | 57 | 1 | 0 |
| app-trace | 27 | 0 | 0 |
| art | 7 | 0 | 0 |
| **Total** | **1027** | **1** | **8** |

- Failing test: `app-headless` `metrics::tests::the_stage_log_gives_replies_questions_and_deliveries` (`crates/app-headless/src/metrics.rs:295`). `metrics.rs` is an untracked file, so this is B1 work in progress, not the baseline.
- An earlier run at 21:29 showed 691 passed and 5 failures in `pane`. Two causes: test binaries were unmapped to their crates (app-game and app-headless showed zero), and `pane` had edits in progress. Both were gone by 21:34. The mapping was fixed in the script after that run.
- The 1027 figure is the working tree's total, not HEAD's. HEAD was not built separately.

## 4. Feature inventory against section 1 of `organic-speech-implementation.md`

Status: verified-present (symbol found), reported-only, missing, or blocked. Every line is from `grep` on the working tree at 21:34.

| Row | Status | Where |
|---|---|---|
| `crates/mind`, "ten modules", `speak_score` | verified-present | `Module::ALL` at `crates/mind/src/topo.rs:37` lists ten network modules (Sensory, Attention, Association, Working, Emotion, Social, Prediction, Motivation, Executive, Language); the crate has five Rust source modules (`learn`, `mask`, `net`, `state`, `topo`), which are not the same thing. `speak_score` at `crates/town/src/minds.rs:458`; `Mode` at `minds.rs:164`. |
| `Chat`, `Conv`, deliveries | verified-present | `crates/town/src/speech.rs`: `Volume` :30, `Utter` :38, `Delivery` :59, `Conv` :284, `Chat` :359, `say` :502. `Life::say` at `crates/town/src/lib.rs:321`. |
| legacy NPC talk | verified-present | `crates/town/src/conversation.rs`, `crates/town/src/happen.rs`, `crates/app-game/src/converse.rs`, `crates/app-game/src/group_conversation.rs`. In `crates/app-game/src/game.rs`: `line` :705, `room_to_speak` :814, `say` :821, `say_line` :829, `chat` :843, `repeat` :863. |
| `RuleVoice` template lines | verified-present | `crates/voice/src/lib.rs:57`; used from `crates/app-game/src/game.rs` (import at :11). |
| hearing | verified-present | `crates/overmind/src/society.rs:121` (`hears`); `crates/overmind/src/group.rs:16` (`group_catch`); `crates/know/src/lib.rs:84` (`reach`); `crates/town/src/handle.rs` covers sight and reach of things (`seen` :103), not speech. |
| `Policy`, `Will` | verified-present | `crates/overmind/src/lib.rs:38` (`Policy`); `crates/town/src/intent.rs:178` (`Will`), `impl Will for Rules` :211. |
| `Frame`, modes | verified-present | `crates/lingua/src/frame.rs:25` (`Frame`), :11 (`Mode`). |
| bubbles | verified-present (legacy contract) | `crates/app-game/src/bubbles.rs` exists (16.5 KB). |
| `winter_finished`, `busy` | verified-present | `crates/app-game/src/ending.rs:104` (`winter_finished`); `crates/app-game/src/game.rs:561` (`busy`). The probe was not checked by line. |
| character input | verified-present | `crates/app-game/src/side/say.rs` exists; `crates/platform-win32/src/lib.rs:195` (`WM_CHAR`), handler :465. |
| `domain_hash` | verified-present | `crates/town/src/state.rs:30`. |
| `HeardSpeech`, `--speech` | `HeardSpeech` missing; `--speech` present in the working tree only | `HeardSpeech`: zero hits in `crates/`. `--speech` is a working-tree change, not in HEAD: `crates/town/src/organic.rs` (untracked; `SpeechMode` :10, `parse` :20), `crates/town/src/lib.rs:168` (field), `crates/app-headless/src/main.rs:469` (flag parse). This row was in progress (C0). |

## 5. Seed sets

Seeds used by earlier experiments (from the docs):

- 1–32: living-world baseline (`living-world-baseline.md`), the bulk sweep and town baseline.
- 1–16: road sweeps, the supplier development set (`exp-supplier.md`), batch runs.
- 1–8: culture experiments (`exp-culture-long.md`, `living-world-implementation.md`).
- 1–128: the one-more-bowl bulk run (`demo-one-more-bowl.md`).
- 101–116 (`exp-supplier.md` protocol), 101–132 (`living-world-implementation.md` plan): held-out seeds for the supplier study. Some were printed; `exp-supplier.md` says they were not used for any decision.
- 1–3: town golden hashes and probe tests.

Proposed sets, disjoint from every seed above and from each other:

- **Development: 201–216** (16 seeds).
- **Reserved: 301–332** (32 seeds), not to be used for tuning. Checking the reserved set once, at the end, is the only use.

Reason: no document or test uses seeds 201–216 or 301–332. The trial indices 200..249 and 300..399 in `exp-supplier.md` are trial counts, not seeds, and do not collide.

## 6. Not checked

- `cargo test -p app-game --features probe` (272 documented), `docs/ui-baseline/check.ps1`, the road sweep 1–16, save/resume and record/verify beyond the workspace tests, clippy, release size.
- HEAD was not built separately from the working tree.
- The `--speech` flag status: it was at `crates/app-headless/src/main.rs:457` in an earlier check and at :469 in the last one, so the file moved during the run.
- The probe session, performance, replay of `lw-baseline`, and any seed 201–216 or 301–332 run.
- The network modules were checked in `Module::ALL` (coordinator correction: the first draft counted Rust `mod` declarations).
