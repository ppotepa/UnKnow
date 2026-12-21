# S3 closing inputs for §12.8 (code reading, SHA_ref 39e1cff, read-only)

Paths are under `crates/` in `E:\Git\uknown-lingua`. Marks: ORD = ordinary game; FLAG = only under a flag/profile; API = only by direct API/test; MOCK; DATA = declared in data only. Tooling: CodeGraph CLI (`callers`) plus targeted reads; MCP `explore` used for the speech path.

## 1. Map of active paths

### 1a. Player to world: typed line -> reader -> MCL -> town answer -> deed/queue -> ledger
| Hop | Mark | Call-site proof |
|---|---|---|
| Typed char -> `send_line` | ORD | `app-game/src/side/say.rs:360-367` (Enter -> `send_line`) |
| `send_line` -> `Life::say` | ORD | `app-game/src/side/say.rs:508` (`self.life.say(utter,&mut cx)`) |
| `Life::say` -> `say_inner` -> `Chat::say_with` | ORD | `town/src/lib.rs:480,487,499` |
| `Chat::say_with` -> `route` (hearing, listeners) | ORD | `town/src/speech.rs:1649-1655` |
| Reader (`Engine.analyze`, world reader "Do you mean X?") | ORD | `lingua/src/english/worldread.rs:95-105` (graph guess), used by the speech path above |
| MCL analysis -> `reply::respond` -> `respond_to` | ORD (organic speech is in `full`) | `town/src/reply.rs:941-945`; `full` profile `town/src/profile.rs:64` |
| Reply holds a `Deed` (Sell/Gift/Lend/Promise...) | ORD | `town/src/reply.rs:2633,2747,2749` |
| Deed applied when the reply is spoken | ORD | `town/src/speech.rs:3091` (`Deed::Sell`), `:4052` (`apply` -> `sell_from_place`) |
| `sell_from_place` -> `Ledger::pay` | ORD | `town/src/reply.rs:864,883`; `town/src/ledger.rs:286` |
| Listeners keep what they heard in memory | ORD | `town/src/lib.rs:500-502` -> `town/src/hear.rs:519` |
| Meat gift: queued order, settled by the game | ORD | `town/src/lib.rs:585`; `app-game/src/board.rs:106` (`settle_meat_gift`) |
| Typed line -> leader Picture | **none** | no call from any chat code reaches `Picture::take` (`overmind/src/picture.rs:158`); see 1b |
| Same chain with headless | API/FLAG | headless callers `app-headless/src/chatlab/session.rs:886`, `chat_script.rs:226`, `dialogs/play.rs:486,564`, `probe.rs:164` (harness, not the player's game) |

The game's speech default is `full` (`app-game/src/main.rs:315`), so the player loop above is the ordinary path. Measured effect is in the A3 and campaign records; this table is only about reachability.

### 1b. Overmind chain: stores -> Picture -> leader -> board -> residents -> ledger
| Hop | Mark | Call-site proof |
|---|---|---|
| Chain exists | FLAG `--leader` (profile `full` sets neurotic) | `app-game/src/main.rs:543-547` -> `app-game/src/tasks.rs:48-49`; `town/src/profile.rs:57,64`; headless `app-headless/src/main.rs:401-402`, callers `stage.rs:296,320`. Profiles `dev`, `dev-leader`-less sets give none (`profile.rs:73-74`) |
| `Chain::reports` (idle/hungry share, Food/Economy) -> `Leadership::report` -> `Leader::hear` -> `Picture::take` | FLAG (leader on) | `town/src/chain.rs:172-221`; `town/src/leader.rs:44`; `overmind/src/leader.rs:199`; `overmind/src/picture.rs:158` |
| Stores -> notice -> `board_reports` -> `read_board` | FLAG (leader on) | `town/src/board.rs:439` (Stores notice from `Sim::stores`); `town/src/picture.rs:97-126` (only `Source::Town`; `_ => {}` at :110 drops Talk and resident posts) |
| Chat / Talk / resident post -> Picture | **no edge** | same lines; confirmed by lab pair, no difference on 3/3 seeds (`results/A5-summary.md`, `design/LEADER-EDGE.md`) |
| Trust, Wellbeing measures | DATA (no producer) | `overmind/src/picture.rs:174-188`; no writer in `chain.rs` or `town/picture.rs` |
| Picture -> leader tasks on the board | FLAG | `overmind/src/leader.rs`; observed OV-path pos 3/3 (`results/OV-path-summary.md`) |
| Take-up by `Chain::answer` (character traits plus hunger) | FLAG | `town/src/chain.rs:150`; NOT by the NPC mind heads |
| `run_errands` -> `Living::transfer_goods` | FLAG | `town/src/chain.rs:287-329`, call at :313; observed errands carry `goods: None`, stores unchanged (OV-path table) |
| Game shows tasks to the player | FLAG (leader on) | `app-game/src/tasks.rs:64-133` |
| Mind heads (`--will net`) | FLAG (`full` sets net) | `town/src/minds.rs:545` (`weigh_in`), `:728`; `town/src/motive.rs:1439`; changes decisions on 3/3 seeds (A5 pairs) |
| Trained weights `--weights` | FLAG, headless only, off in every profile | `app-headless/src/run_setup.rs:16-21`; absent from app-game |
| `overmind::council::Council` | FLAG `--council N`, headless only | `app-headless/src/main.rs:664`; `leader_run.rs:80,124`; `save.rs:146` (changes only the tax) |

### 1c. Dead or test-only (no call from an app main)
- `TownCouncil` (`town/src/council.rs`): only its own test `run` (`:77`); header comment calls it "off" (`council.rs:3-4`).
- `Minds::speak_score` (`town/src/minds.rs:683`): 0 callers. Also `decide_intents`, `point_speech`, `SnapPolicy` (callers only in tests; verified by CodeGraph callers in the earlier pass, `CONTEXT.md`).
- Trust and Wellbeing report kinds: declared, never produced (1b).
- Observer-only (run but change nothing): `--state`/`StateWatch`, `collective`, reward logs, `context::decide` fingerprint (`town/src/reply.rs:946`, "the decision does not read it yet").
- Stale comments claiming the chain is off in game/headless: `town/src/chain.rs:7-9`, `app-game/src/tasks.rs:4-9`, `town/src/leader.rs:3-4`, `town/src/council.rs:3-4` (the call sites above contradict them).

## 2. Reproduction of the leader-edge defect (run; two seeds)
Choice by consequence: a player can tell residents the town has no bread and no part of the governing chain can ever react, though the world-to-leader channel is live. Two things must be shown: (a) a typed line changes nothing at the leader; (b) a store does (positive control). `/chainwatch` and `/inject` are **copy-patch** commands (`copies/S3-001-inject-chainwatch.patch`, S3 bulk build; digest-equal to the release on `sessions/digest-eq.chat`). The release binary has no leader view in the chat lab, so (a) is observable only on the copy; on the release the same scripts (with the `/chainwatch` lines removed) were run and exit 0, but print replies only (`runs/CLOSE/rel-OB-s*.out`).
Env for every command: `TEMP=TMP=F:/Build/uknown-lingua/audit-v2/tmp/S3`; engine `B=F:/Build/uknown-lingua/audit-v2/S3/target-bulk/bulk/uknown-headless.exe`; cwd `lanes/S3`. Provenance: reproduced, 2 of 2 seeds.
```
$B chat --script sessions/rigs/seed1/OB-message-a.chat   # no typed line      -> exit 0
$B chat --script sessions/rigs/seed1/OB-message-b.chat   # "There is no bread in the town. Tell the leader." -> exit 0
$B chat --script sessions/ov/OV-path-pos-s1.chat         # /inject lower 9999 -> exit 0
$B chat --script sessions/ov/OV-path-neg-s1.chat         # store untouched    -> exit 0
```
(Same four with `seed2`, `OV-path-*-s2.chat`; all eight exit 0.) Transcripts: `runs/CLOSE/copy-OB-s{1,2}-{a,b}.out`, `OV-{pos,neg}-s{1,2}.out`.

Actual first output lines (first lines are the echoed script; the result lines follow):
- OB s1 a and b, last `/chainwatch` (day 63), identical in both: `believed food Some(Belief { value: 100, confidence: 35, evidence: Told, age: 3 })`, `picture reports 4`, `last LEADER day:63 holder:16 kind:neurotic tasks:1 open:0 taken:1 done:0 stores:10 tax:0 carried:0`. Diff of all `(info)` lines a vs b: 0 lines; the only difference is the echoed typed line (`> There is no bread in the town. Tell the leader.`). Seed 2: 0 differing `(info)` lines; `last LEADER day:63 holder:0 ... tasks:1 ... stores:19`. The leader believes Food 100 after being told there is no bread.
- OV-pos s1, first lines `> /inject lower 9999` / `(info) stores now 0`, then `believed food Some(Belief { value: 0, confidence: 65, evidence: Told, age: 0 })` and `task Task { id: 1, cause: Cause { measure: Food, believed: 0, confidence: 65, reported_on: 61 }, author: PersonId(16), receiver: Anyone, deed: Bring, ...`. Seed 2: same with `value: 0` and `author: PersonId(0)`.
- OV-neg s1 and s2: `believed food Some(Belief { value: 100, confidence: 55, evidence: Told, age: 1 })` and no Food task (its tasks are the Safety "Guard" ones noted earlier).
Pass criterion for the defect: (a) identical leader lines with/without the line (met 2/2) and (b) Food task only with the lowered store (met 2/2). Not shown: that no *other* route exists; that is the code reading in 1b.

Corrections made while running: the earlier text said `$B chat --script sessions/ov/...` for the typed-line pair and cited a transcript name that does not exist; the typed-line pair is `sessions/rigs/seed{1,2}/OB-message-{a,b}.chat`. The earlier line "ref release alone ... shows a differing state hash" is dropped as evidence.

## 3. Shared-mechanism change
**Where:** `town/src/picture.rs`, `board_reports` (`:97-119`) beside `Chain::reports` (`town/src/chain.rs:172-221`). **In words:** let a told shortage (a Talk notice or resident post whose concept is a ware, evidence `Told`) become the same report `Chain::reports` makes, at a lower weight than a store reading, instead of falling into `_ => {}` (`:110`). No new Picture kind; Trust and Wellbeing could later use the same arm.

**Unblocks:** the gate situations "typed line to collective decision" (0 of 2, `results/A5-summary.md` rows B and D; `design/LEADER-EDGE.md`). It does not repair the language families (W10b-d, W12b, T04, T10-12; A3 FAIL data-gap 40 of 63 FAIL, `lanes/S4/results/S3-adjudicated.jsonl`).
**Risk:** hashes of every `full` run in which residents hear a shortage line change; golden re-record by the coordinator once (`UPDATE_GOLDEN=1`). Determinism: pure function of the line and seed, iterate by id, no floats. Lies are gated by the evidence level, not by the fact.
**Closing test:** pair above (OB-message a/b, 3 seeds): assert Food believed is lower and a Food task appears within one leader morning; control: a non-shortage line leaves the Picture equal; negative control OV-path-neg keeps 0 Food tasks.

## 4. Second candidate defect: the amount of a told theft is lost (S1's finding)
Source: `lanes/S1/RED-TESTS.md` §4 (S1 ran the red test; S3 read the code only, not run).
- Chain: `town/src/answers/news.rs:122-123` `item_concept`: `Stuff::Coins(_) => Concept::Coin` matches the number away; `:216` and `:225` pass only `bare(item_concept(..)?)`; `:138-140` `bare` builds `Np::Bare(concept)`. The amount exists in the data (`Stuff::Coins(u16)`, `lingua/src/mcl/gist.rs:426`).
- Expected `... stole 3 coins from you yesterday.` (`news.rs:679-682`); actual `... stole coins from you yesterday.`
- Smallest repair, in words: no new field is needed. `Say` already carries a quantity (`lingua/src/english/say.rs:115,229,235`: `qty`, `qty_if`) and renders it for a bare kind (`:30`, `:376-397`). Add a sibling of `item_concept` that returns `Some(n)` for `Stuff::Coins(n)` and call `.qty_if(..)` on the built `Say` at `news.rs:216` and `:225` (and the need path `:292` if a sum is ever held). Then re-pin the `pin_said` corpus lines 62 and 69, which pin the defective "coins" wording (`lanes/S1/RED-TESTS.md`).
- Red tests it explains: news `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told` (line 680) and the amount part of `pin_said`; it does not explain the other red tests (they lag decision 296 per S1, "better" verdicts).
- Consequence vs the leader edge: it is wrong in one reported sentence; the leader edge removes a whole player-to-world channel. Hence the leader edge is chosen as the most serious, the coin amount as the cheapest real defect to repair (one function, one re-pin).

## 5. Three priorities (risk first, then families unblocked)
1. **Coin amount** (`news.rs:122-123,216,225` + re-pin): one function, 1 red test plus the pin_said amount; evidence `lanes/S1/RED-TESTS.md`.
2. **Leader edge** (`town/src/picture.rs:110` arm): one hash re-record, unblocks the 2 gate situations; evidence `runs/CLOSE/copy-OB-s*.out`, `results/A5-summary.md`.
3. **Errand goods, hypothesis, not tested.** Reading: an errand carries goods only when `Chain::lacks[m]` is set, and `lacks` is set only inside `Chain::reports` from the idle-for-lack / hungry-share report (`chain.rs:189,199`); the store-notice path (`town/src/picture.rs`) never sets it, so a Food task made from a store gets `goods: None` (`chain.rs:294`) and lands without moving goods (`:309-311`). Consistent with, not proof of: ordinary release run `--profile full --seed {1,2} --days 30` shows `carried:0` on all 30 LEADER lines with 7 and 8 of 9 tasks done (`runs/CLOSE/ref-full-s{1,2}.out`). Cheapest decisive test (not run, it needs a new test in the copy): one unit test in `town/src/chain.rs` that builds a Chain, feeds `reports` a Food measure from a store notice only, takes the task and asserts `errands[0].goods.is_some()`; it should fail at 39e1cff. If it fails, the repair is to set `lacks` on the board path; if it passes, the hypothesis is wrong and `carried:0` has another cause (`may_spare`, `living.rs:545`).
