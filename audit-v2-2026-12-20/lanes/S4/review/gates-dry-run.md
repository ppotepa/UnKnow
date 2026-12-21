# gates.py dry run (S4, 2026-12-20; logs gates-dry-1-1, gates-dry-2-1; output logs/gates-dry/gates.md)
Input: all lanes/*/results/*.jsonl present now (S1 A3 103 records, S3 A3 114, S4 S2-adapter 720; S2a's own 564 UNVERIFIED are not a results file). Profile full. Not a verdict: the lanes are unfinished.
## What gates.py got wrong (found in this run, fixed in tools/gates.py, tests 15/15 OK, log gates-test-7-1)
1. Sub-trial ids were separate planned ids: T01a-c, T02a-b, T09a-c, T12a-d, T13a-b, T14a-c, T15a-b, T16a-b, W10b-kit, W10b-repo counted as their own cases while the planned base ids (T01, T12, W10b ...) stayed `no-record`. G3 planned was 85 and showed 9 phantom no-records. Now a sub-trial counts under its base id (worst status wins, as for seeds); G3 planned 64, no-record 0. The merged ids are listed in gates.md.
2. Profile was the only filter: records of another binary with profile `full` (S1's copy-patch builds, e9795c0) would have been merged into one PASS. Now `--binary` (default the release ref a 0a05dc6c) filters, and the ids of other-build records are listed, not counted.
3. Ids with no gate in the map are listed but still unknown to the lead: W10b (all of its sub-trials) and WINA-1..6 (S2a's driver ids, not planned cases). The gate map needs W10b, or the case is dropped from every gate.
## Not wrong, but visible
- 27 harness records (S1 uses harness for tests that are not chat-lab runs) sit in the G3 excluded column: with the 10% guard this alone caps G3 at PARTIAL; G3 is FAIL because 14 judged cases fail.
- G3 numeric rule (held-out 95% / 90%) is not evaluated because no held-out records exist yet.
- Records with a long provenance text (S1's cargo-test records) are not `reproduced`; they cannot be PASS.
