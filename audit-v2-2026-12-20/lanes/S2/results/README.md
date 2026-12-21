# S2b held-out results (2026-12-20)

File: `S2b-heldout.jsonl`. One record per held-out row x profile x seed (3,564 records) plus one per conversation (60, full, seed 1). Seeds 1-3 are replicas: all 594 rows give the same status and the same reading on every seed, so the engine is deterministic for these inputs. The denominator is 594 distinct inputs (60 conversations), not 1,782.

Headline (full profile, 594 rows, cluster 95% CI on template groups): PASS 138/594 = 23.2% (19.6–26.9); PASS + PASS-NAMED 160/594 = 26.9% (23.1–30.9), reported separately. Limited profile: PASS 122/594 = 20.5% (17.2–23.9); PASS + PASS-NAMED 143/594 = 24.1% (20.3–27.9). Traffic-weighted and per-family figures are in `../heldout/final-tables.md`.

Conversations: PASS 4/60 (scored in `../heldout/conversations-scored.tsv`).

Causes: `engine`, `no-observable`, `kit-stale` (includes the 24 "Later," rows and PASS-NAMED rows, which are PARTIAL with the named status kept in `named_status`), `harness` (scorer rejects an `unknown` filler).
