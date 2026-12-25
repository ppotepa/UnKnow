# V1b: one reading outside the chart (decision 486)

- `frame::is_name` lowers the word once and looks the word classes up in a sorted list.
- `english/read/call.rs`: the outermost `analyze` is one call; a nested `analyze` or `analyze_plain` of the same words, listener and reader switches is read once, and its graph fallbacks are counted again.
- `frame/conjoined.rs`: the wordings of a message are composed once in a call. `frame/direct.rs`: a join of clauses that was refused is not tried again under another frame.
- `frame/conjoined.rs::simple_clauses` keeps its own map, unchanged.
- Tested by `lingua-bench --read-lines` (same bytes), towns of seeds 1 and 2 (same hashes), `UKNOWN_KEPT=checked` (seed 1, small corpus), `cargo test -p lingua --lib` (only known failures).
- Left: the chart is most of what remains (packet V1a). `constructions::introduced::by_clauses` reads every clause of a line to find a name; a test of the words before it would save about a sixth of a reading but is not proved to keep every reading.
