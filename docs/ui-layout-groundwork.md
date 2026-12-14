# Groundwork for the new layout: three inventories

Research for [ui-layout.md](ui-layout.md), 2026-12-14. Nothing was changed or run; only reading and search. **read** = seen in the file (path and line given). **inferred** = my reading of what follows. Line numbers are those of the working tree today.

## 1. The frame: 640x480 to 960x540

`SCREEN_W` and `SCREEN_H` are constants in `crates/platform/src/lib.rs:8,10`, so a change there flows through everything that uses them (read). A search for those names, 640, 480, 639, 479, 320 and 240 found 128 lines in 29 files. The count in ui-layout.md ("34 in present...") was by line over six crates; this one is per file below. No crate other than those listed names the frame.

### platform (6 lines)
| File | About | Kind |
|---|---|---|
| `src/lib.rs:8,10,20,29,85,89` | 2 definitions, 4 uses and comments | **follows** (the definitions are the one edit) |

### platform-win32 (24 lines)
| File | About | Kind |
|---|---|---|
| `src/lib.rs:223-233,437-449,538,556-562` | 12 | **follows**: scale factor, bars, window size, DIB header, blit all use the constants |
| `src/lib.rs:416` | 1 | **other**: comment only ("640*scale") |
| `src/lib.rs:795-825` (tests `layout`, `client_to_frame`) | 9 | **test**: pin 640x480, bars of 320 and 60 at 1920x1080, corner pixels 639/479. All need new expected values (at 960x540 and 1920x1080 the bars become 0) |
| `src/lib.rs:842` | 1 | **other**: `turn(-240)` is a wheel delta |
| `examples/smoke.rs:4,29` | 2 | **follows** |

### present (39 lines)
| File | About | Kind |
|---|---|---|
| `src/canvas.rs:4-42` | 8 | **follows**: clip and fill |
| `src/canvas.rs:135-167` | 4 | **test**: loops over the whole frame; follow by themselves |
| `src/ui.rs:5-8` | 3 | **follows** (`W`, `H`) |
| `src/ui.rs:155` | 1 | **test**: corner probes (639,0), (0,479), (639,479) and centre (320,240) are literals; they would no longer touch the corners |
| `src/ui.rs:161-193` | 5 | **follows** |
| `src/tiles.rs:387-479` | 7 | **follows** (test loops use the constants) |
| `src/sprite.rs:365` | 1 | **breaks** (test helper): row stride 640 written as a literal |
| `src/sprite.rs:404` | 1 | **breaks** (test helper): PPM header `P6\n640 480` as a literal |
| `src/sprite.rs:418` | 1 | **test**: probe point (639,479) |
| `src/palette.rs:115,146,178` | 3 | **other**: colour (240,232,208) |
| `examples/sheet.rs:3-47` | 5 | **follows**; line 47 `fill(0,0,W,372,..)` is a fixed height, **layout** |

### art (15 lines; a study crate, not the game)
| File | About | Kind |
|---|---|---|
| `src/scene.rs:12-16` | 3 | **follows**; but `scene::panel_height` and the tile sizes it derives are the old bottom panel (**layout**, inferred) |
| `src/ground.rs:57` | 1 | **other**: `s*s/320` is a texture density |
| `examples/study.rs`, `examples/closeup.rs` | 11 | **follows**; `study.rs:3` comment says 640 by 480 |

### app-game (about 50 lines, 17 files)
| File | About | Kind |
|---|---|---|
| `book.rs:14,15`, `interior.rs:11,12`, `notices.rs:13,14`, `pointer.rs:17,18`, `things.rs:13`, `view.rs:16,17` | 11 | **follows**: `W`/`H` aliases |
| `view.rs` (about 575-660, read) | 12 or more | **layout**: full-screen talk screen with `panel(8,8,W-16,H-16)`, `(24,24,136,200)`, `(24,232,W-48,96)`, `(24,336,W-48,128)`; status strip at 4,4; side panel `(W-204,28,200,208)` at 414. All replaced by the new widgets |
| `view.rs:246`, `pointer.rs:256` | 2 | **follows**: camera centre `x - W/2`, `y - H/2 - tile/4`. The camera must change to the world rectangle (60 percent), so it is **layout** too |
| `book.rs:284`, `notices.rs:186,205` | 3 | **layout**: `H-30`, `W-40`, hint line |
| `pointer.rs:213,243` | 2 | **layout**: hit rectangles `24..W-24`, `180..W-32`, `y>=116` for the book and menus. Replaced by widget rectangles |
| `bubbles.rs:172,338` | 2 | **follows**: hearing window `W/2-8`, `H/2-24` of the screen; bubble clamp to the screen. Clamp should become the world rectangle (**layout**, inferred) |
| `hover.rs:52,53`, `portrait.rs:31` | 3 | **follows**; same remark: clamps to the screen, should clamp to the world |
| `shot.rs:3,13,15` | 3 | **follows**: BMP header width and height from the constants |
| `view.rs:737` | 1 | **breaks** (test): writes a PPM header `P6\n640 480` as a literal |
| `stage6.rs:204,207` | 2 | **layout/test**: bubble placed at (320,300) |
| `stage6d.rs:208` | 1 | **breaks** (test): `on_screen` hard-codes the camera centre `g.x-320`, `g.y-240`; every click test built on it (`stage6d.rs:228-273`) goes wrong |
| `stage6d.rs:285,290,295` | 3 | **test**: scripted `Click:400:200`, `Click:60:24`; the first asserts the record `Click:400:200 on:walk`, whose meaning depends on what is at that pixel |
| `main.rs:291`, `pointer.rs:5,6,87` | 4 | **other**: comments with example coordinates |
| `converse.rs:656` `MARK_FRAMES=240`, `bubbles.rs:26` `SHOW=240`, `wild.rs:18` `TOAST_FRAMES=240` | 3 | **other**: frame counts |
| `stage6e.rs:101` | 1 | **other**: `40*32` is a tile offset in world space |

