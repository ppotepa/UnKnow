# G1 / G3 / G9 re-measure after the repair wave (Y3)

Date 2026-12-20. Measurer Y3 (Haiku 5.5). Repository edited: none. Cargo not run. Build output: none written by me.

Engine for every check-talk run: `F:\Build\uknown-lingua\fix\main\debug\uknown-headless.exe`, sha256 `607c67a0a4da1656772627ed4b1e6d3a0060219ae3253f8fa83ac6b24354f99a` (debug build). The audit baseline used the release reference `0a05dc6c…` (`F:\Build\uknown-lingua\audit-v2\ref\release\`). The binary differs, so every "same" below is a result of a different build.

Each run used `python -I scripts/check-talk.py`, `--jobs 2`, a new `--out` folder, and a timeout of 8 minutes. None hit the timeout, and no process was left running. Only one check-talk process ran at a time.

## Table

| suite | command (out folder) | flagged now (scenarios / turns) | audit baseline | verdict |
|---|---|---|---|---|
| exchange-controls (`--suite exchange`) | `... --suite exchange --jobs 2` (`Y3\exchange`) | 13 of 38 scenarios, 14 of 61 turns; 354 expectations | 13 scenarios, 14 turns, 354 expectations (S2 `exchange-ref`, `lanes\S2\runs\exchange-ref\summary.txt`) | **same**. The flagged IDs are identical (w01, w02, w08, w09, w10, w10b, w12, w17, w18a, x12, x12a, x13, x14). All 61 turn rows are equal cell by cell to the audit's `turns.tsv` (0 cells differ). |
| conversations-50 (default, `--jobs 2`) | `... --jobs 2` (`Y3\fifty`) | 2 of 50 scenarios, 2 of 281 turns (d11 turn 1, d12 turn 3, both `meaning`); 1402 expectations | none recorded in the audit files | **not comparable** (no audit baseline; GATE-REPRO.md and A1-REPORT.md give none) |
| complex-50 (`--complex`, `--jobs 2`) | `... --complex --jobs 2` (`Y3\complex`) | 1 of 50 scenarios, 1 of 50 turns (x38 turn 1, `meaning`); 337 expectations | none recorded in the audit files | **not comparable** |
| lint-attrs (`--lint-attrs`) | `... --lint-attrs` (`Y3\lint-attrs.stdout.txt`) | see the three lines below | none recorded | **not comparable** (changes no verdict) |
| lingua-bench (`--check`) | `F:\Build\uknown-lingua\fix\main\debug\lingua-bench.exe --check` | 0 lines differ | the committed reports `docs\bench\*.txt` are the baseline | **same** (equal to the recorded baseline) |

Expectations: the exchange count is 354 in both the audit and now, so no check was lost from the fixture (F6 guard, count before and after).

## lint-attrs output (copied)

```
conversations-50.txt: 0 mcl directives with an event node, 0 without polarity, 0 without tense (0 mcl directives with no event node)
complex-50.txt: 0 mcl directives with an event node, 0 without polarity, 0 without tense (0 mcl directives with no event node)
exchange-controls.txt: 8 mcl directives with an event node, 6 without polarity, 8 without tense (2 mcl directives with no event node)
```

## lingua-bench

`lingua-bench --check` prints no score. It compares the five reports it builds with `docs\bench\` and prints each differing line. Output: no lines, exit 0, time 1.261 s. "74 of 120" is not a figure this tool prints (that form is the M3 measure in docs/lingua.md §16, which is not in this output). The check ran without the write mode, so `docs\bench\` was not touched.

## Exit codes

- exchange: 1 (check-talk exits 1 when any turn is flagged; this is the flagged result, not a crash). Stderr empty.
- fifty: 1 (same meaning). Stderr empty.
- complex: 1 (same meaning). Stderr empty.
- lint-attrs: 0. Stderr empty.
- lingua-bench --check: 0.

## G1 and G9

- **G1 (measurement reliability)** was not re-measured here. The mutation runs of A1 (`mutate_trace.py`, `mutate_graphs.py`, `probe8.py`, `kit/check.py`) are outside the four tasks, so no new mutation numbers exist. The A1 verdict stays: FAIL as the exam stood, with the F4 and F6 reasons. The check-count guard (354) is the only G1-related number re-measured.
- **G3 (reader)** is measured only through the fifty and complex suites above. The S4 held-out repro (`GATE-REPRO.md`) was not re-run. Its verdicts were not re-measured.
- **G9**: not measured. The audit had no G9 record to compare, and no tool in my task list produces one.

## Not run and why

- The audit's G1 mutation scripts and kit checks: not in the task list.
- The S4 held-out and seed-4/5 re-runs (`GATE-REPRO.md`): not in the task list.
- The fifty and complex baselines: none exist in the audit folder, so there is nothing to compare against.
- Cargo: forbidden by the task.
