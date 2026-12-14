# Demo, stage 3: a notice board, and something to solve

Stages 1 and 2 ([demo-stage1.md](demo-stage1.md), [demo-stage2.md](demo-stage2.md)) gave a town, talk, trade and things to carry. This stage gives the town a trouble of its own, a board that tells of it, a way to deal with it outside the town, and consequences that depend on who knows. The rules for all packets in the stage 1 file apply unchanged, with these build folders: `target-H`, `target-N`.

**Cost target:** at most 8 coordinator turns; measured at the commit.

## Packet N, the trouble and the wild: `crates/sim`, `crates/genesis`, `crates/world/src/lib.rs`

- **A trouble is part of the town's state, not a script.** For now there is one kind, drawn from the seed in where and how bad: a boar that ruins the fields. While it lasts, the fields see an incident most days, the town's stores shrink a little each day and its strain rises. Give `Sim` a small, exact interface for it, for example `trouble() -> Option<Trouble>` (kind, where the beast lairs, since which day), `end_trouble()`, `stores() -> u16`, `add_stores(n)`. Low stores raise strain, full stores ease it; an ended trouble lets strain fall over the following days.
- **The wild can be walked.** The forest ring around a small town has paths and clearings: at least 40 walkable tiles outside the built area, connected to the town, with a lair for the boar at a seeded spot at least 12 tiles from the square. `World` records the lair and the tiles of the wild so the game can place beasts.
- Tests over seeds 1 to 20: the trouble exists at the start; strain with the trouble is higher after seven days than without it; ending it lowers strain within three days; stores move as described; the lair is reachable on foot from the square. Keep the existing tests green and report any bound you move. Two headless runs give the same hash.

## Packet H, the board, the hunt and who knows: `crates/overmind`, `crates/app-game`, `crates/phrase`, `crates/world/src/social.rs` and `items.rs`

- **The notice board** stands on the square and is a target: Z reads it. It holds N entries (`--board N`, 6 by default, up to 12), rewritten every morning from what is true in the simulation: the trouble, yesterday's incidents and quarrels, what the town's talk holds strongest, prices that moved, and plain matters of the day when little happened. It is never empty and never invents. Reading an entry puts its claim in the player's mind, so it becomes a topic. People read it too in the morning; some do not, and some do not believe it.
- **Beasts in the wild:** a boar at the lair (dangerous, runs or wounds, gives meat and a hide) and a few squirrels (easy, give little). They are targets with one offer, Strike. One strike is one resolution from Body, the weapon in hand and the armour worn, with chance from the seed; no fight system. The player's health can fall, and a tonic or food restores it.
- **Ending the trouble** is a deed (add the deed kinds and claims you need in `social.rs`, with their words in `phrase`). Whoever sees the player come back with the boar is a witness through `know::Minds::witness`; nobody sees what happens deep in the wood.
- **What the player does with it decides who gains:** meat given to the common store raises the town's stores and eases strain; meat given or sold to one household warms that household. Saying "I killed the boar" is a Tell like any other, and it can be a lie.
- **Add operations only if needed;** the set stays at 16 or fewer.
- **Fix from stage 2:** haggling should succeed with a stranger sometimes, more often with skill.
- **Tests, each a scripted play without a window:**
  1. At the start the board names the boar and the town's strain is raised.
  2. The boar killed and carried in past two onlookers: within a game day at least five people hold the deed, strain falls, and next morning's board tells of it.
  3. The same without onlookers: only people who were told hold it.
  4. The player claims the kill when the boar still lives or someone saw otherwise: the lie is found out and trust in the player falls.
  5. Meat to the store against meat to one household: different people warm to the player.
  6. The same keys give the same state hash twice.
- Look at your own screenshots: the board, the wood with a beast marked, a strike, the board the morning after.