### sim (3 lines)
`src/tests.rs:282,580,721`: `slot(480, ...)` is minute 480 (08:00) of a routine. **other**. Nothing in `sim` depends on the frame (read: the three hits are all this). Sim stays as it is.

### Where I worry most
1. **Frame-sized literals in test helpers**: `sprite.rs:365,404`, `view.rs:737`, `stage6d.rs:208`, `ui.rs:155`, the whole `layout` test family in `platform-win32`. They fail loudly, so they are cheap to find.
2. **The camera** (`view.rs:246`, `pointer.rs:256`, `stage6d.rs:208`) is written three times. If the world becomes a rectangle inside the frame, all three must share one function (inferred).
3. **Clamps to the screen** in `bubbles.rs`, `hover.rs`, `portrait.rs` follow the constants but would draw into the side panel once the layout is split (inferred).
4. **Screenshot writer** `shot.rs` follows by itself (read). The pictures the owner has seen so far (docs/art-study) were made at 640x480; their sizes will change.
5. **Hashes of pictures**: not found. I searched `present` and `app-game` tests for a hash of pixel output and saw only asserts on single pixels and sizes. Not checked exhaustively.
6. The game's `hash()` (`game.rs:848`) is of state, not of the picture (read), so the frame does not enter it.
7. Frame size also decides tile counts (inferred): 640/32 = 20 by 15 tiles today; the world rectangle of 576 gives 18 by 17. The hearing window of `bubbles.rs:172` follows the screen, not the world rectangle, so who "hears" in the picture changes with the layout.

## 2. Talk in a living world

### Where the world stops
- `Game::busy` (`crates/app-game/src/game.rs:460`) is true when any of `offer`, `conv`, `inv`, `reading` is set (read): the action menu, a talk or trade, the book (things, people and so on) and the notice board.
- `Game::step` (`game.rs:756-792`): `age` and `refresh_known` run, then `if self.busy() { return; }` (line 760). Everything after it is skipped while busy: `follow_route`, `walk`, `hear_step`, `town::advance` (the town clock), `room::roam`, `carry_home`, passing remarks, and the expiry of bubbles, marks and toasts (lines 786-791). So bubbles and toasts also freeze (read; the expiry compares with `age`, which keeps counting, so a bubble whose time ran out vanishes at the first free step, inferred).
- Other readers of `busy()`: `key_inner` (`game.rs:438`, arrows move the cursor instead of walking and `held` is not set), `pointer.rs:175`, `hover.rs:42`, `portrait.rs:24` (read).
- `open` (`converse.rs:232`) clears `held` and sets `conv`, then makes the greeting move at once (`converse.rs:251`).

### What the person does today
- Nothing: the clock does not move, so they stand where they were, mid-step or mid-errand (inferred from `step`). Nothing in `sim` or `town` marks "in talk" (not found: no `Activity::Talk`; I looked in `crates/sim/src/errand.rs` and grepped `converse.rs`).
- What could hold them: `Sim::send(who, Goal::Person(player)/Goal::Place, until)` (`sim/src/errand.rs:46`) sets an errand and `end_errand` (line 60) returns them to their round. An errand replaces the round's slots except sleep (`on_errand`, line 112), and is hashed (`hash_errands`, line 222). It cannot say "stand still", only "walk to a goal" (inferred). A walker's progress is in `step_walkers`, called from `advance_span`/`advance_second` (`sim/src/lib.rs:660-695`, read); a hold needs a field that makes those skip one person (**not found**, new). It also needs to enter the state hash.
- The clock advances in seconds through `town::advance(self, self.pace)` (`game.rs:770`, `town/src/timeline.rs:15`); each frame moves the town by `pace` seconds (1, or 60 with F4, `game.rs:499`).

