# One More Bowl · playable build

14 December 2026 · [Design](demo-one-more-bowl.md) · [Implementation graph](demo-implementation.md) · [Decisions](FOUNDATION.md#19-decisions)

## Play

```powershell
cargo run --release -p app-game -- --demo week --seed 1
cargo run --release -p app-game -- --demo evening --seed 38
```

You arrive at noon with a chipped bowl, one loaf and 40 coins. Find a winter place before 20:00 on the last day. The rehearsal lasts eight game hours. The full week ends on day seven. Stay for supper and the following morning even if your only bed is the public bench. Outside tidings are disabled. Running without a scenario keeps free play.

- Up and Down select a row. Z, Enter or a click chooses it. X leaves. Tab reopens the winter page, where you can reach your pack and journal. The wheel moves the selection and right click goes back.
- Sign or change terms within three steps of your start in the square. Check the register away from the square for directions. Reading is free. Checking a signed count or filing terms takes five game minutes. Rest an hour, sleep until the next noon or wait for dinner. The bell interrupts long jumps, including recovery.
- Offer one loaf, pay 30 coins or promise to bring a loaf before the bell. The last choice only holds a place until delivery. A replacement agreement must succeed before the clerk releases the old one.
- Ask about the stock count and decide whether to forward it. Even after a worker offers to share, you must accept a place. A corrected report alone can leave you on the bench.
- In the week, a funded farm vacancy can pay ten coins for an hour of packing. A resident at a collection point may take it first. A worker returning before the hour starts can close the opening. Use `--no-trial` to play without paid substitution.
- Near a resident, ask for a story. They can stay silent. A public account can travel on to another resident who has not heard it. The private account stays private. Residents may ask for a hearing. Declining does not give the stranger the missing evidence.
- Near a group that is talking, press Z and choose **Listen to the conversation**. Join to address a resident and share something from your journal. Choose whether to tell it to the group or only the addressee. Use X at the main conversation menu to leave. Residents may carry on after you go.

## Reproduce through ordinary inputs

The script driver uses the game's keys and visible menu rows. Named choices fail when unavailable. It rejects teleportation, developer keys and combinations with `--warp`, `--at`, `--frames` or `--keys`. Run each export in a new directory. The examples below use Windows.

```powershell
cargo build --locked --profile bulk --workspace
$game = 'target/bulk/uknown.exe'
& $game --demo evening --seed 1 --scenario 'choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish' --log target/one-evening.log
target/bulk/trace.exe complete target/one-evening.log
python -B scripts/demo_runs.py --exe $game --out target/evening-check --span evening --count 128 --repeat 2 --jobs 6
python -B scripts/demo_runs.py --exe $game --out target/week-check --span week --count 128 --repeat 2 --jobs 6
python -B scripts/bulk.py --exe target/bulk/uknown-headless.exe --out target/town-check --first 1 --count 128 --days 7 --size 44 --people 16 --jobs 6 --logs --records
```

Each route below starts with the indicated rows. Finish with `choose:Wait,choose:Dawn,choose:Finish`. Prefix each additional row with `choose:`. `Wait:60` advances 60 frames. `choose:Wait` waits for dinner.

| Rows before dinner | What to look for |
|---|---|
| None | Bench, with no promise made |
| Bread | The household takes the guest's loaf |
| Ask, Share | The worker can go back. The guest still has no agreement |
| Ask, Share, Sponsor | A different household, with a portion from the worker |
| Promise | A place lost through a missed delivery |
| Promise, Deliver | The terms are fulfilled |
| Bread, Ask, Share, Change, Sponsor | The guest gets their loaf back |
| Shift, Rent | A paid hour and a room, week on seed 1 |
| Listen, PassOn | A story about a patched coat can travel through the player, seeds 38 and 61 |

## What is connected

| Graph area | Implementation | Remaining work |
|---|---|---|
| REF, MEM, REVIEW | [Roles](../crates/lingua/src/parts.rs), [bounded sources](../crates/know/src/evidence.rs), [open reasons](../crates/town/src/review.rs), [clarification](../crates/town/src/talk.rs) | Only some events have explicit occurrence IDs. Reconsideration covers avoidance. Extending it to every pending offer and warning remains open. |
| TIME, PACT, HOME | [Clock](../crates/town/src/demo.rs), [ledger](../crates/town/src/commitment.rs), [households](../crates/town/src/household.rs) | The first fixture uses the square register, one guest and limited places. A full winter economy and six separate nights at an inn remain design ideas. |
| TALK, TALE, INIT | [Signed evidence](../crates/town/src/register.rs), [local accounts](../crates/town/src/recall.rs), [approaches](../crates/town/src/approach.rs) | The stock dispute is authored. The household, inventory, jobs and recipients depend on the town. Six story themes can circulate. The knocks have no physical puzzle yet. Conversations start within reach. |
| EVE, WEEK, JOB | [Player decisions](../crates/app-game/src/ending.rs), [ending scenes](../crates/app-game/src/winter_view.rs), [paid hour](../crates/town/src/shift.rs), [collections](../crates/app-game/src/trial.rs) | The two closing scenes are illustrated panels. The signed response can change the host's words. Free conversation at the table, a general career system and deliberate forgery remain open. |
| PLAY, QA | [Strict input](../crates/app-game/src/scenario.rs), [rehearsals](../crates/app-game/src/demo_tests.rs), [batch driver](../scripts/demo_runs.py), [boundary validation](../crates/app-trace/src/bowl.rs) | Scripts demonstrate reachability and repeatability. Manual playtesting is still needed for pacing and clarity. |

## Evidence from this wave

Windows x86-64, Rust 1.99.0, Python 3.14.7. Each main batch used seeds 1 through 128, maps 44 by 44 and 16 residents. The batch tools used six workers. Earlier development runs are excluded.

| Final check | Runs | Observation |
|---|---:|---|
| Bulk, one evening | 1,024 | Four strategies twice per seed. All finished as expected. |
| Bulk, full week | 1,024 | All repeated digests matched. The two supported households differed in every seed. Five seeds saw a resident work a substitute shift in at least one route. |
| Release, week without shifts | 512 | All four strategies finished in every seed. |
| Bulk, passive town over seven days | 128 | Complete chronicles and 35,171 choices verified by full replay. |
| Release, additional input sequences | 768 attempted | 576 completed. All 128 seeds supported rent, timely delivery, correction alone and changing from a loaf to sponsorship. An immediate paid hour was available in 62. Immediate listening followed by telling a different person was available in two. The other 192 probes stopped at an unavailable row. |

The 3,264 completed logs passed `trace complete` with 7,999,977 events. The first actionable menu appeared at arrival. Script success says nothing about whether a new player would notice a route. Day-one supplies deliberately make two routes easy.

**Seed 127, passive run.** At 17:11 Gavin Sarnley kills a boar. At 17:21 the backer hears only that he killed an animal. The question and first-hand answer now precede settlement. To follow the chain, run `target/bulk/trace.exe why target/town-check/data/seed-127.log "#3113"`. At 19:40 Orlin still avoids the farm because of a separate report of an attack on Gavin. A payment does not automatically settle that fear.

**Seed 1, playable opening.** The signed count reaches Kana at 12:05. The review links the earlier avoidance and new evidence, then removes the farm notice. Changing the agreement after forwarding the count tests a different choice from accepting the first bed.

In the 128 passive logs the exact text pattern for a kill with an unidentified human victim fell from 75 lines across eight seeds to zero. Several lines can describe one incident. The new logs include 1,421 tale tellings, 522 with an earlier speaker named, and 34 reviews of open restrictions. Twenty-eight reviews freed a route. The remaining six retained another reason. Town settlement records rose from 23 to 24.
