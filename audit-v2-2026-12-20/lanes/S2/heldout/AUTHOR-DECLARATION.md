# Author declaration for handwritten.tsv (S2, updated for the lock rejects R2)

Author: S2b, the S2 agent for held-out design (Claude Haiku 5.5), for the lead's audit of E:\Git\uknown-lingua.
Date: 2026-12-20 (this session).

The file holds **114 handwritten rows**: HW01-HW66 (66), HA01-HA12 (12) and HB01-HB36 (36). I declare that all 114 were written by me one sentence at a time, typed as plain text, in this session.

**Rule that makes each one non-templated:** no sentence is produced by `gen.py`, by a slot table, by a loop, or by copying another row. Each sentence was composed on its own, with its own content words, and then checked by hand for three things: (a) it is not identical, after normalisation, to any row of `known-set/known.tsv` (7,086 rows) or to any generated row (checked by the normalised-equality check in `gen.py`: 0 matches after one replacement, HW61); (b) it is not identical to the audit text or to `kit/cases.json` inputs (checked, no match); (c) its ambiguous readings, where given, name roles that the family in `languages/en/families.txt` or the legend (`docs/mcl-legend.tsv`) does or does not list, and say so.

Rows HB01-HB36 are the ambiguity sentences added for the nine families other than Conflict (the lead's request, 2026-12-20). Each carries `author_date` = "S2b agent (Claude Haiku 5.5), 2026-12-20, typed by hand".

Expected meanings are my reading in the kit's notation. They were not checked by a reader and are not verified. Per-row roles (`expected_roles`) are written in the same way, by hand, for the 114 rows.
