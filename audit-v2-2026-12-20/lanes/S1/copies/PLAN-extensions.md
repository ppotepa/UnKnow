# S1 extension plan (six data-only extensions, in F:\ukaudit\S1; no patch applied yet)

Baseline: F:\ukaudit\S1 is byte-identical to F:\ukaudit\pristine (`diff -rq`, 0 lines). Debug build of the unmodified copy: F:\Build\uknown-lingua\audit-v2\S1\target\debug\uknown-headless.exe; /digest world_hash c4ec30862ba436f0, town_hash abfae08a6b5b6ee0, same as dbg build (equal).

Each extension: before (chat lab), data diff (world/packs/ext-<n>/...), rebuild, after, negative control, revert, diagnostics. Patch saved as lanes/S1/copies/ext<n>.patch with INDEX.md line.

1. Synonym with inflection (e.g. "purchase" for buy): new file world/packs/ext1/en/words.txt, line naming concept buy with forms; before: "What do I need to purchase bread?" unread. Negative: a word from another concept stays unread. Known risk: legend-read words are read by the Rust lexicon first (worldread.rs:6-8), so the worldgraph word is a last resort; expect the change to be invisible unless worldgraph switch is on.
2. Profession from primitives (e.g. "miller" trade is not in TRADES): data only is possible for an activity, but a trade needs social.rs:45-48 (closed 16-string list). Expected FAIL at a Rust edit: add to TRADES. Record as FAIL with first Rust edit named.
3. New sense of an ambiguous verb restricted by object type: data in frames/activities; expected fine for world side (frame and activity), language side is S2's.
4. New syntax/attachment variant: world side only confirms the data S2 needs; no world change planned.
5. New activity from existing operations (alternative recipe, e.g. rolls from flour): data in 80-activities.txt; expected FAIL: Recipe enum (ledger.rs:31-92) and Ledger::make (:312-314) are Rust; frames_q.rs:276-279 gives only material/instrument for an activity without Recipe, so the question answers but execution is impossible.
6. Change of one world condition (e.g. the `owe`/`trade` consent or a material requirement) without language change: change requires/predicts in frames.txt; expected: only trade contract is evaluated (speech.rs:706), so the change of the trade `requires` reaches sale_contract only through the hard-coded role names (speech.rs:707-722): a change of premise kind fails closed (None).

Physical primitive proposal (not counted): a new Kind needs world/things Kind variant, game.txt line, Operation arm (world/things.rs:737-748, 971), handle::Deed variant and an app-game adapter (CONTEXT 2.3). Not a data-only change.

Diagnostics to test (Phase 2): nonexistent role in a frame (build error?), conflicting domain type, alias conflict, inheritance cycle, unknown method, role lost in projection; and ID stability under reordering of pack files (NodeId is position; saves use key_of).
