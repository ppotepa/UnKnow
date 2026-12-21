## Lane 3 — Simulation and world data (12 cards)

**3.1 Conversation memory independent of order — S41**
- Write: `town/src/memory.rs`, `memory/records.rs`, `memory/notes.rs`, `memory/tests.rs`.
- Decision (K): order-independent. `first = min`, `last = max`, topic = the topic of the latest-minute record that has one (equal minutes: the last inserted). In-order input behaves as before. If a field is needed, it is persisted and hashed in the current layout only.
- Tests: all 6 permutations of 600 Apple / 620 none / 610 Bread → Bread, 600, 620, 3; the full record; persist and reload after the second entry; transaction directions kept apart.

**3.2 The scheduler hash sees what it will do — S42**
- Write: `town/src/scheduler.rs`, `town/src/state.rs` (layout version only if needed), `town/src/motive_sched_state_tests.rs`.
- Test first: two pending lines that differ only in `need_plan` flour 2 vs 3, with and without a plan → equal `hash_active` (the bug). Fix: explicit field-by-field encoding (no Debug) of plan, motive, evidence and intent, in the current layout. Frozen old paths and the empty queue are unchanged. Note for K41: headless-2/3 saves.

**3.3 Many outputs at a full counter — S46, W45 living half (provides C-OUT)**
- Write: `town/src/living/work.rs`, `living/eating.rs`, `living/tests.rs`, new `living/outputs_tests.rs` (mod line in the living module file).
- Decision (K): every output of one production goes to sale only if all of them fit (a matching stack of the seller or a free slot per new kind), planned before any input is used. Otherwise the recipe does not run. Core recipes (one output) and draw order are unchanged.
- Tests: an isolated Loaf+Stew fixture; a full counter with a stack matching the first and then the second product; reversed product order; one free slot and two new kinds. Check inputs used, ownership and position.

**3.4 Motive extension runtime with the narrow contract — A42 (town half), S47, A43**
- Write: `motive/candidates.rs`, new `motive/extension.rs` (C-RULE v2), `motive/tests/registry.rs`, new `motive/tests/extension.rs`. Not `rules/index.rs` (generated; K re-renders it at SP2).
- Do: `candidates()` builds a `RuleView` after the 8 sources and calls `run_rules(&rules::RULES, …)`. Tests feed a test list through the same `run_rules`. `generated_rule_ids_match_their_modules` checks `CONTRACT == RULE_CONTRACT` and `RULES[i].id == MODULE_IDS[i]`.
- Tests: the strict parity test of the 8 sources (`registry.rs:117–159`) with an empty list; with a test list: a disabled rule is not called, an enabled one is called exactly once, the prefix is unchanged, the new entry's position and id = len, ranking, ties and winner as in `rank.rs:146–156`, repeated runs equal. The report gives a snippet that should fail to compile (clearing `earlier`, touching `Emitter.out`) for K to try.

**3.5 Trade names cannot collide with other legend classes — W42, L45**
- Write: `crates/lingua/src/mcl/codes.rs`, `mcl/gist/{message,nodes}.rs`, `mcl/tests*.rs`, `crates/overmind/src/spell.rs`, `crates/town/src/concepts.rs`, `crates/worldgraph/src/source/game.rs`, `docs/mcl-legend.tsv` (only column 4 of the Baker row, explicitly allowed).
- Do: one projection in `lingua::mcl::codes` used by both codecs. It requires legend class Trade, a matching target and a unique code. Otherwise the trade is a counted Person from the first gap (decision 301), or worldgraph rejects the contradicting declaration as a `Problem`. Word aliases in town stay legal. Core codes and the content of old saves do not change.
- Tests: a u8 reversibility matrix; `trade boar = baker` (not Beast 0); `trade Smith = baker` (not 7); an alias; a case collision; an unknown trade; a valid entry after the gap; the three tests named in L45.

**3.6 Recipe outputs unique; cook and workplace validated as executed — W43, W46**
- Write: `crates/worldgraph/src/recipe.rs`, `source/game.rs`, `tables.rs`, `tests/recipe_lines.rs`, `tests/diagnostics.rs`, `crates/world/src/roster.rs`.
- W43: one uniqueness check for both lists. `wood*1>plank*1,plank*2` → error naming the product, the side and the line. No silent sum. The tool-vs-input check stays. The old test that accepted 255 copies now expects an error, with new cases of 255 and 256 distinct names. The generator still calls the shared parser.
- W46: a second `cook N = bake` is a located `Problem`, not a panic in `tables.rs`. `NON_WORK_PLACES` (Home, Well) is defined in worldgraph, used by its validator and read by `world::roster`, so world → worldgraph stays the direction. `workplace Well = …` is rejected at validation.

**3.7 Trades and recipes with a real add-on pack — W41 (after SP5)**
- Write: `worldgraph/tests/{trades_and_recipes,pack_order}.rs`, new `worldgraph/tests/addon_pack.rs` with its fixture under `crates/worldgraph/tests/fixtures/addon/`; tests in `crates/world/src/{social,roster}.rs`; `crates/town/src/concepts_graph_tests.rs`; the test in `concepts.rs:500–510`.
- Do: tests aware of the active set. Exact prefix checks for core (codes 0–16 and 0–3), extensions at 17 and 4, a missing legend legal per decision 301, `home 6 = ropemaker`. Core-only selection follows `packs.rs:10,309–312` (read only). The report gives K the steps to build the second configuration with the add-on in the real packs folder, in a separate target.
