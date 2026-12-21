
## H8 · integration (wave 3) · PATCHED_PENDING_VALIDATION (uncompiled, unrun)
Files: plan/mod.rs, plan/turn.rs, english/turns.rs, graph/{mod,search,complete}.rs, composition.rs, dialogue.rs, town speech/interpret/select.rs. Diff: diffs/H8-integration.patch. No new files.
1. DONE. `plan::SearchStop` (8 neutral variants); `Gap::SearchLimit(Range, SearchStop)`; `From<grammar::Exhausted>` in graph/search.rs.
2. SKIPPED. Nothing outside parts.rs calls `read_turn_noted`; the re-export would be an unused import.
3. DONE. `TurnReadings::standing()` in plan/turn.rs; `graph::standing` delegates; select.rs calls it. NOT DONE: plan/listener.rs `ListenerReading::standing` keeps its copy (outside allowlist). Replace body with `self.turns.standing()`.
4. DONE. graph/mod.rs `parse_noted`/`alternatives_noted`; complete.rs `fits` gives no repair when cut; composition.rs and dialogue.rs use them. Identical within budget.
Edits needed outside allowlist (compile breaks until made): parts.rs:254 `Gap::SearchLimit(whole.clone(), (*cause).into())`, parts.rs:431 test; quotes.rs:151 `SearchLimit(r, s) => SearchLimit(shift(r, by), s)`; attach.rs:275 add `SearchStop::Alternatives`; limit_tests.rs:260,262,342 two args.
Still budget-blind: questions.rs:316 `g.parse`; grammar `expectation_search` (no budgeted variant).
Tests: none written or run. Organic: yes. Risks: enum shape change touches five files; re-measure after merge.
