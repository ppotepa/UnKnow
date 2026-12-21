
## I1 · integration follow-ups (wave 5) · PATCHED_PENDING_VALIDATION
Files: `and: None` added to 37 NounGroup literals (13 files, 37 lines; nothing else changed in them). `english/manner.rs` 21: `agreement` removed, `cut_at` uses `order::subject_agreement`. `english/graph/mod.rs` 12: new `expectation_noted`. `english/composition.rs` 14: closure uses it; a cut chart gives no paths. `english/formula.rs` 3: rows "ok", "okay", "I do" (Agreement, Confirm).
Tests: none run or written. Re-run sweep: 0 literals lack `and`. Patch: diffs/I1-integration.patch.
Deviations: `cut_at` agreement now follows order.rs (quantity and uncountable nouns), not `n.number`. Closure takes the line words so a cut note names its line.
Interface changes: none. Golden moves: none expected (formula table ~325 rows, within 280–340). Organic: yes. Risks: unrun; cut-off wording of uncountable subjects may move.
