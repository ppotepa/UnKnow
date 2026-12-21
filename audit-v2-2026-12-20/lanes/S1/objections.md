# S1 objections to criteria (recorded only; criteria are frozen, nothing changes)

1. M09 expects `Unresolved`. HEAD has no such verdict (`answers/claims.rs:14-35`, only `Stands::Disputed` at :24). Criteria say cause `no-observable`; I propose `kit-stale` because the type does not exist at all.
2. M01 expects `oven: true`. HEAD frames_q.rs:7-8,223 and test :531 say no oven by design (wave 2a). The criteria already give `kit-stale`; keep it.
3. M05 cannot be driven from outside: no command re-submits an operation id after load (save.rs; CONTEXT 4.5). Criteria say `no-observable`, correct for chat; the Rust receipt test `t36_save_after_a_sale_resumes_with_the_sale_applied_once` (app-headless/src/save.rs:1277) is the only evidence.
4. T21 and M08 need the game client (`uknown.exe --probe-port`); headless never settles queued deeds (worldgraph/app-headless CONTEXT 0.4). The client binary is not built; request it from the lead.
5. B01, B02, B04, B05, B06 expected meanings (Loan, Exchange, Owe(P,Ada,3coin)) are kit labels. No such concepts exist in the legend; B06's frame `owe` has no creditor role (frames.txt:138-141). The criteria give `kit-stale` only for some; I propose `kit-stale` for all five labels.
6. T08 control text and anchors are in Polish (kit/anchors.tsv). COMMON §8 requires English in documents; harmless for measurement, noted.
7. M03/M06/M07/M10 are Rust-test drive classes with the fixtures named in criteria; the test names are not yet written in criteria. I map them in `scripts/rust_tests.tsv` (to be written at REF READY).
