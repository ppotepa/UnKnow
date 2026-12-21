# T24 driver result (dev-smoke on `F:\Build\uknown-lingua\audit-v2\dbg\debug\uknown-headless.exe`; NOT an audit result; seed 1, profile full, 10:00, keeper Wina)
Script `t24/probe.chat`, transcript `logs/t24-engine-devsmoke-1.log`, driver `t24/t24.py`, output `logs/t24-driver-2.log`. One run each; the driver also re-reads the saved transcript without the engine.

| step | outcome asked | observed (dev-smoke) |
|---|---|---|
| a. first move changed, last kept ("Do you sell bread? Do you buy flour?" vs "... wool ...") | difference detected | **detected at move 1**: `turns` differs at move 1 (`D Bread` vs `entry:wool`), move 2 equal. Side finding: the engine then answered `Clarify` (what do you mean?) and `chosen` became `En unknown`; before the change `chosen` held only the last move (G11) |
| b. remove the `trace` field / a /why key | Unobserved | **kit comparator** reports `T24b missing trace reference` without `trace` (and none with it); **adapter** omits `meaning` and writes `no chosen graph in /why` when the `chosen` key is removed |
| c. exceed the variant limit (10 questions, limit 8 moves) | explicit truncation, no execution | **no execution** (deeds none, change none, obligations none; reply a clarification), but **no explicit truncation marker**: 8 of 10 moves kept, `unknown: cheese`, `turns` verdict `several` (G12) |

Verdict on the exam, not on the game: T24a and T24b are detected; T24c is half: execution is withheld, truncation is silent in the trace. Not checked: the other limits (MAX_TURNS 16, words 24), the release binary, repeat determinism.

## Addendum 2026-12-20: release ref run (what the first report listed as not run)
Binary `F:\Build\uknown-lingua\audit-v2\ref\release\uknown-headless.exe` (sha256 0a05dc6c…), seed 1, profile full, 10:00, keeper Wina. Script `t24/rel/probe.chat` = the dev-smoke script plus one line of 21 content words joined by "and" (above MAX_WORDS 24? no: counted by the engine as content words; see below). Runs `t24/rel/run1`, `run2`, logs `t24-rel-1-1`, `t24-rel-2-1`.
- a, b, c give the same outcomes as in dev-smoke (a detected at move 1; b missing trace reported by the kit comparator, adapter reports no chosen graph; c no execution, 8 of 10 moves kept, no explicit truncation key, `turns: several`, `unknown: cheese`).
- Repeat determinism: run1 and run2 transcripts are byte-identical (sha256 e1386351a8f0a820…).
- Word limit (graph MAX_WORDS 24, crates/lingua/src/english/graph/mod.rs:32): a single question with 18 listed goods ("Do you sell bread and eggs … and beans?") is answered "What?", `read: Exclaim`, `chosen: none`, `verdict: unread`, `unknown: cheese, honey`, deeds/change/obligations none. No execution; the outcome is withheld and visible as `unread`, but it names two unknown words, not the limit; the limit is not named. Whether this line exceeded 24 content words was not counted by me; the engine's own count was not shown, so the word-limit trial is UNVERIFIED as a limit test (it shows unread input does not execute).
- MAX_TURNS 64 (composition.rs:447; the earlier note said 16): not exceeded by a chat line I could build with the question syntax; not tested. The move limit that matters in the trace is 8 (turn.rs:15), already covered in c.
Verdict on the exam: T24a, T24b detected on the release binary; T24c: no execution held, truncation silent (G12 stands). Not run: MAX_TURNS 64, a verified >24-content-word line.
