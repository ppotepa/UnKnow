## Probe: the layer alone (measure.py)
(from probe.txt)

| row | now |
|---|---|
| opening | before 40.0%, after 95.0% (variants 60) |
| greeting | before 50.0%, after 96.9% (variants 32) |
| address | before 30.0%, after 90.0% (variants 40) |
| ending | before 60.0%, after 92.5% (variants 80) |
| again-tag | before 10.0%, after 88.0% (variants 20) |
| middle | before 0.0%, after 100.0% (variants 16) |
| often | before 20.0%, after 95.8% (variants 24) |
| several | before 35.7%, after 97.1% (variants 28) |
| total | before 42.0%, after 89.0% (variants 300) |

check: total after peeling 89.0% is at least 90%: FAILS

## Matrix: whole and by act and family
(from matrix-score.txt)

| row | now |
|---|---|
| pass (answer + unknown) | 300 of 384 (78.1%) |
| answer | 250 |
| unknown | 50 |
| blind | 84 |
| cells that got worse (--compare) | 2 |

check: no cell worse than the baseline: FAILS (2 cells)
check: whole pass 300 not below the baseline 266: holds

## Matrix by family
(from matrix-score.txt)

| row | now |
|---|---|
| exchange | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| transfer | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| conflict | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| movement | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| perception | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| handling | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| production | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| care | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| time | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| request | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| identity | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| state | pass 23 of 32 (answer 20, unknown 3, blind 9) |

check: no family with a pass below the baseline: FAILS: exchange, movement, perception, request, identity, state

## Matrix by act
(from matrix-score.txt)

| row | now |
|---|---|
| tell | pass 23 of 32 (answer 20, unknown 3, blind 9) |
| ask | pass 23 of 32 (answer 20, unknown 3, blind 9) |

check: no act with a pass below the baseline: FAILS: tell, ask

## Matrix: the 12 cells ask/habit-you
(from matrix-score.txt)

| cell | now |
|---|---|
| mx-exchange-ask/habit-you | answer (No, I'm not looking to buy anything right now.) |
| mx-transfer-ask/habit-you | blind (What?) |
| mx-conflict-ask/habit-you | answer (I do not fight.) |
| mx-movement-ask/habit-you | answer (I am not going.) |
| mx-perception-ask/habit-you | unknown (I do not know.) |
| mx-handling-ask/habit-you | answer (I carry it.) |
| mx-production-ask/habit-you | unknown (I do not know.) |
| mx-care-ask/habit-you | unknown (I do not know.) |
| mx-time-ask/habit-you | blind (Sorry, what do you mean?) |
| mx-request-ask/habit-you | unknown (I do not know.) |
| mx-identity-ask/habit-you | unknown (I do not know.) |
| mx-state-ask/habit-you | unknown (I do not know.) |
| blind among the 12 | 2 |

check: at most one blind, the feed line: FAILS (2 blind: mx-transfer-ask/habit-you, mx-time-ask/habit-you)
check: baseline blind among the 12: 5

## Who are you?: the whoami row, and each of the six residents
(from generated\organic.report.md)

| row | now |
|---|---|
| dev-talk: whoami row | judged 13, pass 30%, dead 70% |
| full: whoami row | judged 13, pass 30%, dead 70% |
| dev-talk, keeper 10:00 | judged 2, pass 2, silent 0: pass |
| dev-talk, warm host 08:00 | judged 2, pass 2, silent 0: pass |
| dev-talk, irritable smith 14:00 | judged 2, pass 1, silent 0: not all pass |
| dev-talk, wary farmer 17:00 | judged 2, pass 2, silent 0: pass |
| dev-talk, stern warden 19:00 | judged 2, pass 2, silent 1: pass |
| dev-talk, hungry cook 12:00 | judged 2, pass 2, silent 0: pass |
| dev-talk, lines not in the report | -1 (asleep, skipped by the report; counted above) |
| full, keeper 10:00 | judged 2, pass 2, silent 0: pass |
| full, warm host 08:00 | judged 2, pass 2, silent 0: pass |
| full, irritable smith 14:00 | judged 2, pass 1, silent 0: not all pass |
| full, wary farmer 17:00 | judged 2, pass 2, silent 0: pass |
| full, stern warden 19:00 | judged 2, pass 2, silent 1: pass |
| full, hungry cook 12:00 | judged 2, pass 2, silent 0: pass |
| full, lines not in the report | -1 (asleep, skipped by the report; counted above) |

check: dev-talk: every resident passes: FAILS
check: full: every resident passes: FAILS

## Invariance: peel off and peel on (agreeing of all)
(from inv-off\invariance.report.md and inv-on\invariance.report.md)

| row | peel off | peel on |
|---|---|---|
| whole | 60.0% (120 of 200) | 75.0% (150 of 200) |
| opening | 60.0% (15 of 25) | 80.0% (20 of 25) |
| greeting | 60.0% (15 of 25) | 80.0% (20 of 25) |
| address | 60.0% (15 of 25) | 80.0% (20 of 25) |
| ending | 60.0% (15 of 25) | 80.0% (20 of 25) |
| again-tag | 60.0% (15 of 25) | 80.0% (20 of 25) |
| middle | 60.0% (15 of 25) | 40.0% (10 of 25) |
| often | 60.0% (15 of 25) | 80.0% (20 of 25) |
| several | 60.0% (15 of 25) | 80.0% (20 of 25) |

check: whole: peel on higher than peel off: holds
check: peel on lower than peel off in no group: FAILS: middle

