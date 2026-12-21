# F-A · R5.1 round 8 · HEAD aceeee20 · static, nothing compiled · diff diffs\F-A.patch
PATCHED_PENDING_VALIDATION, organic yes (typed segments, borrowed_from_parent, verb_words re-inflection; no string tests).
- constructions/read/mod.rs (the "read/mod.rs" path): `own_idx` drops the borrowed "and Y" and keeps the shared child's span; `clause()` reads a shared-verb clause with the verb said singular (3rd/1st/2nd) first; `shares_verb`; `collective_gap(text,cx)` -> `plan::Gap::Unsupported(word..word+1)`.
- read/joined.rs: `collective_gap(&Segmentation)`. frame/direct.rs `seg_clauses`: same own-word rule. frame/conjoined.rs: split line is no single clause (comment + test).
- New tests: read/distribute_tests.rs (mod line in mod.rs), frame/distribute_tests.rs (#[path] in conjoined.rs).
NEEDS: read/lines.rs `analyze_lines` must call `collective_gap` and return `Analysis{unsupported: byte span}` (no channel in `Built`). `found()` compares composer wording, so direct_joined may not read the split line. "A and B and C" splits once. Goldens may move.
