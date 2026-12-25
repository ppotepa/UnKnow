# V1b: one reading outside the chart (decision 498)

- `frame::is_name` lowers the word once and looks the word classes up in a sorted list.
- `english/read/call.rs`: the outermost `analyze` is one call; a nested `analyze` or `analyze_plain` of the same words, listener and reader switches is read once, its graph fallbacks counted again.
- `frame/conjoined.rs`: the wordings of a message are composed once in a call. `frame/direct.rs`: a refused join of clauses is not tried again under another frame. `simple_clauses` keeps its own map, unchanged.
- Tested by `lingua-bench --read-lines`, towns of seeds 1 to 5, `UKNOWN_KEPT=checked`, `cargo test -p lingua --lib` (the strict and loose test is in `read/call.rs`).
- Left: the chart is most of what remains. `constructions::introduced::by_clauses` reads every clause to find a name; a word test before it is not proved exact.

The thread's state (`thread_local!`) and the two stores (a store lives for one call: the call's number is in every key):

- In the key: `read/lines` DEPTH, `read/edge` DEPTH, `composition/nested` LEVEL, `graph/bind_told` LEVEL, `graph/bind_loose` LOOSE, `realize/composer` FROM_GRAMMAR, `constructions/simple/clauses` RECIPIENT_AFTER_TO, `worldread` ENTRIES_OPEN; the listener by value.
- Store not used while set: `read/respell` LEFT, `graph/search` TURN_ACCOUNT, `worldread` ON (so ASKED is never written under the store), `constructions` `voice` CURRENT, `joined` MERGE, `spoken` FORCED.
- Constant during a call (set from outside a reading, or by tests only): `mcl/implied`, `dialogue` MESSAGES and LOADED, `composition` LOADED and GRAPH_FIRST, `questions` LOADED, `graph` ON, LOADED, CHANGED and BUDGET, `bind` NATIVE, `choose` SCOPED, `attach` TEST_TABLE, `speech` FRAME_ONLY, `frame` ENABLED, `peel` ON, `read` FIRST, NAMED (off), HOLD, unknown_role ON, `turns/scope` PASS, `worldread` WORDING.
- Written, never read by a reading: FALLBACKS (counted again), `respell` USED, `choose` LOCAL_CALLS, `realize` OLD_CALLS, `analyze/shape` HITS, `kept` COUNTS; `kept` KEEPING only says how a store is used.
- Not set by the reader, and read only for what searches cost or report: `graph/search` TURN, DIAGNOSTIC and WATCH. `turn` is opened only under TURN_ACCOUNT (and by graph tests).
- Memories keyed by their input: `graph/classes` LINES and WORDS, `graph/noted`, `bind_cache`, `spoken` ROWS, `worldread` WORDINGS, `simple_clauses` MEMO, `call` LISTENERS.

A defect of the base, not fixed (a fix can change readings): `graph/bind_told` READ is keyed by the grammar, the clause depth, FIRST and NATIVE, but not by LOOSE or the depths of `read/lines`, `read/edge` and compositions. An inner clause read under one can be answered under another, for 16 entries, so a reading can hang on what was read before it; a store that skips readings changes which entries it holds.
