# H1 run 1: python tests (node A1)

Date 2026-12-20. Repo E:\Git\uknown-lingua, branch main, working tree. No cargo, no slot used. Nothing edited (no repo file changed; scripts/test_check_talk_run.py was not touched).

## Commands and results (logs in logs\H1-*.log)
Isolated runs, `python -I scripts/<name>.py`, from the repo root:

| file | result | log |
|---|---|---|
| test_check_talk.py | OK, 33 tests, 0.13 s | H1-test_check_talk.log |
| test_check_talk_run.py | OK, 8 tests, 0.55 s (whole file, 0.62 s on re-run) | H1-test_check_talk_run.log, H1-run-full-current.log |
| test_turn_trace.py | OK, 8 tests, 1.2 s | H1-test_turn_trace.log |
| test_dialogue_campaign.py | OK (script output, exit 0) | H1-test_dialogue_campaign.log |
| test_archive_batch.py | rc 1: ModuleNotFoundError `archive_batch` | H1-test_archive_batch.log |
| test_bulk.py | rc 1: ModuleNotFoundError `bulk` | H1-test_bulk.log |
| test_compare_runs.py | rc 1: ModuleNotFoundError `compare_runs` | H1-test_compare_runs.log |
| test_demo_runs.py | rc 1: ModuleNotFoundError `demo_runs` | H1-test_demo_runs.log |
| test_recovery.py | rc 1: ModuleNotFoundError `batch_files` | H1-test_recovery.log |

Diagnosis of the five ModuleNotFoundError rows: a harness effect, not a bug. `-I` implies `-P`, so the script's own folder is not on sys.path and the sibling modules (archive_batch.py, bulk.py, compare_runs.py, demo_runs.py, batch_files.py) are not found. Information group, run again without -I (logs H1-*-noI-info.log): test_archive_batch OK (7 tests), test_bulk OK (4 tests; its "1 failures" lines are printed by a negative-path case and are expected), test_compare_runs OK, test_demo_runs OK, test_recovery OK (1 skipped). Owner of these files is not in this audit; nothing red there.

Totals (strict -I run): 9 files; 4 pass, 5 fail on import only (caused by -I). Within check-talk: 41 tests run, 0 failed, 0 errors.

## Open questions from reports\H1.md
1. mock.patch.object(subprocess, "run") takes effect under runpy: yes. check-talk.py calls `subprocess.run` at line 546 (module attribute, looked up at call time). The tests assert specific rows (evidence "Observed", named issues) that could only come from the simulated stdout; with the real call the engine path does not exist and the tests would fail. All pass.
2. Mutation-coverage test (EveryTurn): finishes in 0.28 s (whole file 0.62 s). Current fixture: 38 cases, 61 spoken turns, 1 silent turn (w18a), 244 mutations (61 turns x 4 fields). Detected 244/244 with the current checker. The audit target "228/228" does not match this fixture: 228 = 57 turns x 4, which is the count of the fixture before wave 1 (commit b27b5ba added the new turns). The test does not print the count; it asserts misses == [].
3. Silence fix and old checker: current checker == HEAD. Ran the same test file against the pre-wave-1 checker and fixture (git show b27b5ba^, scratchpad copy): EveryTurn "4 of 228 mutations not caught: w18a.1.deeds, w18a.1.change, w18a.1.counterpart, w18a.1.obligations" (the silent-turn fields). That reproduces the audit's 224/228 figure. The same run also fails 29 other subtests of test_a_repeated_report_keeps_an_effect_failure because the old checker does not print "repeated report" (wave 1 behaviour). So the silence fix holds and the coverage target is met on the current fixture (244/244).

## Exchange fixture
docs/dialogs/exchange-controls.txt parses with `cases(text, exchange=True)`: 38 cases, 61 turns, no ValueError. The file has 10 `# mcl` directive lines. Only one silent turn (w18a turn 1) exists, so "every silent case" covers one case.

## Check against S2's work
The working tree of scripts/check-talk.py, scripts/test_check_talk.py and docs/dialogs/exchange-controls.txt is identical to HEAD (git diff --quiet is 0). reports\S2-run1.md does not exist yet. So S2's changes are not visible in the tree; no repeat of step 2 has been done. A repeat is needed after S2's edits land.

## Red items and owners
None red in the audit-relevant set. Test files owned by no one in this audit (import errors under -I) are a harness detail, not a failure.

## Not verified
- Whether S2's report describes changes not yet written to disk.
- Whether the real engine prints the transcript shape the simulated tests assume (only the checker's splitting code was read).
- The 228 target as stated in the audit: the current fixture gives 244.
