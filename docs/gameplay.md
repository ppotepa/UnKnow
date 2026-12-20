# Gameplay: world, graphics, interface, sound

Brief of lane G: what exists and holds, the checks a change must pass, the baseline pictures, the faults still open. Decisions: [FOUNDATION.md](FOUNDATION.md) 24 (own pixels, font, sound), 38 (size), 40 (screen split 60 to 40), 42 (typed talk). Packets: [plan.md](plan.md). Music: [music-knowledge.md](music-knowledge.md).

## Aims

The world dominates the screen; the interface is not a permanent diagnostic panel. Every visual element has a function and every function a visual form. Depth of what exists comes before new mechanics; a placeholder is marked as one. Compatible with the Overmind and lingua; no research in them from this lane.

## Crates

`world` (map, terrain, rooms, things, items, `joint`, `capabilities`, `things::check`); `genesis` (layout, roads, people, districts, settings, two towns); `art` (procedural assets, layered figures, cache, atlas, studio); `present` (font, palettes, light, tiles, sprites); `pane` (layout table, widgets, type roles); `platform` and `platform-win32` (frame, input, window; `unsafe` only in the latter); `audio`; `app-game` (the game: `view.rs`, `side/`, `figures.rs`, `objects.rs`, `music.rs`, `audible.rs`, probe). `app-game` joins the town, the drawing, `audio` and `platform`. A fault in a `world` definition reaches the player, the pointer and the probe at once. `spikes/ui-pane` is a historical prototype; the game uses `crates/pane`.

## Requirements

Numbers are those of the owner's brief (code cites them). States: built, partial, missing, differs.

### Picture

| Req | State | What exists; what is open |
|---|---|---|
| 2 Resolution | partial | Native tile 32 at every zoom step (x1, x2, x3). Frame = screen divided by a whole number; pixels square. Figure and portrait also have a 64 level (exact at 2x; not drawn). Draw of one figure, release: 75 us at 32, 257 us at 64. The interface does not scale apart from the world |
| 3 Asset engine | partial | `art`: terrain, vegetation, architecture, characters, creatures, items, effects, lighting, particles, interface; one 64-index palette, one ink outline; deterministic by seed, 3+ variants, four detail tiers; cache and shelf atlas. The game draws people, beasts, gates and joined paths, walls, water with it; lighting, particles, interface assets only in the crate. Studio: `cargo run -p art --example studio -- <category> <kind> [--seed N] [--seeds A..B] [--lod all] [--night] [--param k=v]`, `--list`, `--atlas <category>`, `joints <kind>\|all`, `animation`. Reference sheets `golden/art-sheets/<category>.png/.txt`: `studio --atlas <category> --out golden/art-sheets --seeds 1..4 --lod all` (characters `--scale 1 --seeds 1..3`); test `reference_sheets_match_the_generator` |
| 4 Figures | partial | One `art::people::Person` (build, skin, hair, beard, clothing, headwear, body wear, accessory, held item) built by `figures.rs::person_of`; world figure at tile size, card figure 40 px, chat portrait 10 px, via the cache; equipment shows at once. Unverified: a worn jerkin on the world figure |
| 5 Animation | partial | `art::people::Action`: idle, walk, run, talk, listen, hammer, dig, tend, chop, attack, defend, hit, stunned, sleep, death. `figures::action_of`: move gives walk or run (run key); talk gives talk or listen; the swing after felling gives chop; a worker shows by trade (smith, carpenter, cooper hammer; farmer dig; counter tend); `Activity::Sleep` sleep; the player's blow attack; health 0 death; 8 or less (`STUNNED_BELOW`) stunned; a goring defend (armour) or hit. Beasts (boar, squirrel): `beasts::BeastPose`. Probe rows `person`, `player`, `beast` carry `action`. Open: no source for NPC run, attack, defend or player death; sit is an action only; defend and attack/hit facing left read alike |
| 21 Palettes | partial | Daylight, dusk, mono, night, blends; `--palette N`. A new palette is tested by being listed in `PALETTES`. Open: the side and dock are not recoloured (L3) |
| 22 Typography | differs | One 8-pixel own font (`present/src/font.rs`): ASCII, ISO 8859-1, Latin Extended-A, typographic quotes, two dashes, ellipsis; other characters draw an empty box. Roles Title, Heading, Body (`Role::spec`); only the title is drawn at twice the cell. No second face (decision 24; question d) |
| 23 Day, night | partial | `present::palette::light`: smoothstep 05:00 to 08:00 and 17:00 to 20:00, warm dawn and dusk; no colour moves over 6 of 255 a minute. Windows of buildings with someone awake and the inn while open glow. The header names the part of the day. Open: stall awnings stay bright at night (L4) |
| 24 Light, shadow | partial | Local light (`present::light`): lit windows (reach 2 tiles) and doors of rooms with a hearth (3) lift ground below by at most one palette step, dithered, on a clear line, 18:00 to 06:00; no lamps or fires outside. Shadows: `light::sun(minute)` (256ths of a tile, none before 06:00 and from 18:00; west, north at noon, east), `shadow_at`, `cast_height` per kind, flat ground within 3 tiles takes `palette::shaded`; `ShadeCache` rebuilds per 10 game minutes. Integers only. Open: shadows over figures, of fences and bushes |

