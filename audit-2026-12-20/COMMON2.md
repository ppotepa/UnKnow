# Phase 2 addendum (G1 is OPEN: the owner approved the check on 2026-12-20). Overrides the build/test ban of COMMON.md.

Still binding from COMMON.md: main only, no worktree, NO commits/push/stash/reset/checkout (lead commits), others' uncommitted edits
(reply.rs, answers/{asked_tests,day,me,plans,query}.rs, beasts.rs, say.rs, two `learnt` hunks in speech.rs, LOG.md header, concat.*) stay,
never cargo fmt, English, no expectation changed just to match output, honest reports (what ran, how many times, what not checked).

Build and test now ALLOWED, only like this (one heavy command at a time on the machine; the slot serialises you with the other agents):
  pwsh -NoProfile -File scripts/slot.ps1 F:\uknown-target cargo <check|test|clippy> -p <crate> ...
Target dir is F:\uknown-target (D: and C: are too full). Do not build anywhere else. Never run UPDATE_GOLDEN (the lead records goldens).
Never run `-Full` gate or `gate -Measure` (lead only). Never start a program that waits for input or leave one in background.
Save full logs to E:\uknown-lingua-evidence\audit-2026-12-20\logs\<your-id>-<step>.log (create the folder; use `*>` redirection, then read only the failing parts).
Ownership (edit only your own): S1 crates/town, crates/app-game, crates/app-headless. S2 crates/lingua, crates/worldgraph, world/packs/core, scripts/check-talk.py,
docs/dialogs/exchange-controls.txt, scripts/test_check_talk.py. H1 scripts/test_check_talk_run.py + reports. H2 reports only. If a red test belongs to
another agent's files, do not fix it: write it in your report with file:line and the failure text.
A red test must be judged: wrong code, or a test/fixture expectation made false by an intended change (e.g. DeedOutcome::Queued, Steal concept).
Fix the first; for the second change the expectation only when the audit/plan says the behaviour changed on purpose, and list each in the report.
Report at most 150 words, detail in reports\<id>-run1.md.
