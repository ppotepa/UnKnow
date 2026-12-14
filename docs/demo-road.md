# Demo: The Road to Somewhere

The first playable scenario of the living world (packets S3 and a first slice of R1 in [living-world-implementation.md](living-world-implementation.md)). A town in the west, a hamlet in the east, and a band of dense forest between them. Some residents live on one side and work on the other.

## Run it

    uknown-headless --scenario road --days 30 --seed N

`--scenario road` turns `--living on` on by itself. `--scenario town` (the default) gives the ordinary town, and its world hashes are pinned for seeds 1 to 32 by a genesis test. The map is 96 by 96, or the `--size` given when it is 80 or more. The population is `--people`, held between 16 and 32 (the default 30 is kept).

## What is authored (`crates/genesis/src/road.rs`)

- **Geography.** The town fills the west two thirds: a market square with a well and stalls, three or more streets, a tavern, a store, a shrine, two workshops, homes and two fenced farms. The hamlet lies in the east: 3 or 4 homes (never fewer than 2) and one fenced farm. Between them runs a band of mature trees (`Tile::Tree`) 5 to 8 tiles thick from the north edge to the south edge, with no break except one trail two tiles wide along the top edge or the bottom edge of the map (the seed picks which). A narrow trail of dirt leads down each side of the band to that gap. Scattered trees fill the land outside the open ground.
- **People.** Households are built by the ordinary genesis code, sorted so that the largest households come last, and the last 3 or 4 households live in the hamlet. Jobs are the ordinary ones (stallkeeper, host, keeper, warden, smith, carpenter, farmer, and later hands). Because the town has a shrine and farms, it always has a warden and farmers. If fewer than 4 people live on one side and work on the other, hamlet residents who work at the hamlet's own farm are moved to a town job; nobody else is changed.
- **Things.** `town/src/living.rs` seeds them as in any town: spades for farmers, an axe for the warden (else a farmer), hammers and saws, food and a stove at the tavern, and a notebook left on a tavern table by one of its regulars. `road.rs` itself authors none of these.

## What is not authored

No road, no project, no outcome. The generator lays no path through the forest and keeps no record of a plan. Whether residents propose, staff and build a road is decided at run time by `town/src/project.rs`, which measures the need from the walks between home and work.

## The measured detour

From the first hamlet home to the market square, over seeds 1 to 16 (on foot, four directions):

| seeds | walk | straight | ratio |
|---|---|---|---|
| 1 to 16 | 112 to 129 steps | 30 to 37 steps | 3.2 to 4.0 |

A test requires at least 3 times the straight distance for every seed 1 to 16. With the trail shut, there is no way across at all, so the world keeps one long gap and stays playable: every home and every workplace is reachable. People who cross the band take a walk of about 110 to 130 steps each way. Commuters across the band number 7 to 17 per seed; 9 to 15 people live in the hamlet.

## Sweep: seeds 1 to 16, 30 days, `--living on`, `--will rules` (the default)

Run with the release build of `uknown-headless`. `plan` is the number of tiles the project would clear (one per tree it would cross). `done` is how many were made road. In every seed `reconcile` printed `ok`.

| seed | projects proposed | final states | done/plan |
|---|---|---|---|
| 1 | 2 | Abandoned(NoSupport); Abandoned(StalledTooLong) | 0/6; 0/6 |
| 2 | 2 | Abandoned(StalledTooLong); Abandoned(NoSupport) | 0/6; 0/6 |
| 3 | 1 | Abandoned(NoSupport) | 0/8 |
| 4 | none | none | none |
| 5 | none | none | none |
| 6 | 1 | Abandoned(StalledTooLong) | 0/6 |
| 7 | 1 | Abandoned(NoSupport) | 0/6 |
| 8 | 1 | Abandoned(StalledTooLong) | 0/5 |
| 9 | 2 | Abandoned(StalledTooLong) both | 0/5; 0/5 |
| 10 | 1 | Abandoned(NoSupport) | 0/6 |
| 11 | none | none | none |
| 12 | 1 | Abandoned(NoSupport) | 0/5 |
| 13 | 1 | Abandoned(NoSupport) | 0/8 |
| 14 | 2 | Abandoned(StalledTooLong) both | 0/8; 0/8 |
| 15 | 2 | Abandoned(StalledTooLong); Abandoned(NoSupport) | 0/8; 0/8 |
| 16 | none | none | none |

**Result: no road was built in any of the 16 seeds.** A project was proposed in 12 seeds and none got past 0 tiles.

### What stopped them (read from day-by-day states of seeds 1, 2, 9 and 14, not from a tuning run)

- **No proposal (seeds 4, 5, 11, 16).** `THRESHOLD` is 100 and the score is detour times trips on the same pair of doors. One commuter has a detour of about 80 to 95, below 100. A proposal needs two people with the same home and the same workplace. Those seeds have none.
- **`NoSupport`.** Only residents who walk the route are asked for a pledge, and `weigh_pledge` gives 15 per walk (one a day), 20 for holding a tool, less half the hunger. Without a tool, the score is under `PLEDGE_AT` (30), so a commuter without a tool never pledges.
- **`StalledTooLong`.** Every plan starts at a mature tree, which only an axe can fell. The pledgers are farmers with spades, and the stall is `NoTool(Axe)`. The axe is held by the warden, who lives and works in the town, so never walks the route and is never asked. After a few days hunger (`HUNGRY_AT` 70 with strain) also stalls the work, and `STALL_LIMIT` (10 days) ends it.

