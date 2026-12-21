# Handoff: language graph migration (P00-P39)

Read first: the approved plan (`C:\Users\ppotepa\.claude\plans\pasted-content-id-4694-unknow-idempotent-firefly-of-4a1b7579-a1dc-451d-9e32-db73909080c7.md`), `brief.md`, `ledger.tsv`, `packets\RULES.md`, all in or named from this folder.

Owner's orders that override the plan
- Team: first 2 Sonnet medium and 4 Haiku xhigh; on 2026-12-19 the owner asked for half as many agents ("uzyj polowy mniej agentow"), so three at most.
- Code only. No build, no test run, no new tests until everything is written. Then compile and test at the very end.

State on 2026-12-19
- Integration branch `lg/p09-live`, worktree `E:\Git\uknown-lingua-wt\sol`. It is merged into `lingua-graph` (clone `E:\Git\uknown-lingua`). Tag `tested-baseline` (2b3624b) is the last state with a full test run: 3152 passed, 0 failed, 67 ignored.
- Frozen baseline worktree: `E:\Git\uknown-lingua-wt\baseline`. Never edit it.
- State of each packet: `docs/masterplan.md` 11.2 on the integration branch; who does what: `ledger.tsv`.
- Nothing written since 2b3624b has been compiled.
- On the owner's order everything was merged on 2026-12-19, before the first build: p31c, p31b, p37 and p26 into `lg/p09-live`, and that into `lingua-graph` in `E:\Git\uknown-lingua`. Go on from `lingua-graph`. Every commit of every worktree is in it, and all worktrees were clean. The worktrees were then removed, except `baseline`; their branches are kept. Where this note or a packet names a folder under `E:\Git\uknown-lingua-wt\` (also `sol`), read `E:\Git\uknown-lingua`, and make a new worktree from `lingua-graph` for new work. Backup of all branches: `C:\Backup\uknown-lingua\2026-12-19-handoff.bundle`; packets, inventories and contracts are copied to `C:\Backup\uknown-lingua\evidence\`.

Unfinished at the handoff (the owner stopped all workers because the limit was running out)
- `lg/p31c-modes` (2 commits, merged, not reviewed): a mode for each family of answers and what happened to a question. Left of packet P31c: commit 3 (duplicate rules), commit 4 (is `speech/view.rs` of use; it has no caller outside tests), and the lines for `reply.rs`, `speech.rs` and the trace so that the outcome is seen in `/why`.
- `lg/p31b-variants` (1 commit, merged, not reviewed): enum arms written out. Its list `inventory\P31b-variants.md` was never written.
- `lg/p37-tools` (1 commit, merged, not reviewed): `scripts/finish.ps1`. Left of P37a: the fallback report per family, the earliest failure, the blinded review, and how to set a later day in the lab.
- `lg/p31d-lines`: no commit. `contracts\acceptance-readings.md` has 30 rows: 4 same, 1 differs, 25 not followed. So most acceptance lines have not been checked even by reading.
- `inventory\P31-coupling.md`: parts 1 and 2 only, read at 4faf0ee (some modules it calls unwired are wired since). Parts 3 to 5 (dead code, English in town, hidden switches) are missing.
- `inventory\R3-review.md`: items 3, 6, 7 and 9 are not reviewed.
- Nobody but their author has read the coordinator's last commits: 2983d9f (sources, quarrels, steering a story), the gate for lines that only speak about a deed (`TurnReadings::speaks_only_about`, used in `speech.rs`), 8afca36 (digest of `heard_at`), 6211c92 (unknown words before a family answers). The merged P28c and P29c are not reviewed either.
- `know::deliver_correction` and `track_tellings` have no caller: decision 266. P38 should keep or drop them.
- Open packets: P30 (rehearsal), the rest of P31, P37, P38, P39.

At the end, in this order, one heavy command at a time through `scripts/slot.ps1`
1. `cargo check` for grammar, lingua, town, app-headless, app-game; fix; then clippy.
2. Crate tests; explain every moved golden before recording it (only the coordinator records).
3. Cases listed in the workers' reports and in `inventory\R*-review.md`.
4. Baseline campaign and candidate campaign, 1,000 sessions each, paired comparison with `D:\uknown-validation-logs\discourse-candidate-full-v1`.
5. `scripts\check-talk.py`, native probe, release build and sizes.
6. The holdout, once (P39).

