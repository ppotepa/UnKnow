# V1a: chart searches of the English reader

- Searches are kept in ordered stores of 4096 per thread and kind (`lingua/src/english/graph/noted.rs`), with the setting of `lingua::kept` (off, on, checked). The look at the shapes read first is kept too and lists no derivations when no such shape reads the line (`Grammar::parse_alternatives_where`).
- The words of a line and the classes of a word are kept by the text and the world-graph switch (`graph/classes.rs`).
- The chart keeps its buffers between searches (`grammar/src/chart/buffers.rs`); parents are found by rule. Results and `SearchWork` are unchanged.
- Measured (seed 1, two days, base): 18269 looks at first shapes (1664 different, none kept), 39246 first-only searches (33197 from memory, 2154 different), 3914 all-derivation searches (2415 from memory, 929 different).
- Tested by `cargo test -p grammar`, `cargo test -p lingua --lib`, the town hashes of seeds 1 and 2 (one run checked) and `lingua-bench --read-lines`.
- Left: `expectation_noted` is not kept; `lexicon::lookup` and the readers outside `graph/` are other packets.
