# Rules for every worker of the refactor batch (read first)

You are one of five workers. All five work at the same time in the SAME checkout, `E:\Git\uknown-lingua`, on branch `main`. The lead (K) reviews and commits. Breaking these rules destroys other people's work.

## Git
- Read-only git only: `status`, `diff`, `log`, `show`, `blame`, `ls-files`. NEVER `add`, `commit`, `stash`, `reset`, `restore`, `checkout`, `switch`, `rebase`, `merge`, `push`, `clean`, `worktree`.
- Never revert or "fix" a change you did not make. Other files change under you: that is the other workers.

## Files
- Write ONLY the files your card lists as yours ("Write set"). New files only inside the folders your card names; if a new Rust module needs a `mod` line in a file that is not yours, stop that part and report it.
- Never edit `Cargo.toml`, `Cargo.lock`, `golden/*`, or recorded hashes/digests. If your change moves a golden, say which test and why; do not re-record (`UPDATE_GOLDEN` is forbidden for you).
- Do not edit docs (`docs/*`, `LOG.md`, `AGENTS.md`); put the wording you want in the docs into your report and K writes it.
- Keep files at most 600 lines when new; do not grow a file already over 600.

## Mode (since 2026-12-20, owner's order)
- CODE ONLY. Do not run cargo, rustc, clippy, pwsh test scripts or Python tests. K builds and tests everything at the end. Ignore the build/test lines below and in the task cards; write the tests, do not run them. Judge a hypothesis by reading the code (CodeGraph callers/callees); write the regression test so that it would fail on the old code and explain why in the report. Mark every status "untested".

## Tools
- In this indexed checkout use CodeGraph first: MCP `codegraph_explore` with `projectPath` `E:\Git\uknown-lingua` (or `rtk proxy codegraph explore "..."`). Run shell commands through `rtk` (`rtk proxy <cmd>` when exact output or exit codes matter).
- Build only into your own target: set `CARGO_TARGET_DIR=F:\Build\uknown-lingua\lane-P<n>`, `TEMP` and `TMP` = `F:\Build\uknown-lingua\tmp\P<n>` (create them), `CARGO_BUILD_JOBS=3`.
- Test only your crates: `cargo test -p <crate> [filter]`, and check that the filter selected more than 0 tests. Python: `python -I -B scripts/<test>.py`.
- If a build fails in a file you do not own, it is another worker mid-edit: wait a few minutes and retry (up to 3 times), then report it. Do not touch that file.

## Method (from the review kit, `E:\Git\uknown-lingua\refactor_batch\tasks\<ID>.md`)
1. Read the task card. Its line numbers are from an older export: find the place by the symbol name.
2. First write the test that could DISPROVE the hypothesis, and run it on the unchanged code. Save its output to `E:\uknown-lingua-evidence\refactor-batch\logs\<ID>\before.txt`.
3. If the test passes on the unchanged code, the defect is not there: status ALREADY_FIXED or NOT_REPRODUCED; keep the test only if it is a useful regression guard; no fix.
4. If it fails: fix the cause (not the symptom, never by changing an expected value), run again, save `after.txt`. Keep determinism (no float, no hash-map iteration order, no clock, no threads, no I/O in core crates).
5. Save `git diff -- <your files>` for that card to `logs\<ID>\diff.patch` when the card is done, so K can commit cards separately.
6. Cards the review marks as "refactor" must not change behaviour.
7. English in code, comments and test names. Do not name non-public repositories.

## Report (at most 150 words per card, one block per ID)
`ID · STATUS (FIXED | VERIFIED | ALREADY_FIXED | NOT_REPRODUCED | BLOCKED | WAITING_FOR_WAVE) · files · test before → after (command, passed/failed/ignored counts) · deviations · golden moves · doc wording for K · risk`. No questions back; if something blocks one card, go on with the next independent one.
