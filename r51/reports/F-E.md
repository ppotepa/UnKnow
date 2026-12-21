# F-E · R5.1 round 8 · HEAD aceeee20 · static (nothing compiled)
Files: app-headless/src/dialogs/g7_tests.rs, g7_tests/full_effect.rs, g7_tests/row.rs; town/src/chain/tests/settlement.rs. Patch: diffs/F-E.patch (g7_tests files may be untracked in git: patch holds tracked diffs only; see tree). Organic: n/a (tests only).
Deviations: lost bound is 1 in 2 (`full_effect::LOST_AT_MOST`), unit-tested; printed as G7FULL lost=N of=M. Bread stock admission `Stock::Has` is asserted: if the hearing refuses the bread line, that now fails by design.
Not touched: save/tests/**, verify/tests.rs, pairs.rs: S4.2 left only upstream reds (lingua motion lines) and the pre_steal_checkpoint re-record, which belong to the lead.

| Finding | Status |
|---|---|
| 1 redundant assert_ne Measured | done (removed, comment says why) |
| 2 bread arm delivery | done (delivered + admission Has per positive seed) |
| 3 row.rs mod tests mid-file | done (moved to end) |
| 4 mostly-lost run | done (lost_bounded + test) |
| 5 settlement expect | done (anchors leader.task(id) and author before known; known lists authors from the office record) |
| S4.2 items in these files | none open for me |
