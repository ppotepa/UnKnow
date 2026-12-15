# Gameplay: world, graphics, interface, and where the code stands

Status: 2026-12-15. The owner's brief for refining the game, condensed, with the state of implementation of each requirement. The state was read from the code and from pictures taken on 2026-12-14 and 2026-12-15; where nothing was looked at it said **not audited**; the audit of 2026-12-15 (section 9) replaced every one. Update the state with the work.

States used: **built**, **partial**, **missing**, **differs** (built another way than the brief asks), **not audited**.

## 1. The aim

Turn the technical sandbox into a coherent, responsive, procedurally generated living RPG world, without giving up its procedural nature. Find causes, not surface faults, and propose solutions that later work can build on.

- The world dominates the screen. The interface is not a permanently open diagnostic panel.
- Every visual element has a function, and every function has a visual form.
- Quality, consistency, ergonomics and depth of what exists come before new mechanics.
- Working systems are not rebuilt without a reason. A placeholder is marked as one.
- The work stays compatible with the Overmind and the language layer and does not extend research into them.

The brief was written against an earlier state of the prototype. Where it names something the game no longer has (a browser window, a square view, the key Z), the requirement is kept in its meaning.

## 2. Requirements and their state

### Picture

| # | Requirement | State | What exists |
|---|---|---|---|
| 2 | Resolution and style: review the whole pipeline (native sprite and tile size, scale of figures to the world, logical and physical resolution, camera scale, interface scale apart from the world, pixel snapping); compare 16, 32, 48 and 64 pixels with pictures and measurements; an identity of its own | partial | Sprites are drawn by code at any tile size; the game uses 32. A comparison at 16, 24, 32 and 48 exists in [art-study](art-study/README.md). The frame is the screen divided by a whole number, so pixels stay square. No 64-pixel variant; no performance comparison; the interface does not scale apart from the world |
| 3 | One procedural asset engine with a hierarchy (terrain, vegetation, architecture, characters, creatures, items, lighting, particles, interface assets), shared style, seed, layers, variants, levels of detail, cache, atlases, tests per category, export and preview; an Asset Studio tool | partial | The crate `art` has ten categories, each with a sheet: terrain, vegetation, architecture, characters, creatures, items, effects, lighting, particles and interface assets (5G1, 2026-12-15). One shared style (palette indexes, one ink outline). Drawing is deterministic by seed, with three or more variants by seed and detail that follows the pixel size in four tiers. Lighting, particles and interface assets exist in the crate only: the game does not draw them yet. Three preview programs (`closeup`, `measure`, `study`). No studio tool; no cache or atlas exists (read from the code, 2026-12-15) |
| 4 | A modular character generator in layers (body, skin, face, hair, clothing, armour, headwear, accessories, held equipment, animation state); changing equipment shows at once; portraits from the same parameters | partial | The crate `art` draws a person from one description in fixed layers: build, skin, hair, beard, clothing, headwear, body wear, an accessory and what is held; facing and walk step come from the animation (5G4, 2026-12-15). A change of equipment shows at once in the crate's pictures, and the portrait comes from the same description. A sheet of 32 people exists; in four of its portraits (seeds 5, 16, 22 and 30) a hood's shade covers the eyes, to fix when wired. The game does not draw people with the crate yet, so the figure in the world shows no change of equipment. The card's portrait shows what is worn and held (3G5). No test yet checks that each layer changes the figure |
| 5 | Animation states tied to the real state: idle, walk, run, talk, listen, work, carry, chop, attack, defend, hit, stunned, sleep, death; idle out of step; animals too | partial | Breathing and blinking out of step per person; a walk cycle in four facings. Nothing for talk, work, carry, chop, attack, hit, sleep or death. Animals: a small grey boar and tiny brown shapes that cannot be told apart (audit L9) |
| 21 | Palettes: every terrain recognisable without colour (contrast, texture, edges, moving water); the same scenes under every palette; a generated reference sheet; contrast tests for a new palette | partial | Palettes: daylight, dusk, mono, night and blends between them. A sheet example exists in `present`. No contrast test. The mono fault is confirmed: water and grass have almost the same tone and are told apart only by ripples (audit L2); the side does not take the palette (L3) |
| 22 | Typography with character: try technical, retro and pixel faces; check licence and glyph coverage; a system of sizes, spacing and hierarchy | differs | One 8-pixel font made by the project's own code, 95 printable ASCII glyphs; characters outside it draw as "?". Decision 24 forbids outside fonts (open question d in the foundation) |
| 23 | A continuous day and night: dawn, day, dusk, night, changing gradually; ready to tie to schedules, opening hours, rest; time shown in the world's own style | partial | The light is a smooth curve by the minute (`present::palette::light`: a smoothstep of the day from 05:00 to 08:00 and 17:00 to 20:00, a warmth at dawn and dusk, blended in whole steps from the night, day and dusk palettes; no colour moves more than 6 of 255 in a minute, 7G2). The windows of a building with someone inside who is awake glow warm as the light falls, and so does the inn while it is open (its hours from `room::hours`, the hours of the door). The header says the part of the day in the world's words beside the digits: early morning, morning, midday, afternoon, dusk, evening, night, small hours; the word is left out when the place name would be cut. Not yet: lamps, torches and fires (row 24); the stall awnings stay bright at night (L4, 7G3); the glow follows the people awake, not a rest schedule of its own |
| 24 | Light and shadow: global light by the time of day, shadows of buildings and trees that change length and direction, local lights (windows, lamps, torches, fires), light stopped by obstacles | missing | Lit windows only; shading drawn into the sprites |

### World

| # | Requirement | State | What exists |
|---|---|---|---|
| 6 | A town that functions, not a scatter: districts, roads, public spaces, homes, shops, farms, services, nature; every building has an entrance, a road and room to use | partial | `genesis`: a layout, roads, people with homes and work, names. Tests on roads and reachability exist. On five seeds every door is reachable from the square and every room spot but one is reachable (audit, section 9). Districts and a lived-in structure: none; one cluster around a square |
| 7 | Collisions: walls, corners, doors, entering and leaving, decorations, navigation, layers, roofs hiding figures; picture, collision and navigation from one definition of the object | partial | Walkability is decided by the terrain and by rooms; the pointer and the probe plan with the same test. Audited 2026-12-15: about 2,480 bumps into solid tiles on five seeds, none passed; faults W1 to W7 of section 9 (the feet reported on the solid tile after a bump, leaving a room needs a tap back, shut doors silent), repaired in 2G1 and 2G2. Layers (2G3): what stands on a tile (tree, rock, fence, well, stall, wall, roof, door; a table of heights measured from the art) is drawn in one list with the ring, the board post, beasts, people and their signs, sorted by base, so it covers a figure behind it where they overlap; indoors unchanged. No art reaches above its own tile yet, so the effect is small until art with an overhang exists |
| 8 | Fences joined by their neighbours: horizontal, vertical, corners, ends, T-joints, crossings, gates, posts, broken parts; the same mechanism for roads, walls, rivers, shores | partial | A fence piece is drawn from its four neighbours. Joints are drawn whole on the seed 1 farms (audit L12). Gates and broken parts do not exist; roads, walls and rivers do not share the mechanism (read from the code) |
| 18 | Objects that can be used through one general mechanism of capabilities: tree (look, fell), bush, flowers, stone, door, chest, bed, chair, well, fire, table, fence, gate | partial | The player's actions are a fixed list: talk, trade, listen, give, hand to the stores, read, strike, enter, intrude, leave; tables and shelves can be examined. No general mechanism of capabilities per object |
| 19 | Item operations told apart and validated (drop, place, give, store, equip, use, consume): range, receiver, state; nothing lost or duplicated | partial | The world's things can be moved, split, merged, consumed, worn and owned, with a check of the whole (`world::things`); the town's ledger records every change. The player's item operations are checked in one place before they run (`world::things::check`, 3G2), and a refusal gives a word. Faults I1 (a purchase took no coins) and I2 (a loaf eaten with no word) are repaired (3S10, 3G2). A scripted player's coins, items and things balance over 30 days on five seeds (3G3). Drop and pick up are by mouse (3G5). Giving an item to a door cannot be done: no give action exists except meat |
| 20 | Combat that can be read: start, target, attack, damage, end; animations of attack, hit, dodge; damage marks; the enemy's portrait; states such as "stunned" shown and named clearly | missing | An action "strike" and beasts drawn in the world. No presentation of a fight was found |
| 27 | Tests over many seeds that find: unreachable buildings and doors, wrong collisions, broken fences and roads, objects inside objects, people outside reachable ground, stuck navigation, missing sprites, bad palettes, unreachable interactions, lost or duplicated items, slower runs; each fault with its seed and a minimal scenario; reference pictures | partial | About 1,300 tests in the code (971 ran in the last full run of 2026-12-14, one failing in `audio`); digests of whole runs; reference pictures at two sizes with a script that compares them; road and reachability tests in the generator. Not one suite organised by the list above |

