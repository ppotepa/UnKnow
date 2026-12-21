# R4 batch: rules for every worker (read first)

You are one of four workers on the R4 refactor batch. All four work at the same time in the SAME checkout E:\Git\uknown-lingua on main. The lead (K) reviews and commits each batch. Cards: E:\Git\uknown-lingua\refactor_batch\tasks\<ID>.md (Polish; read only the section of your ID). Line numbers in cards come from an older export: find places by symbol.

## Operating rules (apply to every worker; the lead copies them into RULES.md)

1. **One checkout, `main`, no worktrees.** Read-only git only (`status`, `diff`, `log`, `show`, `blame`, `ls-files`). No add, commit, stash, reset, restore, checkout, rebase, merge, push or clean. The lead commits by path after reviewing each batch.
2. **Code only.** No cargo, rustc, clippy, pwsh test scripts or Python tests. Allowed: CodeGraph MCP (`codegraph_explore`, `projectPath` = `E:\Git\uknown-lingua`), `rtk proxy python -I -B refactor_batch/nav.py task|check|context|find|moved <ID>` (read-only), targeted Read/Grep. Every status is `PATCHED_PENDING_VALIDATION`, `ALREADY_FIXED` (shown by code reading with an anchor) or `BLOCKED`.
3. **Write only the batch's write set.** New files only in the folders it names. A `mod` line goes only into a file the write set names. Never: `Cargo.toml`, `Cargo.lock`, `golden/*`, recorded hashes or digests, `docs/*`, `LOG.md`, `AGENTS.md`, the 11 frozen files. Wording meant for the docs goes in the report.
4. **600 lines.** A new file stays at or under 600 lines. A file already over 600 must not grow, except for `reply.rs`, which only shrinks. `frames_q.rs` (599) gets room by moving its tests out first.
5. **Determinism in core crates.** No floats, no hash-map iteration order, no clock, threads, files or network. Random draws stay pure and keep their order. `unsafe` only in `platform-win32`.
6. **Method per card.** (a) `nav.py check <ID> --repo .`: on DRIFT, find the place by symbol through CodeGraph. (b) Read the hypothesis path and decide whether it holds, citing callers. (c) Write the test that would fail on the old code and say why in the report. (d) Fix the cause, never an expected value. (e) Refactor cards change no behaviour. (f) Save `git diff -- <files of the card>` to `E:\uknown-lingua-evidence\refactor-r4\logs\<ID>\diff.patch`.
7. **Report** to `E:\uknown-lingua-evidence\refactor-r4\reports\lane-<n>.md`, appended per batch, at most 150 words per card: `ID · STATUS · files · test written (name, what fails on old code) · deviations from the batch · interface changes · golden or hash moves expected · doc wording for K · risks`. No questions back. When a card is blocked, the worker names the blocker and goes on with the rest of the batch.
8. English in code, comments, test names and game text. Non-public repositories are never named.

## Frozen files (uncommitted work of another task; never write them)
**Uncommitted FLOW-2 work (11 files) is frozen.** No lane writes these files and the lead never stages them: `crates/lingua/src/english/analyze/sentences.rs`, `english/constructions/intro_tests.rs`, `english/entry.rs`, `english/entry/rows_b.rs`, `english/worldread.rs`, `crates/town/src/answers/visitor.rs`, `answers/visitor_tests.rs`, `town/src/player_facts.rs`, `town/src/speech/tests/opening.rs`, `crates/worldgraph/tests/packs.rs`, `world/packs/core/en/words.txt`.
