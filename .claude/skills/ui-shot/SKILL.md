---
name: ui-shot
description: Take pictures of the game's interface (or the ui-pane prototype) as PNG files and look at them. Use before and after any change to a screen or widget, and whenever asked what a screen looks like.
---

# ui-shot: see the interface

Use it before you change a screen or widget (the "before" picture), after the change (the "after"), and whenever someone asks what a screen looks like. Do not describe a screen from the code alone.

## Commands

Run from anywhere (PowerShell). Output goes to `D:\Temp\ui-shot`, build output to `D:\Temp\ui-shot-target`.

```
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Sheet          # all built-in game shots + sheet.png
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Shots book,board
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Name mine -Keys "I,Down" -At store
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Name mine -Demo evening -Keys "Z"   # the demo evening (or week)
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Shots street,talk -Size 640x480
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Game -Shots street -Layout D:\Temp\table.txt   # a layout table with world and side
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Proto -Sheet         # ui-pane: book, shop, board
pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1 -Proto -Size 960x540 -Palette 2
```

Built-in game shots: `street`, `book`, `book-self`, `book-requests`, `book-journal`, `book-people`, `board`, `shop`, and, in the demo evening, `winter-register`, `winter-ask`, `winter-pack`, `winter-bell`, `winter-dawn`, `winter-end`, `town-evening`, `ring-offers`, `talk`, `talk-ask`, `talk-how`, `talk-reply`. A shot may carry `demo` (`evening` or `week`); `-Demo` sets it for `-Name`. The baseline pictures (the split layout at 960x540 and 640x480) and the digests are in `docs/ui-baseline/`; its `check.ps1` compares against them. The pictures from before the side, with the old full-screen layout, are in `docs/ui-baseline/before/` and are not compared. With neither `-Game` nor `-Proto`, both run. `-Seed N` (default 1), `-Out`, `-Target` change the seed and the folders.

The script prints one line per picture: name, size, path. A failure prints `FAILED at step '...'` and exits non-zero.

## Then look

Read the PNG files with the Read tool (or `sheet.png` for an overview) and look at them. A path in the output is not a check. Say what you saw: layout, text, clipping, overlap, colours.

## Traps

- C: is full. Never build there; the script refuses a target on C: and any target inside the repository. Do not pass `-Target` on C:.
- Other agents may be editing the tree, so `-Game` can fail to compile. Then report the compiler text and stop. Do not fix their code. `-Proto` builds on its own and often still works.
- `-Proto` also shoots the mock-up of the new layout (`ui-mock`, states `walk`, `talk`, `board`) as `mock-walk`, `mock-talk`, `mock-board`, with the same `-Size` and `-Palette`. For another state, tab or layout table run `ui-mock.exe` from the target folder yourself: `--state`, `--tab`, `--layout FILE`, `--size WxH`, `--shot FILE`.
- The game is a GUI exe: run it through the script, not by hand in the shell (a plain call does not wait for it). A shot never opens a window.
- Game keys for `-Keys`, comma separated, as in `"I,Down"`: `W` `A` `S` `D` walk; the arrows (`Up`, `Down`, `Left`, `Right`) move the side's cursor, or the cursor of what is open (register, offers, talk, window); `E` acts, `Z` or `Enter` confirm, `X` or `Esc` back; `T` talks; `Tab` moves between the world and the side's parts; `C` `I` `P` `R` `J` open the book's pages (self, things, people, requests, journal); `H` hints. A key held for frames: `D:40`.
- In the demo evening the register is a menu: `Down` moves, `Z` chooses; "Go back to town" (eight `Down`, then `Z`) leaves the street, where `Z` opens the ring's offers and `Z` again the talk.
- `--at` takes board, store, tavern, home or lair.
- Game pictures are 960x540 when `-Size` is not given: the world and the side, the real frame, not scaled. `-Size WxH` changes the game's frame and the prototype's. `-Layout` takes `split` (the default) or a layout table file; the old full-screen layout is gone.

## Where pictures go

Pictures stay in `D:\Temp\ui-shot`. Copy any into `docs/` only when the task says so, with the name the task gives.