### What could set patience
- `world::Temperament` (`crates/world/src/lib.rs:144`): `openness`, `discipline`, `sociability`, `warmth`, `neuroticism`, each `Unit` (u16, 0 to 65535 as a fraction, inferred from `Unit(32768)` and `u.0 * 100 / 65535`, `rules.rs:53`).
- `world::Tension` (`lib.rs:155`): `anxiety`, `irritability`, `suspicion`, each `Unit`. Live per person: `sim.tension(who)` and `set_tension` (`converse.rs:301,321`).
- `world::social::Relation` (`social.rs:298`): `familiarity` u8 0 to 100, `liking` i8 -100 to 100, `trust` i8 -100 to 100. Read as `soc.minds.relation(a, b)` (`converse.rs:612`).
- The choice among these is a design decision; nothing computes a patience today (not found).

### Do the rules ever refuse, dismiss, leave, not know?
All four are chosen by `Rules` (`crates/overmind/src/rules.rs`), read:
- `DontKnow`: the default for an act with no rule (line 40); a question not willingly answered unless the contest was hard (141-143); several unknown topics (153-227).
- `Refuse`: a hard question answered by an edgy mind, i.e. `Outcome::Hardens` and irritability or suspicion at 35 percent or more (141-143); pressure that hardens (341, with `Op::End`, and 347, a loss without end); a regard act with no rule (306); a trade that is not fair or too wary (391, 400).
- `Dismiss`: a praise that fails (282), a tease that fails (291), an insult answered gently (324).
- `TakeLeave`: the answer to the player's own `TakeLeave` or `Dismiss`, with `Op::End` (28-31). An unprovoked insult can end with `Insult` and `End` (321).
So they answer a plain line with refusal only when the line was pressure, a failed regard, a question the person is edgy about, or a trade. A person never leaves because of waiting or a boring line (inferred; nothing reads elapsed time).
- How a talk ends by itself today: `Talk::over` (`crates/talk/src/lib.rs:376`) is true after `TakeLeave` or `Dismiss` (set at line 355), after two exchanges in a row that changed nothing, or after six exchanges. `admits` refuses further moves once over (346). The game then sets `Stage::Over` (`converse.rs:362`); `back` closes it (518).

### What assumes nothing happens during a talk
- `Moment.now` is taken once per exchange from `sim.now()` (`converse.rs:305`); voice draws use `sim.now().0` (`converse.rs:415`). With a running clock the same keys at the same frames give the same draws only if the clock is itself deterministic from frames (it is: pace per frame, inferred), but the talk would no longer be independent of how long the player takes to choose.
- `Game::hash` (`game.rs:848`) includes the conversation, `talk.hash_into` (875-876), the pointer (905) and hearing (906): a talk that lasts several frames and moves the town changes the hash at each frame, which headless comparisons see.
- Scripted plays (`main.rs:289-314`) hold each key `frames` frames then step once; during a talk `step` does nothing today, so all existing `--keys` scripts that talk are insensitive to the number of frames spent in a menu. They would become sensitive (inferred; this is the biggest effect on existing tests). Stage tests that stop on `Z` and `X` in a talk: `main.rs:478`, `stage5.rs:85`, `stage6.rs:156`, `game.rs:1062-1067`.
- The chronicle (`crates/chronicle/src/lib.rs`): the only mention of talk is the kind of event at line 43. I found no assumption of a stopped world there (inferred; I did not read the file whole). Causes are required except for root kinds (`lib.rs:194`, `complete.rs:44`), so a new "left in the middle of a talk" event needs a cause (the exchange or the wait).

### Smallest change for "waits, then may leave"
1. Add a hold on the person: a field in `Sim` (new, hashed), set by `begin_talk` and cleared on close or on end of talk. `step_walkers` skips a held person; an errand is not ended.
2. Let `Game::step` run while only `conv` is set: split `busy()` into "the world is stopped" (`inv`, `reading`, `offer`, maybe) and "a talk is open". Keep the cursor behaviour of `key_inner` on the wider test.
3. Add a patience in game seconds, computed once at `open` from the types above, stored in `Conversation` and hashed. Count it down in `step` using `pace`.
4. When it reaches zero: close the talk with a reply of `TakeLeave` or `Dismiss`, write it to the chronicle with the opening exchange as the cause, release the hold, end any errand, adjust liking by a small step.
5. For "may decline to answer" after a line: choose in `rules.rs` among the existing acts. No new act is needed.
6. Tests: re-record the scripted talks that last more than one frame.

