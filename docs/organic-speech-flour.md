# Missing Flour: paired branches

Packet F3 (wave O05) of [organic-speech-implementation.md](organic-speech-implementation.md). It checks the Missing Flour slice by numbers and traces: `scripts/os-flour.ps1` runs the fixture in paired branches, writes the artefacts to `D:\Temp\os-f3\runs` (outside the repository) and rewrites the table below. Prose here is by hand; rerun the script to refresh the table only.

## What ran

- Build: `cargo build --release -p app-headless -p app-trace --locked` from the repository root with `CARGO_TARGET_DIR=D:\Temp\os-f3`. Commit `e60abf4` plus uncommitted work of other workers in the tree at the run time (see the first line of the table).
- Fixture: `--fixture flour-no-player` (the keeper's need, no visitor), `--speech organic --living on`, two days. A, A2 and C use the fixture's default seed (`town::fixtures::SEED`, 1). The paired branches pass `--seed` 201 to 204; the seed changes the state hash and the speech log, while the timeline (first ask, first hand-over, first trade) is the same for every seed.
- Paired branches (packet R2): B is `--fixture flour-far-no-player` (farmer out of earshot), A is `--fixture flour-no-player`, both `--will rules`, paired by seed.
- Tree: the table comes from a run on a tree with 137 changed paths, other workers' work included. The A row differs from the first F3 run (32 emissions then, 58 now; the speech wording changed), so compare rows within one table only.
- Wording: the script matches "Will/Can/Could/Would you bring me" for asks, "cost N coins" for prices and "Here you are." for hand-overs. The item word now varies by speaker (`flour` from the farmer, `wheat` from the stranger), so trades are counted in the journal, not by the words.

## Branches

- **A (farmer in earshot, `--will rules`).** The keeper asks the farmer for flour, the farmer names a price of 6 coins, the keeper accepts, and the farmer hands over, all within 180 seconds of the first ask. The journal books the sale at the same minute (`OP TRADE fas bedre flour qty:2 price:6`, day 61 12:04). A second sale follows on the next day at 10:56, again from the farmer. Causal trace, seed 1 (speech-log clock, seconds after the first ask):
  - +0 keeper to farmer: "Will you bring me some flour?"
  - +60 farmer: "The two measures of flour cost 6 coins."
  - +120 keeper: "Yes, gladly."
  - +180 farmer: "Here you are."

  **Outcome: asked, priced, accepted, handed over, and booked in the journal, in every seed 201 to 204.** The journal is no longer empty in fixture mode: it carries the sales (seller, buyer, quantity, price), so the transfer is recorded, not only said.
- **B (farmer out of earshot, `--fixture flour-far-no-player`).** The fixture now exists (packet R2), so B runs for seeds 201 to 204. The keeper's first ask goes to the stranger (p2), who sells: 8 coins for two measures, handed over 180 seconds after the first ask in all four seeds. The journal books the sale (`OP TRADE yora bedre flour qty:2 price:8`, day 61 12:04) and a second sale the next day at 12:01 (one measure, 4 coins), again from the stranger. The farmer never sells in B. Causal trace, seed 201:
  - +0 keeper to stranger: "Will you bring me some wheat?"
  - +60 stranger: "The two measures of wheat cost 8 coins."
  - +180 stranger: "Here you are."

  Asks: 3, 2, 2, 3 in A and 4, 4, 4, 3 in B (means 2.5 and 3.75). B asks more and the asks reach the stranger first. Whether the farmer's absence causes the extra asks is not tested: one fixture, four seeds, and the seed changes the hash but not the timeline.
- **C (`--will rules` against `--will net`).** Differs from A (state and speech log). The net now takes effect in the fixture (packet F7), so C is a measured difference, not a null: the farmer still hands over at 180 seconds, with 54 emission lines against 58. One seed, one fixture: no claim about the net's quality.
- **D (determinism, T35).** A and A2 give the same speech log (SHA-256 prefix equal), the same state hash and the same `trace speech` result. Checked for this build only.
- **E (resource integrity).** The ledger line lists production (+), consumption (−) and balance (=): grain +26 −10 =16, flour +13 −6 =7; coins 115 of 115 declared. The ledger reconciles. The opening stock is not printed; the balance minus flows gives 0 for grain and flour, which only shows that the ledger accounts for everything it holds, and does not say whether the farmer's own flour is inside it. The journal's flour sales come to 12 coins in A (6 + 6) and 12 coins in B (8 + 4); the ledger's coin total is not split by sale, so the two are not matched line by line. Totals only, as the packet allows.

## What was not checked

- The with-player variant of B (`--fixture flour`), a probe session, and any seed beyond 201 to 204 (A, A2 and C use the fixture's seed 1).
- The F5 loop ("Pardon?" repeated hourly, seen in the F1 run): it does not appear in these runs (no "Pardon" line in run A), but the runs are two days long.
- `perceive` and `PROF` lines on the headless stdout come from uncommitted code; they are kept in each `stdout.txt` and do not affect the summary.

## Commands

```powershell
# from the repository root; builds into D:\Temp\os-f3 and writes runs and this table
.\scripts\os-flour.ps1

# one branch by hand (the speech log and journal must be new files)
D:\Temp\os-f3\release\uknown-headless.exe --fixture flour-no-player --speech organic --living on --will rules --days 2 --speech-log D:\Temp\os-f3\runs\A\speech.txt --log D:\Temp\os-f3\runs\A\journal.log --speech-metrics
D:\Temp\os-f3\release\trace.exe speech D:\Temp\os-f3\runs\A\speech.txt

# the causal lines for the keeper (p0) and the farmer (p1)
Select-String -Path D:\Temp\os-f3\runs\A\speech.txt -Pattern 'speaker=p[01] ' | Select-Object -First 12
```

## Table

<!-- os-flour:begin -->

Run 2026-12-14 23:02 UTC at commit e60abf4 with 137 changed paths in the tree; build ok after 0 retries. Common prefix: `--fixture flour-no-player --speech organic --living on` (A, A2, C, default seed); then `--days 2 --speech-log <run>/speech.txt --log <run>/journal.log --speech-metrics`.

| Branch | Command (after the common prefix) | Exit | `trace speech` | Emissions | Heard | Keeper asks | Prices (any seller) | Keeper accepts | Hand-overs (any seller) | Handover s after first ask | Refusals (town-wide) | Causal lines | Journal lines | Grain (ledger) | Flour (ledger) | Coins | Reconcile | State hash | Speech log SHA-256 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | `--will rules` | 0 | speech-check ok emissions=58 deliveries=105 (exit 0) | 58 | 105 | 2 | 2 | 4 | 2 | 180 | 3 | 28 | 207 | +26 -10 =16 | +13 -6 =7 | 115 of 115 declared | ok | `c7c26ae5c8adb184` | `A3513B94BDA9` |
| A2 | `--will rules` | 0 | speech-check ok emissions=58 deliveries=105 (exit 0) | 58 | 105 | 2 | 2 | 4 | 2 | 180 | 3 | 28 | 207 | +26 -10 =16 | +13 -6 =7 | 115 of 115 declared | ok | `c7c26ae5c8adb184` | `A3513B94BDA9` |
| C | `--will net` | 0 | speech-check ok emissions=54 deliveries=89 (exit 0) | 54 | 89 | 3 | 2 | 2 | 2 | 180 | 2 | 24 | 206 | +26 -10 =16 | +13 -6 =7 | 115 of 115 declared | ok | `a6e9d0e0cd3a8d24` | `B4713FFB653E` |

Paired branches, seeds 201 to 204, `--will rules`: A is `--fixture flour-no-player --seed S`, B is `--fixture flour-far-no-player --seed S`. Asks are the keeper (p0) lines that begin "Will/Can/Could/Would you bring me"; a trade is a journal line `OP TRADE seller buyer flour`; the handover is the first "Here you are." by anyone but the keeper.

| Seed | Branch | Keeper asks (asked to) | Flour trades (journal) | First trade (journal clock) | Handover s after first ask | Handover from | State hash | Speech log SHA-256 |
|---|---|---|---|---|---|---|---|---|
| 201 | A | 3 (p1,p1,p4) | 2 | d61 12:04 fas to bedre, qty 2, price 6 | 180 | p1 | `53eed205654f1709` | `4A97A156A9A6` |
| 201 | B | 4 (p2,p4,p4,p4) | 2 | d61 12:04 yora to bedre, qty 2, price 8 | 180 | p2 | `f3c0f61055fce03f` | `004836945535` |
| 202 | A | 2 (p1,p4) | 2 | d61 12:04 fas to bedre, qty 2, price 6 | 180 | p1 | `4d24ec9e8e69f412` | `1568C36E80C8` |
| 202 | B | 4 (p2,p4,p4,p4) | 2 | d61 12:04 yora to bedre, qty 2, price 8 | 180 | p2 | `4ddb904e2bd1fdc5` | `B9D732B7D350` |
| 203 | A | 2 (p1,p4) | 2 | d61 12:04 fas to bedre, qty 2, price 6 | 180 | p1 | `eb3f1e8db7c36f38` | `FC8F5C24BAD2` |
| 203 | B | 4 (p2,p4,p2,p4) | 2 | d61 12:04 yora to bedre, qty 2, price 8 | 180 | p2 | `b32d80e833c8d549` | `2B5FE77B0FDE` |
| 204 | A | 3 (p1,p1,p4) | 2 | d61 12:04 fas to bedre, qty 2, price 6 | 180 | p1 | `ef3af2873fb7b532` | `CC893A3C6200` |
| 204 | B | 3 (p2,p4,p4) | 2 | d61 12:04 yora to bedre, qty 2, price 8 | 180 | p2 | `768f1f4683f77706` | `D90EBB417D72` |

Determinism (T35): A and A2 speech logs and state hashes are **identical** (A A3513B94BDA9, A2 A3513B94BDA9; state c7c26ae5c8adb184 and c7c26ae5c8adb184).
Will (C): the state and speech of C equal A: **no**.
Resource integrity (E): implied start before the run (ledger balance minus flows): grain 0, flour 0; coins 115 of 115 declared.

<!-- os-flour:end -->

