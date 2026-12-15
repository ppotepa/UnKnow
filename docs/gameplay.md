# Gameplay: world, graphics, interface, and where the code stands

Status: 2026-12-15. The owner's brief for refining the game, condensed, with the state of implementation of each requirement. The state was read from the code and from pictures taken on 2026-12-14 and 2026-12-15; where nothing was looked at it says **not audited**. Update the state with the work.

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
| 3 | One procedural asset engine with a hierarchy (terrain, vegetation, architecture, characters, creatures, items, lighting, particles, interface assets), shared style, seed, layers, variants, levels of detail, cache, atlases, tests per category, export and preview; an Asset Studio tool | partial | The crate `art`: ground, plants, buildings (wall, roof, door, window, fence), people, beasts, things, effects, a scene; deterministic. Three preview programs (`closeup`, `measure`, `study`). No lighting, particles or interface assets; no studio tool; cache and atlases not audited |
| 4 | A modular character generator in layers (body, skin, face, hair, clothing, armour, headwear, accessories, held equipment, animation state); changing equipment shows at once; portraits from the same parameters | partial | Layers exist: figure, head, torso, equipment, portrait, all from one description. Whether a change of equipment shows on the figure at once: not audited |
| 5 | Animation states tied to the real state: idle, walk, run, talk, listen, work, carry, chop, attack, defend, hit, stunned, sleep, death; idle out of step; animals too | partial | Breathing and blinking out of step per person; a walk cycle in four facings. Nothing for talk, work, carry, chop, attack, hit, sleep or death. Animals: not audited |
| 21 | Palettes: every terrain recognisable without colour (contrast, texture, edges, moving water); the same scenes under every palette; a generated reference sheet; contrast tests for a new palette | partial | Palettes: daylight, dusk, mono, night and blends between them. A sheet example exists in `present`. Contrast tests and the mono fault (water against grass): not audited |
| 22 | Typography with character: try technical, retro and pixel faces; check licence and glyph coverage; a system of sizes, spacing and hierarchy | differs | One 8-pixel font made by the project's own code, 95 printable ASCII glyphs; characters outside it draw as "?". Decision 24 forbids outside fonts (open question d in the foundation) |
| 23 | A continuous day and night: dawn, day, dusk, night, changing gradually; ready to tie to schedules, opening hours, rest; time shown in the world's own style | partial | A clock, parts of the day, palettes that blend between night and day, lit windows at dusk and night where someone is awake inside. Whether the change is gradual in play: not audited. The clock is shown as numbers |
| 24 | Light and shadow: global light by the time of day, shadows of buildings and trees that change length and direction, local lights (windows, lamps, torches, fires), light stopped by obstacles | missing | Lit windows only; shading drawn into the sprites |

### World

