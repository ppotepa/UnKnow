# P0 - observation of `39e1cff` as it stands (2026-12-20, lead)

Nothing was repaired and no golden was re-recorded. The checkout is `E:\Git\uknown-lingua` at `39e1cff` (the only dirty files are `concat.txt` and `concat.zip`, rewritten by something outside the audit at 10:06).

| Command | Target dir | Result | Log |
|---|---|---|---|
| `cargo check --workspace --all-targets` | `F:\Build\uknown-lingua\audit-v2\p0` | exit 0, 25 s, 0 errors, warnings only | `logs/p0-check-1.log` |
| `cargo test --workspace --no-fail-fast` (jobs 10) | same | exit 101: 91 test binaries, 3429 passed, **8 failed**, 67 ignored | `logs/p0-test-1.log` |

## The eight failures (first line of each, provenance: reproduced)

| Test | What it says | Reading (lead, to be confirmed by S1/S2 in Phase 2) |
|---|---|---|
| `town` `answers::news::tests::what_happened_is_the_newest_most_confident_thing_held` | left "Yora Harlley took Bedre Brantham's bread earlier." right "...stole..." | the pin expects "stole" for a seen theft, the engine now words it as "took" (merge decision 296: a seen theft is a Take, a told one a Steal) |
| `town` `...the_five_questions_of_the_news_are_read_and_answered` | "took ... yesterday" vs "stole" | same |
| `town` `...the_reader_reads_the_questions_it_can` | "took your bread" vs "stole" | same |
| `town` `...what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told` | "stole coins from you yesterday" vs "stole 3 coins from you yesterday" | the amount (3) is lost in the wording: a possible defect of the merge resolution of the news fixture, not only a stale pin |
| `town` `pin_said::said_corpus_is_pinned` | smalltalk baseline differs in several lines ("Good morning!" then "Hello." now "Greetings." and others) | goldens recorded earlier; LOG.md says the pin was already failing before the merge |
| `worldgraph` `golden` `counts` | left 40, right 37 (frames) | stale pin: waves 2a/3 added frames owe, pay, lend |
| `worldgraph` `golden` `frames` | 6 frames differ (pay, lend, ...) | stale golden/frames.tsv |
| `worldgraph` `golden` `likeness` | 24 pairs differ by a few points | follows the frame change |

These are facts about `39e1cff`. The "Działanie" gate (full project gate green) is therefore not PASS on this SHA; it is FAIL with the causes above, and the audit continues on the binaries of this SHA. Whether to fix them is the owner's decision after the report.
