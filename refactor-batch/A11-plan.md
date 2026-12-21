# A11 plan: the whole tree to at most 600 lines per file

Measured on the CURRENT worktree (`python -I -B scripts/line_gate.py --source worktree`, report only; nothing built or run): **154 of 1202 text files are over 600** (the old `LIMIT_600.tsv` has 158). Table: `A11-plan.tsv` (path, lines, old_lines, kind, lane, card, status, batch, recipe_and_seams, dependency_risks). Seams are computed from top-level item starts (`L<line>:<item>`), aiming at chunks of about 520 lines. "Item >600" means one fn/impl is itself too big, so helpers must be extracted before it can be cut.

## Counts
Status: SPLIT 131, BLOCKED 18, DOC 5.
Lane x status: P5 62 SPLIT + 1 BLOCKED; P2 26; P3 19 SPLIT + 2 BLOCKED; P1 15 SPLIT + 9 BLOCKED (golden/*.txt); P4 9; K 5 DOC + 6 BLOCKED (docs data, lockfiles).
BLOCKED: 3 lockfiles (`spikes/ui-egui`, `spikes/ui-size`, `tools/talk-tui`: reduce dependencies or move the spike out, report as debt); 9 `golden/*.txt` (the `golden` crate maps one name to one file: add `check_parts`, split the pin tests, K re-records once); 2 worldgraph golden TSVs; `lingua/data/intents.txt` (5 readers by name); 3 `docs/dialogs/*` (consumer scripts name the file; `campaign.json` is one JSON document).

## Batches (one lane works its batch without touching another lane's files)
- B1 data and test files first: `languages/en/turns.txt`, concept files of the core pack, `words/meanings/hints.txt` (after `source::kind` learns segment names), test files split into `tests/` folders.
- B2 python scripts (P1).
- B3 production Rust owned only by A11 (first move each inline `mod tests`, then cut the prod at the listed seams, keep the old file as facade with `pub use`).
- B4 files a named card already covers (D05-D09, S08, H08, L07, L08, U07, U08, U09, W06, A03-A05, S10) and files with uncommitted work: do after that card lands; the card's worker does the split.

## Top risks
1. Uncommitted work is already splitting `town/ledger`, `town/motive`, `worldgraph/source` (+ new `recipe.rs`): leave until K commits.
2. `app-game/src/journal.rs` is compiled twice (`#[path]` in app-headless): child modules of a `#[path]` file resolve beside it, so a folder module breaks P4; split into siblings with `#[path]` in both crates.
3. Source-text guards: `app-game/stage6.rs` SOURCES (8 files, rejects unlisted submodules), `lingua/inventory_tests.rs` (19 files, walks depth), `town/source_guards_tests.rs` (walks src), `pane` lib/widgets tests, `town/pin_heard` reads `lingua/.../b2c1.rs` as text.
4. `include_str!` relative `../` counts change when a test moves one folder deeper (adapt, say, segment, composition, families, peel, intents, grammar tests, qa_tests).
5. worldgraph data: `source::kind` accepts only exact `words/meanings/hints.txt`; `build.rs` skips unknown names and lists `src/*.rs` by name in `rerun-if-changed`. Concept ids follow file-then-line order, so split names must sort exactly between their neighbours (`-` sorts before `.`).
6. Giant items: `town/speech.rs` `impl Chat` (~3500 lines), `reply.rs`, `lingua/english/analyze.rs`, `general.rs`: need helper extraction, not just moving.
7. `golden` format change needs K to re-record; workers may not.
