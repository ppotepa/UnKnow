# UI baseline, 2026-12-14

## Check, 2026-12-16 (packet 8G2)

`check.ps1` was run on main (b74d017) with a fresh build on D: and printed `same` for all 73 checks: the 21 digest rows and 52 pictures (26 at 960x540, 26 at 640x480). No picture differed, so none was taken again. The changes of 4G3 (the V fold key), 7G4 (shadows) and 7G8 (the Del key) were already in these folders from their own retakes; the check confirms the folders match the game as it is now. The audit of what the interface gives away was run on all 52 pictures; its result is in [docs/state/8G2.md](../state/8G2.md).

## New pictures, 2026-12-16 (packet 4G3)

The key strip under the world gained `V fold` (`unfold` when the side is folded), the key that folds the side (the chosen layout: 60 to 40 with a fold key, OD5's default). Seven pictures at each size show the strip and were taken again: street, town-evening and the five talk-distance shots (fade, far, mid, near, out). Only the strip changed (one more key cap; at 640x480 it now wraps to a second row, as the talk shots already did). The 21 digests did not change.

Pictures and digests of the game as it is before the interface is rebuilt (packet BASE of the interface plan, now in the git history; the present state of the interface is in [gameplay.md](../gameplay.md)). Later packets must give the same pictures and the same digests; `check.ps1` in this folder compares them.

## Correction, 2026-12-15

The pictures of 3G4 below were taken with `shot.ps1 -Game`, which now starts the game with organic speech; `check.ps1` takes its pictures with the flags of the baseline (`shot-old-flags.ps1` in its output), so 15 of them differed ("Talk" against "Chat", the hint line, the dock's first line) on unchanged code. They were replaced by the pictures `check.ps1` takes. Take new baseline pictures with `check.ps1` (its `-Out` folder), never with `shot.ps1 -Game`.

## New pictures, 2026-12-15 (packet 3G4)

The book gained a sixth tab, Gear, so every picture that shows the side moved; all 40 split pictures were taken again (`shot.ps1 -Game -Size 960x540` and `-Size 640x480`, seed 1). The 21 digests did not change. The pictures had also drifted before this packet (the one purse of 3S10 and the merged speech changes), which this new set takes in.

## New pictures, 2026-12-14 (packet CLEAN)

The old full-screen layout (`--layout whole`) is gone: every screen of the game is now drawn with the world and the side. The first pictures showed that layout and can never be taken again, so they were moved, unchanged, to `before/`, and `check.ps1` no longer compares them. The pictures it compares now are the same named shots with the split layout, at two frame sizes:

- `split-960x540/`: the default frame.
- `split-640x480/`: the smallest frame the layout is checked at.

Taken with `shot.ps1 -Game -Size 960x540` and `-Size 640x480`, seed 1. The book shots now open their page by its letter (`I`, `C`, `R`, `J`, `P`) instead of `Tab` and `Right`; every other shot keeps its keys. Each picture was taken twice into two folders on D: and the two runs gave the same hash for every picture.

The digests did not change: the same 21 rows give the same printed lines with the split layout, since the layout never changed the game's state. The walking row keeps its arrows: in the demo evening the register is open and takes them, as it did before.

The rest of this file describes the first baseline (pictures now in `before/`).

## How these were made

Build and pictures, seed 1, game frame 640x480, no scaling:

```
pwsh .claude\skills\ui-shot\shot.ps1 -Game -Out D:\Temp\ui-base-a
```

Every picture is `<name>.png`, taken with `uknown.exe --seed 1 --no-log --mute 1 [--demo evening] [--at A] [--keys K] --shot <file>`. The keys are those of the table, comma separated; `Down x8` means eight `Down` entries. Named shots live in `shot.ps1` (`$gameShots`). Run a new one with `-Name N -Keys K [-At A] [-Demo evening]`.

Digests, one run per row, through the release exe the script built:

```
uknown.exe --seed N --demo <mode> --scenario "<script>"
```

run with `Start-Process -Wait -WindowStyle Hidden -RedirectStandardOutput <file>` (it is a GUI-subsystem exe). The printed line is the table's last column. No script failed on any of the three seeds.

## Pictures

Each was taken twice into two different folders on D:; `Get-FileHash` gave the same hash for all 20.

| Name | Keys | What it shows | Size |
|---|---|---|---|
| game-street | (none) | Town square at the start, no demo. | 640x480 |
| game-book | Tab | Book, section Things. | 640x480 |
| game-book-self | Tab,Right | Book, section Self. | 640x480 |
| game-book-requests | Tab,Right,Right | Book, section Requests. | 640x480 |
| game-book-journal | Tab,Right x3 | Book, section Journal. | 640x480 |
| game-book-people | Tab,Right x4 | Book, section People. | 640x480 |
| game-board | --at board; Z,Z | Notice board. | 640x480 |
| game-shop | --at store; Z,Down,Z | Shop. | 640x480 |
| game-winter-register | --demo evening; (none) | Winter register at 12:00, first screen (check the stock count). | 640x480 |
| game-winter-ask | --demo evening; Down x4,Z | Register after asking a neighbour for a local story. | 640x480 |
| game-winter-pack | --demo evening; Down x5,Z | Pack screen opened from the register (Things). | 640x480 |
| game-winter-bell | --demo evening; Down x7,Z | Wait for the bell: the public bench at 20:00. | 640x480 |
| game-winter-dawn | --demo evening; Down x7,Z,Z | First light, day 2 07:00. | 640x480 |
| game-winter-end | --demo evening; Down x7,Z,Z,Z | The ending screen, The End. | 640x480 |
| game-town-evening | --demo evening; Down x8,Z | Go back to town: the street with the stranger marked by the ring. | 640x480 |
| game-ring-offers | --demo evening; Down x8,Z,Z | List of offers in the ring (Talk). | 640x480 |
| game-talk | --demo evening; Down x8,Z,Z,Z | One-to-one talk screen, first exchange, verbs Ask Tell Regard Press. | 640x480 |
| game-talk-ask | --demo evening; Down x8,Z x4 | Talk: ask about what. | 640x480 |
| game-talk-how | --demo evening; Down x8,Z x5 | Talk: ask how (plain, warm, firm, sly). | 640x480 |
| game-talk-reply | --demo evening; Down x8,Z x6 | Talk: the stranger has answered, exchange 2 of 6. | 640x480 |

Not reached: a group talk (the keys do not open one in the demo evening without a group conversation in progress; not tried further). The prototype shots (`-Proto`) are not part of this baseline.

## Digests

| Seed | Mode | Script | Printed line |
|---|---|---|---|
| 1 | evening | `choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Bench place:- worker:unknown hash:df1197edf48789a7` |
| 1 | evening | `choose:Bread,choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Bread place:5 worker:unknown hash:d8e2f79879b45ee8` |
| 1 | evening | `choose:Rent,choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Rent place:5 worker:unknown hash:791d0b0f77c5e111` |
| 1 | evening | `choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Sponsor place:7 worker:returned hash:eade6b8f910fd7f0` |
| 1 | evening | `choose:Promise,choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Missed place:- worker:unknown hash:ccb893bbff2d2397` |
| 1 | week | `choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Bench place:- worker:unknown hash:e6b6a1e549ba9f7a` |
| 1 | evening | `Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish` | `seed:1 phase:Finished outcome:Bench place:- worker:unknown hash:a588cbefeaaaee83` |
| 2 | evening | `choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Bench place:- worker:unknown hash:85859d15cee029b3` |
| 2 | evening | `choose:Bread,choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Bread place:7 worker:unknown hash:23761b1c91a1239f` |
| 2 | evening | `choose:Rent,choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Rent place:7 worker:unknown hash:eb522db81b3f2c43` |
| 2 | evening | `choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Sponsor place:8 worker:returned hash:a08601643a8359a0` |
| 2 | evening | `choose:Promise,choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Missed place:- worker:unknown hash:6ffa2e445ac08d47` |
| 2 | week | `choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Bench place:- worker:unknown hash:25d6695ad8d41619` |
| 2 | evening | `Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish` | `seed:2 phase:Finished outcome:Bench place:- worker:unknown hash:778940c989aaa793` |
| 127 | evening | `choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Bench place:- worker:unknown hash:b7cafaace2fca8d7` |
| 127 | evening | `choose:Bread,choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Bread place:5 worker:unknown hash:40b83512ebcb3a77` |
| 127 | evening | `choose:Rent,choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Rent place:7 worker:unknown hash:175d8d3838a3a512` |
| 127 | evening | `choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Sponsor place:7 worker:returned hash:c64aab38c8282683` |
| 127 | evening | `choose:Promise,choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Missed place:- worker:unknown hash:90fa9d0d44d5ed97` |
| 127 | week | `choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Bench place:- worker:unknown hash:db7f4a4943808c31` |
| 127 | evening | `Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish` | `seed:127 phase:Finished outcome:Bench place:- worker:unknown hash:31a14fd8bbd10a39` |

Every row was run twice (the recording run, then a `check.ps1` run) and the two printed lines were identical for all 21 rows. Machine-readable copy: `digests.csv`.

## Checking later

```
pwsh docs\ui-baseline\check.ps1 -Target D:\Temp\base-check-target -Out D:\Temp\base-check-out
```

It rebuilds into `-Target`, retakes all pictures at 960x540 and 640x480 (compared with `split-960x540/` and `split-640x480/`), reruns all 21 digest rows, and prints `same` or `DIFFERENT` for each; the exit code is 0 only if all are same. It refuses folders on C: or inside the repository. `-Record` rewrites `digests.csv` (only BASE should do that).

## After LIVE

Packet LIVE (2026-12-14) lets the town run while a talk is open, at one sixth of the walking pace (one desk second is ten game seconds), and the person addressed is held and waits (`town::wait`, `sim` hold). This changes what a play means only where a script opens a talk.

**Rows whose digest changed: none.** None of the 21 scripts of `digests.csv` opens a talk (they choose rows of the winter register, or walk while it holds the keys), so the world never ran at the talk's pace and nobody was held; the hold and the wait write nothing into any digest while nobody is held. Proof, three ways:

- `check.ps1 -Target C:\BuildTemp\live-check -Out C:\BuildTemp\live-check-out` printed `same` for all 21 digest rows. The only `DIFFERENT` lines were the four talk pictures at each frame size (`game-talk*.png`): the composer now shows the person's patience ("They are listening.") and the town moves while the keys are pressed.
- The test `converse::live_tests::every_baseline_row_that_never_talks_keeps_its_digest` plays every row of `digests.csv` and compares the printed line.
- `the_live_table_keeps_the_baseline_and_its_talks_give_their_digest_twice` checks that the first 21 rows of `digests-live.csv` equal `digests.csv`.

`digests-live.csv` adds three rows that talk, one per seed, with no row of the baseline to compare against: `choose:Walk,Z,Z,Z,Z,Z,Wait:600,X,X,Tab,choose:Wait,choose:Dawn,choose:Finish` (back to town, greet the one in reach, ask what is new, stand silent ten desk seconds, take leave, close, finish the evening). Its digest differs from what the same keys would have given before LIVE because talk time now advances the town: each frame of the talk moves the clock a sixth of a game second, the person addressed is held while the others go on, and their wait is part of the town's hash. Each was played twice with the same line.

Note (packet QA, part A): the talk pictures in both folders already show the state after LIVE (the patience sign, the town moving); check.ps1 printed "all rows same" against them, so they were not re-recorded again.

## Re-recorded after the QA fixes (2026-12-14)

Five small fixes changed the pictures, and only where each change is explained by a fix. Each old and new picture was looked at; the digests were all same.

1. The key strip wraps to two rows instead of dropping keys, and the offers list shows "Arrows" only with two or more rows.
2. Windows show "^ more" / "v more" when rows do not fit, and the board's author is shown as the player knows them.
3. The composer wraps its note and question and takes more height; the People page no longer words another person's liking or trust; a store card names its keeper only if seen or learnt.
4. Signs over heads seen in the first frames draw full size instead of as empty boxes.
5. The winter register shows a name only once learnt.

Replaced, 960x540: game-board, game-book-people, game-ring-offers, game-talk, game-talk-ask, game-talk-how, game-talk-reply, game-winter-pack.
Replaced, 640x480: game-board, game-book, game-book-self, game-book-requests, game-book-journal, game-book-people, game-ring-offers, game-street, game-talk, game-talk-ask, game-talk-how, game-talk-reply, game-town-evening, game-winter-pack.

No fix 5 or store-card difference showed in these pictures. No picture was left out.

## Re-recorded for the chat dock (2026-12-14, packet U1 of the organic speech plan)

Owner decision: the chat moves out of the side into a dock along the foot of the window (15 % of its height, the full width, `pane::layout::DOCKED`), and the line to type in is a box that appears only while typing (T opens it, Enter sends and closes it, Esc drops the draft). The world is now the upper 85 % and the side the same height beside it, so every picture changed.

Replaced: all 20 pictures in `split-960x540/` and all 20 in `split-640x480/`. Looked at, with the ui-review checklist, at both sizes: the street, the talk (its composer is laid over the foot of the side while a talk is open), the board and the trade window, the register and its ending (the register's tall panel is drawn over the dock at the smallest size, and the key strip stands at the foot of that area), the book pages. Nothing cut off, the dock legible, the world not covered, the box visible while typing.

**Digests: all 21 rows `same`** (`check.ps1`), and the golden hashes of the workspace tests are unchanged: the layout decides nothing the town does.

## New pictures, 2026-12-15 (packet 3G7)

The book has a seventh tab, Map (key M), so every picture's tab strip changed: the 40 pictures were taken again by `check.ps1` (`-Out`, then copied), and `game-game-map.png` was added at both sizes. The 21 digest rows did not change.

## Board pictures, 2026-12-15 (packet 4S1)

The board holds twelve notices instead of six, so `game-board.png` at both sizes shows all eight news notices of the start; the run header says `board:12`, which moved the digests' hashes only (`scripts/golden-diff.py`: the header line alone differs).

## Pictures, 2026-12-15 (packet 3G6)

A person in reach now offers "Give a loaf of bread" beside Talk, in the ring and on the card, so 36 pictures were taken again by `check.ps1`. The digests did not change.

## Pictures, 2026-12-15 (packet 7G1)

Ten palette entries changed so that every terrain pair passes the contrast test and water's ripples differ from grass in mono: 42 pictures were taken again (34 differ only in the embedded palette, 8 in pixels: the map and three winter scenes, both sizes). The digests did not change.

## Pictures, 2026-12-15 (packet 4G5)

The self page names each line in plain words (Condition, Trade, Feeling, Relations, Reputation, Position, Skill): `game-book-self.png` at both sizes taken again.

2026-12-15, 4G7: the talk, talk-ask, talk-how, talk-reply and shop pictures re-taken at both sizes: a named speaker's chat line now carries a 10-pixel portrait. Nothing else moved.

2026-12-15, 7G2: 52 pictures re-taken: the header names the part of the day beside the digits (48), and the dawn of the winter demo takes the light of its minute (winter-dawn, winter-end at both sizes).

2026-12-15, 5G4b and 7G3: 52 pictures re-taken: people, the card's picture and the chat's portraits are drawn with art's layered figure; winter-bell (20:00) shows the lift of lit windows.

2026-12-15, the figure's shadow and face: 52 pictures re-taken: the shadow under the feet darkens the ground it falls on; faces carry an expression.

2026-12-15, 4G6: game-board re-taken at both sizes: the board is its own screen of pinned papers.

2026-12-16, 7G4: 52 pictures re-taken: every world view by day now carries the shadows of buildings, trees, the well and stalls, one step darker ground, falling west in the morning and east in the evening (noon: short, to the north). The side panel also moved in some pictures from work merged since the last retake (winter-bell differs only there). Digests unchanged, 21 of 21.

## New pictures, 2026-12-16 (packet 7G8)

The board's key strip gained `Del` (give back a task taken from the leader), so the two board pictures (`game-board.png`, both sizes) were taken again with `check.ps1`. Every other picture and every digest row is the same.
