# Typed line -> leader: where the edge is missing (one page, for S4 to check)
Source: repo 39e1cff, CodeGraph (`codegraph callers`, `codegraph_explore`) and Read, no run needed for the code claims. Run evidence: runs/A5/seed{1,2,3}/OB-message.v2.json, OD-false-message.v2.json (talk), OA-pos-store-notice.v2.json (store).
## The only writers of the leader's Picture
`Picture::take` (crates/overmind/src/picture.rs:158) is the only way a report enters the Picture. Its production callers:
1. `Leader::hear` (crates/overmind/src/leader.rs:199-201) <- `Leadership::report` (crates/town/src/leader.rs:44-45) <- `Chain::reports` (crates/town/src/chain.rs:207, 213). `Chain::reports` (chain.rs:172-221) builds Food and Economy reports only from `LivingReport` (`idle_for_lack`, hungry share >= 20%), evidence always `Told`. No text, no `Chat`, no belief store is read.
2. `read_board` (crates/town/src/picture.rs:122-126) <- `board_reports` (picture.rs:97-119) <- `Leadership::step` (town/src/leader.rs:51). It reads only `Source::Town(Notice::...)` notes: `Stores{days}` -> Food, `Quiet` -> Safety, `Quarrel`/`Fact` -> Safety (picture.rs:102-113). `Notice::Talk` and resident posts (`Source::Warning`) fall through the `_ => {}` arm (picture.rs:110).
Other callers of `Leader::hear`: `Council::hear` (overmind/src/council.rs:56, reached by `--council`, headless only, same feeds) and tests; `TownCouncil::report` (town/src/council.rs:33-36) has no non-test caller.
## Where chat ends
A typed line goes `Chat::route` -> reading -> `hear::normalise_line` (town/src/speech.rs:2311) -> `take_in_heard` (town/src/lib.rs:502) -> `know::Minds` held claims. None of these call `Leadership::report`, `Leader::hear` or add a `Notice` to the board. A resident may later post (`Intent::Post` -> `Life::post`, board.rs:732) but the board reader above ignores those posts.
## Real channels into the leader (3)
1. `LivingReport` hunger/idle (chain.rs:172-221). 2. `Sim::stores()` -> `Board::notices` (town/src/board.rs:439, `Notice::Stores`) -> picture.rs:104. 3. Quiet/Quarrel/Fact notices -> Safety.
## What the runs show (S3 copy and ref, seeds 1 2 3)
- Store lowered to 0 (channel 2): leader believes Food 0 next morning and posts a Bring task, 3 of 3 seeds (OA-pos-store-notice: 4 `/chainwatch` blocks differ each seed; control identical).
- One resident hungry (95), stores full: no leader difference, 3 of 3 (OA-hidden-shortage): below the 20% share.
- Typed message about the shortage to the resident (OB-message) and a false message with no shortage (OD-false-message): no `/chainwatch` block differs, 3 of 3 seeds; only later chatter words differ (the draw shifts), so no path from talk to the leader.
- Injected `Report` (OF, direct call `Leadership::report`): the picture takes it the same day; next morning the board's `Stores` notice (full stores, value 100) replaces it (Picture::believed picks the most confident, newer on ties, overmind/src/picture.rs:174-188).
## Statement for the gate
"Typed line -> collective decision" has 0 confirmed situations because the code has no edge between the chat/belief side and `Chain`/`Leader`. This is by construction, not a tuning failure. Stale comments (chain.rs:7-9, app-game/src/tasks.rs:4-9) say the chain is off; it is on in the game under profile full (app-game/src/main.rs:315, tasks.rs:49).
