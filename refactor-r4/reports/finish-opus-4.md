# finish-opus-4 (tooling, validation, measurement)

## Item 1 (part A, no binary needed) · PASS
Files changed: none. Logs: E:\uknown-lingua-evidence\refactor-r4\final\opus-4\
- `python -I -B scripts/rules.py validate` exit 0 (rules-validate.log); `check` exit 0, status current, 0 generated rules, run order of the 8 built-in sources (rules-check.log).
- `pwsh scripts/test-gate-artifacts.ps1` exit 0, 29 checks passed; `test-gate-paths.ps1` exit 0, 36 passed; `test-gate-v4.ps1` exit 0, 10 passed; `test-worker-checkout.ps1` exit 0, fixture passed.
- Python unittest discover: run after item 3 (needs UKNOWN_TEST_BIN), see below.

## Item 2 · line gate
- `line_gate.py --source worktree --mode migration --base f97be66b` exit 1, 3 violations, all in the 11 frozen FLOW-2 files (uncommitted): english/analyze/sentences.rs 610 (base 573), town/src/player_facts.rs 994 (allowed 855), world/packs/core/en/words.txt 1156 (allowed 1155). Not R4's; FLOW-2 must shrink them before it is committed.
- Same on the committed tree (`--source commit --rev HEAD`): exit 0, 0 violations. Base f97be66b had 35 files over 600, HEAD has 26.
- `--mode strict` (worktree) exit 1, 27 over 600. Reasons: code files left: `town/src/player_facts.rs` 855 at HEAD (frozen FLOW-2 file, 994 in the tree), `town/src/speech/interpret.rs` 603 (unchanged since base, not in any R4 card), `lingua/.../sentences.rs` 610 (worktree only, frozen). Documents: LOG.md 1565, docs/lingua.md 3379, docs/masterplan.md 1212, docs/overmind.md 615, docs/measures/gaps.md 1341, docs/dialogs/{campaign.json 1171, conversations-50.txt 1086, gaps.txt 1442, v4-intro.txt 1161} (docs out of R4 scope). Recorded goldens (9 files under golden/, re-recorded only by the lead; splitting moves the readers). Lock files (spikes/ui-egui 618, spikes/ui-size 5361, tools/talk-tui 1738; generated). Data: world/packs/core/en/hints.txt 992 and meanings.txt 1025 (opus-2 item 2, A45 rest), words.txt 1156 (frozen).
Logs: line-gate-migration.log, line-gate-strict.log, line-gate-head-migration.log, line-gate-base-report.log.

## Item 3 · release build · PASS
`slot.ps1 F:\Build\uknown-lingua\r4\opus-4 cargo build --release -p app-headless -p app-trace -p app-game` (shared checkout = HEAD a67776d8 plus the uncommitted work of the tree at 19:2x) exit 0, 123 s. Log: final\opus-4\release-build.log.
Ready folder: F:\Build\uknown-lingua\r4\opus-4\release\ — uknown-headless.exe 5,200,384 B; trace.exe 243,200 B; uknown.exe (app-game) 5,189,632 B (lingua-choose-train.exe 157,696 B). Warnings in release: lingua 26, town 18, app-game 9, app-headless 6, platform-win32 2, know/pane/phrase 1 each, worldgraph build script 1 (owners: opus-1/2/3).

## Item 1 (part B) · Python unittest · FIXED
- Without UKNOWN_TEST_BIN: 204 run, OK, 1 skipped (unittest-nobin.log).
- With UKNOWN_TEST_BIN=F:\Build\uknown-lingua\r4\opus-4\release: exit 1, 204 run, 1 failure: test_recovery.RealRecoveryTests.test_snapshot_pair_... (`3 runs, 0 reused, 3 failures`: "missing world or state hash", no .log). Cause, pre-existing (not R4; run_setup/run_options unchanged since f97be66b, test never run before): affect is on by default (2S1), so a plain `--record-run` takes the options path (TOWN-RUN-7), which prints only the receipt and writes no chronicle; and batch_files expected the TOWN-RUN-2 header, while the plain record is TOWN-RUN-5 now.
- Fix (scripts only): bulk.py runs each seed with `--affect off` (the plain, option-free run the audit was written for); batch_files.RUN = 'TOWN-RUN-5', TOWN-RUN-2 kept readable in TRAILERS; test_recovery's synthetic envelope uses files.RUN. Patch: final\opus-4\item1-bulk.patch.
- After: 204 run, OK, 0 skipped, RealRecovery ok (unittest-2.log).
- Doc wording for K: "bulk.py runs the plain configuration (--affect off) and records TOWN-RUN-5."

## Item 5 · replay · EQUAL (no difference found)
- Old: f97be66b, `git worktree` F:\Build\uknown-lingua\r4\wt-base, release into F:\Build\uknown-lingua\r4\opus-4-base (exit 0, 144 s, base-release-build.log). New: clean HEAD a67776d8 from `git archive` into F:\Build\uknown-lingua\r4\src-head (not the shared tree, which holds uncommitted work), release into F:\Build\uknown-lingua\r4\opus-4-head (exit 0, 128 s, head-clean-release-build.log). Exes differ (sha256 455cdac9… vs 99aa1070…).
- `same_run.ps1 -Days 2 -Sequential -ExactState -Work F:\Build\uknown-lingua\r4\replay` through the slot: exit 0, `equal (20 streams, with exact world and state digests)`, seeds 1-5, events/said/chronicle/measure all equal, world and state hashes equal (replay.log).
- Extra: base vs the shared-tree build (HEAD + uncommitted FLOW-2 and finish work at ~19:25): also exit 0, all equal (replay-tree.log).
- So the expected S41/S42/S46 differences do not appear in this configuration (--living on --speech organic, 2 days, 5 seeds); either they lie outside these streams (S42's scheduler hash is not in the state hash or the event rows) or need other options. Not investigated further.
- Sizes (clean builds) f97be66b → HEAD: uknown-headless.exe 5,167,616 → 5,196,288 (+28,672); uknown.exe 5,156,864 → 5,185,536 (+28,672); trace.exe 243,200 = 243,200.

