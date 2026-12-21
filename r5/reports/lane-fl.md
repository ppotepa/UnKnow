# F-L wave 6 (cargo stopped by owner rule after one run; rest PATCHED_PENDING_VALIDATION). Diff: diffs/fl-wave6.patch

Run once before the rule (fl-1.log): 952 pass, 33 fail (3 families tests fixed by my first edit).

- families binding_tests x2, families/tests unseen verb: fixed-code. `Row::key` lacked `child`, so "attach Buy for money" and "attach Buy for person" collided (binding.rs). Passed on the run.
- learn::describe x5: fixed-test. `cx()` lacked Lamp (a MORE concept villagers do not say); the fixture now says it. The unsupported-kind test still removes it.
- grammar examples, limit_tests x3: fixed-code (grammar.txt) + fixed-test. The 6 repair constructions tied on cost with do-statement/command and file order broke the tie; moved them after `i-see`. `chart_only_lines` picked rows examples.tsv lists as read, but examples.tsv is recorded with the chart off; it now picks rows not read.
- attach_tests (go to John): fixed-test. A person after "to" keeps the older reading (code comment says so); asserts no typed participant.
- parse_table, say::of_content, analyze_after_realize: fixed-code (say.rs, builder.rs: Say carries `participants`) + fixed-test (`without_mirrored_ends`: typed Goal/Source beside the flat place is compared as the plan holds it).
- repair x4 + turns self-repair: fixed-code. `mend` blocked every reading with `frame.message`; it now mends the message too (count/coins), or clears it for a replaced thing.
- GOLDEN-MOVE: chart.tsv (15 new rows, new order), examples.tsv (15 rows, "none"), dialogue streams pin (31133, 908 lines; +860 bytes from turns-2.txt run-site/task-outcome).
- Still failing, unread cause: learn::form x6 (bind gives Reject::Slot for "Do you want a drink?"), overlay "I handed flour to Hera." (hand not read), oracle shortage "There is no bread." (no reading) and "from clay" (Source given), where_is_the_mill/second_request (turns empty, Conversion gap), mcl witness_b ambiguous_ref.
- Clarify cascade: not in `Engine.analyze` (parse_table 228/234 pass; the 6 are participants) nor in `repair_request` (accepts only the 6 constructions by name). Suspect turn path / town. Not found.
