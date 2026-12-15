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
| 3 | One procedural asset engine with a hierarchy (terrain, vegetation, architecture, characters, creatures, items, lighting, particles, interface assets), shared style, seed, layers, variants, levels of detail, cache, atlases, tests per category, export and preview; an Asset Studio tool | partial | The crate `art`: ground, plants, buildings (wall, roof, door, window, fence), people, beasts, things, effects, a scene; deterministic. Three preview programs (`closeup`, `measure`, `study`). No lighting, particles or interface assets; no studio tool; no cache or atlas exists (read from the code, 2026-12-15) |
| 4 | A modular character generator in layers (body, skin, face, hair, clothing, armour, headwear, accessories, held equipment, animation state); changing equipment shows at once; portraits from the same parameters | partial | Layers exist: figure, head, torso, equipment, portrait, all from one description. Whether a change of equipment shows on the figure at once: not testable, the book has no equipment page and nothing can be worn (audit L10) |
| 5 | Animation states tied to the real state: idle, walk, run, talk, listen, work, carry, chop, attack, defend, hit, stunned, sleep, death; idle out of step; animals too | partial | Breathing and blinking out of step per person; a walk cycle in four facings. Nothing for talk, work, carry, chop, attack, hit, sleep or death. Animals: a small grey boar and tiny brown shapes that cannot be told apart (audit L9) |
| 21 | Palettes: every terrain recognisable without colour (contrast, texture, edges, moving water); the same scenes under every palette; a generated reference sheet; contrast tests for a new palette | partial | Palettes: daylight, dusk, mono, night and blends between them. A sheet example exists in `present`. No contrast test. The mono fault is confirmed: water and grass have almost the same tone and are told apart only by ripples (audit L2); the side does not take the palette (L3) |
| 22 | Typography with character: try technical, retro and pixel faces; check licence and glyph coverage; a system of sizes, spacing and hierarchy | differs | One 8-pixel font made by the project's own code, 95 printable ASCII glyphs; characters outside it draw as "?". Decision 24 forbids outside fonts (open question d in the foundation) |
| 23 | A continuous day and night: dawn, day, dusk, night, changing gradually; ready to tie to schedules, opening hours, rest; time shown in the world's own style | partial | A clock, parts of the day, palettes that blend between night and day, lit windows at dusk and night where someone is awake inside. The change is in steps, not gradual, and dawn looks like noon (audit L1). The clock is shown as numbers |
| 24 | Light and shadow: global light by the time of day, shadows of buildings and trees that change length and direction, local lights (windows, lamps, torches, fires), light stopped by obstacles | missing | Lit windows only; shading drawn into the sprites |

### World

