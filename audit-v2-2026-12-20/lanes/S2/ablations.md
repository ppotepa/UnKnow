# S2 ablation plan (written, not run). Rule: switches first, a copy patch only where no switch exists.

Source of each rule: context S2 section 1 (route map) and section 2d (switches). Copy: F:\ukaudit\S2 (patch against F:\ukaudit\pristine; INDEX in lanes/S2/copies/INDEX.md when a patch is made).

## Runtime switches (no edit; run on ref after REF READY)
| # | ablation | how | rule(s) it removes | source |
|---|---|---|---|---|
| R1 | grammar off | `/switch grammar off` | select_turn: turn and composition routes | interpret.rs:666 (context 2d) |
| R2 | intent off | `/switch intent off` | intent-based turn selection | context 2d |
| R3 | worldgraph off | `/switch worldgraph off` | last-resort worldgraph reader for words outside the lexicon (sword, war) | worldread.rs (context 2f) |
| R4 | peel off | `/switch peel off` | talk-word removal before reading | peel.rs (context 2d) |
| R5 | legacy answers | `/families all=legacy` | older family answer modes (17 families) | answers/modes.rs (context 2d) |
| R6 | frame only | env `UKNOWN_FRAME_ONLY=1` at process start | older parser's content dropped; frame reader only | speech.rs:29 (context 2d) |
| R7 | native vocabulary off | `/switch native-vocab off` | learner vocabulary (limited-vocab profile) | speech.rs:376-430 (context 2f) |

Each R-run is labelled with the switch line in its log; a switch that the binary does not accept is a harness failure, not a result.

## Copy patches (no switch exists)
| # | rule | guard to add in the copy | source |
|---|---|---|---|
| P1 | read_direct whitelist (hard-coded direct questions) | return None for every whitelist entry | port.rs:321-390 (context 2 and 1) |
| P2 | purchase_inquiry reader route | skip the reader for turn route | interpret.rs:320 |
| P3 | bind_direct_question | return None | speech.rs:329 |
| P4 | conjoin (sequence of two clauses) | return no conjunction | frame.rs:31 |
| P5 | CONNECTIVES (turn links: But, Because, ...) | empty table | turns.rs (context 1) |
| P6 | role_of gap (a role the family lacks) | return the legacy role | families.rs:494-536 (context 2a) |

Each patch: one rule, no other edit; digest check on an unmodified scenario first (COMMON §2). Expected effect: only the held-out inputs that use the rule change (the claim to test: a rule that is removed makes only the inputs that use it fail). A rule whose removal changes nothing is reported as a finding (the route is elsewhere); the next route is then sought, not a guess.

## Order
R1, R6, R5 first (cheapest, cover most routes); then R2-R4, R7; then P1-P6 only for rules still on the path after R1-R7. No run on held-out text before the lock and REF READY.
