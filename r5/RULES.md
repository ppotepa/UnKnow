# R5 batch: rules for every worker (read first)

You are one of five workers on the R5 English dialogue batch. All five work at the same time in the SAME checkout `E:\Git\uknown-lingua` on `main`. The lead (K) reviews and commits each wave. Your cards are in `E:\uknown-lingua-evidence\r5\HANDOFF.md`. Read §1 and §3 once, then your card (by B code) and its §7 rows. Line numbers there come from an older export, so find places by symbol.

1. **One checkout, `main`, no worktrees.** Use read-only git only (`status`, `diff`, `log`, `show`, `blame`, `ls-files`). Never add, commit, stash, reset, restore, checkout, rebase, merge, push or clean. Other workers' uncommitted edits are in the tree: leave them alone.
2. **Code only.** Run no cargo, rustc, clippy, pwsh gates or Python tests. The owner checks everything at the end. You may use:
   - CodeGraph MCP `codegraph_explore` with `projectPath` = `E:\Git\uknown-lingua`, first
   - `rtk` for shell reads
   - targeted Read/Grep
   - `rtk proxy python -I -B` only for read-only inspection scripts that change nothing
   Every card ends as one of:
   - `PATCHED_PENDING_VALIDATION`
   - `ALREADY_FIXED`: shown by reading the code, with an anchor and a counterexample test
   - `BLOCKED`: with the blocker named
3. **Write only your packet's allowlist.** Create new files only in the folders it names. Add a `mod` line only to a file the allowlist names. Never write `Cargo.toml`, `Cargo.lock`, `golden/*`, recorded hashes or digests, `docs/*`, `LOG.md`, `AGENTS.md` or `CLAUDE.md`. Anything meant for the docs goes in your report. If you need a file outside your allowlist, write in the report what change it needs, then go on.
4. **600 lines.** A new file stays at or under 600 lines. A file already over 600 must not grow. Move tests out to a sibling first.
5. **Determinism in core crates.** No floats, no hash-map iteration order, no clock, threads, files or network. Random draws stay pure and keep their order. `unsafe` only in `platform-win32`.
6. **Organic language.** Meaning comes from grammar data, constructions and typed readings (`Analysis`, `Message`, frames, `TurnReadings`). Never from word lists, token `matches!`, `contains()` or other string tests in town. If a fix would need a string pattern, report the missing construction instead. Mark each fix "organic: yes/no".
7. **Method per card.**
   - (a) Find the place by symbol and read its callers (`codegraph_explore`).
   - (b) Decide whether the card's hypothesis holds, citing code.
   - (c) Write the test that would fail on the old code, and say why in the report.
   - (d) Fix the cause, never an expected value.
   - (e) Mechanical moves change no behaviour. Keep moves and behaviour changes in separate files or separate steps, and say which is which.
   - (f) Do not edit tests owned by others to make yours pass.
   - (g) Save your diff: `rtk proxy git diff -- <your files> > E:\uknown-lingua-evidence\r5\diffs\<lane>-<card>.patch`. New untracked files: list them in the report.
8. **Tests you write must be non-vacuous.**
   - Assert typed fields, not strings, where a typed value exists.
   - A selection that could match zero items must assert it matched at least one.
   - Name tests in plain English sentences, like the existing ones.
9. **Report:** append to `E:\uknown-lingua-evidence\r5\reports\lane-<n>.md`, at most 150 words per card:
   `ID · STATUS · files · tests written (name: what fails on old code) · deviations · interface changes needed · golden/hash moves expected · doc wording for K · organic yes/no · risks`.
   Ask no questions back. When a card is blocked, name the blocker and go on with the rest.
10. English in code, comments, test names and game text. Never name non-public repositories.
