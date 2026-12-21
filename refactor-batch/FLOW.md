# Refactor batch: flow graph (code-only mode, owner's order of 2026-12-20)

Mode: workers write code and regression tests but build and run nothing. K reviews every diff and commits each stage with "Not compiled, not tested.". At the END K compiles, runs everything, fixes what breaks, re-records goldens, runs the gate -Full and pushes. Max 5 Sonnet medium agents at a time, one per lane; each stage starts a fresh agent per lane (keeps contexts small).

Done before this mode: W00 (baseline 420d537: build 0, 3491 passed / 0 failed / 67 ignored), T01 T02 T03 T04 T05 T07 A02 (tested).

## Lanes (file ownership, unchanged from PLAN.md, plus)
- P1 also owns: `crates/present/`, `crates/audio/`, `crates/app-game/src/{devview.rs,qa_tests.rs}`, `crates/pane/src/widgets.rs` (from stage 1 U07), `crates/overmind/tests/`.
- P2 owns `crates/town/src/answers/*` except `frames_q.rs`, `making.rs` (P3).
- P3 also owns `crates/town/src/timeline.rs` for S10 in stage 2.
- U01 whole (app-game and app-headless `main.rs`) is P5.

## Graph

```mermaid
flowchart LR
  subgraph S1[Stage 1]
    direction TB
    P1a[P1: U06 → U07 → U08 → A06]
    P2a[P2: A10 → A01town → D01 → D02 → D03 → H03town → D04 → S07]
    P3a[P3: W02 → W03 → S01 ; W01 → W04 → S02 ; W07 → W08 ; S03]
    P4a[P4: H01 ; H02 ; H05 → H06 ; H04 → H07]
    P5a[P5: A01lingua/app-game/pane → L01 → L02 → L03 ; L05 ; U01 → U02 → U03 → U04 → U05]
  end
  subgraph S2[Stage 2]
    direction TB
    P1b[P1: A11 plan]
    P2b[P2: S06 → S09]
    P3b[P3: S04 → S05 ; W05 → W06 ; S10]
    P4b[P4: H03diag → T06]
    P5b[P5: L04 → L06 → L07 ; L08 ; U09]
  end
  subgraph S3[Stage 3: cuts]
    direction TB
    P2c[P2: D05 → D06 → D07 → D08 → D09]
    P4c[P4: D06save → H08]
  end
  subgraph S4[Stage 4]
    direction TB
    P2d[P2: S08 → A03 → A04town]
    P3d[P3: A04mind/overmind ; A05know]
    P5d[P5: A05phrase/talk/voice]
  end
  subgraph S5[Stage 5]
    direction TB
    P2e[P2: A07 → A08]
    P1e[P1: A09 → A12]
  end
  END[K: build, clippy, tests, fix, UPDATE_GOLDEN, gate -Full, same_run vs 420d537, push]
  S1 --> S2 --> S3 --> S4 --> S5 --> END
  P2a -. D03 .-> P3b
  P2a -. H03town .-> P4b
  P3a -. W01 .-> P5b
  P3a -. W07 W08 .-> P2c
  P5a -. L01 L02 .-> P2c
  P5b -. L06 .-> P2c
  P3b -. S04 .-> P2c
  P4b -. T06 .-> P4c
  P2c -. D09 .-> P2d
  P2c -. D09 .-> P3d
  P2d -. A03 S08 .-> P2e
```

Edges inside a box are the card's `after` order inside the lane; dotted edges are the cross-lane dependencies that force a stage boundary. Each stage ends when all its lanes reported; K reviews, commits per card (by path), updates matrix.tsv, then launches the next stage.

## Stage rules
- No `cargo`, no `pwsh` test scripts, no Python test runs. Reading, CodeGraph and editing only. A hypothesis is judged by reading the code; the regression test is written so that it would fail on the old code; the final run decides.
- Status in reports: FIXED (code changed), ALREADY_FIXED / NOT_REPRODUCED (reading shows the defect absent; say why), BLOCKED, WAITING_FOR_WAVE. Each marked "untested".
- Refactor cards (stage 3-5) move code without changing behaviour; keep test names so the final run can compare.