| # | Requirement | State | What exists |
|---|---|---|---|
| 6 | A town that functions, not a scatter: districts, roads, public spaces, homes, shops, farms, services, nature; every building has an entrance, a road and room to use | partial | `genesis`: a layout, roads, people with homes and work, names. Tests on roads and reachability exist. On five seeds every door is reachable from the square and every room spot but one is reachable (audit, section 9). Districts and a lived-in structure: none; one cluster around a square |
| 7 | Collisions: walls, corners, doors, entering and leaving, decorations, navigation, layers, roofs hiding figures; picture, collision and navigation from one definition of the object | partial | Walkability is decided by the terrain and by rooms; the pointer and the probe plan with the same test. Audited 2026-12-15: about 2,480 bumps into solid tiles on five seeds, none passed; faults W1 to W7 of section 9 (the feet reported on the solid tile after a bump, leaving a room needs a tap back, shut doors silent), repaired in 2G1 and 2G2. Layers (2G3): what stands on a tile (tree, rock, fence, well, stall, wall, roof, door; a table of heights measured from the art) is drawn in one list with the ring, the board post, beasts, people and their signs, sorted by base, so it covers a figure behind it where they overlap; indoors unchanged. No art reaches above its own tile yet, so the effect is small until art with an overhang exists |
| 8 | Fences joined by their neighbours: horizontal, vertical, corners, ends, T-joints, crossings, gates, posts, broken parts; the same mechanism for roads, walls, rivers, shores | partial | A fence piece is drawn from its four neighbours. Joints are drawn whole on the seed 1 farms (audit L12). Gates and broken parts do not exist; roads, walls and rivers do not share the mechanism (read from the code) |
| 18 | Objects that can be used through one general mechanism of capabilities: tree (look, fell), bush, flowers, stone, door, chest, bed, chair, well, fire, table, fence, gate | partial | The player's actions are a fixed list: talk, trade, listen, give, hand to the stores, read, strike, enter, intrude, leave; tables and shelves can be examined. No general mechanism of capabilities per object |
| 19 | Item operations told apart and validated (drop, place, give, store, equip, use, consume): range, receiver, state; nothing lost or duplicated | partial | The world's things can be moved, split, merged, consumed, worn and owned, with a check of the whole (`world::things`); the town's ledger records every change. Giving an item to a door cannot be done: no give action exists except meat. Fault I1: a purchase in the trade window gives the goods and takes no coins (section 9) |
| 20 | Combat that can be read: start, target, attack, damage, end; animations of attack, hit, dodge; damage marks; the enemy's portrait; states such as "stunned" shown and named clearly | missing | An action "strike" and beasts drawn in the world. No presentation of a fight was found |
| 27 | Tests over many seeds that find: unreachable buildings and doors, wrong collisions, broken fences and roads, objects inside objects, people outside reachable ground, stuck navigation, missing sprites, bad palettes, unreachable interactions, lost or duplicated items, slower runs; each fault with its seed and a minimal scenario; reference pictures | partial | About 1,300 tests in the code (971 ran in the last full run of 2026-12-14, one failing in `audio`); digests of whole runs; reference pictures at two sizes with a script that compares them; road and reachability tests in the generator. Not one suite organised by the list above |

### Screen and controls

