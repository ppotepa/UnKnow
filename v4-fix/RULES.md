# Fixing the red tests of the game: rules for both workers

Repository: `E:\Git\uknown-lingua`, branch `main`, the working tree itself (no worktree). Two workers edit at the same
time: L owns `crates/lingua/**` and `languages/**`; T owns `crates/town/**`. Never edit outside your crate; say in the
report what you would need there. `CONCEPTS/` is not part of this.

- Messages of every red test: `E:\uknown-lingua-evidence\v4-fix\full-1.log` (find `---- <test> stdout ----`).
- For each red test first find out WHICH SIDE IS RIGHT. Use `git log -S'<text>' --oneline -- <file>` and `git show <commit>`:
  the test was green once; find the commit that moved the behaviour and read whether it was meant. `docs/lingua.md`,
  `docs/overmind.md` and section 4 of `docs/FOUNDATION.md` (the decisions) say what is meant.
  - The code is wrong -> fix the code, at the cause, in the smallest way. Never weaken a test to make it pass.
  - The test states an older meant behaviour (a count, a version byte, a list of switches) -> correct the test's expectation
    and say why in one line of the report.
  - A recorded file (`docs/bench/**`, `golden/**`, `chart.tsv`, `examples.tsv`, `docs/*.tsv`) -> do NOT record it. Report the
    first differing lines and the cause of each kind of difference. Never set `UPDATE_GOLDEN`.
- Hard rules of the core crates: no floats, no HashMap iteration, no clock, no threads, no files, no new dependencies.
- Heavy commands only through the slot, one at a time, from `E:\Git\uknown-lingua`:
  `pwsh -NoProfile -File scripts/slot.ps1 'E:\Git\uknown-lingua-wt\target-main' cargo test -p <crate> --offline --lib <filter>`
  (four jobs are set by the slot). It waits for its turn; another command may hold it for many minutes, so start it in the
  background and read code meanwhile. Use filters; run the whole crate once, at the end.
- If the build breaks in the other worker's crate, wait a minute and try again; do not touch it.
- Keep the tree compiling: make an edit complete before you go on.
- No `cargo fmt`, no `git add/commit/stash/reset/checkout/restore/rebase/push`. Leave your changes in the working tree.
- Code and comments in English, in the style of the file.
- Report in at most 150 words: per test: code fault or old expectation, the cause with the commit, the file changed; totals of
  the last run of the whole crate; what is left red and why.
