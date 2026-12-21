# S2 adapter judgement (S4, tools/s2_judge.py; provenance reproduced = adapter on raw traces)

records: 720 from 12 run directories

## full: planned 180, PASS 72, FAIL 18, PARTIAL 21, UNVERIFIED 69; lower bound 40.0%; PASS/(PASS+FAIL) 80.0%
status x cause: FAIL/data-gap 9, FAIL/engine 9, PARTIAL/no-observable 21, PASS/- 72, UNVERIFIED/data-gap 27, UNVERIFIED/kit-stale 36, UNVERIFIED/no-observable 6

## dev-talk: planned 180, PASS 66, FAIL 24, PARTIAL 21, UNVERIFIED 69; lower bound 36.7%; PASS/(PASS+FAIL) 73.3%
status x cause: FAIL/data-gap 6, FAIL/engine 18, PARTIAL/no-observable 21, PASS/- 66, UNVERIFIED/data-gap 27, UNVERIFIED/kit-stale 36, UNVERIFIED/no-observable 6

## limited: planned 180, PASS 66, FAIL 24, PARTIAL 21, UNVERIFIED 69; lower bound 36.7%; PASS/(PASS+FAIL) 73.3%
status x cause: FAIL/data-gap 13, FAIL/engine 11, PARTIAL/no-observable 21, PASS/- 66, UNVERIFIED/data-gap 27, UNVERIFIED/kit-stale 36, UNVERIFIED/no-observable 6

## e9795c0-full: planned 180, PASS 72, FAIL 24, PARTIAL 15, UNVERIFIED 69; lower bound 40.0%; PASS/(PASS+FAIL) 75.0%
status x cause: FAIL/data-gap 9, FAIL/engine 15, PARTIAL/no-observable 15, PASS/- 72, UNVERIFIED/data-gap 27, UNVERIFIED/kit-stale 36, UNVERIFIED/no-observable 6

