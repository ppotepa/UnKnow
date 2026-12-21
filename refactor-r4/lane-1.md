## Lane 1 — Tooling, gates and the extension CLI (12 cards + the CLI goal)

**1.1 Line gate honest about Git conflicts — T43**
- Write: `scripts/line_gate.py`, `scripts/test_line_gate.py`.
- Anchors: the index reader that drops `_stage` and keeps the last stage per path (`line_gate.py:108–154`, by symbol); the tests at `test_line_gate.py:97–110,161–176`; `refactor_batch/proof/probe_v4.py` (T43 case: stages of 1, 601 and 2 lines give exit 0).
- Do: in `--source index`, any path with stage ≠ 0 → `BLOCKED: unresolved conflict <path> (stages 1,2,3)` and exit 2. In `--source worktree`, read `git ls-files -u -z` and report unmerged paths as BLOCKED (exit 2). The policy goes into the module docstring. `--source <rev>` never looks at the index. Read errors give exit 2 in every mode.
- Tests: stages 1/2/3, add/add (2+3), modify/delete (1+2), resolved index (only 0) passes, plain deletion, UTF-16 and CRLF still handled, report mode still gives 2 on a tool error.

**1.2 Gate report integrity and path union — T41, T42**
- Write: `scripts/gate.ps1`, `scripts/gate-plan.ps1`, `scripts/test-gate-artifacts.ps1`, `scripts/test-gate-paths.ps1`.
- Read: `gate.ps1:67–72,99–130,181–267`, `compare-gate.py:27–62`, `check-talk.py:38–39`, `trace-compare.py:36–50`.
- T41: separate stderr from the JSON stream. An unparsable line → a named problem that fails the run (not `Odd`). Compare each binary's libtest summary (`N passed; M failed; K ignored`) with the test rows received. A legal zero is allowed when the summary says 0. Keep "execution failed" apart from "evidence incomplete". The guarantee (integrity of the received stream; a whole lost artifact is caught only by the expected-target list) goes in a comment.
- T42: `@(ConvertFrom-DiffZ …) + @(ConvertFrom-PorcelainZ …)`, normalised and deduplicated after the union. Map helper modules to their real tests (`check_talk_graph.py` → `test_check_talk.py`, `test_check_talk_run.py`; `trace_compare_mcl.py` → its tests). Golden-only and `docs/ui-baseline` changes select the compiled tests that read them. Anything unassigned prints `UNMAPPED: <path>`. `gate.ps1` passes on exit 2 from line_gate.
- Tests: two artifacts with the second object cut; two exit-0 processes, the second claiming 2 passes and sending 1 row; a valid zero-test binary; ignored tests; both concurrency modes. Path union with 0, 1 and many paths per side, duplicates, spaces, renames, plus the case `crates/town/src/features.rs` committed and `scripts/check_talk_graph.py` local.

**1.3 Rules CLI tells the truth — A41, A42 (Python half)**
- Write: `scripts/rules.py`, and new `scripts/rules_kit/*.py` if needed to stay under 600 (`rules.py` stays the entry point; it adds its own folder to `sys.path` because `-I` drops it). Also `scripts/test_rules.py`, and new `scripts/test_rules_cli.py`.
- Read: `rules.py:180–189,245–320,395–428,448–466`, `candidates.rs` `SOURCES`, `motive/tests/registry.rs:117–159`, `proof/probe_v4.py` (A41, A42).
- Do: one `analyze()` result used by `check`, `context` and `list`. `requested_profile` (manifests) is kept apart from `index_profile` (parsed from the generated index.rs), with `status: current|stale|unknown` and `evidence: "source-text"`, never a claim about the binary. Built-ins point to the real file `crates/town/src/motive/tests/registry.rs`, the test function names found there, and a cargo filter that matches them. A new rule gets `planned: true` paths. On error the output is still JSON, `{"ok":false,"problems":[…]}`, with exit 1. Id check under C-RULE v2: textual comparison of the generated `ID` line with the manifest, and the report names the authority, `rust test motive::tests::registry::generated_rule_ids_match_their_modules`. No Rust parser beyond the two fixed generated lines.
- Tests: each of the 8 built-ins, a new rule, a disabled rule, an enabled rule, a stale index (manifest-only change), a broken manifest. Every built-in filter matches at least one test name. `list`, `context` and `check` change nothing (the test compares a tree hash before and after).

