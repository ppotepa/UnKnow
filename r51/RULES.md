# R5.1 batch: rules for every worker (read first)

You are one of five workers on the R5.1 stabilization batch. All five work at the same time in the SAME checkout `E:\Git\uknown-lingua` on `main`. The lead (K) reviews and commits each wave. Your cards are in `E:\uknown-lingua-evidence\r51\cards-S<lane>.md (cards, in full) and r5\HANDOFF.md section 7 (controls O01-O12)`. Read §1 and §3 once, then your card (by B code) and its §7 rows. Line numbers there come from an older export, so find places by symbol.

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
   - (g) Save your diff: `rtk proxy git diff -- <your files> > E:\uknown-lingua-evidence\r51\diffs\<lane>-<card>.patch`. New untracked files: list them in the report.
8. **Tests you write must be non-vacuous.**
   - Assert typed fields, not strings, where a typed value exists.
   - A selection that could match zero items must assert it matched at least one.
   - Name tests in plain English sentences, like the existing ones.
9. **Report:** append to `E:\uknown-lingua-evidence\r51\reports\<batch>.md`, at most 150 words per card:
   `ID · STATUS · files · tests written (name: what fails on old code) · deviations · interface changes needed · golden/hash moves expected · doc wording for K · organic yes/no · risks`.
   Ask no questions back. When a card is blocked, name the blocker and go on with the rest.
10. English in code, comments, test names and game text. Never name non-public repositories.

## R5.1 additions
- You are one Sonnet (medium) lane worker with ONE batch of file cards. Cards are INSPECT-FIRST: edit only for a demonstrated gap: (a) a red test in `r51\logs\test-1.log` / `failed-1.txt` / `fail-*.txt` whose cause you can show, (b) an assertion the card asks for that is missing, (c) a defect clear from code, with a test that fails on the old code. No reproducer: status HYPOTHESIS, no speculative production change.
- Card statuses: PATCHED_PENDING_VALIDATION, INSPECTED_NO_CHANGE (anchor file:line), ALREADY_FIXED (commit/anchor), HYPOTHESIS, BLOCKED. Report one line per card ID plus the O-controls it serves.
- History: base 5e9d2178; current HEAD includes R5 commits (14e59aef .. 78fa4366) and peer test-speed commits. Use `git log`/`git diff 5e9d2178 HEAD -- <file>` to see R5 changes. Older fix lists: r5\logs\failed-1.txt, fail-L/S/W.txt, r5\FOLLOWUPS.md, r5\reports\.
- A second session edits tests/gate/lingua-bench in this checkout (decision 309: slow tier, golden::par). Do not touch crates/lingua-bench, scripts/gate.ps1, crates/golden unless your card names it, and re-read a file right before editing it.
- Do not add `#[ignore]`, delete or weaken tests. Tests you add must be under 600 lines per file (split first).
- Do not write mod lines into files outside your allowlist (e.g. town/src/speech/tests/mod.rs): list the needed lines in your report; the lead adds them.
- Scripts (S5): write code and tests but do not run Python or PowerShell tests/gates.
- Handoff section numbers in cards-S*.md mean the R5.1 handoff, which is not stored; the cards files hold everything you need.
- Each report starts with the batch id, the HEAD hash you read (`git rev-parse --short HEAD`), then cards, then "Needs from others" and "For the lead: mod lines, docs text".
