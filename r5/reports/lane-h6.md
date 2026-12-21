
## H6 (helper, R5 wave 2): code only, nothing run

1. engage.rs `hear_player` · PATCHED_PENDING_VALIDATION · `refused` is `Vec<crate::hear::Why>`, pushes `e.why`, `Kept::Refused(why)`. Net 0 lines. W4's `reconstructed: false` line kept. Organic: yes.
2. long_line_tests.rs `read_of` · PATCHED_PENDING_VALIDATION · `listener_facts(&cx)` then `&facts.view()`, as route.rs does. +1 line.
3. one.rs + select.rs · PATCHED_PENDING_VALIDATION, with a deviation. `compat::refused(&read)` needs the `ListenerReading`, which is not in scope in either file (route.rs and interpret/tests.rs are outside my allowlist). So select_turn computes the same test from `TurnReadings` (`validate` on each turn, gaps, truncated) and passes a `refused: bool` into `interpret_one`. This duplicates `ListenerReading::standing`; K should replace it with a lingua helper. Risk: a Read line with no attached analysis is no longer counted as refused (intended).
4. lib.rs · NOT NEEDED. `mod hear;` is private. The only use outside town (g7_tests/trial.rs) calls `why.code()` and names no type.
5. scripts/rules.py · DONE. v2 → v3 in lines 2, 7, 67, 73.

Patch: E:\uknown-lingua-evidence\r5\diffs\h6-patch.patch (includes other workers' edits to engage.rs).
Tests: none run. Golden moves: none expected. Unpushed, no git writes.