Known before the first build, to check or mend then
- Numbered days: the status line and "What day is it?" show index + 1, spoken "day N" uses the raw index (`when::span`, `when::relative`, day.rs, people.rs, place.rs, reply.rs, hear.rs). Mend after the first build: stored messages are touched.
- `chain.rs:359`: an accepted hire does not set the task to Taken, so a volunteer may also get it (found by reading).
- Harvest leaves no record of who reaped. `common.rs::deadline` is worded poorly ("must do the thing").
- `speech/thread.rs` (P26a) is merged and not wired: no `mod` line names it, so it is not compiled. Decision 265 says why; P38 keeps or drops it.
- Digests move wherever `organic.memory` is on (new work records).

Rules that are easy to forget
- After each merge into `lingua-graph`: `git fsck`, then a bundle to `C:\Backup\uknown-lingua\`.
- No push. `D:\Git\uknown` is left alone. Status to the owner in Polish with the percentage of packets.

## Coordinator continuation, 2026-12-19

- `lingua-graph` is the integration branch. `68f7f91` contains the handed-off worktree branches. `a34d1c4` and `614b12c` subsequently restored the missing turn-reader helpers and separated the ways construction. The frozen baseline stays at `2b3624b`.
- At `80b1c73`, family modes and planning outcomes are wired into the live chat and `/why`. The lab accepts later start days. P37 offline analysis exports fallback observations, earliest paired differences and a blinded sample. The runner archives failed attempts before replacing step logs.
- The independent static worksheets are `inventory/R3-review.md`, `inventory/P31-coupling.md`, `inventory/P31b-variants.md` and `contracts/acceptance-readings.md`. All 30 acceptance rows were followed as far as static evidence allowed. Exact reading, state and delivery still require runtime checks. Mixed turns with protected scope conservatively cannot execute a deed; the compatibility planner does not yet identify which move authorized one.
- Static checks at `80b1c73` passed: `git diff --check`, Python AST parse, PowerShell syntax parse, `git fsck --full --no-dangling` and verification of `C:\Backup\uknown-lingua\2026-12-19-80b1c73.bundle`. `rtk proxy codegraph status` reported the checkout is unindexed.
- Validation has begun through `scripts/finish.ps1` and `scripts/slot.ps1`, with four jobs and four test threads. Target `I:\UnKnow-Lingua\target-80b1c73`, step logs `I:\UnKnow-Lingua\validation-80b1c73`. The I: drive is healthy NTFS. Holdout remains sealed. No goldens changed.
- At `80b1c73`, the 24 package checks, workspace all-target check and workspace Clippy passed. Kernel passed 27 tests and Grammar passed 26. The first Lingua run passed 645, failed 4 and ignored 42. The log preserves all four failures. The follow-up run after the structural fixes passed 648, failed 0, ignored 42 and filtered out the corpus inventory golden. That retry preceded the final restriction of the indefinite-recall guard to one question. The Town run is pinned to `f04a338`. Its bundle passed verification and `git fsck`.
- P30 inputs: `D:\uknown-validation-logs\discourse-manifest-v1.json` matches both archived campaign runs at SHA-256 `283a327ca3085044fdaaa8319355d58b1db04d2a6af570d50cc849742aa32890`. Each archived run records 1,000 requested and completed sessions. The older archive lacks state digests. The historical candidate has them. A fresh exact-tag baseline and the migration candidate still require paired runs.
- Corpus preview checkout `I:\UnKnow-Lingua\golden-preview-f04a338` is detached and isolated. The main worktree's examples are unchanged. Git on the preview path needs a command-local `-c safe.directory=I:/UnKnow-Lingua/golden-preview-f04a338` because its common Git directory resides on exFAT.
- The first Town test build at `f04a338` needed the new `Conv.dispute` field in a fixture. The repaired build ran 845 tests: 838 passed, one failed, six were ignored. The seed-two legacy-affect test changed from 153 to 154 decisions as well as both hashes. The independent review traced a candidate cause to `f0c7f7f`, which put the correction exception into generic autonomous retelling. `9d1199e` narrows the exception to the explicit dialogue path. The exact legacy pin is being rerun with no update flag. The first failing log was preserved under `validation-80b1c73/attempts`.
- `3d690c8` makes displayed dialogue days one-based while keeping recorded MCL day indices zero-based. It removes the half-spoken reply prototype, which had no module declaration, and updates existing fixtures. Its bundle is `C:\Backup\uknown-lingua\2026-12-19-3d690c8.bundle`. `9d1199e` also preserves the recipient of a controlled infinitive and updates the exact `/why` schema assertion.
- The first preview at `3d690c8` moved six corpus rows. Two numeric day indices moved by one, one indefinite person lost an incorrect plural, two unsupported subordinate openings stopped looking like bare refusals, and one controlled subject acquired its own role. The new isolated preview at `9d1199e` will check that the controlled recipient survives too. No corpus pin was accepted into the main checkout yet.
- The targeted legacy Town pin passed at `9d1199e` on the existing three seeds, including both affect-off configurations, with no golden update. The first headless pass at `3d690c8` passed 202 and failed only the exact diagnostic field list. The expected list now covers the added fields. `33e0fcd` extends protected-scope visitor gating to old speech and has not run through the full suite. The frozen baseline release is queued in the same slot.
- At `0dd2057` the six reviewed corpus rows are recorded. The accepted bytes match the isolated preview, including the addressee as the helper and the speaker as the recipient. The preview is archived as `I:\UnKnow-Lingua\validation-0dd2057\examples-preview-9d1199e.tsv`. Both temporary proof worktrees were removed without force; the original baseline is untouched and the pre-existing build worktree is still at its integrated ancestor.
- The exact-tag baseline release built from `2b3624b`, with 3,981,312 bytes and SHA-256 `97ce4caee9efb1166b2235b03ca99b95593709ce059673716867daae832ad586`. It differs from both archived executables, so run a fresh baseline against the frozen manifest rather than reusing those binary results as the migration baseline. `0dd2057` passed `git fsck` and its verified bundle is `C:\Backup\uknown-lingua\2026-12-19-0dd2057.bundle`.

## Handoff checkpoint for the next coordinator

- Clean integration head `0dd20575c6551b1bebc13bf3f6de71fe5a540ebd` on `lingua-graph` in `E:\Git\uknown-lingua`. All local branches are ancestors of it. The original `baseline` worktree is still at `2b3624b`; the previously existing `build` worktree is at `614b12c`. Neither needs another merge.
- The exact-head validation sweep is running through `finish.ps1` and `slot.ps1`. At handoff, all 24 individual crate checks, the workspace all-target check and Clippy had completed successfully. Kernel, Grammar, Lingua, World, Sim, Mind, Know and Overmind tests had completed; Town was running. Lingua passed 649, failed zero and ignored 42. Check the files under `I:\UnKnow-Lingua\validation-0dd2057` for the latest exit lines before restarting. The target is `I:\UnKnow-Lingua\target-80b1c73`. An independently launched `cargo run -p app-game --release` was also visible, outside the coordinator's slot. Leave that process alone.
- `finish.ps1` currently reuses `check-talk` as the name of both the crate check and the post-run suite. Invoke `scripts/check-talk.py` directly via `slot.ps1` for the fixed, complex and exchange suites. The completion exit `3` can mean the post-run steps were only printed; inspect the per-step logs. No P30/P37 thousand-session migration run, native probe or P39 holdout has run on this head.
- The native probe input is `I:\UnKnow-Lingua\native-exchange.chat`, a seed-one inn analogue. The frozen baseline executable is `I:\UnKnow-Lingua\baseline-target-2b3624b\release\uknown-headless.exe`. Use the same frozen manifest and adaptive input replay for baseline and candidate. The historical candidate archive is the input replay source, not a substitute for the exact-tag baseline run.
- The remaining implementation estimate at handoff was 5–10%, conditional on failures found in validation. The remaining project effort estimate was 35–45%, mainly paired campaigns, native and reference checks, P38 adjudication and P39. Treat both percentages as estimates.
