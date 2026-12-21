# Common rules for S1, S2, H1, H2 (from AGENTS.md and the owner's standing orders)

Repository: E:\Git\uknown-lingua, branch main. You work directly on main in the working tree. NO worktree.
The tree already has uncommitted edits of others (speech.rs, reply.rs, answers/*.rs, app-game beasts.rs, side/say.rs,
LOG.md, concat.*). Never revert, stash, reset, checkout or reformat them. Edit only inside your own files, in place.
- Do NOT commit, push or run git write commands. The lead commits.
- Do NOT compile, run cargo, run tests, run the game or run python test files. The owner orders one check at the end.
  Code by careful reading. Re-read your own diff once. Report "written, not compiled, not tested".
- Tools: use CodeGraph first (`codegraph_explore` with projectPath "E:\Git\uknown-lingua") for Rust; shell via `rtk`
  (e.g. `rtk proxy <cmd>` when exact output matters). Targeted Read/Grep for unindexed files (python, txt, md).
- Never run cargo fmt. English in code, comments, fixtures. No cost figures. No non-public repository names.
- Core crates (town, lingua, worldgraph...): no floats, no HashMap iteration, no clock, threads, files, network.
- The model never decides: outcomes belong to the engine.
- Do not change expectations only to match current output. A wrong packet: do the right thing, name the deviation.
- Report at most 150 words: files, what is written, deviations, what is left, what you could not verify. No questions.
- Audit text (source of truth for findings): E:\uknown-lingua-evidence\audit-2026-12-20\AUDIT.md
