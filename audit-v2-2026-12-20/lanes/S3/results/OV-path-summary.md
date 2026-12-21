# OV-path: store -> board task -> take-up -> delivery -> effect (G7 question: any causal path from a mind to the world?)
Records: results/OV-path.jsonl (OV-path-{pos,neg}-s{1,2,3}); traces runs/OV/*.txt (sha256 in the records). Engine: S3 copy, bulk profile (digest equal to ref release on digest-eq.chat), `/inject lower 9999` for the positive control, `/chainwatch` each morning for 8 days, leader neurotic, profile full, one run per cell (no control repeat in this pass; determinism was 54/54 in A5).
| cell | tasks posted (8 days) | Food tasks | volunteered | Done events | Accept/Refuse answers | goods in errands | stores first->last |
|---|---|---|---|---|---|---|---|
| pos s1 | 4 | 2 | 3 | 4 | 1/2 | none | 0->0 |
| pos s2 | 4 | 2 | 4 | 4 | 0/3 | none | 0->0 |
| pos s3 | 4 | 2 | 1 | 3 | 1/0 | none | 0->0 |
| neg s1 | 2 | 0 | 0 | 2 | 2/0 | none | 137->137 |
| neg s2 | 2 | 0 | 1 | 2 | 1/1 | none | 152->152 |
| neg s3 | 2 | 0 | 1 | 1 | 0/1 | none | 148->148 |
Reading: (1) positive control: a lowered store produces a Food task on day 61 and again on day 64 on 3 of 3 seeds; the negative control (store unchanged) produces 0 Food tasks on 3 of 3 (it does produce 2 Safety "Guard" tasks per seed, from Quiet/Quarrel notices, so "nothing" holds only for Food). (2) Take-up exists: residents volunteer or accept (Volunteered/Answered events) and Done events follow within 1-2 days. Take-up is decided by `Chain::answer` from character and hunger (chain.rs:150), not by the NPC mind heads. (3) No effect on the cause: errands carry `goods: None` and the store stays 0 through day 68, so the leader keeps believing Food 0 and reposts. A Done event is not a delivery that restores the store. Wages (budget 48 on one task) and ledger coins were not read. (4) Client: not run (no client command lowers the store pool).
Verdict for G7 wording: a causal path exists from the town state (not from a typed line, see design/LEADER-EDGE.md) through the leader and the board to residents' acts (take-up, Done); an effect back on the world (store) was not observed in 8 days x 3 seeds.