### Screen and controls

| # | Requirement | State | What exists |
|---|---|---|---|
| 9 | The whole window and real full screen: 16:9, 16:10, 21:9; adjustable zoom; a camera that follows smoothly and may lead in the direction of movement; pixel art scaled correctly; the interface scaled apart; the field of view extended, not stretched | partial | Full screen at the screen's resolution; the frame is the screen divided by a whole number; F11 switches. Zoom in whole steps, 1x to 3x: keys + and -, the wheel over the world, or `--zoom N` (4G1). Each step keeps the pixels square; the mouse is read in the zoomed view. The camera eases a quarter of the gap each frame and leads a walk by two tiles; it settles back after about a dozen still frames (4G1). A wider frame shows more tiles at the same tile size; the pictures at 16:10 and 21:9 are not taken yet. The interface does not scale apart from the world yet: windows and bubbles in the world grow with the zoom |
| 10 | The interface redesigned: three layouts compared (a full-screen world with a minimal HUD; a world with an optional right panel; a world with temporary overlays), by legibility, ergonomics, space and ease; diagnostic elements out of the player's view | differs | A study compared ways to build the interface, and the owner chose a permanent split of 60 to 40 (decision 40). A chat dock at the foot was added later across the full width. The three layouts of the brief were not compared (open question e); pictures in [ui-layouts](ui-layouts/) (1G7) |
| 11 | Tab opens a character menu with tabs: inventory, equipment, character, quests, journal, perhaps people and map; clicking, dragging, equipping, using, details, dropping; the change shows on a preview of the figure; every item has a name, icon, category and use; the starting 40 coins and the loaf have a purpose | partial | Since 3G6 the first card says "You have 40 coins and a loaf. Buy at the inn's counter; give the loaf to someone who may be hungry." A person in reach offers "Give a loaf of bread", a hungry receiver answers "Thank you, I was hungry."; the journal writes both. The book in the side has seven pages: Self, Things, People, Requests, Journal, Gear and, since 3G7, Map. Keys C, I, P, R, J, G, M or a click on the tab open them; the wheel over the book moves the chosen row; Tab moves between world, book and chat. The Map page shows the town's places the player has seen or entered, named, with the player's position; a home is shown only as a house. The Gear page (3G4) lists every item with its name, category and use. With the mouse (3G5): a click chooses an item row, a second click soon after uses or equips it, a drag onto the card equips or uses it, and a drag onto the world drops it; the dropped pile is drawn in the world and can be picked up. The card's portrait shows what is worn and held. The figure in the world does not yet show what is worn (row 4). No quests page yet |
| 12 | The mouse everywhere: hover and click on every element; left click selects or acts, right click opens the actions of that object; click to move and walk up to the object first; W, A, S, D kept; Shift runs; Enter confirms; Esc closes; F11 full screen | partial | Click, right click and wheel; click to move with a planned path and arrival before the action; W, A, S, D, Enter, Esc, F11; Shift is the run key. **Audited 2026-12-15 by reading the code and the tests named here; the tests were not run (no build in this packet).** Met for the parts the tests name, on the kinds they name: hover (`hover_names_what_is_under_the_pointer` in `probe_mouse_tests.rs`; `a_hover_gives_every_thing_in_view_a_card` in `mouse_tests.rs`); left click walks up first (`a_left_click_on_a_far_well_walks_up_first_then_looks`, `mouse_tests.rs`; `left_click_on_a_person_chats_or_lists`, `probe_mouse_tests.rs`); right click lists rows (`rclick_on_a_person_lists_look_chat`, `probe_mouse_tests.rs`; `no_shown_mouse_action_does_nothing`, `qa_tests.rs`, seeds 1 and 7); W, A, S, D (`w_a_s_d_walk_and_the_arrows_do_not`, `game.rs`; `w_a_s_d_walk_unless_a_window_or_the_composer_holds_the_keys`, `focus.rs`); Enter (`enter_acts_on_the_holders_row_and_the_world_keeps_its_keys`, `focus.rs`); Esc (`close_returns_the_keys_to_the_world`, `probe/tests.rs`); Shift runs a click's walk (`shift_runs_a_walk_begun_by_a_click`, `mouse_tests.rs`). **Not met as worded:** "every element" is not proven. `no_shown_mouse_action_does_nothing` asserts only at least three kinds on two seeds, and the object list of requirement 18 has no test yet (`every_object_of_requirement_18_offers_its_actions`, to write). F11 has no test: its handler is `crates/platform-win32/src/lib.rs:482`, and a real window is the owner's check (section 8, items 1, 7 and 8). |
| 13 | Animated context marks: fade, pulse, scale, float, highlight under the cursor, cursor change, confirmation, dimming of what is unavailable; a cycle hidden, available, hovered, selected, executing, done or failed | partial | A ring with the keys that work on the nearest target; signs over heads that grow in. No full cycle of states |
| 14 | Unknown people are recognised by look or a general description; the name appears once learnt; a small panel on hover, approach or talk with portrait, learnt name, seen state, actions; the same in a fight; nothing the player should not know | built | Descriptions until a name is learnt; a focus card with portrait and actions; an audit of what the interface gives away, with four leaks fixed. Open: a name a villager says in typed talk is not learnt ([chat-english-analysis.md](chat-english-analysis.md)) |
| 15 | Dialogue windows: animated opening, height by content, word wrap, a limit on width, scrolling, an optional typewriter effect with skip, answers by mouse and keys, the speaker marked, a portrait, the history of the talk; drawing kept apart from what generates the text | differs | Talk is typed in a chat dock (decision 42); there is no dialogue window. The chat keeps today's lines and one line for earlier days. The wheel, PageUp and PageDown scroll it back to the first line and forward to the newest, with marks for lines out of view (4G7). A named speaker's line carries a small portrait from the speaker's figure. The optional letter-by-letter effect (`--typewriter`, off by default) types a villager's newest line at one letter every two frames; any key or click shows the whole line. Not built: an opening animation for a dialogue window. Faults of the dock are listed in the chat analysis. What a villager can answer, from what they know (4S2 to 4S5): where a place or a person is, and where to sleep or eat (no directions or distances); who someone is, and what is thought of them, which depends on trust (refused below 0, guarded from 0, open from 40; only "Tell me about X." is read as an opinion question); their trade, home and workplace (kin, years in the town and likes are not in the world, so "I won't say."); the part of the day, whether it is late, the day and the season (weather is not modelled, so "I don't know."). Not read yet: "What time is it?", "What day is it?", "Is it far?", "Who runs ...?", "What are you doing?", "What do you like?" and "Do you have a family?". The reader's general vocabulary is 2,948 lemmas in 143 classes (5L7). A word it knows only by its class is asked about, never guessed: "I disagree." gets "What do you mean, disagree?" |
| 16 | Talk between villagers visible in the world: far away a dimmed bubble with moving dots; clearer as the player nears; states out of range, detected, partly heard, fully heard, ended; bubbles that do not pile up | partial | Bubbles; a mark for talk seen and not heard; words lost with distance; a dotted outline for a whisper. Bubbles do not avoid each other or the hint cards; a bubble stays a fixed time whatever its length |
| 17 | The town's board as its own handsome screen, like a local paper or pinned papers; tabs news and rumours, jobs, requests, marketplace; each notice with layout, author, text, date, category, perhaps a portrait; reading leads to the author without starting a task; new notices marked; reading, noting and accepting are different things | partial | A window over the world with pages; authors shown as the player knows them. At most six notices; no paper style; reading, noting and accepting are not told apart: the window only reads (audit L7; 18 notices exist on seed 1 where six are shown at once, with a scroll mark) |
| 25 | Speeds apart: simulation, world time, the player's movement, the villagers' movement, animation, drawing; developer controls for each; a developer view of collisions, paths, interaction points, ids, seed, timings; none of it visible in ordinary play | partial | F4 runs the simulation 60 times faster (the brief's "Fast"); a warp of the starting time; the probe and the runs without a window. Under `--dev`, four developer keys set four rates apart: 8 the simulation (1, 2 or 4 times, or 0 to stop the world), 7 the player's walk, 6 the animation and 5 the drawing (each 1, 2 or 4); 0 turns on the developer view (collision boxes, person ids, the seed and frame timings). The rates start at today's values, so ordinary play is unchanged (7G5). World time and the villagers move with the simulation rate, not apart. Fast time (F4) still speeds the player three times while the world runs sixty times faster, so a walk of five tiles costs 27 game minutes against one (audit L11, still open). F2 turns on a town overlay (row 26); it works without `--dev`. Leftovers of 7G5: the boxes draw over the F2 panel, two panels overlap at the top left, timings read 0 in shots, route dots are faint |
| 26 | Names the player can understand: "Standing", "Office", "Town mood" do not say what they mean; keep apart reputation, trade, social position, relations, physical condition, emotional state; no internal names on screen; reconsider showing the town's mood at all | partial | The Self page (key C) uses plain headings, one to a line: Condition, Trade, Feeling, Relations, Reputation and Position, then one line for each skill (reading, speaking, charm, guile, grit, lore) (4G5). A test looks for internal names on seven book pages, the board and a talk (`no_internal_name_on_screen`). The F2 overlay still shows "town mood", "people listen to:" and "holds the post of ...". It works without `--dev`, so these words reach ordinary play (audit L8). The developer view and `--research` keep internal names by design. Whether to show the town's mood at all is open |

### The three layouts compared (packet 1G7, 2026-12-15)

Open question e (owner decision OD5) asks for a choice. The game draws all three: `uknown --layout side|full|overlay` (default `side`, which is the game as it was) and V folds or brings back the side in every layout. Pictures, seed 1, the street, a talk, the book and the board at 960x540 and 640x480: [ui-layouts](ui-layouts/) (`<layout>-<scene>-<size>.png`; `side-folded-street-*` show the side folded away). In `full` and `overlay` the side comes by the book keys (C I P R J G M) or by a talk, and goes with V. `full` is `side` folded plus a one-line bar (place, day, time, how the character feels, coins); in `overlay` nothing stays but the hint line, and the chat dock shows only while the side is up or the player types.

| | `side` (60 to 40, V folds) | `full` (bar, side by key) | `overlay` (nothing stays) |
|---|---|---|---|
| Text, 960x540 and 640x480 | the same size in all three; the side's text is never over the world | the same; over the world the side is opaque, so it reads as well as in `side` | the same; the board and the card cover the world they are about |
| World in tiles (32 px), 960x540 | 18 by 14, folded 30 by 14 | 30 by 14 | 30 by 17 |
| World in tiles, 640x480 | 12 by 12, folded 20 by 12 | 20 by 12 | 20 by 15 |
| Keys to read the chat | 0 (the dock), T to write | 0 (the dock), T to write | 1: T opens the dock; nothing at rest |
| Keys to reach the book | 0 shown; a page key changes the page | 1: a page key; V to put it away | 1: a page key; V to put it away |
| Keys to reach the card (who is near) | 0 shown | 1: V; and a talk brings it | 1: V; and a talk brings it |
| Hidden | nothing; the world is 40 percent narrower | the side; the world is 15 percent shorter (the dock) | the side, the status, the chat at rest |

What the pictures show: at 640x480 the side leaves a world 12 tiles wide, and the board window (about 365 px) nearly fills it; in `full` the same window sits in the world with room round it. In `overlay` the world is largest, but the day, the time and the health are not on the screen at all until a page is opened and, in `full`, the side's panel covers the right 40 percent of the world, where people who stand to the right of the player are hidden while the book is open (the camera keeps the player in the middle).

Recommendation: keep `side` as the default (OD5's default) with V as the fold, and offer `full` as the choice for small windows and for those who want the world: it is the folded `side` with a bar, so it costs no second design, and it keeps the facts a player glances at (time, health, coins) on the screen. `overlay` is not recommended: it hides the status and the chat at rest, and it buys only two more tiles of height. The owner chooses; 4G3 builds the chosen one.

## 3. Order of work

The brief's own order. Regression tests run after every step, not only at the end.

| Step | Priority | Scope | State |
|---|---|---|---|
| R01 | P0 | Audit of the code; reproduce the faults | done 2026-12-15: the catalogue is section 9 |
| R02 | P0 | Collisions, doors, fences, navigation | audited: collisions hold; faults W1 to W7 |
| R03 | P0 | Mouse and validation of interactions | partial |
| R04 | P0 | Inventory and item operations | partial |
| R05 | P1 | Camera, resolution, full screen | done, except the interface scale (zoom built in 4G1) |
| R06 | P1 | Interface redesign and typography | built another way (decision 40) |
| R07 | P1 | Inventory, equipment, journal, quests | partial |
| R08 | P1 | Dialogues, icons, portraits | partial; dialogue replaced by typed chat, which scrolls, shows portraits and has the optional typewriter (4G7) |
| R09 | P1 | Procedural asset engine | partial |
| R10 | P1 | Character and equipment generator | partial |
| R11 | P2 | Animations of people and creatures | started: idle and walk |
| R12 | P2 | Use of the environment; combat | started; combat missing |
| R13 | P2 | The board | partial |
| R14 | P2 | Palettes and legibility | audited: faults L2 to L4 |
| R15 | P2 | Day and night, light, shadow | started: continuous light, lit windows and the inn, the header's words (7G2) |
| R16 | P2 | Optimisation and developer tools | partial |
| R17 | P0 | Final integration and regression tests | not done |

## 4. What the brief asks for before building

| Deliverable | State |
|---|---|
| An audit of the code and architecture | partial: section 9 traces each fault to its code |
| A catalogue of confirmed faults | section 9 |
| A graph of how the systems depend on each other | missing; the foundation has a table of parts |
| An analysis of the existing generators | missing |
| A comparison of asset resolutions | exists: [art-study](art-study/README.md), without 64 pixels and without timings |
| Proposals for rebuilding the interface | made, and one chosen; not the three of requirement 10 |
| A plan of modules | section 7 lists the modules; no dependency graph of them yet |
| Acceptance criteria for each step | section 7: a check for every line of R01 to R17; 33 tests and 2 scripts still to write; R16's frame time in a window has no check |
| A strategy of automatic tests | partial: digests, reference pictures, the probe |
| A baseline of performance | measured without a window (section 9); frame time in the window not measured |

## 5. When it is done

The player moves through the world without thinking about it, works the interface with the mouse, gets to know people, uses the inventory, changes equipment and sees it, enters buildings, acts on the environment, and sees the result of each action. The world is varied, animated, lit and generated by consistent rules.

## 6. What to do first

The packets for all of this, in order and with their owners, are lane G of [masterplan.md](masterplan.md).

1. **R01, the audit.** One pass over requirements 7, 19, 21, 25 and 26 and every "not audited" above, by play through the probe and by pictures, ending in a catalogue of confirmed faults, each with a seed and the steps to see it. This document is then corrected from it.
2. **R02 to R04**, from the catalogue: collisions and doors, the mouse on every element, item operations.
3. The owner's choice between a permanent side and a world that fills the screen (open question e), before more interface is built.
4. Then the order of section 3.

## 7. Acceptance criteria and the strategy of tests (packet 1G8, 2026-12-15)

Each step is accepted when every line of its rows holds. A line names its check in one of three ways:

- **probe**: a command sequence from [probe.md](probe.md), with the response text expected;
- **test**: a Rust test that exists, named with its file;
- **to write: `name` in `file`**: a test that does not exist yet. Such a line is not checkable until the test is written.

A picture is named only where the line is about look or layout. It is **ui-shot**, with the item numbers of the ui-review checklist (`.claude/skills/ui-review/SKILL.md`). "Seeds" means the seed suite, `crates/genesis/tests/seed_suite.rs`, seeds 1 to 50. Probe commands are those of [probe.md](probe.md) and run with `--no-window`.

| Step | Accepted when | Check | Expected |
|---|---|---|---|
| R01 | a catalogue of confirmed faults exists, each with a seed and steps | probe: the steps of each row of section 9 in order, on the seed the row names; to write: `scripts/replay-catalogue.txt`, one file holding all the steps | each row shows the reply its "How to see it" names; a closed row shows its fixed reply, an open row its fault |
| R01 | no "not audited" is left in this document | no probe or test sees prose. The one text check kept is a search of this file for "not audited", run at review | no match |
| R02 | for every object kind one definition answers drawing, collision and navigation | to write: `one_definition_per_object_kind` in `crates/app-game/src/layer_tests.rs` (existing: `the_tall_table_matches_the_art`) | the footprint of each kind in the height table is the same for the drawing, the collision test and the planner |
| R02 | on the seeds no player, villager or pointer test disagrees with the picture | to write: `walks_and_pointer_agree_with_the_picture` in `crates/app-game/src/collision_tests.rs`, over seeds 1 to 50. Probe, one seed: `goto` a tile beside a tree, rock, wall, roof, water, fence, well and stall, then `walk` into it | every walk into a solid kind answers `blocked`; no walk moves onto a solid tile |
| R02 | every door can be passed both ways | to write: `every_door_passes_both_ways` in `crates/app-game/src/collision_tests.rs`. Probe, per public door: `goto X,Y` on the tile before it, `walk n tiles=1`, then `walk s tiles=1` | each walk through a public door answers `moved`; a closed home door answers its card and no move (existing: `w3_a_closed_home_door_says_it_is_a_home`) |
| R02 | every fence joint has a sheet | to write: `every_fence_joint_has_a_sheet` in `crates/present/src/tiles.rs` (existing: `fences_grow_arms_towards_their_neighbours`) | each of the 16 neighbour patterns draws arms only towards the neighbours it has |
| R02 | no fault of the catalogue's world section is open | probe: section 9's steps for W1 to W7, I4 and I5; to write: `w7_acting_at_bare_floor_says_nothing_of_a_counter` in `crates/app-game/src/collision_tests.rs` | W1: `goto 19,26` arrives; W2: `act` at the door offers the way out at once; W7: `act` on bare floor says nothing of a counter; I4 and I5 answer their rows' fixed replies once closed |
| R02 | (support: the world's invariants over seeds) | existing: `every_door_is_reachable_from_the_square`, `no_walkable_tile_is_cut_off`, `furniture_stays_inside_its_room_and_off_the_doorstep`, `every_room_spot_is_reachable`, `every_person_has_a_home_and_work_that_exist`, `generation_is_deterministic` in `crates/genesis/tests/seed_suite.rs` | all pass on seeds 1 to 50 |
| R03 | every element that shows an action answers the mouse | existing: `no_shown_mouse_action_does_nothing` in `crates/app-game/src/qa_tests.rs` | no dead row: on seeds 1 and 7 at 960x540 the things in view, street and room, offer rows that do something (the test asserts at least 20 rows of 3 kinds) |
| R03 | right click on any object lists its actions | existing: `rclick_on_a_person_lists_look_chat`, `rclick_on_a_shut_door_shows_a_dimmed_row_with_a_reason` in `crates/app-game/src/probe_mouse_tests.rs`; to write: `rclick_lists_rows_for_every_kind` in the same file. Probe: `rclick tile=X,Y` on a person, a door, a tree, a well, a stall, the board and a bed | one `menu <kind> <name>` line, then at least one `row` line per object; no `err` |
| R03 | a test fails if a shown key or action does nothing | existing: `no_shown_key_does_nothing`, `strictly_no_shown_label_is_dead` in `crates/app-game/src/qa_tests.rs` | no label of the key strip is dead |
| R04 | every item operation is checked in one place with a reason on refusal | existing: `check_refuses_a_give_to_nobody_in_reach`, `check_refuses_goods_to_use`, `check_refuses_ruined_food_to_eat`, `check_refuses_a_store_away_from_its_door`, `check_refuses_a_take_from_a_closed_chest`, `check_refuses_what_another_person_holds`, `check_is_pure_over_seeded_random_states` in `crates/world/src/things.rs`; `check_agrees_with_apply_on_pinned_scenarios` in `crates/overmind/tests/item_check.rs` | each refusal names its `Reason`; the agreement test passes on its pinned cases; its four `#[ignore]` cases stay ignored |
| R04 | 30 days on 5 seeds with a scripted player doing each operation balance in the ledger | command, seeds 1 to 5: `uknown-headless --player-script all --days 30 --seed N` (`crates/app-headless/src/player_script.rs`) | exit 0 and no imbalance line on each seed; a difference prints its kind, day and last six operations, and the run exits 1 |
| R05 | zoom in whole steps | to write: `zoom_moves_in_whole_steps` in `crates/app-game/src/screen.rs`. No zoom exists | each step changes the scale by one; no fractional scale |
| R05 | the camera leads movement | to write: `camera_leads_a_walk` in `crates/app-game/src/screen.rs`, through `Game::camera` | after a walk the camera's offset in the walk's direction is larger than at rest |
| R05 | 16:9, 16:10 and 21:9 widen the view without stretching | existing: `the_world_is_six_tenths_of_the_width_within_a_pixel_at_every_size_and_table` (`crates/app-game/src/qa_tests.rs`), `default_world_is_sixty_percent_of_the_frame` (`crates/pane/src/layout.rs`); to write: `a_wider_frame_shows_more_world_at_one_tile_size` in `crates/app-game/src/screen.rs` | at 960x540, 960x600 and 1260x540 a tile is the same number of pixels, and the wider shape shows more tiles across |
| R05 | the interface scale is apart from the world's | to write: `interface_keeps_its_scale_when_the_zoom_changes` in `crates/app-game/src/screen.rs` | with the zoom changed, the side's text size and widths are the same |
| R05 | pictures at three shapes | ui-shot at 960x540, 960x600 and 1260x540 (to write: those sizes in `shot.ps1`, which takes 960x540 and 640x480 today); ui-review items 1, 4 and 5 | no text cut off; every window inside the frame; the side about 40 percent of the width |
| R06 | the owner's layout is built as its mock-up | ui-shot at 960x540 and 640x480 against the layout of decision 40 (60 to 40); existing: `default_world_is_sixty_percent_of_the_frame` in `crates/pane/src/layout.rs` | ui-review items 3 and 5 pass; the world takes 60 percent of the width |
| R06 | one typographic system (sizes, spacing, hierarchy) is used by every widget | to write: `every_widget_takes_its_sizes_from_one_scale` in `crates/pane/src/widgets.rs` | no widget sets a size or a spacing outside the one scale. Today the font has one size |
| R06 | a sheet of every size and glyph | to write: `font_sheet_shows_every_glyph_and_size` in `crates/present/src/font.rs` (existing: `print_glyphs`, `no_two_printable_glyphs_are_identical`) | every glyph of the set at every size on one sheet; ui-review item 2 |
| R06 | typed letters beyond ASCII draw | probe: `key T`, `type Zażółć gęślą`, `state` (existing: `what_the_font_lacks_is_drawn_as_one_fallback_glyph_per_cluster` in `crates/app-game/src/side/say.rs`) | `state` holds `input text="Zażółć gęślą"`; the picture shows the letters, not "?" (today the font draws "?"); the owner's check, section 8 item 3, decides it on a window |
| R07 | the book has character, equipment, requests, journal, people and map pages, each reachable by key and mouse | probe: `key C`, `key I`, `key G`, `key P`, `key R`, `key J`, each then `state` (`focus part=book`); existing: `the_letters_open_their_pages_in_the_side`, `a_click_on_a_tab_opens_it_and_a_click_on_the_world_is_not_the_sides` in `crates/app-game/src/side/book.rs`; to write: `book_has_a_character_and_a_map_page` in the same file, and a `book page=` line in `state` | each key and each click opens its page. Pages C, I, G, P, R and J exist. The map page and the character page of 3G7 do not |
| R07 | every item has name, icon, category and use | to write: `every_item_has_name_icon_category_and_use` in `crates/app-game/src/side/book.rs` (existing: `the_gear_page_lists_every_item_after_a_purchase`) | for every item kind the four fields are non-empty and the icon draws |
| R07 | equipping changes the figure at once | to write: `equipping_changes_the_figure_on_the_next_frame` in `crates/app-game/src/side/book.rs` (existing: `drag_to_figure_equips`, `wearing_says_put_on`; `an_axe_shows_on_figure_and_portrait` in `crates/art/src/tests.rs`). Probe: `drag item=NAME to=figure`, `state` | the toast says `put on`; the figure drawn on the next frame carries the item. Today the figure in the world does not show what is worn (row 11) |
| R08 | the chat scrolls back | existing: `the_wheel_scrolls_the_chat_and_stops_at_the_first_line`, `page_keys_move_the_stream_by_a_page_and_stop_at_the_newest` in `crates/app-game/src/side/chat.rs`; `chat_lines_scroll_by_key_and_never_past_the_first_line` in `crates/pane/src/widgets.rs` | scrolling back stops at the first line and comes back to the newest |
| R08 | the chat marks the speaker with a portrait | to write: `a_chat_line_shows_its_speakers_portrait` in `crates/app-game/src/side/chat.rs` | a line from a known person carries that person's portrait; an unknown speaker shows none. The chat has no portrait today |
| R08 | the optional letter-by-letter effect, which a key skips | to write: `typewriter_reveals_letters_and_a_key_skips_them` in `crates/app-game/src/side/chat.rs` | with the effect on, the line shows a prefix of its text at first, and the key shows the whole text at once. No effect exists today |
| R09 | every asset category of requirement 3 has a sheet | to write: `every_asset_category_has_a_sheet` in `crates/art/src/tests.rs` | one sheet per category: terrain, vegetation, architecture, characters, creatures, items, lighting, particles, interface assets. Lighting, particles and interface assets have none (section 2, row 3) |
| R09 | the same seed gives the same bytes | existing: `same_description_and_seed_give_the_same_cell`, `different_seeds_give_different_ground` in `crates/art/src/tests.rs` | equal cells for an equal seed and description; different ground for other seeds |
| R09 | the studio draws any asset by seed | to write: `studio_draws_any_asset_by_seed` in `crates/art/src/tests.rs`. No studio exists; the preview programs `closeup`, `measure` and `study` are not one | two runs with one seed give equal bytes; the picture of it is ui-shot with item 13 |
| R10 | every layer of the figure exists | to write: `every_figure_layer_is_drawn` in `crates/art/src/tests.rs` (existing: `figure_and_portrait_of_a_helmeted_person_show_the_helmet_colour`) | changing each layer's value (body, skin, face, hair, clothing, armour, headwear, accessories, held equipment, animation state) changes the figure's cell. The layers absent today fail the test |
| R10 | 32 people with portraits on one sheet look different | to write: `thirty_two_portraits_differ` in `crates/art/src/tests.rs`; ui-shot of the sheet, item 2 | no two of 32 portrait cells are equal |
| R10 | an equipment change shows at once | to write: `equipping_changes_the_figure_on_the_next_frame` in `crates/app-game/src/side/book.rs` (see R07) | as R07 |
| R11 | every state of requirement 5 has its animation | existing: `every_step_frame_differs_in_every_facing`, `a_blink_changes_the_eyes_only` in `crates/present/src/sprite.rs`; `people_breathe_out_of_step_and_walkers_cycle` in `crates/app-game/src/view.rs`; to write: `every_state_has_frames_that_differ` in `crates/present/src/sprite.rs` | the frames of run, talk, listen, work, carry, chop, attack, defend, hit, stunned, sleep and death differ from idle's in every facing. None of these twelve has an animation today |
| R11 | the probe's state matches the frame shown | to write: `drawn_activity_is_the_probe_activity` in `crates/app-game/src/view.rs`. Probe: `look`, the `activity=` field | the frame drawn for a person is the one for the `activity` the probe reports; one ui-shot per state, item 11 |
| R12 | every object of requirement 18 offers and performs its actions | to write: `every_object_of_requirement_18_offers_its_actions` in `crates/app-game/src/qa_tests.rs`. Existing for tree, well and stall: `a_look_at_a_well_a_tree_and_a_stall_is_a_line_in_the_style_of_the_cards` in `crates/app-game/src/mouse_tests.rs`. Probe: `rclick tile=X,Y`, `choose N`, `state` | each of bush, flowers, stone, tree, door, chest, bed, chair, well, fire, table, fence and gate offers an `ok` row, and `choose` changes the state (a toast or an item). No general mechanism exists yet (row 18), so this cannot pass yet |
| R12 | a fight with the boar is readable from start to end, in pictures and in the probe | to write: `a_fight_reads_from_start_to_end` in `crates/app-game/src/wild.rs`. Probe: `look`, `goto` beside the boar, `act`, `wait frames=N`, `state` after each turn; ui-shot at each turn, items 6 and 9 | the lines name the start, the target, each attack, the damage and the end (stunned or dead). A fight is a toast today (L9) |
| R13 | the board is its own screen with tabs, authors, dates, categories and new marks | existing: `the_author_is_shown_as_the_player_knows_them`, `entries_the_board_does_not_show_are_counted_under_the_rows` in `crates/app-game/src/windows.rs`; to write: `board_shows_dates_categories_and_new_marks` in the same file. Probe: `goto X,Y` beside the board, `act`, `state` (the board is not in `state` today) | the board has the tabs of requirement 17. It has four (news, work, requests, goods); the brief names five (news and rumours, jobs, requests, marketplace), so this line fails until the difference is decided. Each notice carries its date, category and a new mark |
| R13 | reading, noting and accepting are three actions | to write: `reading_noting_and_accepting_are_three_actions` in `crates/app-game/src/windows.rs`. Existing keys: `E` reads, `Esc` closes (`crates/app-game/src/notices.rs`) | `E` reads; noting and accepting each change their own state and show their own toast. Only reading exists today |
| R14 | a contrast test runs for every palette | existing: `every_palette_keeps_ground_apart_by_brightness`, `at_least_three_palettes_with_readable_ink` in `crates/present/src/palette.rs`, both looping over `PALETTES`; picture: the game argument `--palette N`, ui-review item 7 | both pass for every entry of `PALETTES`; a new palette is tested by being listed there |
| R14 | every terrain is told apart without colour | existing: `water_and_field_read_without_colour` in `crates/present/src/tiles.rs`, which covers two of the five ground kinds. To write: `every_terrain_reads_without_colour` in the same file, over tree, water, grass, field and path. Probe: `--palette 2` (mono, a game argument), `goto 9,22`, `shot`; ui-shot, items 6 and 7 | every pair of the five differs by at least the bound the palette test uses. Water and grass fail today (L2) |
| R15 | day and night are continuous | existing: `night_is_darker_than_day_but_the_interface_keeps_its_colours` in `crates/present/src/palette.rs`; written 2026-12-15: `light_is_continuous`, `night_is_darker_than_noon`, `full_day_is_the_day_palette_and_full_night_the_night_one`, `windows_glow_warm_at_night_and_not_by_day` in the same file. Probe: `--warp` to 05:00, 06:30, 08:30, 18:30 with `state` (`time clock=`) | no colour moves more than 6 of 255 in a minute; night is under three quarters of noon; dawn and dusk are under nine tenths of noon |
| R15 | day and night are tied to opening hours | existing: `a_public_door_is_shut_outside_its_hours` in `crates/app-game/src/stage4.rs`; written 2026-12-15: `the_inn_glows_while_open` and `a_window_glows_when_its_people_are_home_at_night` in `crates/app-game/src/view.rs`. Probe: `--warp`, `goto inn`, as before | the shut door answers its card before its hours and opens inside them; the inn is lit while `room::hours` says it is open, and a home is lit only while someone inside is awake |
| R15 | light from windows, lamps and fires is stopped by walls | to write: `light_stops_at_a_wall` in `crates/present/src/palette.rs`. Not built (row 24) | no lit tile lies behind a wall from its light |
| R15 | shadows change with the hour | to write: `shadow_length_follows_the_hour` in `crates/present/src/palette.rs`. Not built (row 24) | the shadow of one building at 08:00, 14:00 and 18:00 has three different lengths and directions |
| R15 | pictures every game hour | ui-shot, one picture per game hour (seed 1, the street, `--warp` ((h+12) mod 24) * 60 minutes from the 06:00 start); ui-review items 1, 7 and 13 | 24 pictures, each legible, and a contact sheet; taken 2026-12-15 to D:\Temp\w-7G2-pics, not in the repository. Night readable: the player and the paths are seen at 00:00 to 04:00 |
| R16 | each speed is set alone | to write: `each_speed_is_set_alone` in `crates/app-game/src/main.rs` (existing: `running_doubles_the_walk_and_the_fast_mode_speeds_it_further` in `crates/app-game/src/stage6.rs`) | setting one of the six speeds (simulation, world time, the player, the villagers, animation, drawing) changes that speed only. The one switch of F4 fails it today |
| R16 | the developer view shows collisions, paths, interaction points, ids, seed and timings, and none of it shows in ordinary play | to write: `developer_view_lists_six_things_and_ordinary_play_has_none` in `crates/app-game/src/main.rs`. Probe: `state` with and without `--dev`; ui-shot of the F2 overlay, item 4 | the overlay names each of the six; without `--dev` there is no overlay and no developer line in `state` |
| R16 | no frame is slower than the baseline | `scripts/lw-perf.ps1`, which times the headless tick (not a frame; existing). Reference: section 9, 30 people median 0.10 ms and 99th percentile 3.0 ms; 200 people median 2.4 ms and 99th 15 ms | no figure above the reference on the same machine. Frame time in the window has no check: it needs a window (section 8) |
| R17 | the seeds, the regression pictures, the probe acceptance script of section 5 and the release size all pass | existing: `crates/genesis/tests/seed_suite.rs` (six tests, seeds 1 to 50); `pwsh -NoProfile -File scripts/gate.ps1 -Full`; `docs/ui-baseline/check.ps1 -Target D:\Temp\base-check-target -Out D:\Temp\base-check-out`; `scripts/size.sh` | the seed tests pass; the gate ends `gate: ok`; check.ps1 prints `same` for every digest row and exits 0; size.sh prints no warning above 500,000 bytes |
| R17 | the probe acceptance script of section 5 passes | to write: `scripts/probe-acceptance.txt`, a probe file of the checks of section 5, with each expected reply in a comment. No such file exists; section 5 is prose | every reply as its comment states |

**Recount (2026-12-15).** All 17 steps have at least one check that a probe or a test can make. R04 is checked entirely by existing tests and a command. The other sixteen need tests written: 33 named tests (listed above as "to write") and two scripts, `scripts/replay-catalogue.txt` and `scripts/probe-acceptance.txt`. Lines with no probe or test at all: R16's frame time in a window (it needs a window, section 8); and R01's "no not audited" line, which is a search of this file, since no probe or test sees prose. R15's picture per game hour is the one line that is a picture alone; it judges the look, and the ui-review checklist decides it.

**Strategy of tests.** Unit tests per crate for rules; the probe for behaviour, as text compared between runs; the digests of `docs/ui-baseline` for the state of a run; reference pictures for layout and look only; the seed suite (requirement 27) for generation; a ledger balance for items. A test that needs a person at the keyboard (the real window, requirement 9) is a checklist for the owner, run at gate 0 and gate 8.

**Plan of modules.** World and its definitions: `world`, `genesis`; drawing: `present`, `art`; the screen and its widgets: `pane`, `app-game/src/side`, `app-game/src/view.rs`, `bubbles.rs`, `hints.rs`, `pointer.rs`, `book.rs`, `windows.rs`; input: `platform`, `platform-win32`; sound: `audio`; the probe: `app-game` with the `probe` feature and `scripts/probe.ps1`.

## 8. A check for the owner at the keyboard (packet 0G5)

What no probe can see, to be tried once on a real window and answered yes or no. Each "no" becomes a fault in the catalogue.

1. Full screen fills a 16:9 screen with no bars, and on a 16:10 or 21:9 screen the world is wider, not stretched.
2. T opens the chat without typing a "t"; Esc closes it; Enter sends; Shift+Enter also sends.
3. Letters typed with AltGr (Polish ą, ę, ł, ż) appear as letters, not as nothing.
4. Holding Backspace deletes letter after letter; holding Left and Right moves the cursor.
5. Up recalls the line sent last; Tab does not clear the draft.
6. A line pasted from the clipboard with a line break arrives as one line.
7. The mouse cursor is visible; hovering a person or object shows what it is; a right click lists what can be done.
8. F4 time ×60 and back; F11 leaves and returns to full screen without losing the picture.
9. Walking by keyboard never passes through a wall, a fence or a closed door; every door you try lets you in and out.

## 9. The catalogue of confirmed faults (packets 0G2 to 0G4 and 0G6, 2026-12-15)

Found by a worker through the probe and pictures on seeds 1, 2, 3, 7 and 42 (default game, 16 people). Each has steps that show it again; the command files are kept outside the repository. Severity: **blocks** play, **visible**, **minor**.

| Id | Req | Fault | How to see it | Severity | Packet |
|---|---|---|---|---|---|
| I1 | 19 | A purchase in the trade window gives the goods and takes no coins: the window's rows are the old holdings while the purse is the ledger's, and the two are not kept equal | seed 1, 7 or 42: `goto inn`, `goto 2,3`, `walk n tiles=1`, `act`, `key Z`, `key E`, `key E`, `inv`: a draught gained, purse still 40 ten hours later | blocks | 3S10, repaired 2026-12-15 (the probe: purse 40 to 30 on a purchase, the draught gained) |
| W1 | 7, 12 | After walking into a solid tile from the north, the player's tile is reported as the solid tile (the feet pixel is on its edge); the planner starts inside the obstacle and every later `goto` fails | seed 1: `goto 19,24`, `walk s tiles=1`, `goto 19,26` gives "blocked at 19,25" | visible | 2G2 |
| W2 | 7 | Walking south onto a door tile from inside stops with the feet below it: no "way out" card, E does nothing until the player taps north | seed 1: `goto 13,21`, `walk n tiles=1`, `key S frames=40`, `act` | visible | 2G2 |
| I2 | 18, 19 | Down then Z in the world uses the first item of the book: the only loaf disappears with no word | seed 1: `key Down`, `key Z`, `inv` | visible | 3G2, repaired 2026-12-15 (the toast "You eat a loaf of bread.") |
| I4 | 18 | Acting on a stall, the well, a tree or an empty tile gives nothing at all | seed 1: `goto 22,22`, `walk n tiles=1`, `act` | visible | 6G3 |
| L1 | 23 | Day and night change in steps; dawn is almost as bright as noon (world brightness: noon 141, dusk 122, night 115, dawn 135) | `--warp` to 05:00, 06:30, 08:30, 18:30 | visible | closed by 7G2: the light is continuous (`light_is_continuous`), dawn and dusk under nine tenths of noon (`night_is_darker_than_noon`) |
| L2 | 21 | In the mono palette water and grass have almost the same tone | probe `--palette 2`, `goto 9,22`, `shot` | visible | 7G1, closed: the ripples of water had grass's tone (157 in mono, one shade of six), so water read as grass with dark gaps; the ripples are now a lighter tone in every palette (mono 202 against grass 157), held by `water_ripples_differ_from_grass_in_every_palette` in `present` |
| L5 | 13, 6 | The prompt ring ("T Chat / E Trade") is drawn over the player's head | any street picture beside a villager | visible | 2G7 |
| W3 | 7 | Walking into a closed home door gives no word | seed 1: `goto 19,15`, `walk n tiles=1` | minor | 2G2 |
| W4 | 7 | Shut public doors say different things on the card and in the toast; the tavern gives no hours | seed 1 at night: `goto 13,21`, `walk n tiles=1` | minor | 2G2 |
| W5 | 7 | The probe's `walk` through a door reports 13 tiles for one | seed 1: `goto 13,21`, `walk n tiles=1` | minor | 2G2 |
| W6 | 7 | The tavern keeper's spot is sealed by the counter and barrels on every seed; speech reaches only from against the counter | every seed: `goto inn`, `goto 2,3` | minor | 1S4, 2G2 |
| W7 | 7 | Acting at an empty counter says "Nothing is on the counter." even facing bare floor; one toast gives five "Saw" lines | seeds 2 and 3: `goto inn`, `goto 2,3`, `walk n`, `act` | minor | 1G1, 2G6 |
| I3 | 18 | The trade window cannot be read through the probe; the first E only passes the greeting | seed 1 | minor | 3G2, repaired 2026-12-15 (`state` lists the trade rows with their prices) |
| I5 | 19 | Typed lines cannot move items ("I give you 5 coins." only speaks) | seed 1 | minor | 4S7, 6S6 |
| L3 | 21 | Palettes recolour the world only, not the side and the dock | mono and night pictures | minor | 7G1 |
| L4 | 21 | At night stall awnings stay bright | night picture | minor | 7G3 |
| L6 | 16 | Bubbles cover heads behind them and can reach the frame's top | street and fast pictures | minor | 1G5 |
| L7 | 17 | The board window covers the player and those it was opened beside | board picture | minor | 4G6 |
| L8 | 26 | Standing, office and town mood show only in the developer overlay | F2 | minor | 4G5 in part: the Self page is in plain words; F2 still shows "town mood" in ordinary play (row 26) |
| L9 | 20 | A fight is a toast; animals cannot be told apart | `--at lair`, act | minor | 6G2, 6G4 |
| L10 | 4 | Nothing can be worn; the book has no equipment page | the shop | minor | 3G4 and 3G5, repaired 2026-12-15 (the Gear page; wearing and the mouse; the figure in the world does not show what is worn yet) |
| L11 | 25 | Fast time speeds the player 3 times against the world's 60 | F4 | minor | 7G5 in part: keys 7 and 8 set the rates apart; F4 is unchanged, so still open |
| B1 | 6, 27 | Bread stopped after about a month on every seed (the saw took all wood, grain reached the oven only on harvest days) | 100 days without a window | blocks | 2S7, repaired 2026-12-15 |

**Found right.** Collisions: about 2,480 walks into trees, rocks, walls, roofs, water, fences, wells and stalls from every free side on five seeds, none passed. Every public building entered and left on five seeds; homes refuse a walk and offer to enter uninvited. Opening hours hold. Every door tile is reachable from the square, no walkable tile is cut off, furniture is never on a doorstep or outside its room. No villager stuck in 24 hours on any seed. Fence joints drawn whole. Same seed and steps, same answers.

**Not checked.** The mouse, hover and clicks (a real window: section 8); pictures with a held key (the shot tool hung on them, cause not found); equipment on the figure; giving meat; pictures beyond seed 1 and 960x540.

**The generators, read.** `genesis` builds one cluster of buildings around a square with roads to each door, homes by household, workplaces by trade, and farms at the edge; the living world (`town::living`) furnishes rooms from `world::rooms` and stocks them. The checks above are its proof of reachability. It has no districts, no second settlement, and its stocks were the cause of B1.

**How the systems depend on each other.** `kernel` (time, draws, hashing) under `world` (map, places, people, things) under `genesis` (makes a world) and `sim` (moves time and bodies); `know`, `mind`, `overmind` and `lingua` beside `sim`; `town` joins them into a living town; `app-headless` runs it without a window; `present`, `art` and `pane` draw; `app-game` joins the town, the drawing, `audio` and `platform`. A fault in the world's definitions (W1, W2) reaches the player, the pointer and the probe at once, since all three use `world` and `app-game::room`.

**Baseline of speed (without a window, release build, seed 1, living world and organic speech, 10 days).** 30 people: 3.7 seconds, a game minute 0.10 ms at the median and 3.0 ms at the 99th percentile, a morning 2.3 ms. 200 people on a map of 128: 50 seconds, a game minute 2.4 ms median and 15 ms at the 99th percentile, a morning 28 ms. Frame time in the window was not measured.

### The design of 3G2: item operations in one place

Written by packet 3G2 on 2026-12-15 from commit `ac629b2`. Design only: no code changed. Probe runs are on seed 1 with `--living on`, the commands as written. Lines are `file:line` at that commit.

**What exists.** Two models carry items. A person's counted holdings (`world::items::Holdings`, the player's `soc.goods`) change only through overmind's operations, applied in `overmind/src/apply.rs`. The town's physical things (`world::things::Things`) change through `move_to`, `split`, `merge`, `consume`, `wear`, `set_owner` and `set_open`. The player has no physical-thing operation: the book shows counts. Twenty operations exist, in the table below. Drop and place do not exist for the player. Give to a door does not either (a door offers only Enter and Intrude, `game.rs:445-449`), and a give in typed talk is no operation at all (fault I5).

**(1) The operations that exist today.** Checks: R range (reach, or being in the place), Rc receiver, S state (closed, ruined, asleep), O ownership or holding, P purse, Q quantity or kind.

| # | Operation | Decided at | Checks | Misses | Fault |
|---|---|---|---|---|---|
| 1 | Use from the book (Enter, click) | `side/book.rs:109-119` to `shop.rs:101-117` to `apply.rs:352`, `use_item` 365-385 | Q; goods refused (`shop.rs:102`, `apply.rs:382`) | any word, on success or refusal; the log only | I2 |
| 2 | Equip weapon or armour (toggles) | `apply.rs:372-373` | Q | a word; a second item of a slot replaces the first silently | none |
| 3 | Consume food or potion | `apply.rs:374-381` | Q | a word; no state check on the drinker | none |
| 4 | Give meat to a person | `game.rs:694-696`, `wild.rs:232-250`, `apply.rs:302-312` | R only `room.rs:68-70` (same room or both outdoors, no distance); O; Q; Rc `real(to)` | distance (only the pointer's walk-up limits it); S (asleep, talking); a word, the refusal returns `false` (`wild.rs:237-239`) | none; R gap |
| 5 | Store meat at a store | `game.rs:697-704`, `wild.rs:267-300`, `apply.rs:345-351`, `wild.rs:277` | R (`wild.rs:260-263`: a store, player at its door or inside); Q | the operation runs before the `n == 0` test (`wild.rs:271-273`); no keeper check; two records: `book.common` (`apply.rs:349`, written and hashed, read by nothing) and the sim's stores | none; 3G3 |
| 6 | Buy from a keeper | `converse.rs:315-324`, `rules.rs:401-425`, `apply.rs:178-205` (Give and Pay as one) | R (`converse.rs:317`); P (`apply.rs:204`); O (stock); S (trust, in the rules) | the window's rows do not reach the probe; "too dear" only at `shop.rs:39` | I3 open; I1 closed |
| 7 | Sell to a keeper | as 6; the keeper's coins at `shop.rs:27` | as 6 | as 6 | none |
| 8 | Take spoils from a beast | `game.rs:708`, `wild.rs:100-120`, `struck` 123-148, `apply.rs:337-344` | beast alive (`wild.rs:101`); Q | no reach test in `strike` itself (the pointer chose the target); the spoil is a count | L9, a fight, not an item fault |
| 9 | Give a thing in reach (gift, lend) | `speech.rs:1720`, `handle.rs:251-265` (`Deed::Give`) | R (`grasp`, reach 1); O (`handle.rs:254`); Rc (`handle.rs:258-261`); storage `Refuse` | receiver state; no hands capacity | none |
| 10 | Take, put, open, close (handle deeds) | `handle.rs:203-250` | R, O, S (closed), Q, storage | no caller in the game: only the module's tests call them, so drop and place exist only here | G-19 gap |
| 11 | Sell a thing | `ledger.rs:406-439`, called from `speech.rs:1695` | O by "held by seller or owned by seller" (`ledger.rs:408`); Q; P (`ledger.rs:415`); rollback | R (the caller); S (a closed chest, a ruined item); the "or" sells an owned item lying in another room | G-19 range, state |
| 12 | Sell from a place's stock | `reply.rs:384-403` (`sell_from_place`) | owner is the place; the seller works there and stands in its room; the root is that room; Q; P; rollback | the buyer's reach; closed containers | none; the best check today |
| 13 | Eat a thing | `ledger.rs:376-387` | O (`ledger.rs:378`); food (381); Q | S: a ruined food (condition 0) is eaten; no word | none |
| 14 | Spoil | `ledger.rs:390-395`, called by `project.rs:1042` for the tool strip | Q only | no food check, so spoil also discards tools; the name says food | none; naming |
| 15 | Make (craft) | `ledger.rs:281-349`, `usable` 204 | inputs present; tool held, in reach or on the same tile or room; oven; tool condition; rollback (`snap`) | the output goes to the first input's place without its own reach test | none |
| 16 | Fell a tree | `ledger.rs:352-373` | axe held by `by`, kind, condition; rollback | reach to the tree (the caller's) | none |
| 17 | Take one, merge, carry, serve | `living.rs:481-490`, `590-603`, `605`, `920-935` | `things` conservation only | reach and owner, left to the caller | none |
| 18 | Lend, return, crew kit | `project.rs:708-711`, `958`, `970` | return checks `at == Held(borrower)` (970); lend and kit check only the plan | owner and reach | none |
| 19 | Wear, set owner, set open | `things.rs:467-493`; callers `ledger.rs:338,363`, `living.rs:659`, `project.rs:463`, `reply.rs:398` | none in the call: `wear` ignores a missing id; `set_open` refuses only a non-openable | all of R, O, S | none |
| 20 | Import (arrival of goods) | `ledger.rs:398-402` | storage checks (container, surface, capacity) | the arrival place (none needed) | none |

Across the rows: no refusal reaches the player (rows 1, 4, 5, 13 return nothing or `false`); each site re-derives reach and ownership; range is the caller's job everywhere except rows 9, 10 and 12; the store has two records (row 5).

**Probe check of the faults, 2026-12-15, seed 1.**
- I1, closed by 3S10: `goto inn`, `goto 2,3`, `walk n tiles=1`, `act`, `key Z`, `key E`, `key E`, `inv`, `close`, `wait minutes=600`, `inv`. The purse fell from 40 to 30 with the purchase, the draught was gained, and after 600 minutes the purse still read 30 with the things unchanged. `close` is needed: without it the talk stays open and `wait` advances 0 minutes. The catalogue row should read closed.
- I2, open: `inv`, `key Down`, `key Z`, `inv`. The loaf of bread went, the purse stayed 40, and the probe printed no line and no toast.
- I3, open: after `key Z` (greeting) and one `key E` the card and the lines do not change; the purchase shows only on the second `E`. The probe prints no window rows.

**(2) The one place.** A pure validator in `world/src/things.rs`. It reads the state, changes nothing, draws nothing, and uses no float or map iteration. `handle::Stand` moves here and `handle` re-exports it.

```rust
pub struct Stand { pub who: PersonId, pub place: Option<PlaceId>, pub tile: Pos }
pub enum Lot { Thing(ThingId, u16), Count(Item, u16) }
pub enum Operation {
    Drop(Lot),
    Place(Lot, At),
    Give(Lot, PersonId),
    Store(Lot, PlaceId),
    Equip(Lot),
    Use(Lot),
    Consume(Lot),
    Take(Lot),
}
pub struct Stock<'a> { pub things: &'a Things, pub holds: &'a [Holdings] }
pub enum Reason {
    Missing, NotHeld, NotYours, OutOfReach, NoTaker, NotAStore,
    Closed(ThingId), Ruined(ThingId), TooFew, NotUsable, NotFood, NotEquippable,
    Refused(Refuse),
}
pub fn check(world: &World, stock: &Stock, who: Stand, others: &[Stand], op: &Operation) -> Result<(), Reason>;
```

`Refuse` stays the storage error. `Reason` is what the game words; it carries the id it needs. The rules: a lot must be held by the actor (`NotHeld`, `NotYours`) or be in reach (`OutOfReach`); a give needs its receiver in `others` within reach (`NoTaker`); a store needs a store at the actor's door or inside it (`NotAStore`, `OutOfReach`); goods are `NotUsable`; a use needs food or a potion (`NotFood`); a ruined thing is `Ruined`; equipping needs a weapon, armour or tool (`NotEquippable`); a closed container is `Closed`; a count short is `TooFew`.

Callers go through it:
- App-game: `Game::stock(&self) -> Stock<'_>` (`soc.goods`, and the living things when the living world is on), and `Game::stand(&self) -> Stand`. Each of `use_item`, `give_meat`, `store_meat`, the book's confirm and the offer menu calls `check` first. A refusal becomes a toast worded in `shop.rs`, and the operation is not run. The offer menu lists only what `check` allows.
- Residents: `handle::act`, and the ledger's `sell`, `eat`, `spoil`, `make` and `fell`, and `sell_from_place`, call `check` for their lot before they move anything.
- Overmind keeps its own guards in `apply.rs`, so replays of old records still run; step C proves the two agree.

**(3) Steps.** Each step owns its files and no other step's.

| Step | Files (owner only) | Tests | Probe that shows the fault closed | Runs with |
|---|---|---|---|---|
| A. The validator | `world/src/things.rs` (the types, `check`, `Stand` moved) | `check_refuses_a_give_to_nobody_in_reach`, `check_refuses_goods_to_use`, `check_refuses_ruined_food_to_eat`, `check_refuses_a_store_away_from_its_door`, `check_refuses_a_take_from_a_closed_chest`, `check_refuses_what_another_person_holds`, `check_is_pure_over_seeded_random_states` | none: nothing changes yet | first; the rest need its signatures |
| B. The player's operations and I2's word | `app-game/src/shop.rs`, `wild.rs`, `game.rs`, and `side/book.rs` (`confirm` only) | `use_refuses_goods_with_a_word`, `book_enter_says_what_was_used`, `give_meat_refuses_out_of_reach_with_a_word`, `store_meat_with_no_meat_is_refused_before_the_operation`, `offers_list_only_what_check_allows` | `inv`, `key Down`, `key Z`, `inv` on seed 1: the loaf goes and a line says so (I2) | C, D, E after A |
| C. The agreement test | `overmind/tests/item_check.rs` (new) | `check_agrees_with_apply_on_pinned_scenarios` (Give, Store, Use, Take, Pay: `check` is Ok exactly when `apply` is Done) | none | B, D, E |
| D. Residents | `town/src/handle.rs`, `town/src/ledger.rs`, one line in `town/src/project.rs` | `eat_refuses_ruined_food`, `sell_refuses_an_item_in_a_closed_chest`, `spoil_refuses_a_tool_and_discard_keeps_the_entry`, `handle_give_checks_the_receiver_in_reach` | none; the digests must not move | B, C, E |
| E. The trade window in the probe (I3) | `app-game/src/probe.rs` only | `probe_lists_the_trade_rows` | `goto inn`, `goto 2,3`, `walk n tiles=1`, `act`, `key Z`, `state`: the buy and sell rows with prices appear | B, C, D |
| F. Coordinator | none | `gate.ps1 -Full` | the catalogue rows I1, I2, I3 set in section 9 | last |

Step D splits `spoil` in two: a food check, and `discard` for the tool strip in `project.rs:1042`. `discard` writes the same `Entry::Spoiled`, so the ledger and its digests do not change. Step B shares the book's `confirm` with lane G's book work (3G4 and 3G5 own the rest of `side/book.rs`): B changes that one function and 3G5 starts after it. Step E touches only `probe.rs`, so it shares no file with B. I2 is listed under 3G5 in section 9, but its word is the same path as row 1, so 3G2 closes the word and 3G5 keeps the book's mouse work.

**What step C found (2026-12-15).** `check` and overmind's `apply` agree on 16 pinned cases (give, store, use, take; pay is not compared, since an operation of `check` carries no coins). They disagree on 7, kept as ignored tests in `overmind/tests/item_check.rs`; in every one `apply` lets through what `check` refuses, or clamps where `check` allows:

| Case | `check` | `apply` | Kind |
|---|---|---|---|
| a give out of reach | NoTaker | Done | expected: overmind has no places, so `check` stands in front of it |
| a store away from the door | OutOfReach | Done | expected, the same |
| a give of nothing | TooFew | Done | a fault of `apply`: an operation that moves nothing should not count as done |
| a store into the tavern | NotAStore | Done | a fault of `apply` |
| a use of a knife | NotFood | Done | a fault of `apply` |
| a take from land when nothing is held | NotHeld | Done | a fault of `apply` |
| a take of five from fewer | Ok | Clamped | a fault of `check`: it should say TooFew, or allow a part and say so |

The five faults go to 3G3 ("nothing lost, nothing doubled"), which checks the totals against the ledger and is the packet that may change what `apply` does; until then `check` stands in front of every caller in the game and the town (steps B and D), so no caller reaches the faults of `apply`.

**How 3G3 closed them (2026-12-15).** A give of nothing is now Dropped by `apply`. A take above `world::things::MAX_TAKE` (4) is refused whole by both (`check`: TooFew, `apply`: Dropped), not clamped: the ledger then sees what was asked. A take of a count from the land is the spoils of a kill (`hunt`), so refusing it in `apply` would end hunting; the fault was in `check`, which now bounds it (1 to `MAX_TAKE`) instead of asking for it in hand. The use of a knife was a mistake of the case: overmind's `Use` of a weapon or armour is the wield toggle, which `check` knows as `Equip`; both allow it. A store into a place that is not a store cannot be refused by `apply`, since `Op::Store` names no place; it stays with the two expected cases, `check` standing in front. No state hash moved (seeds 1 to 5, 10 days).

**The balance of 3G3 (2026-12-15).** `uknown-headless --player-script all --days 30 --seed N` puts a scripted player in the living town (the slot after the townsfolk, 80 coins and a kit) and, every day at fixed hours, does take, buy, give, store, use, sell, eat and equip of counted items (through overmind's operations) and buy, eat, drop, take and give of a physical thing (through the ledger and `town::handle`; drop and take of things exist only there, the book has no drop). At each midnight the total of coins (every ledger account), of each item (everyone's holdings and the common store) and of each thing (wherever it lies) is compared with the previous day's total plus what the entries say (Init, Mint, Sink, Made, Felled, Import, Eaten, Spoiled) and, for counted items, what `Society::flow` says `apply` made (a take) and used up (food, potions). A difference is printed with its kind, day and the last six operations, and the run exits 1. Seeds 1 to 5, 30 days: no difference. The check reads, and `Society::flow` is neither hashed nor saved.

- Done (3G2): `sell_from_place` (`reply.rs`) goes through `check` as a take by the seller; a place's keeper (`Person.work`) takes its stock from anywhere inside, opening its closed containers, and anyone else is refused (`NotYours`).
- The worn axe of seed 1, day 43: `spoil` refused it (`Store(Different)`, the tool test), so `axe_of` could not replace it. It now calls `discard`, which writes the same `Spoiled` entry.

**(4) What moves.**
- Golden values: none expected from A, C, D or E's logic, since no operation changes state. The golden transcript `golden/headless-probe.txt` and the digests in `docs/ui-baseline/digests*.csv` move only where a new line or toast enters them (B and E). The coordinator re-records them once with `UPDATE_GOLDEN=1`; a worker leaves them and says so in its report.
- State hashes: `pwsh -NoProfile -File scripts/gate.ps1 -Measure -Days 10` (seeds 1 to 5), run before step A and after each merge. This packet did not record the baseline. Expected: identical. If a hash moves, one operation that was allowed is now refused, and the report names it; that is a finding, not an error to hide.
- Pictures: none. Layout does not change; the new words and the trade rows are text, checked by the probe.
- Why: 3G2 changes no state. It refuses only what the operations already refuse or what the pointer already forbids, and it adds the reasons that are missing. Unifying the store's two records (row 5) is left to 3G3, since it changes the store's count.
