# R5.1 contracts (lead-owned). Base HEAD 47a7e172, 2026-12-20. Static mode: no cargo, no tests, no gates.

## Allowlists
A batch may write: the files named by its cards, plus NEW sibling test files in the same folder as a card file (named in its report). Nothing else. Files named by cards of other batches are read-only. Cards of one lane never share a file with another batch except as listed here.
- S1.1 also: crates/grammar/src/** (all). crates/lingua-bench: INSPECT ONLY (peer session edits it) - put needed changes in the report.
- S4.1: crates/app-headless/src/dialogs/g7_tests.rs and g7_tests/** , crates/app-headless/src/pairs.rs, crates/app-headless/tests/profile.rs, dialogs/organic.rs.
- S3.1: crates/know/src/** . S3 test files under crates/town/src/speech/tests/ are S3.4 / S3.3 (not round 1).
- S5.0 writes only r51\ledger.tsv and r51\reports\S5.0.md (no source files).

## C-A standing / perceived text / effect authorization (S1 <-> S2)
`TurnReadings::standing` (crates/lingua/src/plan/turn.rs) is the one rule of Read / Refused / PassedOn. A `Gap::Conversion` alone passes on with the English reading (fix 15370dc7). `protects_deeds` is separate from standing. `validate_in` runs on the string the listener actually heard. Action authorization is independent of classification: Refused/cut/tied never authorize a deed.

## C-B testimony keys / payment evidence / clock (S3 <-> S4)
A testimony row is keyed by (holder, source, occurrence). A receipt exists only after a ledger success (Pay). Day/tick come from the chain's own day boundary (06:00), not from the speech clock.

## D-R51-1 compound subjects on the reading side (applies from S1.6, round 5)
"X and Y V ..." is read as two clauses joined by And, one subject each (distributive). Collective predicates ("together") are refused with a typed gap. No new MCL node. Lead records it as decision 310 in docs/FOUNDATION.md before S1.6 starts.

## D-R51-2 release scoring (S5.2)
dialogue_score.py gets a `release` mode requiring identity + scenarios + units; exploratory scoring stays as is.

## Peer session
test-speed-optimization-plan edits tests, scripts/gate.ps1, crates/lingua-bench, crates/golden, Cargo.toml profile. Treat those as hands-off unless a card names them; re-read before editing.

## Matrix S1 -> S2 (filled by S1.2 in its report, round 1): per input class (See you later! / true unknown / clipped actionable order / refused with attachment) the resulting standing, number of reads/parses, and first divergence between adapter and compat path.
