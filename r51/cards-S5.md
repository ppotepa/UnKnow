# S5 cards (Evidence, tooling, integration). Inspect first; edit only for a demonstrated gap. Python/PowerShell scripts: write code and tests, do NOT run them in STATIC mode.

## S5 investigations (handoff §3)
1. Own the red-test ledger, initial signatures, documentation and orchestration. Separate baseline changes, fixture updates and production repairs. Goldens only after the specific changed outputs have independent assertions and reviewer signoff. No broad replacement or retroactive baseline rewrites.
2. scripts/dialogue_score.py:468 identity, scenarios and frozen units are optional in the general tool. Require all three for release. :342 unit grouping, :376 thresholds. Add a release-level check in the validation harness that rejects missing metadata, evidence gaps, failed critical constraints and an unaccepted summary even on exit 0. Keep exploratory scoring usable. Tests: empty identity, absent scenario, missing twin, duplicate key, retry, mismatched engine. Keep study and performance verdicts separate from rubric acceptance.
3. scripts/analyze_dialogue_campaign_review.py:112 prefix samples vs :313 session_sample; :356 session_sample_command for whole pairs. Separate answer key and blind sheet. Check missing tails and unequal input histories before accepting pairs. Release evidence links from verdict to raw events. Never label an unobserved event as a negative result.

## Cards (S5.1 writes document content into its REPORT only; lead applies to Cargo.toml, LOG.md, golden, docs)
F001 Cargo.toml:28 [profile.test] — Compare cold and warm test build time for line-tables-only with the historical profile. Retain actionable panic locations. (report only; note decision 309 / commit 4dbf0199)
F002 LOG.md:5 English dialogue batch R5 — Record the exact tested tree, red to green mapping, skips, measured evidence and still-blocked work after each integration. (draft text in report)
F019 crates/golden/src/lib.rs:44 par — Inspect mismatch output, recording scope and write protection. Keep UPDATE_GOLDEN off during discovery.
F184 crates/town/src/motive/rules/index.rs:10 RULES — Generated index only. Regenerate through rules CLI after manifest review, compare bytes twice. (do not hand-edit)
F258 docs/FOUNDATION.md:401 308 — Record any new policy before implementation. Preserve decisions 306 and 308 and date changes. (draft in report)
F259 docs/lingua.md:3381 ### 22.21 — Update only with measured reader, grammar and form coverage. Separate untested claims. (draft in report)
F260 docs/masterplan.md:1036 ## 9. Conversations — Reconcile P37-P39 status with actual comparison and fresh evaluation evidence. (draft in report)
F261 docs/overmind.md:252 **Since R5 — Update participant knowledge, trust and propagation claims only for verified routes. (draft in report)
F266 scripts/analyze-dialogue-campaign.py:14 _sibling — Compare fixed inputs before adaptive outcomes. Verify blind export covers complete sessions.
F267 scripts/analyze_dialogue_campaign_review.py:313 session_sample — Inspect sample unit and completeness. Refuse missing tails and leaked version labels.
F268 scripts/check_layers.py:54 Blocked — Reject transitive reverse edges incl. renamed and platform-specific dependencies. Keep dev edges separate.
F269 scripts/constructions.py:45 cmd_validate — Dry-run, invalid metadata, application and repeated generation in a disposable checkout.
F270 scripts/constructions_kit/__init__.py — Command imports side-effect free. No writes on help or validation.
F271 scripts/constructions_kit/draft.py:25 SimulatedCrash — Refuse conflicting drafts and roll back interrupted publication. Preserve source files on error.
F272 scripts/constructions_kit/grammar.py:14 __init__ — Reject slot type or duplicate production before any generated output changes.
F273 scripts/constructions_kit/sources.py:20 inside_root — Each generated reference targets an existing source; deterministic order.
F274 scripts/dialogue_evidence.py:115 check_run — Cross-file consistency checks between event IDs, scenarios and evidence paths. Reject missing raw materials.
F275 scripts/dialogue_score.py:468 cmd_score — Preserve historical rubric extraction, first attempts and all thresholds. Add a strict external release check per S5.2.
F276 scripts/fixtures/constructions/base/crates/lingua/src/english/graph/mod.rs:5 load — Construction fixture only. Generated module registration happens once.
F277 scripts/fixtures/constructions/base/crates/lingua/src/english/graph/tests.rs:3 simple_statement_is_read — Expected fixture tests remain discoverable after repeated generation.
F278 scripts/fixtures/constructions/base/languages/en/grammar.txt:1 — Mutate one valid declaration per negative test. Keep baseline grammar reproducible.
F279 scripts/fixtures/dialogue_score/identity_ok.json:2 "rubric" — Copy fixture to temp input; inject wrong revision, engine and sealed seed separately.
F280 scripts/fixtures/layers/accepted.json:2 — Retain a clean dependency graph as an accepted baseline.
F281 scripts/fixtures/layers/dev_only.json:2 — A development-only edge remains correctly classified.
F282 scripts/fixtures/layers/renamed.json:2 — Renamed dependencies resolve by package identity.
F283 scripts/fixtures/layers/target_specific.json:2 — Platform-conditional reverse links appear in diagnostics.
F284 scripts/fixtures/layers/transitive.json:2 — Assert the whole indirect dependency chain in the failure message.
F285 scripts/gate.ps1:94 Invoke-LineAndLayerChecks — Fast and Full propagate hard failures and separate report-only findings. (peer session also edits gate.ps1: coordinate, read git log first; lead decides)
F286 scripts/line_gate.py:214 migration — Recount Git worktree, new and moved files. Rust strict and text migration verdicts independently.
F287 scripts/rules.py:63 command — Contract and context on built-in, new and stale IDs. Never publish a test rule to production.
F288 scripts/rules_kit/commands.py:153 tests_command — Returned file allowlist, tests and profile order vs the active index.
F289 scripts/rules_kit/core.py:46 __init__ — Reject cycles and unknown predecessors before rendering. Stable tie order.
F290 scripts/rules_kit/templates.py:9 mod_rs — Generated signatures and version vs the live extension API.
F291 scripts/test-gate-artifacts.ps1:19 New-FakeBinary — Simulate missing evidence, empty test selection and stale outputs. Reject false green gates.
F292 scripts/test_check_layers.py:19 fixture — Accepted and four negative or classified edge cases with full chain assertions.
F293 scripts/test_constructions.py:21 run — Deterministic generated bytes, empty dry-run diff and no writes on malformed drafts.
F294 scripts/test_dialogue_evidence.py:25 scenario — Delete a raw file and alter another between checks. Manifest verification failure.
F295 scripts/test_dialogue_score.py:35 make_handoff — 89/100, 90/100, missing pair, missing mandatory and superficially valid evidence-free submissions.
F296 scripts/test_line_gate.py:297 rust — 599, 600, 601 lines with or without final newline, CRLF and newly added paths.
F297 scripts/test_rules.py:336 fresh_tree — Validation vs stale index and duplicate rules with rollback.
F298 scripts/test_rules_cli.py:29 Cli — Disposable end-to-end CLI sequence; the actual test filter selects a test.
F299 scripts/test_session_sampler.py:16 session — Reject truncated pairs and mismatched session IDs. Label blinding and unique keys.
F300 scripts/validate-refactor.ps1:21 Test-Within — Evidence collection uses the newly built release and real binary tests; inspect skips.
