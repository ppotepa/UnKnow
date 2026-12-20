# Plan

The open work and how it is run. Packets live in `docs/packets.tsv` (id, stage, lane, needs, model, status, files, done-when); `python -I scripts/ready.py` checks the graph and prints the percent, the ready set and the critical path (`--waves`, `--graph FILE` for more). The foundation wins over this file ([docs/FOUNDATION.md](FOUNDATION.md)).

## Lanes

Three lanes own disjoint crates, so that agents never edit one file. A packet that must touch another lane's file names it in its files column.

| Lane | Work | Owns |
|---|---|---|
| L Language | MCL, composer, reader, lexicon, grammar data | `lingua`, `grammar`, `lingua-bench`, `worldgraph`, `languages/` |
| S Society | minds, feelings, knowledge, town, governance, runs without a window | `know`, `mind`, `overmind`, `town`, `talk`, `phrase`, `voice`, `chronicle`, `sim`, `app-headless`, `app-trace` |
| G Game | world, graphics, interface, controls, sound, the probe | `app-game`, `pane`, `present`, `art`, `genesis`, `world`, `audio`, `platform`, `platform-win32`, `kernel`, `scripts`, `golden/ui` |

`golden` (test-only) is re-recorded by the coordinator alone. Where two lanes name one file in one stage, the coordinator lists the exact files in both contracts and the packets run one after the other.

## How a packet runs

The skill `.claude/skills/packet` holds the template and the rules for a worker; `review-branch` holds the checklist for a reviewer.

- The coordinator writes the interface and the packet from its row, reads every diff, runs the full gate, merges, re-records goldens and updates the documents. A packet goes to one worker whole, its steps as commits.
- A worker has its own worktree and branch, edits only what the packet owns, and ends with `scripts/gate.ps1 -Fast` clean. Model column: H (small) for pins, tables, documents and audits; S for integration and numerics; owner for the owner's own check.
- Recorded hashes (`golden/`, `golden/ui/digests*.csv`) are re-recorded only by the coordinator with `UPDATE_GOLDEN=1`, once per merge, then `scripts/golden-diff.py` checks the diff. A packet marked **D** only draws and moves no digest; one marked **=** changes representation only and keeps every digest (`scripts/same_run.ps1`).
- One heavy command at a time, through `scripts/slot.ps1`, at most 80 percent of the logical processors.
- Behaviour is checked through the probe and text state; pictures are for layout. The reserved corpus is never read by an agent who changes the reader.
- Each lane's diff is read by another lane's agent (L reads S, S reads G, G reads L) and by the coordinator.
- Builds and tests wait for the owner's order. "Written" means committed and read, neither compiled nor tested.

## Where the work stands

- `docs/packets.tsv`: 218 packets; 189 done, 13 partial, 16 open (86.7 percent; 88.3 without the 4 optional ones). Critical path: 6L8, 6L9, 6L5, 7L1, 7L2.
- Last compiled and tested state: the full gate passed 3,401 tests with 67 ignored, with Clippy warnings and five reporting-only v4 failures (gossip 1, name 3, time 1). The exchange control flagged 10 of 57 turns. The release game measured 5,075,456 bytes against the target of about 500 KB (decision 38, advisory).
- Written since and never built: audit waves 1 to 3, the merge of the g5 branches (listener graph v2, theft reports, gifts, checkpoint migration), the repair wave of decision 297, professions and recipes from data (decision 299, `1c60b5f`).
- Next in the repair line: reader classes for the held-out failures (G3), the old speech path (G9), a re-measurement on a new held-out set.
- First check, when the owner orders it: `cargo test -p town -p lingua -p worldgraph -p app-headless`, clippy, `python -I scripts/test_check_talk.py`, then `scripts/finish.ps1`. Goldens that will move and are not re-recorded: `pin_said` (amount lines 62 and 69), worldgraph `frames.tsv` (steal and rob rows), pinned lines with "stole" or "took", any `--leader` run that takes a Food errand.

## Open packets

| Lane | Partial | Open |
|---|---|---|
| L | 6L1, 6L5, 6L7, 6L8, 6L9 | 6L2, 6L3, 6L4, 7L1, 7L2 (owner grades 60 exchanges), 7L3, 8L3; optional 7L7, 8L4, 8L5, 8L6 |
| S | 4S4, 4S5, 4S6, 7S1, 7S7, 8S1, 8S4 | 4S11, 8S2, 8S3, 8S5 |
| G | 2G4 | 7G7 |

Ready now: 2G4, 4S4 to 4S6, 6L1, 6L7, 6L8, 7G7, 7S1, 7S7, 8L3, 8S1, 8S2, 8S4. 7L1 runs the reserved set once and reports it as found; its predictions, written before the run: form read 80 percent, unknown tokens under 2 percent, adequate replies 85 percent. 6L5 removes the old reader, the old composer and their types.

### Language graph migration

One family of conversation at a time moves from the old readers and reply branches to one path: heard text, candidate graphs, bound roles, accessible evidence, a decision, a pending reply, delivered parts. Exchange goes first. A family passes through Legacy, Observe, Compare, Selected, Primary and Retired; one route has authority at each step, and an uncertain reading never falls through to a more permissive old branch. Design: `docs/lingua.md`, `docs/overmind.md`.

| Packets | State |
|---|---|
| P00 to P03 | done |
| P04 | baseline tests and operations map done; the baseline campaign runs at the end |
| P05 to P18, P20 to P25, P27 to P29, P32 to P36 | written, not built |
| P26 | whole-line delivery active (decision 265) |
| P30 | rehearsal tooling in work |
| P31 | static reviews and first repairs done; acceptance queued |
| P37 | tooling written; paired replay and blind semantic review pending |
| P19, P38, P39 | open: first playable milestone, repairs and retirement of old routes with rollback, then the frozen candidate on the unseen set, opened once |

Acceptance: 1,000 accounted sessions, no missing traces or unclassified turns, 25 of 25 deterministic repeats, no trace-induced state change; zero unintended deeds, invented evidence and disclosure leaks; no unexplained regression; the 331 fixed inputs, the 50 dialogues, the 50 complex inputs, the workspace gate and the five-seed reference replay rerun. Tools: [docs/tools.md](tools.md).

## Leftovers

Still in force, to close with their packets or on the owner's word:

- Off in the `full` profile by the owner's order: `--lingua-choose` (8L1; on, exact repeats within 7 days rise by 22 to 31 per mille and wall time by about 12 percent, and the state hash moves; the arm experiment of `docs/lingua.md` is not run), trained weights, acts (6S2; 16 of 48 act lines read back as another act) and groups (6S9).
- Owner checks no probe can make: keyboard, mouse, full screen at 16:9, 16:10 and 21:9, F11 and frame time on a real window.
- `town/src/admit.rs`: `admit` and `audit` still take the claim beside the plan (3S5).
- Two-word names are worded by the old realizer, because MCL names are one word (4L11); 10 of 82 corpus meanings do not compose (4L8).
- 5L10: the strict round trip of reading is unmet; pronouns without a referent, perfect after a modal and operator roots do not read back.
- 7G5: developer view boxes draw over the F2 panel; timings read 0 in shots. 7G2: stall awnings are not lit at night.
- Reader gaps and their causes: [docs/lingua.md](lingua.md#known-gaps).
- Not done from the audit repair wave: the chat to leader edge (D-05) and the held-out failure classes.