Depends on repair-plan.md step T (`docs/repair-plan.md:107-115`): one shared advance operation in `town`, with a defined phase order and the player's entry; the talk's patience counts on that clock and on exact game seconds in the record. Without T, a frame that runs the world during a talk goes through the old path (`town::advance` as above) and the same keys can give different results in the game and in headless.

## 3. Keys

- Logical keys: `enum Key` in `crates/platform/src/lib.rs:41-56`: `Up, Down, Left, Right, Confirm, Cancel, Menu, Text, Dev1, Dev2, Dev3, Dev4, Run` (13). Typed characters arrive as `InputEvent::Char` (line 62).
- Mapping: `map_vkey` in `crates/platform-win32/src/lib.rs:242-259`: arrows and W A S D (0x57, 0x53, 0x41, 0x44) to the four directions; Z and Enter to `Confirm`; X and Esc to `Cancel`; Tab to `Menu`; T (0x54) to `Text`; F1 to F4 to `Dev1` to `Dev4`; Shift to `Run`. F11 is handled apart (line 370). Test at 849-853.
- Readers in `app-game` (read):
  - `game.rs:429-457` walking (`held` slots 0 to 3) and cursor when busy; `482-499` `Menu`, `Confirm`, `Dev2`, `Dev3`, `Dev4`; `510-513` offer menu.
  - `book.rs:228-231`, `notices.rs:116-125`, `shop.rs:107-110`, `converse.rs:495-498`: each screen reads arrows, Confirm, Cancel (and `Menu` to close).
  - `pointer.rs:176,219,235,247`: the mouse fakes `Cancel`/`Confirm`.
  - `jot.rs:26-32,114-123`: names for the log; which keys the journal records.
  - `main.rs:415-419`: `Dev1` and `Run` read from the event loop. `Key::Text` is not read anywhere in `app-game` beyond the name in `jot.rs:27` (read; not found elsewhere).
  - `game.rs:929-936`: a built-in demo sequence of keys.
- Scripted words (`main.rs:251-275`, `parse_keys`): `Z`/`Enter`, `X`/`Esc`, `Up`, `Down`, `Left`, `Right`, `F2`, `F3`, `F4`, `Tab`/`Menu`, `Wait`; suffix `:frames`; prefix `Shift+`; `|@place|` moves the player (`main.rs:278-286`). Mouse words (`pointer.rs:87-95`): `Click:x:y`, `RClick`, `Move:x:y`, `Wheel:n`. Unknown names are skipped silently (`main.rs:270`), so a renamed word makes a script wrong without an error.
- To add or change: new logical keys for the side cursor, so that arrows stop being `Up/Down/Left/Right` for walking (for example `Walk*` and `Cursor*`, or keep the four and add four more), plus `Act` (E), `Talk` (T, now `Text`), `Self_/Things/People/Requests/Journal` (C I P R J), `Hints` (H) and a way to know Tab's new meaning (book to chat; today `Menu` opens the book). `Run` and Esc/Enter stay. In `map_vkey`: W A S D to walk, arrows to cursor, new codes for the letters. In `parse_keys`: new words, and decide what `Up`/`Down` mean (cursor). In `jot.rs:26` add names. In `game.rs:444-457` walking reads the walk keys; cursor handling in the four screens reads the cursor keys; `T`/`Text` must keep a reserved typed-line role or give it up.
- Existing scripted tests whose meaning changes if arrows stop walking (inferred from the `Right:30`, `Down:20` words that walk): `main.rs:478` (`Right:40,Down:20,...,Left:30`), `main.rs:490` test of `parse_keys`, `stage5.rs:85` (`Right:30,Down:20`), `game.rs:929-936` (the demo), `stage6d.rs:163-171,285` (`Tab,Right,Right` in the book: that uses arrows as the cursor, which stays), `stage6.rs:156`. The `--keys` docs and the headless and trace crates that pass key words were not read.

## Not checked
- `app-headless`, `app-trace`, `chronicle` and the docs of `--keys` were searched by count only for key words; their frame use is not covered. The `docs/art-study` pictures were not opened.
- Whether any test hashes a whole picture: searched, not found, not proved.
- `view.rs` pixel positions are listed from a search for `W - ..`, `H - ..`, not from reading the whole file.
- The `town` crate's own tests for scripted talks and the effect of `town::advance` while a talk is open were not run or read in full.
- Behaviour of `step_walkers` for a person talked to was not read; a hold is therefore only inferred.
- No build or test was run. Every "breaks" is by reading, not by trying 960x540.
