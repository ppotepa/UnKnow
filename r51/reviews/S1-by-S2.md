# S1 reviewed by S2 (R5.1, HEAD aceeee20; static, nothing compiled)

Summary: Checked the S1 lane (grammar, lingua english/plan/mcl, languages/en) against range 47a7e172..HEAD. I found no COMPILE errors. I read the new test files, helpers, imports and every production hunk, and checked symbols with Read/Grep, plus one sub-reader for the families tests. One test is WRONG: it fails as written. Four `#[ignore]` were added, and one control (F064) no longer discriminates. The goldens are not re-recorded (S1.9 says so). No file is over 600 lines. No new floats, hash maps or clock use, and no string matching in town code. No docs were written by workers.

## Findings
1. plan/standing_tests.rs:72 | WRONG | Row "a turn that is no turn" gives `only() == Some(broken)`: one turn, no gap, not truncated. So `assert!(read.only().is_none())` fails for a Refused row. Fix: skip it for that row, or assert `only().is_none_or(|t| t.validate().is_err())`.
2. english/tests/gameplay_sentences.rs (4x `#[ignore]`: trade_twenty_and_we_have_a_deal, trade_would_you_trade_a_knife_for_the_coat, work_three_sacks_from_the_mill, service_how_long_will_it_take) | WEAK/RULE | New `#[ignore]`s, and the file header says the tests were "written, not run". Fix: delete the two keeper-line tests (not player input), and drop or implement the other two. Many asserts are loose `matches!(act, A|B|C)`.
3. english/turns/partial_tests.rs:6-18 | WEAK | After the new `keeper-question` construction, "who runs it" is read. The turn then has 2 moves and the `if turn.moves.len()==1` branch never runs. The test passes on the old `composed_part` too, so F064/F065 is not discriminated. Fix: use a truly unread second question (a lone unknown-verb question) and assert `len()==1` plus the Conversion gap unconditionally.
4. english/limit_tests.rs `chart_only_lines`/`a_budget_one_below...` | WEAK | The selection was loosened (it was empty in the 2026-12-20 run). The loop now `continue`s over lines that are not cut. Only `cut_lines>=1`, satisfied by the pushed "Do you have bread?", guards it. `lines.dedup()` runs on an unsorted list (STYLE). Fix: assert the cut for every line that `graph::read` reads, or name the lines.
5. languages/en/grammar.txt keeper-question; lexicon.rs:142 (sunset/dusk alt); coverage.rs counter_p4 (gap marker removed) | WEAK | The goldens `examples.tsv`, `chart.tsv`, the inventory test and the `the_chart_is_pinned` test will move (S1.9 admits it). "sunset" and "dusk" are already Evening in general/nouns_b.rs:255,257, so the entry is doubled. Check for an overlap or golden test. The counter_p4 expectation is unrun.
6. english/analyze/clauses.rs sum_form / sentences.rs:332 | WEAK | "Will you take five?" or "Would you accept two?" with a quantity of goods now reads as a coin sum. Nothing tests the contrast.
7. english/turns/links.rs:238 | WEAK | A partial turn stands as `Standing::Read` with only a Conversion gap. `protects_deeds` stays true (the gap blocks `only()`), which is honest. Check that town consumers do not drop the unread rest.
8. english/frame/heads.rs:203-216 | STYLE | `count_tests` duplicates the existing test at heads.rs:192-212 (65535/65536).
9. english/morph/tests.rs (variants) | WEAK | The "hand-written" rows are the rows of irregular.rs:248-258. It pins the table and does not check it independently. It passes on old code (tests only).
10. grammar tests/budget_edges.rs:36-44, 150-158 | WEAK | Assumes `edge_visits<=1` at a zero budget, `single.chart.items == search.chart.items` and the depth thresholds 66/64. These are unrun guesses. The forward references in the `chain()` rules are unverified too.
11. english/compat_tests.rs:~112 | STYLE | Doc claims "first difference is repair", which the test does not show. The mod line at mod.rs:544 is in one-line style.
12. english/tests/part_2.rs `count test` (spec "I need 65536 loaves") | WEAK | Passes with zero readings. Add a positive control that a reading exists or is refused.

## Controls
- F091 manner tense: discriminating (fails on old code).
- F117 open_participant: discriminating (fails on old code).
- F052/F133/F137/F138 standing and slot/Nx: control rows present. Standing is pinned, with item 1 as the exception.
- F064/F065: NOT served (item 3).
- O08.10 limit: served by limit_tests and compat_tests (conditional only for the loosened lines, item 4).
- O04.02 count: served by heads.rs plus the overflow test (item 12 for the vacuous case).
- Compile: grammar, standing_tests, compat_tests, overlay more_tests, pilot/oracle tests, order/verbgroup/manner_tense, canon_edges, open_tests, names/chart/about_me: symbols, imports and types checked OK.