Nothing in `project.rs` was changed or tuned. A different mix of people (for instance a warden who lives in the hamlet and works in the town) might let a project start, but such a choice would be a script and is not made here.

## Checks

`cargo test -p genesis -p world -p app-headless`, including the pinned town hashes, determinism, the band, the detour, at least 3 commuters, and reachability of every home and workplace.

## Paired controls

`uknown-headless --scenario road --days 30 --seed N --without LIST` removes resources at day 0 (LIST is comma separated: `axe`, `spade`, `food`, `wood`). It works only in a living run, is recorded in a save as `without=axe,spade` and restored on resume (older saves have no such line and load as before), and is carried by `--record-run` (a `TOWN-RUN-3` record). Each removal is a declared `Spoiled` ledger entry, so `reconcile` holds from the first moment. `food` removes loaves, stews and grain; `wood` removes the stored wood. Preregistered expectation: with a needed tool or food gone the project pauses (Stalled), is abandoned, and no tile is counted that was not laid.

Seeds 1 to 16, 30 days. Each cell lists the projects of the run in order as `final state tiles done/plan` (`Stalled` is `Abandoned(StalledTooLong)`, `NoSupp` is `Abandoned(NoSupport)`). `reconcile` was `ok` in all 80 runs.

| seed | unmodified | no axe | no spade | no food | no wood |
|---|---|---|---|---|---|
| 1 | Done 6/6 | Stalled 0/6; NoSupp 0/6; NoSupp 0/6 | Stalled 0/6; NoSupp 0/6; NoSupp 0/6 | Stalled 0/6; NoSupp 0/6; NoSupp 0/6 | Done 6/6 |
| 2 | Done 6/6 | Stalled 0/6 | Stalled 0/6 | Stalled 0/6 | Done 6/6 |
| 3 | Done 8/8 | Stalled 0/8 | Stalled 0/8 | Stalled 1/8 | Done 8/8 |
| 4 | Done 6/6 | Stalled 0/6 | Stalled 0/6 | Stalled 0/6 | Done 6/6 |
| 5 | Done 5/5 | Stalled 0/5 | Stalled 0/5 | Stalled 0/5 | Done 5/5 |
| 6 | Done 6/6 | Stalled 0/6 | Stalled 0/6 | Stalled 1/6 | Done 6/6 |
| 7 | Done 6/6 | Stalled 0/6 | Stalled 0/6 | Stalled 0/6 | Done 6/6 |
| 8 | Done 5/5 | Stalled 0/5; NoSupp 0/5 | Stalled 0/5; NoSupp 0/5 | Stalled 0/5; NoSupp 0/5 | Done 5/5 |
| 9 | Done 5/5 | Stalled 0/5; NoSupp 0/5 | Stalled 0/5; NoSupp 0/5 | Stalled 2/5; NoSupp 0/5 | Done 5/5 |
| 10 | Done 6/6 | Stalled 0/6; NoSupp 0/6 | Stalled 0/6; NoSupp 0/5 | Stalled 1/6; NoSupp 0/4 | Done 6/6 |
| 11 | Done 5/5 | Stalled 0/5; NoSupp 0/5 | Stalled 0/5; NoSupp 0/4 | Stalled 1/5; NoSupp 0/3 | Done 5/5 |
| 12 | Done 5/5 | Stalled 0/5 | Stalled 0/5 | Stalled 0/5 | Done 5/5 |
| 13 | Done 8/8 | Stalled 0/8; NoSupp 0/8 | Stalled 0/8; NoSupp 0/7 | Stalled 0/8; NoSupp 0/8 | Done 8/8 |
| 14 | Done 8/8 | Stalled 0/8; NoSupp 0/8 | Stalled 0/8; NoSupp 0/8 | Stalled 1/8; NoSupp 0/8 | Done 8/8 |
| 15 | Done 8/8 | Stalled 0/8; NoSupp 0/8 | Stalled 0/8; NoSupp 0/8 | Stalled 1/8; NoSupp 0/6 | Done 8/8 |
| 16 | Done 8/8 | Stalled 0/8; NoSupp 0/8 | Stalled 0/8; NoSupp 0/7 | Stalled 3/8; NoSupp 0/5 | Done 8/8 |

Seeds with a Done road: unmodified 16 of 16, no axe 0, no spade 0, no food 0, no wood 16 of 16.

Why each case ends as it does:

- **No axe and no spade.** The plan starts at a mature tree that only an axe fells, and every road tile is laid with a spade. With either tool gone the first tile stalls on `NoTool`, nobody owns another one (nothing makes tools in this world), the stall lasts `STALL_LIMIT` days and the project is abandoned with 0 tiles; the later proposals found no supporters. The count of tiles stays 0, so no phantom completion.
- **No food.** The work starts, a few tiles are laid in seeds 3, 6, 9, 10, 11, 14, 15 and 16 (at most 3), then hunger passes the working limit and the project stalls and is abandoned. The tavern's grain is gone too, so nobody can make a meal and the harvest only comes on its own days; the partial tiles are real, laid before hunger bit.
- **No wood.** This control does not block anything. No road step takes wood as an input; felling a tree gives wood (the road tiles that follow trees add it) and only the tavern woodpile and ovens use it. Every run still completes the road, as the unmodified one does, and reconcile holds. No other tool source exists, so no control completes a road by an alternative route; the only completing control is the one that removes something the road does not need.
