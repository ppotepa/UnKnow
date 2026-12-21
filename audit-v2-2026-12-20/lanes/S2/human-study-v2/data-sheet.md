# Data sheet (one row per pair per rater; file: blind-template.csv)

| field | type and range | who fills it | note |
|---|---|---|---|
| anon_id | 8 hex digits | fixed | pair identifier from `rater-packets/` |
| rater | R01–R39 | fixed | rater identifier |
| presented_order | A/B | fixed | the order the rater saw; not the key |
| choice_A_or_B | A, B or tie | rater | "machine side" choice |
| confidence_0_100 | integer 0–100 | rater | confidence in the choice; replaces the S4 1–5 scale |
| naturalness_side_A_1_5 | integer 1–5 | rater | P3, not gated |
| naturalness_side_B_1_5 | integer 1–5 | rater | P3, not gated |
| inconsistency_turn_index_or_none | integer or `none` | rater | the turn of the greatest inconsistency |
| goal_completed_side_A_0_1 | 0 or 1 | assessor | from the world log only; see `assessor.md` |
| goal_completed_side_B_0_1 | 0 or 1 | assessor | from the world log only |
| assessor_id | A-id | assessor | the independent assessor's id |
| justification_text | free text | rater | one or two sentences |
| tie_flag | 0/1 | analysis | set from choice = tie |
| exclusion_flag | 0/1 | analysis | attention check or drop-out rule (protocol.md freeze rules) |
| exclusion_reason | text | analysis | required when the flag is 1 |

The analysis table is `blind-template.csv` joined to `answer-key/assignment.csv` after unblinding. Unblinding happens once, after the planned count. The analysis table is never shown to the actor, the player or any rater.