### World

| Req | State | What exists; what is open |
|---|---|---|
| 6 Town | partial | `genesis`: one cluster round a square, roads to each door, homes by household, workplaces by trade, farms at the edge. Districts derived, not stored (`districts.rs`). `Setting::Prototype` (32 people, 8 households, 16 buildings, 10 trades) is not yet an option of `app-headless` or `app-game`; the save stores no setting. `Scenario::Towns` (`--scenario towns`): two 48-tile towns on a 116-tile map, path road between; people stay in their town |
| 7 Collisions | partial | Terrain and rooms decide walkability; pointer, probe and planner share one test. Tall things sort by base in one draw list with figures (`layer_tests.rs`); no art reaches above its tile yet |
| 8 Joins | partial | `world::joint` (4-bit mask, shared by `art` and `present`); `view.rs` (`joint_mask`, `tile_here`, `joint_over`, `fence_mask`) draws fences, gates, paths, bridges, walls, water and shores. Tiles `Gate`, `GateOpen` (one per farm fence, `Edit::Swing`, `gate_over`). Sheet: `studio joints all`. Open: no gate where a street meets a yard |
| 18 Objects | partial | `world::capabilities`: thirteen kinds, each action a pure rule. `objects.rs` runs them through the ledger (felling: axe, mature tree), terrain (gate swing), handle (chests, tables) and place hours (doors); a bed passes the night to 06:00. E lists actions; right click lists the same, dimmed rows say why; probe `object`, `action`, `act NAME`. Open: bush and flowers have no tile; stone and fence offer a look; `Draw` at the well has no vessel; chests are not drawn in rooms |
| 19 Items | partial | See [Item operations](#item-operations). Open: no give to a door |
| 20 Combat | missing | Action `strike`, beast poses. A fight is a toast: no start, target, damage, end (L9) |
| 27 Seed tests | partial | See [Acceptance checks](#acceptance-checks) |

### Screen and controls

| Req | State | What exists; what is open |
|---|---|---|
| 9 Window | partial | Full screen at the screen's resolution, F11. Zoom 1x to 3x (keys + and -, wheel, `--zoom N`). Camera eases a quarter of the gap a frame, leads a walk by two tiles. Wider frames show more tiles. Open: pictures at 16:10 and 21:9; windows and bubbles grow with zoom |
| 10 Layout | differs | Split 60 to 40 (decision 40) and a chat dock (15 percent of the height). See [Layouts](#layouts) |
| 11 Book | partial | Seven pages: Self, Things, People, Requests, Journal, Gear, Map (C, I, P, R, J, G, M or a tab click; Tab moves between world, book, chat). Gear: click chooses, second click uses or equips, drag to the card equips, drag to the world drops (the pile can be picked up). Self uses plain headings (Condition, Trade, Feeling, Relations, Reputation, Position). Open: no quests page |
| 12 Mouse, keys | partial | Click walks a planned path and acts on arrival; right click lists actions; wheel; W, A, S, D; Shift runs; Enter, Esc, F11. Not proven: "every element" (`no_shown_mouse_action_does_nothing` asserts 3 kinds on seeds 1 and 7); F11 (`platform-win32/src/lib.rs`) has no test |
| 13 Context marks | partial | A ring with the keys for the nearest target; signs over heads. No full cycle of states |
| 14 Unknown people | built | Descriptions until a name is learnt; focus card. Open: a name said in typed talk is not learnt |
| 15 Dialogue | differs | Typed chat in the dock (decision 42). Today's lines plus one for earlier days; wheel, PageUp, PageDown scroll; a named speaker's line has a portrait; `--typewriter` (off) types the newest line, any key shows all. What villagers answer: [lingua.md](lingua.md) |
| 16 Villager talk | partial | Bubbles, a mark for talk seen not heard, words lost with distance, dotted outline for a whisper. Open: bubbles do not avoid each other or hint cards |
| 17 Board | partial | Own screen of pinned papers (category, day, author name and portrait once seen, NEW mark). Tabs News and rumours, Jobs, Requests, Market. Read (E), Note (J), Accept (T, after reading) are three actions; Del gives back a taken task. Leader tasks (`--leader off\|calm\|neurotic`, off by default) appear as Job papers and on the Requests page; probe `requests`, `task`; the wage arrives next morning; Guard, Find, Repair are done by waiting a day, not by a walk. Open: the town's own news has no portrait; no market action |
| 25 Speeds | partial | F4: world 60 times faster (not the player). `--dev`: 8 simulation rate (0, 1, 2, 4), 7 walk, 6 animation, 5 drawing; 0 developer view (boxes, ids, seed, timings); F2 town overlay. Open: boxes draw over the F2 panel; timings read 0 in shots |
| 26 Names | partial | `no_internal_name_on_screen` checks seven book pages, the board and a talk. F2 and `--research` keep internal names by design. Open: whether to show the town's mood |

## Layouts

`--layout side|full|overlay|FILE` (default `side`, also `split`; FILE is a layout table). V folds the side in every layout; the key strip says `V fold` or `V unfold`; in `full` and `overlay` the side comes by the book keys or a talk. At 960x540 the world is 18 by 14 tiles in `side` (30 by 14 folded), 30 by 14 in `full` (one-line bar: place, day, time, feeling, coins), 30 by 17 in `overlay` (hint line only; hides status and chat; not recommended). At 640x480: 12 by 12, 20 by 12, 20 by 15. Open question e: permanent side or a world that fills the screen.

## Sound

`audible::Audible { music, effects, volume }` on `Game`; the player's, in no hash, save or chronicle. `--music 0|1`, `--effects 0|1`, `--volume 0..100`, `--mute 1` (no device). Two buttons, "music" and "sound", 2 px inside the world's top-left (`audible_rects`; none under a window, register or research panel); off shows darker paper and a line through the word. A click flips it and the player does not walk. The probe's `state` has `audible music=on effects=off volume=100`. Music off: no stinger; effects off: no step or blip. Open: hover look, key, in-game volume, remembered setting. The director: [music-knowledge.md](music-knowledge.md#director).

## Item operations

`world::things::check(world, stock, who, others, op) -> Result<(), Reason>` is the pure validator (no float, no map iteration). `Operation`: Drop, Place, Give, Store, Equip, Use, Consume, Take. `Reason`: Missing, NotHeld, NotYours, OutOfReach, NoTaker, NotAStore, Closed, Ruined, TooFew, NotUsable, NotFood, NotEquippable, Refused. A lot is held by the actor or in reach; a give needs a receiver in reach; a store needs a store at the actor's door; a take is 1 to `MAX_TAKE` (4).

- `app-game` (`shop.rs`, `wild.rs`, `game.rs`, `side/book.rs`) calls `check` first: a refusal is a toast and nothing runs; offers list only what it allows. Residents (`town::handle`, ledger sell, eat, make, fell, `sell_from_place`) call it too.
- Overmind's `apply` keeps its guards for old records; `overmind/tests/item_check.rs` pins 16 agreeing cases and ignores three where `check` stands in front (give out of reach, store away from the door, store into a non-store).
- Balance: `uknown-headless --player-script all --days 30 --seed N`, seeds 1 to 5: exit 0, no imbalance line.
- Open: the store keeps two records (`book.common` and the sim's stores); typed lines move no items (I5).

## Acceptance checks

Seeds are 1 to 50. Probe commands: [tools.md](tools.md#probe), `--no-window`. `scripts/gate.ps1 -Full` ends `gate: ok`.

| Area | Check | Holds when |
|---|---|---|
| World | `genesis/tests/`: `seed_suite.rs` (doors reachable, no cut-off tile, furniture off doorsteps, room spots reachable, homes and work exist, determinism), `town_function.rs`, `seed_list.rs` (walkability per tile, closed farm fences with one gate, no object inside another, routine places reachable, a reachable side for wells and furniture), `prototype_town.rs`, `two_towns.rs`; `town/tests/seed_board.rs` | pass |
| Sprites, palettes | `present/tests/sprites_and_palettes.rs`; `art/tests/seed_sprites.rs`; palette tests (req 21); `every_terrain_reads_without_colour` | pass |
| Mouse, keys | `qa_tests.rs`: `no_shown_mouse_action_does_nothing`, `no_shown_key_does_nothing`, `strictly_no_shown_label_is_dead`; `collision_tests.rs` | no dead row or label |
| Layout | `default_world_is_sixty_percent_of_the_frame` (`pane`), `the_world_is_six_tenths_of_the_width_within_a_pixel_at_every_size_and_table` | world 60 percent |
| Items | `check_*` in `world/src/things.rs`; `item_check.rs`; `player_script` totals (5 days on seeds 1 to 50, 30 days on 5) | pass |
| Light | `light_is_continuous`, `night_is_darker_than_noon`, `windows_glow_warm_at_night_and_not_by_day`, `the_inn_glows_while_open`; `present::light` tests; shade cache equals the direct walk | no colour jump over 6 of 255 a minute; night under three quarters of noon |
| Figures | `every_layer_value_is_drawn`, `the_shipped_sizes_keep_their_pixels` in `art/src/tests.rs`; `figures::tests`, `beasts::tests` | pass; a golden moves only with a stated art change |
| Pictures | `golden/ui/check.ps1`; `ui-shot` then `ui-review` for a layout or look change | all `same`; checklist passes |
| Whole | `scripts/acceptance.ps1`; `scripts/lw-perf.ps1`; `scripts/size.sh` | no FAIL; speed not above the baseline; size reported |

Not yet written (no test of the name exists; look for an equivalent first): picture-against-walk and pointer-against-picture over seeds; every door passed both ways; a sheet per fence joint; right-click rows for every object kind; zoom steps, camera lead, wider frames at one tile size, interface scale apart from zoom; one type scale for every widget; item name, icon, category and use; equipping changes the figure on the next frame; a chat portrait test; a sheet per asset category; every action's frames differ; drawn activity equals probe activity; a fight read start to end; board dates, categories and marks; light stopped by walls; shadow length by the hour; each speed set alone; developer view only under `--dev`; a runtime stuck-walk test. Pictures still to take: 960x600, 1260x540, one per game hour.

## UI baseline

`golden/ui/`: `split-960x540/` and `split-640x480/` (26 pictures each, seed 1: street, book pages, board, shop, winter register scenes, talk steps, map), `digests.csv` (21 rows of `uknown.exe --seed N --demo <mode> --scenario "<script>"`, seeds 1, 2, 127), `digests-live.csv` (three talking rows more), `check.ps1`. `app-game` tests read both CSVs.

- `pwsh golden/ui/check.ps1 -Target <build dir> -Out <picture dir>` rebuilds, retakes both sizes, reruns the rows and prints `same` or `DIFFERENT` for each of 73 checks; exit 0 only if all are `same`. It refuses folders on C: and inside the repository. Last run: all `same`.
- Retake only what a change moves, with `check.ps1` (not `shot.ps1 -Game`, whose flags differ), after looking at old and new. `-Record` rewrites digests; the lead does it once per merge. A digest moves only when state moves.
- Disclosure audit (ui-review items 11 and 12) read all pictures: no failure. Unchecked in state: the "overheard by" bystander changes between exchanges; the trade window names a keeper in full where the store card gives the first name.

## Baselines

- Headless (release, seed 1, living world, organic speech, 10 days): 30 people 3.7 s, a game minute 0.10 ms median, 3.0 ms at the 99th percentile; 200 people on a map of 128: 50 s, 2.4 ms and 15 ms. Window frame time is not measured.
- `draw_bench` (960x540, seed 1, 09:00): 271 to 452 us with the shade cache; target 800 us.
- Release size: `uknown.exe` 3,067,904 bytes against 500,000 (decision 38: advisory); `uknown-headless.exe` 2,574,848.

## Done when

The player moves through the world without thinking about it, works the interface with the mouse, gets to know people, uses the inventory, changes equipment and sees it, enters buildings, acts on the environment and sees the result of each action. The world is varied, animated, lit and generated by consistent rules.

`scripts/acceptance.ps1` splits this into twelve lines (seeds 1 to 3, nine headless games). Last run: 0 FAIL; lines 1 to 4, 6 to 8, 12 PASS; 5 (equipment), 9 (variety), 10 (animation), 11 (light) are OWNER. Not covered: felling and doors on seed 1, the real window.

## Owner checks

On a real window, yes or no; each "no" becomes a fault.

1. Full screen fills 16:9 with no bars; 16:10 and 21:9 show a wider world, not a stretched one.
2. T opens the chat without typing "t"; Esc closes; Enter and Shift+Enter send.
3. AltGr letters (Polish ą, ę, ł, ż) appear as letters.
4. Held Backspace deletes letter after letter; held Left and Right moves the cursor.
5. Up recalls the last line; Tab keeps the draft.
6. A pasted line with a break arrives as one line.
7. The cursor is visible; hover names things; right click lists actions.
8. F4 time x60 and back; F11 leaves and returns to full screen intact.
9. Walking never passes a wall, fence or closed door; every door lets you in and out.

## Known faults

Ids appear in test names. Closed: I1 to I4, B1, L1, L2, L10, L11, W1 to W7 (a barrel behind the tavern counter has no reachable side).

| Id | Req | Fault | Status |
|---|---|---|---|
| I5 | 19 | Typed lines cannot move items | open |
| L3 | 21 | Palettes recolour the world, not the side and dock | open |
| L4 | 23 | Stall awnings stay bright at night | open |
| L5 | 13 | The prompt ring is drawn over the player's head | unverified |
| L6 | 16 | Bubbles cover heads behind them and can reach the frame's top | unverified |
| L7 | 17 | The board window covers the player | unverified |
| L8 | 26 | "town mood" and "people listen to:" in the F2 overlay | by design, `--dev` |
| L9 | 20 | A fight is a toast; animals hard to tell apart | open |
| - | 14 | A name said in typed talk is not learnt | open |

`Stew` and `Key` have no own sprite (`lying_art` in `interior.rs` draws a grey box).

## Open questions

- d: the brief names outside fonts; decision 24 says the font is our own (req 22).
- e: permanent side or a world that fills the screen (req 10).
- Where Friend, Stranger and Hearth should play ([music-knowledge.md](music-knowledge.md#director)).
