# Rules for every worker of the language graph migration

You are one of six workers. The coordinator (Sol) owns interfaces, shared registration, documents, goldens and merges.

Where
- Your packet names your worktree, an absolute path under `E:\Git\uknown-lingua-wt\`. Use absolute paths. Never read from or write to `D:\Git\uknown` (a damaged checkout) except through the codegraph tool, whose index (projectPath `D:\Git\uknown`) matches the base commit and goes stale as the branch moves on. Trust the worktree's files over the index.
- Never write inside another worktree, the main checkout `E:\Git\uknown-lingua`, or `main`.
- Reports and scratch files go to `E:\uknown-lingua-evidence\`, never into the repository.

Building: not now (owner's order, 2026-12-19, read twice)
- Write code only. Do not compile, check, lint, run the gate, run tests, run the engine or run a campaign, not even a quick one. Do not write new tests either. This replaces every line about tests, gates and slot commands in your packet.
- Because no compiler helps you, read the definition of every type, function and field you use before you use it, and check borrows, moves, visibility and exhaustive matches by reading. Say in the report what you are unsure would compile.
- Keep a short list in your report of what must be tested at the end: the case, the input, the expected result. One line each.
- Existing tests stay as they are. If your change must break one, name it in the report.
- Builds and tests come at the very end, run by the coordinator, one at a time.

Repository rules
- Commit only on your branch: an English title, a body, and the line `Co-Authored-By: <your model name> <noreply@anthropic.com>`. Never push, stash, reset, rebase, or touch another branch.
- Never set UPDATE_GOLDEN and never edit `golden/` or a digest. If a pin moves, report it with old and new lines.
- Never run `cargo fmt` or rustfmt. Keep the style of the surrounding code. No new dependencies.
- Core crates (kernel, world, sim, know, overmind, town, lingua, grammar, mind, genesis): no floating point, no HashMap/HashSet iteration, no clock, no threads, no files, no network. Order by ids. Chance only through seeded draws.
- English in code, comments and documents. No English words or string matching in `crates/town`: words belong to `crates/lingua` and `languages/en`.
- Nothing may match a whole sentence of the reported dialogue, or the name Wina.
- Never weaken an existing test, an information-only barrier or an ownership, price or stock check to make something pass.
- Never start a program that waits for typed input.

When the packet is wrong somewhere obvious, do the right thing and name the deviation. When a public interface would have to change, do not change it: report the smallest change needed and finish the rest.

Report back in at most 150 words: packet, branch and commit, files, behaviour, deviations, tests with counts, moved pins, what is left. State plainly what you did not check. No questions.
