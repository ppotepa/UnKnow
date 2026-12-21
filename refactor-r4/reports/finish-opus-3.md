# finish-opus-3 (apps, platform, grammar, lingua English, pane)

## Item 1a · app-headless bin failures (memexport x2, scenario x1) · FIXED
- Files: crates/app-headless/src/chatlab/session/memexport.rs (tests only), crates/app-headless/src/dialogs/scenario.rs (test only).
- memexport: the old tests made a *directory* named `2-B.mem` to force a write failure. Under H41 a `.mem` name that exists and no list names is foreign, so the export now stops before writing anything (correct by H41's design); the tests' setup contradicted H41, not the code. The failure is now forced by a directory at `rows.tsv` (a non-`.mem` name, which the foreign check does not cover), so the half-way failure, the retry list and the resume are really exercised. Same change in `a_pending_file_that_the_retry_wants_is_reused`, which passed only vacuously before (nothing was created) and now asserts 3-C.mem was created before the failure.
- scenario (H45 test): the scenario had no `resident` line, so it picked the default `role baker`, and seed 1 has no baker. Added `resident role keeper` (as the dialogs/mod.rs tests do). No code change.
- Run: `cargo test -p app-headless --bin uknown-headless -- memexport scenario::` exit 0, 14 passed, 0 failed, 261 filtered. Log final/opus-3/ah-fix.log.
- organic: yes (no language code touched).
- g7_tests failures are opus-1's file; not touched.

## Item 1b · lingua-bench the_committed_reports_match · NOT A CODE FAULT (frozen FLOW-2)
- The diff (entry.rs 1025 → 1028 entries; read back 3331 → 3337 forms) is exactly the 3 rows (surname, thirsty, married) the uncommitted frozen FLOW-2 work adds to `english/entry/rows_b.rs`/`entry.rs`. Check at HEAD without FLOW-2: see below. docs/bench is not mine to rewrite; it must be re-written (`cargo run --release -p lingua-bench`) when FLOW-2 is committed, together with it.
- organic: n/a.

## Item 1c · lingua english::attach_tests conflict test (L42) · TEST CORRECTED, parser unchanged
- File: crates/lingua/src/english/attach_tests.rs (test only). Renamed `a_conflict_keeps_the_first_amount_in_the_graph_and_loses_the_second` → `a_conflict_keeps_the_amount_of_the_table_rule_in_either_order_and_loses_the_count_of_coins`.
- Evidence (scratch dump, log final/opus-3/lingua-attach-scratch.log; scratch test removed): for "I will buy bread on 3 coins on money." AND for the swapped "… on money on 3 coins." the older reading's content holds `coins: Some(3)`, and its message holds one Amount = `Coin` with `Plural`, no count (the "on money" phrase that the table rule `attach Buy on money price` attaches via `analyze::generic_reading` → `Families::role_of`/`carrier`); the count then finds Amount taken in `adapt/build.rs` `put(.., "coins")` and is reported lost ("coins"). The graph (`read_turn`) reads no move for either conflict line. So the order of phrases does not matter; the table's explicit attachment wins, which is what L42 asks ("keep the precedence of explicit rules"). The old expectation (first phrase, Some(3)) contradicted that; no parser change was justified.
- New test: both orders; lost is true; exactly one Amount, no number (no invented price), Theme bread, valid, no Place; same for whatever the graph reads.
- Run: `cargo test -p lingua --lib attach_tests` exit 0, 12 passed, 0 failed. Log final/opus-3/lingua-attach.log.
- organic: yes — the amount comes from the families table construction (`attach Buy on money price`) and the typed reading; no word or string special case added. No missing construction found for this case.

## Item 1d · app-headless --test profile full_is_pinned_deterministic_and_the_books_balance · PIN MOVE EXPLAINED (lead re-records)
- Method: HEAD tree exported with `git archive HEAD` to F:\Build\uknown-lingua\r4\opus-3-headsrc (no FLOW-2 files), target F:\Build\uknown-lingua\r4\opus-3-head, then probes with one line switched off in that copy only (the checkout untouched).
  1. HEAD export: only line 2 differs: `seed 1 hash c91dc46314420ddd lines 987` (golden b06632a01530905d lines 987); seeds 2, 3 equal the golden. exit 101. log final/opus-3/profile-head-export.log.
  2. HEAD export with S42's `hash_cand(h, &p.cand)` off: still c91dc463 → S42 not the cause here. log …-s42off.log.
  3. HEAD export with S41's `topic_at` hash block in `Memory::hash` (memory.rs, `if held > 0`) off, S42 on: all three seeds equal the golden, exit 0, 1 passed. log …-s41hashoff.log.
- Cause in R4: S41 (c7ccc49b) — seed 1 ends with a talk whose topic minute is older than its last minute, so `topic_at` is held and hashed (intended by S41, "hashed only when there is one"). Lines unchanged.
- The rest of test-1's diff (lines 987→993, 996→1002, 979→978 and seed 2/3 hashes) comes from the uncommitted frozen FLOW-2 work.
- For the lead: at R4 HEAD without FLOW-2 the golden line 2 becomes `seed 1 hash c91dc46314420ddd lines 987 hungry-median 0`; lines 3, 4 unchanged. With FLOW-2 in the tree the values are those of test-1.log.
- organic: n/a (no code change).