| # | Requirement | State | What exists |
|---|---|---|---|
| 9 | The whole window and real full screen: 16:9, 16:10, 21:9; adjustable zoom; a camera that follows smoothly and may lead in the direction of movement; pixel art scaled correctly; the interface scaled apart; the field of view extended, not stretched | partial | Full screen at the screen's resolution; the frame is the screen divided by a whole number; F11 switches. No zoom control; camera lead not built; the interface does not scale apart |
| 10 | The interface redesigned: three layouts compared (a full-screen world with a minimal HUD; a world with an optional right panel; a world with temporary overlays), by legibility, ergonomics, space and ease; diagnostic elements out of the player's view | differs | A study compared ways to build the interface, and the owner chose a permanent split of 60 to 40 (decision 40). A chat dock at the foot was added later across the full width. The three layouts of the brief were not compared (open question e) |
| 11 | Tab opens a character menu with tabs: inventory, equipment, character, quests, journal, perhaps people and map; clicking, dragging, equipping, using, details, dropping; the change shows on a preview of the figure; every item has a name, icon, category and use; the starting 40 coins and the loaf have a purpose | partial | A book in the side with seven pages: self, things, people, requests, journal, gear and, since 3G7, a map (the town's places the player has seen or entered, named, with the player's position; a home is shown only as a house), opened by C, I, P, R, J, G, M or a click on the tab; the wheel over the book moves the chosen row; Tab moves between world, book and chat. The Gear page (3G4) and, since 3G5, the mouse: a click chooses, a second click uses or equips, a drag onto the card equips or uses and onto the world drops; the card's portrait shows what is worn and held. The figure in the world does not yet show them, a dropped item lies in `Game::ground` and cannot be picked up, |
| 12 | The mouse everywhere: hover and click on every element; left click selects or acts, right click opens the actions of that object; click to move and walk up to the object first; W, A, S, D kept; Shift runs; Enter confirms; Esc closes; F11 full screen | partial | Click, right click and wheel; click to move with a planned path and arrival before the action; W, A, S, D, Enter, Esc, F11; Shift is the run key. Hover and clicks not audited: they need a real window (the owner's check, section 8) |
| 13 | Animated context marks: fade, pulse, scale, float, highlight under the cursor, cursor change, confirmation, dimming of what is unavailable; a cycle hidden, available, hovered, selected, executing, done or failed | partial | A ring with the keys that work on the nearest target; signs over heads that grow in. No full cycle of states |
| 14 | Unknown people are recognised by look or a general description; the name appears once learnt; a small panel on hover, approach or talk with portrait, learnt name, seen state, actions; the same in a fight; nothing the player should not know | built | Descriptions until a name is learnt; a focus card with portrait and actions; an audit of what the interface gives away, with four leaks fixed. Open: a name a villager says in typed talk is not learnt ([chat-english-analysis.md](chat-english-analysis.md)) |
| 15 | Dialogue windows: animated opening, height by content, word wrap, a limit on width, scrolling, an optional typewriter effect with skip, answers by mouse and keys, the speaker marked, a portrait, the history of the talk; drawing kept apart from what generates the text | differs | Talk is typed in a chat dock (decision 42); there is no dialogue window. The stream wraps and scrolls. Faults of the dock are listed in the chat analysis |
| 16 | Talk between villagers visible in the world: far away a dimmed bubble with moving dots; clearer as the player nears; states out of range, detected, partly heard, fully heard, ended; bubbles that do not pile up | partial | Bubbles; a mark for talk seen and not heard; words lost with distance; a dotted outline for a whisper. Bubbles do not avoid each other or the hint cards; a bubble stays a fixed time whatever its length |
| 17 | The town's board as its own handsome screen, like a local paper or pinned papers; tabs news and rumours, jobs, requests, marketplace; each notice with layout, author, text, date, category, perhaps a portrait; reading leads to the author without starting a task; new notices marked; reading, noting and accepting are different things | partial | A window over the world with pages; authors shown as the player knows them. At most six notices; no paper style; reading, noting and accepting are not told apart: the window only reads (audit L7; 18 notices exist on seed 1 where six are shown at once, with a scroll mark) |
| 25 | Speeds apart: simulation, world time, the player's movement, the villagers' movement, animation, drawing; developer controls for each; a developer view of collisions, paths, interaction points, ids, seed, timings; none of it visible in ordinary play | partial | F4 runs the simulation 60 times faster (the brief's "Fast"); a developer overlay on F2 and a `--dev` profile; a warp of the starting time; the probe and the runs without a window. One switch, not six separate speeds. Fast time speeds the player three times while the world runs sixty times faster, so a walk of five tiles costs 27 game minutes against one (audit L11): likely the fault the brief means |
| 26 | Names the player can understand: "Standing", "Office", "Town mood" do not say what they mean; keep apart reputation, trade, social position, relations, physical condition, emotional state; no internal names on screen; reconsider showing the town's mood at all | partial | The three terms show only in the developer overlay (F2), not in ordinary play; the side's Self page has none (audit L8; the overlay itself was not seen in a picture) |

## 3. Order of work

The brief's own order. Regression tests run after every step, not only at the end.

| Step | Priority | Scope | State |
|---|---|---|---|
| R01 | P0 | Audit of the code; reproduce the faults | done 2026-12-15: the catalogue is section 9 |
| R02 | P0 | Collisions, doors, fences, navigation | audited: collisions hold; faults W1 to W7 |
| R03 | P0 | Mouse and validation of interactions | partial |
| R04 | P0 | Inventory and item operations | partial |
| R05 | P1 | Camera, resolution, full screen | done, except zoom and interface scale |
| R06 | P1 | Interface redesign and typography | built another way (decision 40) |
| R07 | P1 | Inventory, equipment, journal, quests | partial |
| R08 | P1 | Dialogues, icons, portraits | partial; dialogue replaced by typed chat |
| R09 | P1 | Procedural asset engine | partial |
| R10 | P1 | Character and equipment generator | partial |
| R11 | P2 | Animations of people and creatures | started: idle and walk |
| R12 | P2 | Use of the environment; combat | started; combat missing |
| R13 | P2 | The board | partial |
| R14 | P2 | Palettes and legibility | audited: faults L2 to L4 |
| R15 | P2 | Day and night, light, shadow | started: lit windows |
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
| A plan of modules | missing |
| Acceptance criteria for each step | missing |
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

Each step is accepted when every line of its row holds. "Probe" means a script of probe commands whose text output is compared; "seeds" means the suite of 50 seeds of requirement 27; "pictures" means the two reference sizes (640x480 and 960x540) reviewed with the ui-review checklist.

| Step | Accepted when |
|---|---|
| R01 | a catalogue of confirmed faults exists, each with a seed and steps; no "not audited" is left in this document |
| R02 | for every object kind one definition answers drawing, collision and navigation; on the seeds no player, villager or pointer test disagrees with the picture; every door can be passed both ways; every fence joint has a sheet; no fault of the catalogue's world section is open |
| R03 | every element that shows an action answers the mouse; right click on any object lists its actions; a test fails if a shown key or action does nothing |
| R04 | every item operation is checked in one place with a reason on refusal; 30 days on 5 seeds with a scripted player doing each operation balance in the ledger |
| R05 | zoom in whole steps; the camera leads movement; 16:9, 16:10 and 21:9 widen the view without stretching; the interface scale is apart from the world's; pictures at three shapes |
| R06 | the owner's layout is built as its mock-up; one typographic system (sizes, spacing, hierarchy) is used by every widget; a sheet of every size and glyph; typed letters beyond ASCII draw |
| R07 | the book has character, equipment, requests, journal, people and map pages, each reachable by key and mouse; every item has name, icon, category and use; equipping changes the figure at once |
| R08 | the chat scrolls back, marks the speaker with a portrait, and has the optional letter-by-letter effect that a key skips |
| R09 | every asset category of requirement 3 has a sheet; the same seed gives the same bytes; the studio draws any asset by seed |
| R10 | every layer of the figure exists; 32 people with portraits on one sheet look different; an equipment change shows at once |
| R11 | every state of requirement 5 has its animation; the probe's state matches the frame shown |
| R12 | every object of requirement 18 offers and performs its actions; a fight with the boar is readable from start to end in pictures and probe |
| R13 | the board is its own screen with tabs, authors, dates, categories and new marks; reading, noting and accepting are three actions |
| R14 | a contrast test runs for every palette; every terrain is told apart without colour |
| R15 | day and night are continuous and tied to opening hours; light from windows, lamps and fires is stopped by walls; shadows change with the hour; pictures every game hour |
| R16 | each speed is set alone; the developer view shows collisions, paths, interaction points, ids, seed and timings, and none of it shows in ordinary play; no frame is slower than the baseline |
| R17 | the seeds, the regression pictures, the probe acceptance script of section 5 and the release size all pass |

**Strategy of tests.** Unit tests per crate for rules; the probe for behaviour, as text compared between runs; the digests of `docs/ui-baseline` for the state of a run; reference pictures for layout only; the seed suite (requirement 27) for generation; a ledger balance for items. A test that needs a person at the keyboard (the real window, requirement 9) is a checklist for the owner, run at gate 0 and gate 8.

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
| L1 | 23 | Day and night change in steps; dawn is almost as bright as noon (world brightness: noon 141, dusk 122, night 115, dawn 135) | `--warp` to 05:00, 06:30, 08:30, 18:30 | visible | 7G2 |
| L2 | 21 | In the mono palette water and grass have almost the same tone | probe `--palette 2`, `goto 9,22`, `shot` | visible | 7G1 |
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
| L8 | 26 | Standing, office and town mood show only in the developer overlay | F2 | minor | 4G5 |
| L9 | 20 | A fight is a toast; animals cannot be told apart | `--at lair`, act | minor | 6G2, 6G4 |
| L10 | 4 | Nothing can be worn; the book has no equipment page | the shop | minor | 3G4, repaired 2026-12-15 (the Gear page; wearing is shown, the mouse is 3G5) |
| L11 | 25 | Fast time speeds the player 3 times against the world's 60 | F4 | minor | 7G5 |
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