**1.4 Extension CLI for agents (primary goal; A43 template part)**
- Write: the same files as 1.3.
- Commands (JSON by default, `--text` for people, read-only unless marked):
  - `contract`: version 2, the Rust signatures of C-RULE v2, contract file paths (`motive/extension.rs`, `candidates.rs`), the ranking anchor (`motive/rank.rs`), the privacy guarantees.
  - `new <id> [--after X] [--dry-run]` (writes; `add` stays as an alias): renders the v2 `mod.rs`, manifest and tests.
  - `register [--check]` (writes unless `--check`; `sync` stays as an alias): renders `index.rs` with `RULES`, `MODULE_IDS` and `CONTRACT`.
  - `deps <id>`: resolved run order, predecessors, cycle diagnostics.
  - `tests <id>`: existing test files and filters (verified to exist), or the planned ones.
  - `validate [<id>]`: manifest, ids, index freshness, wiring and contract version, plus the cargo commands for K. It runs no cargo.
  - `context <id>`: a one-shot bundle with the contract, the files to create or edit, tests, deps and validation commands, so an agent needs no other navigation.
- Tests in `test_rules_cli.py`, one temporary layout per command (the pattern of `test_rules.py:64–89`). `--help` documents each command. The report gives a ≤10-line usage block for the AGENTS.md note.

**1.5 One validation entry for K — T44**
- Write: `scripts/validate-refactor.ps1`.
- Read: `gate.ps1:85–105,270–277`, `validate-refactor.ps1:77–136`, `test_recovery.py:322–332`.
- Do: before generation and before compiling, `python -I -B scripts/rules.py validate` (no automatic sync). Then the whole Python discovery (`-m unittest discover -s scripts -p "test_*.py"`), separate runs of `test-gate-artifacts.ps1`, `test-gate-paths.ps1` and `test-gate-v4.ps1`, `test-worker-checkout` kept, and `UKNOWN_TEST_BIN` = the release folder with `uknown-headless.exe` and `trace.exe`. A test skipped for lack of a binary is listed as skipped. The line report prints its exit code, the files and the difference from `-Base`. Each step logs to its own file with its exit code.

**1.6 Source-rule tests that survive moves — U45, A44**
- Write: `crates/pane/src/widgets/tests.rs`, `crates/pane/src/tests.rs`, new `crates/pane/src/source_rules.rs` (test-only shared list, with a `#[cfg(test)] mod` line in `crates/pane/src/lib.rs`); `crates/town/src/pin_heard.rs`; the HeardSpeech text test in `crates/town/src/admit.rs`; `crates/lingua/src/inventory_tests.rs`; the source-check test in `crates/app-game/src/stage6.rs`.
- U45: one list of allowed sources and rules, a recursive walk (including `widgets/text/`), and production declarations after the first `cfg(test)` are also checked. Where text can't be split reliably, require tests to sit after the production code or in their own file. All 74 cases are kept.
- A44: replace indentation-exact text reads (347 entries, 120 TSV rows) with typed or token reads. Expected results stay independent. An exhaustive destructuring pattern (no `..`) forces review of each new field. No lingua→town dependency, no file access outside tests. The report names the perturbations K should try (moved entry, changed entry, extra field).

**1.7 Lingua tests that check what they claim — L42, L43**
- Write: `crates/lingua/src/english/attach_tests.rs`, `crates/lingua/src/english/graph/tests.rs`.
- L42: for every accepted reading find the Buy event (also under an operator), require exactly one `Amount` of the expected type and value, the right Theme and a valid message. Cover "on 3 coins", a conflict, and a control without the rule. `money` without a number invents no price. Keep the older-analysis path apart from the graph path (`attach.rs:119–159,239–248`, `turns/links.rs:163–179`).
- L43: keep source spans (`plan/turn.rs:100–101`), require a Greet covering the second clause or a documented merge spanning both. Cases with a name and with "Hello" alone. "Nice to meet you. I buy the": error placed in the second clause. No parser change.

**1.8 Line limit for data and fixtures — A45 (after SP3)**
- Write: `world/packs/core/concepts/{20-people,30-items,80-activities}.txt` and the new split files next to them; `crates/lingua/data/intents.txt` and its loaders (`english/intents.rs:32`, `english/graph/inventory.rs:15`); `languages/en/turns.txt` and `english/dialogue.rs:260`; `crates/worldgraph/tests/golden/{describe,roundtrip}.tsv`, `tests/golden.rs`, `examples/golden_dump.rs`; `crates/worldgraph/src/source.rs`, `build.rs`.
- Excluded: `en/words.txt` (frozen), `meanings.txt` and `hints.txt` (only if the loader accepts parts without change; otherwise BLOCKED with the reason), `golden/*.txt` (proposal only), `docs/*` and `LOG.md` (a split proposal for K), Cargo.lock files (never).
- Step 0: explain the five growths in `proof/limit_v4.txt`. Then for each set: prove the loader order (`source.rs:415–425`, `build.rs:34–50`). Split only on section boundaries, with names that sort into the same place. Separators, headers, order and line diagnostics stay the same. Write a test that compares the joined stream before and after (or the generated tables and ids).