| # | Requirement | State | What exists |
|---|---|---|---|
| 6 | A town that functions, not a scatter: districts, roads, public spaces, homes, shops, farms, services, nature; every building has an entrance, a road and room to use | partial | `genesis`: a layout, roads, people with homes and work, names. Tests on roads and reachability exist. Districts and "lived-in" structure: not audited |
| 7 | Collisions: walls, corners, doors, entering and leaving, decorations, navigation, layers, roofs hiding figures; picture, collision and navigation from one definition of the object | not audited | Walkability is decided by the terrain and by rooms (`world`, `app-game::room`); the pointer and the probe plan paths with the same test. No audit of walking through walls has been made |
| 8 | Fences joined by their neighbours: horizontal, vertical, corners, ends, T-joints, crossings, gates, posts, broken parts; the same mechanism for roads, walls, rivers, shores | partial | A fence piece is drawn from its four neighbours. Gates, broken parts and the same mechanism for other things: not audited |
| 18 | Objects that can be used through one general mechanism of capabilities: tree (look, fell), bush, flowers, stone, door, chest, bed, chair, well, fire, table, fence, gate | partial | The player's actions are a fixed list: talk, trade, listen, give, hand to the stores, read, strike, enter, intrude, leave; tables and shelves can be examined. No general mechanism of capabilities per object |
| 19 | Item operations told apart and validated (drop, place, give, store, equip, use, consume): range, receiver, state; nothing lost or duplicated | partial | The world's things can be moved, split, merged, consumed, worn and owned, with a check of the whole (`world::things`); the town's ledger records every change. The reported fault (giving an item to a door): not audited |
| 20 | Combat that can be read: start, target, attack, damage, end; animations of attack, hit, dodge; damage marks; the enemy's portrait; states such as "stunned" shown and named clearly | missing | An action "strike" and beasts drawn in the world. No presentation of a fight was found |
| 27 | Tests over many seeds that find: unreachable buildings and doors, wrong collisions, broken fences and roads, objects inside objects, people outside reachable ground, stuck navigation, missing sprites, bad palettes, unreachable interactions, lost or duplicated items, slower runs; each fault with its seed and a minimal scenario; reference pictures | partial | About 1,300 tests in the code (971 ran in the last full run of 2026-12-14, one failing in `audio`); digests of whole runs; reference pictures at two sizes with a script that compares them; road and reachability tests in the generator. Not one suite organised by the list above |

### Screen and controls

