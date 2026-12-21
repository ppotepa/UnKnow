# Held-out counts (S2, generated from inputs.tsv by counts.py; rerun after any change)

inputs.tsv rows: 594 (generated 480, handwritten 114). Distinct after normalisation: 594.

## Family x operation (generated + handwritten)

| family | question | relation | negation | hypothesis | repair | total | in families.txt |
|---|---|---|---|---|---|---|---|
| Exchange | 11+5 | 11+3 | 11+4 | 11+1 | 11+3 | 71 | yes |
| Transfer | 9+3 | 11+3 | 11+2 | 9+1 | 9+1 | 59 | yes |
| Conflict | 32+3 | 20+1 | 32+2 | 8+1 | 8+1 | 108 | yes |
| Movement | 6+4 | 8+2 | 8+1 | 6+0 | 6+2 | 43 | yes |
| Perception | 11+5 | 11+2 | 11+2 | 11+1 | 11+0 | 65 | yes |
| Handling | 11+5 | 11+4 | 11+2 | 11+0 | 11+1 | 67 | yes |
| Production | 6+3 | 8+4 | 8+2 | 6+2 | 6+0 | 45 | yes |
| Care | 6+5 | 8+2 | 8+3 | 6+2 | 6+1 | 47 | yes |
| Speech | 6+5 | 7+5 | 7+1 | 6+1 | 6+1 | 45 | no (hand-typed, D1) |
| Owing | 6+4 | 7+4 | 7+2 | 6+1 | 6+1 | 44 | no (hand-typed, D1) |

Cells are generated+handwritten. Speech and Owing: 45 and 44 rows (generated 32+32, handwritten 13+12).

## Variant x source

| variant | generated | handwritten | total |
|---|---|---|---|
| person | 135 | 14 | 149 |
| argument | 61 | 19 | 80 |
| tense | 55 | 12 | 67 |
| word order or synonym | 92 | 5 | 97 |
| context | 77 | 13 | 90 |
| real ambiguity | 60 | 51 | 111 |

## Conversations

conversations.tsv rows: 60 (10 families x 6 scenarios).
Scenario names: change of state during negotiation; interruption and return; justified refusal; role correction; source conflict; success after clarification.
