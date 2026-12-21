
## H10 · search-limit call sites and standing · PATCHED_PENDING_VALIDATION (uncompiled, unrun)
Files: turns/parts.rs (`noted` binds `cause`, builds `(*cause).into()`; test asserts `EdgeVisits`), attach.rs (`SearchStop::Alternatives`, import), limit_tests.rs (`SearchLimit(..)`; `Insertions` at 262 and 342; import), plan/listener.rs (`standing` → `self.turns.standing()`), questions.rs:316 (`graph::parse_noted`). Diff: diffs/H10-search-limit.patch, which also holds H8 hunks in these files if still uncommitted. No new files.
Tests: none written or run. Existing tests now assert the stop kind.
Outside allowlist: no single-field `SearchLimit(` left in crates/. quotes.rs:151 and turns.rs:313 already take two fields.
Deviations: test 342 uses `Insertions` as an arbitrary fixture.
Golden moves: none expected. Organic: yes. Risk: questions.rs now notes a cut inside a Watch; none is expected within budget.
