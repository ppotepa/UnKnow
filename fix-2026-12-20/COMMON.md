# Rules for every worker of the repair wave (H1-H6)

You are a worker on the Rust repository uknown. You repair one defect found by the audit of `39e1cff` (report: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\report\AUDIT-REPORT.md`, defect register in its Appendix B, also `report\DEFECTS.md`).

## Where you work
- **No git worktree, no git at all in the main checkout.** Your copy is a plain directory `F:\ukfix\Hn` (n = your packet number), a `git archive` of `main` prepared by the lead. Edit only the files your packet names, inside that copy. Never edit `E:\Git\uknown-lingua`.
- **Deliver** a patch of your copy against the pristine copy `F:\ukfix\pristine`:
  `diff -ru F:/ukfix/pristine F:/ukfix/Hn > E:/uknown-lingua-evidence/fix-2026-12-20/Hn/Hn.patch` (only your files may appear in it; exclude build output).
- **NO BUILDS AND NO TESTS in this round (owner's order 2026-12-20).** Do not run `cargo` (no build, check, test, clippy, bench), no Python test runs, no engine runs. Write the code and the tests the packet names by careful reading of the source (CodeGraph shows verbatim source and callers); the lead compiles and tests later. Because nothing is compiled, be exact: check every type, field, import and signature against the source before you write it, use only items that exist, and re-read your whole patch once at the end looking for syntax and type errors. Where a packet says "check" or "run", it is deferred: say in your report what the lead should run.

## Tools
- CodeGraph first: MCP `codegraph_explore` with `projectPath` `E:\Git\uknown-lingua` (the index is of the main checkout; your copy has the same source). If MCP is unavailable, `rtk proxy codegraph explore "<names>"`.
- Shell through RTK (`rtk proxy <cmd>` when exact output or exit codes matter). Report any tool fallback.

## Rules (AGENTS.md)
- Core crates (`lingua`, `town`, `overmind`, `worldgraph`, `world`, `kernel`): no floating point, no iteration over hash maps, no wall clock, no threads, no files, no network. Random draws only through `kernel::draw`.
- No external crates. English in code, comments and game text. Never run `cargo fmt` or rustfmt. Never start a program that waits for typed input; never leave a command running in the background.
- **Recorded hashes and goldens** (`golden/`, `docs/ui-baseline/digests*.csv`): never re-record. If yours move, list each moved line, old and new, judged better / same / worse. Worse means fix it before you hand back.
- **Do not open** `E:\uknown-lingua-evidence\audit-v2-2026-12-20\lanes\S2\heldout\` (the locked held-out set; it is kept for the re-measurement).
- If the packet is wrong in an obvious place (a field a type lacks, a wrong English form, a test that contradicts its rule), do the right thing and name the deviation. If an interface outside your files must change, do not change it: say so in the report.

## Report (at most 150 words, to the lead)
Patch path; files; deviations from the packet; tests written (names), none run; goldens that would move (your reading); anything left undone; what the lead must run first. No questions back.