| # | Requirement | State | What exists |
|---|---|---|---|
| 9 | The whole window and real full screen: 16:9, 16:10, 21:9; adjustable zoom; a camera that follows smoothly and may lead in the direction of movement; pixel art scaled correctly; the interface scaled apart; the field of view extended, not stretched | partial | Full screen at the screen's resolution; the frame is the screen divided by a whole number; F11 switches. No zoom control; camera lead not built; the interface does not scale apart |
| 10 | The interface redesigned: three layouts compared (a full-screen world with a minimal HUD; a world with an optional right panel; a world with temporary overlays), by legibility, ergonomics, space and ease; diagnostic elements out of the player's view | differs | A study compared ways to build the interface, and the owner chose a permanent split of 60 to 40 (decision 40). A chat dock at the foot was added later across the full width. The three layouts of the brief were not compared (open question e) |
| 11 | Tab opens a character menu with tabs: inventory, equipment, character, quests, journal, perhaps people and map; clicking, dragging, equipping, using, details, dropping; the change shows on a preview of the figure; every item has a name, icon, category and use; the starting 40 coins and the loaf have a purpose | partial | A book in the side with five pages: self, things, people, requests, journal, opened by C, I, P, R, J; Tab moves between world, book and chat. No equipment page, no dragging, no preview of the figure; item descriptions were lost in the last rebuild |
| 12 | The mouse everywhere: hover and click on every element; left click selects or acts, right click opens the actions of that object; click to move and walk up to the object first; W, A, S, D kept; Shift runs; Enter confirms; Esc closes; F11 full screen | partial | Click, right click and wheel; click to move with a planned path and arrival before the action; W, A, S, D, Enter, Esc, F11; Shift is the run key. Hover on every element: not audited |
| 13 | Animated context marks: fade, pulse, scale, float, highlight under the cursor, cursor change, confirmation, dimming of what is unavailable; a cycle hidden, available, hovered, selected, executing, done or failed | partial | A ring with the keys that work on the nearest target; signs over heads that grow in. No full cycle of states |
| 14 | Unknown people are recognised by look or a general description; the name appears once learnt; a small panel on hover, approach or talk with portrait, learnt name, seen state, actions; the same in a fight; nothing the player should not know | built | Descriptions until a name is learnt; a focus card with portrait and actions; an audit of what the interface gives away, with four leaks fixed. Open: a name a villager says in typed talk is not learnt ([chat-english-analysis.md](chat-english-analysis.md)) |
| 15 | Dialogue windows: animated opening, height by content, word wrap, a limit on width, scrolling, an optional typewriter effect with skip, answers by mouse and keys, the speaker marked, a portrait, the history of the talk; drawing kept apart from what generates the text | differs | Talk is typed in a chat dock (decision 42); there is no dialogue window. The stream wraps and scrolls. Faults of the dock are listed in the chat analysis |
| 16 | Talk between villagers visible in the world: far away a dimmed bubble with moving dots; clearer as the player nears; states out of range, detected, partly heard, fully heard, ended; bubbles that do not pile up | partial | Bubbles; a mark for talk seen and not heard; words lost with distance; a dotted outline for a whisper. Bubbles do not avoid each other or the hint cards; a bubble stays a fixed time whatever its length |
| 17 | The town's board as its own handsome screen, like a local paper or pinned papers; tabs news and rumours, jobs, requests, marketplace; each notice with layout, author, text, date, category, perhaps a portrait; reading leads to the author without starting a task; new notices marked; reading, noting and accepting are different things | partial | A window over the world with pages; authors shown as the player knows them. At most six notices; no paper style; the difference between reading, noting and accepting: not audited |
| 25 | Speeds apart: simulation, world time, the player's movement, the villagers' movement, animation, drawing; developer controls for each; a developer view of collisions, paths, interaction points, ids, seed, timings; none of it visible in ordinary play | partial | F4 runs the simulation 60 times faster (the brief's "Fast"); a developer overlay on F2 and a `--dev` profile; a warp of the starting time; the probe and the runs without a window. One switch, not six separate speeds. The reported fault (fast time does not speed the player): not audited |
| 26 | Names the player can understand: "Standing", "Office", "Town mood" do not say what they mean; keep apart reputation, trade, social position, relations, physical condition, emotional state; no internal names on screen; reconsider showing the town's mood at all | not audited | All three terms are still in the code; where the player sees them was not checked |

## 3. Order of work

The brief's own order. Regression tests run after every step, not only at the end.

| Step | Priority | Scope | State |
|---|---|---|---|
| R01 | P0 | Audit of the code; reproduce the faults | not done; no catalogue of confirmed faults exists |
| R02 | P0 | Collisions, doors, fences, navigation | not audited |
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
| R14 | P2 | Palettes and legibility | not audited |
| R15 | P2 | Day and night, light, shadow | started: lit windows |
| R16 | P2 | Optimisation and developer tools | partial |
| R17 | P0 | Final integration and regression tests | not done |

## 4. What the brief asks for before building

| Deliverable | State |
|---|---|
| An audit of the code and architecture | missing |
| A catalogue of confirmed faults | missing |
| A graph of how the systems depend on each other | missing; the foundation has a table of parts |
| An analysis of the existing generators | missing |
| A comparison of asset resolutions | exists: [art-study](art-study/README.md), without 64 pixels and without timings |
| Proposals for rebuilding the interface | made, and one chosen; not the three of requirement 10 |
| A plan of modules | missing |
| Acceptance criteria for each step | missing |
| A strategy of automatic tests | partial: digests, reference pictures, the probe |
| A baseline of performance | not audited |

## 5. When it is done

The player moves through the world without thinking about it, works the interface with the mouse, gets to know people, uses the inventory, changes equipment and sees it, enters buildings, acts on the environment, and sees the result of each action. The world is varied, animated, lit and generated by consistent rules.

## 6. What to do first

The packets for all of this, in order and with their owners, are lane G of [masterplan.md](masterplan.md).

1. **R01, the audit.** One pass over requirements 7, 19, 21, 25 and 26 and every "not audited" above, by play through the probe and by pictures, ending in a catalogue of confirmed faults, each with a seed and the steps to see it. This document is then corrected from it.
2. **R02 to R04**, from the catalogue: collisions and doors, the mouse on every element, item operations.
3. The owner's choice between a permanent side and a world that fills the screen (open question e), before more interface is built.
4. Then the order of section 3.