## per case (profile full, seeds 1-3 then dev-talk, limited): status letters
| case | full s1 s2 s3 | dev-talk s1 s2 s3 | limited s1 s2 s3 | e9795c0 s1 s2 s3 | cause | engine reading (full s1) |
|---|---|---|---|---|---|---|
| B01 | U U U | U U U | U U U | U U U | kit-stale | Assert Borrow(agent=P,theme=Saw,source=Ada) |
| B02 | U U U | U U U | U U U | U U U | kit-stale | Assert Lend(agent=Ada,theme=Saw,recipient=P) |
| B03 | P P P | F P F | F P F | P P P | - | Assert Offer(agent=P,theme=Saw,recipient=Ada) |
| B04 | U U U | U U U | U U U | U U U | kit-stale | Assert Buy(agent=P,theme=Bread,source=Ada) |
| B05 | U U U | U U U | U U U | U U U | kit-stale | Assert Sell(agent=Ada,theme=Bread,recipient=P) |
| B06 | P P P | P P P | P P P | P P P | - | Assert Owe(agent=P,theme=3c,recipient=Ada) |
| B07 | P P P | P P P | P P P | P P P | - | Assert Buy(agent=P,theme=Flour,amount=3c) |
| B08 | P P P | P F F | P F F | P P P | - | Assert Buy(agent=P,theme=Flour,beneficiary=Smith) |
| B09 | p p p | p p p | p p p | p p p | no-observable | AskIf Buy(agent=N,theme=Thing,source=P) |
| B10 | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=P,theme=Bread) |
| B11 | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=N,theme=Thing) |
| B12 | U U U | U U U | U U U | U U U | kit-stale | Deny  // AskIf Buy(agent=N,theme=unk) |
| B13 | p p p | p p p | p p p | p p p | no-observable | AskIf Buy(agent=N,theme=Thing) |
| C01 | P P P | P P P | P P P | P P P | - | Assert Fight(agent=P,patient=Wolf) |
| C02 | P P P | P P P | P P P | P P P | - | Assert Attack(agent=P,patient=Wolf) |
| C03 | F F F | F F F | F F F | F F F | engine | Assert Fight(agent=P,patient=John) |
| C04 | P P P | P P P | P P P | P P P | - | Assert Fight(agent=P,side=John) |
| C05 | F F F | F F F | F F F | F F F | data-gap | Assert Fight(agent=P) |
| C06 | U U U | U U U | U U U | U U U | no-observable | Assert Talk(agent=P,topic=Interest) |
| C07 | U U U | U U U | U U U | U U U | data-gap | Assert Find(agent=P,theme=Thing,place=Mistake) |
| C08 | P P P | P P P | P P P | P P P | - | Assert Leave(agent=Person,source=unk) |
| C09 | U U U | U U U | U U U | U U U | kit-stale | Order Give(agent=N,theme=Bread,recipient=P) |
| C10 | P P P | P P P | P P P | P P P | - | Assert Fight(agent=P,place=Forest) |
| C11 | U U U | U U U | U U U | U U U | data-gap | Assert Fight(agent=P,place=unk) |
| C12 | F F F | F F F | F F F | F F F | data-gap | Assert Fight(agent=P,patient=Wolf,place=Forest) |
| S01 | p p p | p p p | p p p | p p p | no-observable | Assert Take(agent=Person,theme=Thing) |
| S02 | p p p | p p p | p p p | F F F | no-observable | Assert Steal(agent=Person,theme=Thing,source=unk) |
| S03 | U U U | U U U | U U U | U U U | no-observable | Assert Take(agent=Person,theme=Thing) // Assert Steal(agent=Person,theme=Thing,source=unk) |
| S06 | p p p | p p p | p p p | F F F | no-observable | AskIf Steal(agent=Person,theme=Thing,source=unk) |
| S07 | U U U | U U U | U U U | U U U | data-gap | Assert Talk(agent=P,topic=entry:goblin) |
| S08 | U U U | U U U | U U U | U U U | kit-stale | Report Steal(agent=Person,theme=Thing,source=unk) |
| S09 | U U U | U U U | U U U | U U U | data-gap | Assert Talk(agent=P,topic=entry:magpie) |
| S10 | U U U | U U U | U U U | U U U | data-gap | Assert Take(agent=Person,theme=Bread,place=Mistake) |
| S11 | p p p | p p p | p p p | p p p | no-observable | Assert Steal(agent=unk,theme=Bread,source=unk) |
| S12 | U U U | U U U | U U U | U U U | data-gap | Assert Talk(agent=P,topic=entry:theft) |
| T01a | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=N,theme=Thing) |
| T01b | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=N,theme=Thing) |
| T01c | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=N,theme=Thing) |
| T02a | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=P,theme=Bread) |
| T02b | P P P | P P P | P P P | P P P | - | AskIf Buy(agent=P,theme=Grain) |
| T05 | p p p | p p p | p p p | p p p | no-observable | AskIf Buy(agent=N,theme=Thing,source=P) |
| T06 | P P P | P P P | P P P | P P P | - | Assert Buy(agent=P,theme=Flour,amount=3c) |
| T07 | P P P | P F F | P F F | P P P | - | Assert Buy(agent=P,theme=Flour,beneficiary=Smith) |
| T09a | P P P | P P P | P P P | P P P | - | AskWh Sell(agent=N,theme=asked) |
| T09b | P P P | P P P | P P P | P P P | - | AskWh Sell(agent=N,theme=asked,place=Shop) |
| T13a | P P P | P P P | P P P | P P P | - | Assert Fight(agent=P,patient=Wolf) |
| T13b | P P P | P P P | P P P | P P P | - | Assert Attack(agent=P,patient=Wolf) |
| T14a | F F F | F F F | F F F | F F F | engine | Assert Fight(agent=P,patient=John) |
| T14b | P P P | P P P | P P P | P P P | - | Assert Fight(agent=P,side=John) |
| T14c | F F F | F F F | F F F | F F F | data-gap | Assert Fight(agent=P) |
| T15a | U U U | U U U | U U U | U U U | kit-stale | Assert Talk(agent=P,topic=Wheat) |
| T15b | U U U | U U U | U U U | U U U | kit-stale | Assert Talk(agent=P,topic=Wheat) |
| T16a | U U U | U U U | U U U | U U U | kit-stale | Request Give(agent=N,theme=Bread,recipient=P) |
| T16b | F F F | F F F | F F F | F F F | engine | Assert Give(agent=P,theme=Bread,recipient=N) // Request Pay(agent=N,recipient=unk) |
| W01 | U U U | U U U | U U U | U U U | data-gap | Assert Have(agent=P,theme=Ada) |
| W02 | U U U | U U U | U U U | U U U | data-gap | AskWh Do(agent=N,theme=asked) |
| W10a | P P P | P P P | P P P | P P P | - | AskIf Sell(agent=N,theme=Thing) |
| W12 | U U U | U U U | U U U | U U U | kit-stale | Assert Talk(agent=P,topic=entry:bakery) |
| X12 | U U U | U U U | U U U | U U U | data-gap | AskWh Be(theme=Shop,place=asked) |
| X15 | U U U | U U U | U U U | U U U | kit-stale | AskIf Buy(agent=P,theme=unk); Bring(agent=N,theme=unk,goal=unk) |
