# Recorded files of lingua still differing (not recorded, by the rules)

The two tests stop at the first differing line, so only the first line of each is known; a full list needs a run that may write (UPDATE_GOLDEN), which was not done.

## languages/en/chart.tsv (graph::tests::the_chart_is_pinned): same 29, differs 6, new 5, unread 36
- line 10, "I can sell bread.": file `Assert ... Sell ... m:can`, chart `Offer ... m:can`. Cause not yet traced: the chart now takes the line up as an offer (frame::takes_up). Probably moved by 119d9ee / the v4 commits, not by this packet's edits (the failure was in the first full run, before any edit).
- the other 5 "differs" and the "new" rows are likely the same kinds: acts moved to Offer/Promise, and lines read now that carry/kill/boar/meat are known to from_legend.

## languages/en/examples.tsv (graph::inventory::the_inventory_is_what_the_reader_gives)
- line 92, "Shall I carry it?": file `weak`, `Ev Do agent theme unknown`; reader `read`, `Ev Bring agent theme goal(unknown)`. Cause: 448a151 made carry a word of Bring. This is the wanted new reading; the file only needs re-recording by the coordinator.
