# Log

What was done in this project, newest first. Entries before the document cleanup of 2026-12-15 link documents that were removed then; they are in the git history up to commit `cde4004`.

## 2026-12-17 · Research: focus, listening and a dictionary of concepts (lingua.md section 16)

- Asked by the owner: attention of villagers in a talk, and a wider memory through a dictionary of concepts with organic synonyms. Three read-only studies (the conversation code, the owner's lexFlex, concepts and memory) and the literature (attentional state, centering, the givenness hierarchy, questions under discussion, spreading activation, engagement, Versu, Talk of the Town, WordNet and ConceptNet).
- Found: what was talked about is kept four times and the four do not feed each other; `know::Context.topic` and its open questions are hashed but never set; answers always say "the X"; `Member.engagement` is 100 and never lowered; a claim needs the town's gist, which holds 20 verbs and 10 items against 239 English concepts; memory is never found by concept; relations between concepts sit in six hand tables that disagree; the composer varies the words of two concepts only. lexFlex's discourse layer is mostly specified, not built; its document resolver (integer scores, a threshold and a margin) is the part worth copying.
- Proposed: one principle (memory holds meaning; synonyms only at the edges), one focus store per talk, a listening level per listener, one dictionary in `lingua`, wider memory, recall through the dictionary, joined answers, synonyms said per person; stage 9 packets 9M0 to 9L3; six decisions asked of the owner (lingua.md 16.10). Nothing built.

## 2026-12-15 · 7G3: local light at dusk and night, a faint lift in front of the windows

- `present/src/light.rs` (new): `Source` (a tile and a reach in tiles); `fade(minute)` (0 from 06:00 to 18:00, a straight fade 18:00 to 19:00, full 19:00 to 05:00, a fade 05:00 to 06:00); `falloff` (full at the source, falling with the square of the distance, 0 at the reach); `seen_by` (front side only: the tiles below the source's row, within the reach, with a clear line); `sees` (a Bresenham line on the tile grid, the two ends aside); `intensity_at` (the strongest source). Integers only. Tests: `local_light_falls_off`, `walls_stop_light`, `no_local_light_by_day`, `light_is_deterministic` (the same intensities for any order of the sources).
- `present/src/palette.rs`: the four unused indexes 28 to 31 hold the lifted ground: grass, dirt, path and field, each an eighth of the way from the ground to `WINDOW_LIT` (`LIT_GRASS` and so on; `lifted(index)`). They are computed in `light()` and scaled by `fade`, so they are black by day and at dawn before 06:00, and the 8-bit pictures of day keep their colour table. Test: `lifted_ground_is_a_faint_lift_never_brighter_than_day`.
- `art/src/lighting.rs`: `lit_pixel(f, x, y)`, an ordered dither in 4 by 4 cells: the pixel takes the lifted colour when its intensity f (0 to 256) is above its threshold, so the lifted pixels thin out to the edge of the light, with no outline. Test: `the_lift_thins_out_by_a_dither_and_never_outlines`. `ring_colour` stays for the window sprite's glow.
- `present/src/canvas.rs`: `Canvas::at(x, y)` reads a pixel.
- `app-game/src/view.rs`: `light_sources` (a window is a wall tile of a lit building's front row, reach 2; the door of a lit building whose room has a hearth, reach 3, through `world::rooms::lay`); `lift_tile` (flat tiles only, drawn in the tile loop under the figures): each pixel's intensity times the fade decides by `lit_pixel` whether it takes `palette::lifted` of its ground. Walls, roofs, doors, trees and rocks stop the light.
- The world has no lamps, torches or fires outside buildings (hearths are in rooms: the inn, the workshop and homes, seen through the door only), so none are lit; adding them would move the state hashes.
- Pictures (seed 1, `--warp` in minutes: 360 is 18:00, 480 is 20:00, 600 is 22:00; 960x540), in `D:\Temp\w-7G3-pics`: `street-1800.png` (no lift: the fade starts at 18:00), `street-2000.png` (a dither in front of the lit windows of the building right of the street and of the building on the left), `street-2200.png` (the left building's front), `inn-door-2000.png` (`--at tavern`: the inn's three lit windows and its door, the grass beside the path lifted by a dither; the path barely lifted).
- Baseline (`docs/ui-baseline/check.ps1`, not re-recorded): all 21 digests same; 50 of 52 pictures same; 2 differ, `game-winter-bell` at both sizes (20:00, the bench at night). The 07:00 pictures (`winter-dawn`, `winter-end`) are unchanged: the fade is 0 there. Pixel differences in `winter-bell`: 964 at 960x540, 298 at 640x480.
- Measured state hashes, seeds 1 to 5, 10 days (`gate.ps1 -Measure`): seed 1 b0b3444cc4289768, 2 5d716f455aece932, 3 a530cc39d374a9ed, 4 f7e23e11886407c3, 5 6dc02af4dc436b46 (all as before). `gate.ps1 -Fast`: 571 tests pass.
- Not done: the stall awnings stay bright at night (L4); shadows (7G4); the lift is one palette step, so it is faint by design; the inn's door lift on the path is barely visible.

## 2026-12-15 · 7G2: day and night continuous; the time in the world's words

- `present/src/palette.rs`: `daylight(minute)` is a smoothstep (whole numbers) from 05:00 to 08:00 and 17:00 to 20:00; `warmth` peaks at dawn and dusk; `light(minute)` blends the night, day and dusk palettes in 1/256 steps. The hour-stepped `for_hour` and `windows_lit` are gone; `PALETTES` stays for the palette key and the art tools. Tests: `light_is_continuous` (no colour moves more than 6 of 255 in a minute), `night_is_darker_than_noon`, `windows_glow_warm_at_night_and_not_by_day`, `full_day_is_the_day_palette_and_full_night_the_night_one`.
- `app-game`: `paint_palette` paints the light each frame when the palette setting is automatic. `lit_places` lights a building with someone inside who is awake, and a public place while `room::hours` says it is open (the inn). Tests: `a_window_glows_when_its_people_are_home_at_night`, `the_inn_glows_while_open` (`view.rs`).
- The header (pane `status`, side `status.rs`): the hour and the part of the day in the world's words ("early morning", "morning", "midday", "afternoon", "dusk", "evening", "night", "small hours"), refining the town's four parts. The word is left out when the place name would be cut at the narrowest strip. Tests: `the_header_names_the_part_of_the_day_in_the_worlds_words`, `the_part_of_the_day_is_told_where_the_place_has_room...`.
- Pictures: seed 1, the street, 24 game hours, `--warp` ((h+12) mod 24) * 60 minutes from the 06:00 start. In `D:\Temp\w-7G2-pics` with a contact sheet (`contact-sheet.png`). The sheet shows smooth steps, the player and paths visible at night, the lit windows of the occupied houses and the inn at 19:00 to 23:00.
- Picture baseline (`docs/ui-baseline/check.ps1`, not re-recorded): all digests same; 52 of 104 pictures differ. 48 differ only in the header's first line (the part-of-day word added after the hour, about 94 pixels). 4 differ across the frame: `winter-dawn` and `winter-end` at 960x540 and 640x480, the demo's dawn, where the palette now follows the light of the minute.
- Measured state hashes unchanged, seeds 1 to 5, 10 days (`gate.ps1 -Measure`): b0b3444cc4289768, 5d716f455aece932, a530cc39d374a9ed, f7e23e11886407c3, 6dc02af4dc436b46. `gate.ps1 -Fast`: 582 tests pass.
- Not done: lamps, torches and fires (7G3, 5G1 lighting); the stall awnings stay bright at night (L4, 7G3).

## 2026-12-15 · 4S2: answers about places come from what the person knows

- `town/src/answers/place.rs` (new; `answers` is a module with a file for each family of questions, 4S3 to 4S7 add theirs) answers "Where is the inn / the shop / the smith / Mara?", "Where can I sleep / eat / find ...?", "Where am I?" and "What is this place called?". `reply.rs` dispatches one arm (organic mode only). A resident knows the public places, their own home and work, those of the people they have met, the place they stand in, and every place a held claim puts someone at; a stranger out of doors knows none, and says "I don't know.". A person is told as seen now, or from the latest held claim with "I think" and the day when it was not today. The world is never read for an answer.
- Gaps for the language lane: the reader gives no reading for "How do I get to ...", "Who runs ...", "Which way is ...", and has no word for "far", "called", "nearby" (the line is asked about as an unknown word and never reaches a reply); the language has no compass or distance concept, so an answer names the place and gives no direction. Of the 12 lines of the corpus on places, 2 get a real answer now (before: 0); `pin_said::said_corpus_is_pinned` moves on those two lines and is not re-recorded. State hashes of seeds 1 to 5 over 10 days are unchanged.

## 2026-12-15 · Conflict markers are refused at commit

- A merge stopped on a conflict, the rest of the coordinator's command went on, and `git commit -a` committed the markers into docs/gameplay.md (found two merges later). `scripts/hooks/pre-commit` now refuses staged conflict markers (`git config core.hooksPath scripts/hooks`). Rule: a command that merges stops the chain on failure (`&&`, never `;`).

## 2026-12-15 · A re-record is checked line by line

- `scripts/golden-diff.py` masks hashes, the token form and version digits and fails if any changed golden line differs beyond them. Its first use, on 4L1a's re-record: 1,225 of 1,233 lines differed only so; 8 showed a topic chosen differently in the overmind world scenario, which the run comparison could not see. The re-record waits for the fix.
## 2026-12-15 · 3G6: the coins and the loaf have a purpose

- The first card says "You have 40 coins and a loaf. Buy at the inn's counter; give the loaf to someone who may be hungry." The inn's counter sells bread, meat and draughts; there is no stew among the counted items, so the card does not promise one.
- A person within reach offers "Give a loaf of bread" when the check allows it (`Offer::GiveBread`, `Game::give_bread`, as for the cut of meat). They answer in a line and a bubble: "Thank you, I was hungry." when the town's hunger of them is 60 or more, else "Thank you, that is kind of you."
- The journal (J) starts with the player's two firsts: "Your first purchase: a loaf of bread for 2 coins." and "You gave Lemon a loaf." (`Game::diary`, not hashed). The probe has a `journal` command for it.
- Seed 1, `goto inn`, `goto 2,3`, `walk n`, `act`, `Z`, `Down`, `E`, `E`: bought at 12:05, five minutes in; the gift at the same minute. The state hashes of the simulation are unchanged (`gate.ps1 -Measure -Days 10`); `pin::the_recorded_behaviour_of_app_game_holds` moves by the new first card and is left for the coordinator to re-record.

## 2026-12-15 · The full gate runs its tests side by side

- Each step of the gate prints its seconds and the crates compiled, and appends them to `D:\Temp\gate-times.csv`, so where the time goes is measured, not guessed.
- The first reading: of the full gate's 83 s, 78 were `cargo test --workspace` with 2 crates compiled; the 49 test binaries ran one after another, 53 s in all, the longest app-headless's 16 s, town's 11 s and lingua's 7 s.
- `-Full` now builds them once and runs 8 at a time, each in its package's folder: 29 s, and the same 1,935 tests pass as under `cargo test`.

## 2026-12-15 · Two scripts for the coordinator's routine

- `scripts/merge-worker.ps1`: merges a worker's branch, stops on a conflict with the worktree and branch kept (a branch deleted beside a conflicting merge cost a recovery through MERGE_HEAD), cleans up only after a clean merge, and runs the named crates' tests printing only failures and totals.
- `scripts/time-pair.ps1`: times two builds alternately and gives the medians and the quiet pairs' medians, since single timings on a shared machine varied by half (6.6 against 4.4 s for one build).
## 2026-12-15 · 4L1p: the probes before the frame is deleted

- `scripts/same_run.ps1` compares two builds' runs (seeds 1 to 5, 30 days, living, organic speech) on four streams with every 16-digit hash cut: the happenings and the lines said and heard (`--events PATH` of `app-headless`, which writes PATH and PATH.said and changes no hash), the chronicle and the standard output (a superset of the `gate -Measure` table). It prints the first differing row with its day. The same build twice: 20 of 20 streams equal; a scratch copy with the rest time after a quarrel changed from 3 to 4 hours: differs at the first quarrel.
- `know/tests/order_same.rs` measures the message's order against the frame's over the 7,121 frames: the order is unrelated (the verbs come in another order, and about half of the same-verb pairs swap), so 4L1a needs an explicit tie-break wherever a choice takes the first or the last of a sorted memory. `know/tests/bench_all_held.rs` times `all_held` (ignored; run in release).
- No game state changed: `gate -Measure -Days 10` gives the recorded state hashes.

## 2026-12-15 · `app-game` on MCL; a state is a message

- 3G1 done: the fields `app-game` keeps are claims, and a scan test fails if the frame is named outside four files. Pins, golden files, the picture baseline and the state hashes did not move in nine steps.
- 3S5 done in part: a candidate line carries its state as an MCL message, read through `from_message`. The plan's own message cannot yet say which shelf ("I need wheat" is about the work place's stock), so the message still travels beside the plan; 4L11 takes the rest.
- 3S8 started: only what the player tells a villager will be kept; the residents' own talk already reaches memory through telling.

## 2026-12-15 · The inventory by mouse

- 3G5: on the Things and Gear pages a click chooses an item, a second click soon after uses or equips it, a drag onto the card puts it on or uses it and a drag onto the world drops it where the player stands; each goes through `check` first, so a refusal is the key's toast. While an item is carried the card shows the character, whoever is in the ring, and the portrait shows the jerkin or coat worn and the knife, spear or bow in hand in the same frame. Drop had no operation: `Operation::Drop` exists in `check`, and the player's drop is a pile on `Game::ground` (in the hash only once something lies there), not yet a thing of the world, and nothing picks it up. The probe has `drag item=NAME to=figure|world`. The state hashes of five seeds and the baseline pictures did not move.

## 2026-12-15 · Every record replays; speech recorded and verified

- 3S9: the replay refused the speaker's own react record, 133 of 1,322 in a pinned run, because it asked every record for as many earshot entries as listeners, and a react record carries none. The replay was wrong, not the record (giving the speaker an earshot would have changed what the policy reads). Every record replays now; overmind's pins were re-recorded once, every "replay none" became "replay true" and nothing else moved but the tallies and digests. A run's record (`TOWN-RUN-4`) now carries each speech decision: the context's fingerprint, the answer and a fingerprint of the words; verifying a run fails at the first changed line and says whether the context, the answer or the words differ. `TOWN-RUN-3` still verifies.
- Selling from a place's stock goes through `check`: a place's keeper reaches its stock anywhere inside and opens its closed barrels; anyone else is refused.

## 2026-12-15 · Nothing lost, nothing doubled; the answer done

- 3G3: `--player-script all` has a scripted player buy, sell, give, store, use, eat, equip, take and drop each day, and every midnight the totals of coins, items and things must equal yesterday's plus what the ledger and the society say was made, used, minted or sunk. All five seeds balance over 30 days, with and without organic speech. Three of the five faults of `apply` that 3G2 found are closed; one was a wrong test case; one (a store into a place that is not a store) waits until `Op::Store` names the place.
- 3S7 done: the answer of every reply and self-started line is a `say` operation, the text unchanged, the time unchanged.
- The picture baseline was retaken the way `check.ps1` takes it: taken with `shot.ps1 -Game`, which now starts organic speech, 15 pictures differed on unchanged code.

## 2026-12-15 · Items checked in one place; the answer; `app-game` on MCL begun

- 3G2: every item operation of the player and of the residents asks `world::things::check` first; a refusal is worded ("That is for trade, not for use."), and the operation is not run. Using an item from the book now says what was used (I2), and the probe lists the trade window's rows (I3); one purse had already closed I1. The first version took a give across the tavern counter away; a give reaches over a counter again and not over a wall. Residents' checks were first run against an empty world, which skipped every rule that needs the map; they get the real one now. A test against overmind's `apply` found seven cases where `apply` lets through what `check` refuses: two are expected (overmind has no map), five are faults of `apply` and go to 3G3.
- 3G4: the book has a Gear page; the 40 baseline pictures were taken again for the new tab, the digests did not move.
- 3S7, five of seven steps: a reply and a self-started line now carry their answer, a `say` operation with an MCL message, worded through the adapter where it can and through the old plan where it cannot; every line said is pinned and the same text. The adapter words from the message only about half of the self-started lines (quantities, determiners, want, need to, named things fall back): that count is now the measure of 4L11.
- 3G1, six of ten steps: what the player knows, the journal, the notes, the bubbles and the conversation carry claims; app-game's pins and the pictures unchanged.

## 2026-12-15 · The context of a decision; `town` half on MCL; two designs

- 3S9: two commits. The replay fault of 3S2p: the speaker's own react record was built with an empty earshot while `reading.heard_by` counted the listener's; the replay was wrong: the speaker's situation carries no earshot list by design (changing it would change the policy's input and the chronicle's SIT lines), so `replay.rs` now ties the count to the list in a decide record only and demands no list in a react record. A run record `TOWN-RUN-4` carries the speech decisions (`TOWN-SAID-1` rows, `town/src/said_record.rs`); verification re-runs and compares each at its line; `TOWN-RUN-3` still loads. `Op::say_record` keeps what the reverse of `say_operation` loses.
- 3S6: before a person speaks, the town builds the context of the decision: numbered records of thirteen kinds (self, facing, near, thing, place, heard, memory, relation, open, need, feeling, now, candidate), at most 64, and a fingerprint over them sorted by content, so their order changes nothing. It is built only when something could be said (building it at every look made a run ten times slower) and nothing reads it yet: 3S7 will answer from it and 3S9 will record the fingerprint. The first version kept the reply's fingerprint in a thread-local; it now travels on the turn.
- 3S4 done: `town` carries claims in ten steps (pins, the builders, intents and their record, weighing, acting, the board, reasons and telling, requests and the dispute, the group telling, the weighing door and the reports); every state hash equal after each. Two workers wrote the same helper at once (`question_of`); it is one function now. The frame stays where it is stored, hashed or copied, for 4L1.
- The designs of 3G1 (`app-game` on MCL, lingua.md 13.5) and 3G2 (item operations in one place, gameplay.md 9) are written. The probe confirms that one purse closed fault I1; I2 and I3 are open.

## 2026-12-15 · One purse; `talk`, `phrase` and `chronicle` on MCL

- 3S10: a person has one purse. `overmind` cannot see the town's ledger, so its holdings keep a mirror of the coins, and `Life::one_purse` turns every change of the mirror into ledger entries after each step that can move coins, then writes the balance back. The first version made unmatched changes into mints and sinks; the review found that a trial wage, request rewards and the rescue fee went through that hole and that two payments in one step could be paired with the wrong people. Now an unmatched change is a fault: a test drives a window purchase, a reward, a trial shift and a winter bed through a real game and finds none; the only mint is the adoption at day 0. Golden values re-recorded once (the road rows and the eight lines).
- 3S3: `talk`, `phrase` and `chronicle` carry claims; the chronicle's lines of a real run are pinned and stayed the same text.
- 3S4 and 3S6 started: `town` on MCL is designed (13.4), and the context builder is being built.

## 2026-12-15 · `know` and `overmind` on MCL; register and manner in the wording

- 3S1 and 3S2 are done: `know` and `overmind` keep a claim (an MCL message with its frame as the view) beside every frame they hold, compare and blur on the message, and read and hash the view. Twenty-one steps by workers, each merged alone; after every one the state hashes of five seeds, the pins (1,626 lines for `know`, 260 KB for `overmind`) and the golden values stayed the same. The design's aims for the count of the frame's names were wrong: `know` went from 127 to 93 (the public doors alone hold 36), `overmind` rose from 119 to 130 with its twins. The rest goes when 4L1 deletes the frame. Nothing ran slower; `Society::bears` got faster behind a filter on the views.
- Found on the way: 133 of 1,322 recorded decisions of a pinned run do not replay (the speaker's own reaction is recorded with an empty earshot; for 3S9); a mutter's "I need wheat" is claimed against the work place's state, not the speaker's (for 3S5's second half, after 3S7); two examples of the corpus said Bad where the legend has Tired (corrected; the composer's Rest also says "tired", a collision to settle).
- 3S5, first half: a state is an MCL fact of having.
- 4L9: certainty, source and register in the wording ("I think", "I guess", "Mara told me that ..., I think", families of formulas in four registers). 4L10, under review repairs: whole, short and broken speech.

## 2026-12-15 · The town's faults closed, joined clauses, the first steps of `know` on MCL

- Wave W is finished. W9 closed the five faults of the food chain: almost every meal is now eaten from the home chest (871 of 900 in 30 days on five seeds), the till holds a day of meals, stews stack, the oven fires only when the bread has a place, and the host pays out the day's takings read from the ledger since the last wages. The review found that wages between hosts and sales in talk were miscounted, and the coordinator found that the wage mark was not saved (a game loaded mid-day paid differently); the living save is at version 2.
- W10 gave hostility a natural source: a heated talk insults both speakers, a broken promise the one promised. Resentment did not fade at first (303 resentful pairs at day 90 on one seed); it now has a half-life of 30 days. Curt answers rose from about 10 to 164 a seed in 30 days, all from willingness lowered by quarrels.
- Golden values re-recorded once for W9 and W10: the road rows of the probe, the eight lines of speech and the UI digests; the rows without the living world stayed the same. `gate -Full` passes.
- 4L8: the composer joins clauses (and, but, so, because; if in three kinds; reported speech; want ... to; lists): 72 of 82 meanings of the corpus composed, from 60. The review caught "I want to be ready" for "I want the bread to be ready", "it" for a person and "if it was"; repaired before the merge.
- 3S1, `know` on MCL, is designed in lingua.md 13.1 (a claim keeps its frame as the view: the view is read, the message changed; no hash moves until the frame is deleted in 4L1) and built in steps: 3S1p pins the present behaviour (1,374 lines of a scripted run, 252 of episodes), 3S1a and 3S1b put the frame's ladders and contradiction on the message, equal to the frame's over 427,260 blurs and 27.9 million pairs.

## 2026-12-15 · Wave W: the work made faster

A review of the session found where the time went (docs/masterplan.md section 6a) and the repairs were built the new way: each worker in its own git worktree and branch, a reviewer reading the branch by a fixed checklist before the merge, the coordinator merging.

- Recorded hashes are text files in `golden/`, compared by the test-only crate `golden` and re-recorded by `UPDATE_GOLDEN=1`; the values were extracted before the change and did not move.
- `scripts/gate.ps1`: `-Fast` (the crates changed, seconds), `-Full` (the workspace, 146 s), `-Measure` (5 seeds, one table).
- The slow suite: one test of `know` gave a person the id u32::MAX, and `adjust` made a row for every id below it, four billion rows; with a far id of 2^20 the everyday run of the workspace went from about 130 s to 16 s. The rows are being made sparse (W12).
- `lingua-bench` writes what the language does as text: 56 of the 120 corpus sentences are read, 60 of the 82 example messages compose, and 3 of those 60 read back to the same content. The reader loses the tense most often (18), takes "feel" for "be" (5) and drops "can" (3). These are the reader's next tasks.
- Layers (2G3): what stands on a tile covers a figure behind it. The review before the merge found the ring drawn over the board post and beasts, indoor order changed, and signs drawn above other figures; all repaired on the branch before it was merged.
- Reviews before the merge found real defects in two of three branches; none reached `main`.

## 2026-12-15 · Master plan, stage 0 and the first of stage 1

- The owner set the goal of carrying the master plan to its end with at most two worker agents at a time. Three lanes are kept by packet ownership; the coordinator works one lane where no worker is free. Stages may overlap where nothing is open between lanes (the plan's section 2); work goes on with MCL version 1 as written (OD6 changed).
- **Stage 0.** The development corpus (344 lines, `english/b2c1.rs`), 40 composer/reader pairs, a checklist of 228 constructions A1 to C2 (`docs/lingua-constructions.tsv`) and a sealed reserved corpus of 151 lines written by a worker who never read the reader. One command plays a corpus in the game (`scripts/chat-corpus.py`): the 120-line baseline came out the same, 32 replies, twice byte-identical. The migration map and the list of every concept-like code are in lingua.md section 13. Every "not checked" of overmind.md resolved from the code. The green build: two clippy warnings moved, the music test passed unchanged. Thirty comments naming removed documents fixed.
- **Measured.** Turning the network, feelings and learning on changes nothing that matters in 30 days on five seeds: feelings on change two lines in 68,000; the untrained net departs from the rules in 1 decision of 1,000, with learning 15. The headless tool now prints the decision heads' counts. Baselines of five experiments are in overmind.md section 16.
- **A fault found and repaired (2S7).** Bread stopped after about a month on every seed: the carpenter sawed all wood into planks nothing used, and grain reached the oven only on harvest days. Now the oven's wood comes first, planks are capped at 12, the farms send grain to the tavern daily, and the farms start with last season's grain. Over 100 days on seed 1, 344 loaves are eaten instead of 152; a test asks for bread every week of 100 days on three seeds. Hashes re-recorded: the eight-lines baseline of `town::speech` and the road rows of `app-headless::probe`; two learning tests run four days instead of two, since with bread there are fewer requests in two.
- **Specified (stage 1).** MCL version 1 (lingua.md 7.4: 36 acts, one inventory of 232 concepts in `docs/mcl-legend.tsv`, roles, attributes, operators, entities, ladders, the message, text and byte forms, validity, the context and the answer); the English clause plan (8.1); what a mind is given today (overmind.md 13.1); feelings in speech (7.1); sixteen traits, eight needs, the leader's powers, the fields of a task, the two rewards (6, 11, 12, 15); acceptance criteria for R01 to R17 and the owner's keyboard check (gameplay.md 7, 8).
- **Built (stage 1, lane L).** Repairs no longer repeat nonsense, social lines are read and worded, a line of several sentences is told from an ambiguous one (`Analysis.sentences`, `alternatives`, `Engine::realize_many`), casual forms read. The development corpus rose from 98 to 149 lines read of 344; in the game from 73 to 87 replies. One line got worse ("cant pay rn" now reads as a refusal).
- **Built (stage 1, lane S).** In organic speech an open line now goes to the keeper in their own place, else the last partner within ten minutes, else the nearest listener facing the speaker; "how are you", thanks and apologies get social replies; an understood statement gets a reaction with a next step; every sentence of a line is answered in one turn; a name the player gives is kept per villager and used in greetings; after the quota of repair questions a short line ("Come again?") replaces silence. The development corpus in the game: 179 replies of 344 instead of 87, but 111 of them are repairs; replies with content 68 instead of 52, the expected class 40 instead of 30. The corpus script counted the short repair lines as reactions at first, which made the result look better than it was; corrected.
- **The audit (0G2 to 0G4, 0G6).** 24 faults with seeds and steps, in gameplay.md section 9. One blocks play: a purchase in the trade window takes no coins. Collisions held in about 2,480 tries on five seeds. A baseline of speed without a window: 30 people 3.7 seconds for 10 days, 200 people 50 seconds.
- **MCL worked out by hand (1L10).** 60 corpus lines and 20 answers with their contexts in `docs/mcl-examples.txt`, each checked by `scripts/mcl-check.py`; writing them needed six amendments (lingua.md section 15) and showed what the legend still lacks (weather, losing, news, comparison, quantifiers, a "why" that asks for a cause).
- **Built (stage 1, lane G).** The chat's stream drops the "turns to look" lines and inks replies to the player plainly; the open chat is as high as its lines and the draft wraps; the keyboard faults are mended (no stray "t", AltGr letters, Tab keeps the draft, held keys repeat, Up recalls the last line, a pasted line break is a space); the head says who will hear the line and follows a typed name; three dots show over a villager who owes a reply; bubbles keep clear of each other and of the hint card; a name said in the player's hearing is learnt. Domain digests unchanged; nothing tried in a real window yet. Seen in the pictures: the ring prompt still covers a bubble (audit L5) and the addressee is written twice above the draft.
- **Built (stage 2, lane L).** MCL version 1 is code: `lingua::mcl` with the legend of 232 concepts generated from the table, the canonical form, the text and byte forms and validity; every worked example parses, validates and spells back exactly; 10,000 generated messages survive both round trips; parsing never panics on 10,000 random inputs. One order was settled from the code (attributes `t:`, `a:`, `m:`, `neg`; lingua.md 15). Nothing uses it yet.
- **Built (stage 2, lane L, the rest).** Knowing less over MCL (one step down a ladder never adds; the frame's blur, covers, merge and contradicts tests hold over MCL), the context and the answer with an order-free fingerprint, the old frame to MCL and back (2,394 frames return equal), and adapters: 116 of the 149 corpus lines read convert with no loss (losses: pronouns 17, roles 14, question words 4); 54 of the 82 worked messages word as a present speech plan, the rest name what the old plan cannot hold (attributes, acts, records, operators). "Why" and "whose" have no MCL form yet.
- **Found (audit I1, cause).** A person has two purses: the society's holdings, which the player trades and sees, and the living world's ledger; neither moves the other. The window and the state now agree; the ledger is joined in a new packet, 3S10.
- **Built (stage 2, lane G).** One rule says where feet may stand, used by the walk, the pointer, the probe and villagers; the player's tile is never a solid one after a bump. The seven collision and door faults of the audit are repaired, each with a test on its seed: goto after a bump, leaving by the door at once, a word at a home's door, one sentence with hours for every shut door, the probe's walk counting one tile, the keeper reached along the counter, one honest line at an empty counter.
- **Built (stage 2, lane S).** The feelings model is on by default in the game and without a window (`--affect off` turns it off). Hunger and a cook's missing grain raise tension each morning; the hungry go to the inn more, ask those believed to have bread, and the cook walks to the farms. Measured on five seeds over 30 days: talks 47.2 a day (43.3 before), quarrels 10.1 (6.8), mood 34.6 % (33.8 %), loaves 924 (652), ledger 5 of 5. With `--without food` requests rise from 20,733 to 28,376, but mood barely moves.
- **Found (2S9).** The town is hungry with nothing missing: about 25 of 30 people stand at hunger 60 or more from day 6. Thirty people need about 15 meals a day; the cook bakes once a day (three loaves) and the harvests bring a third of the grain needed. This is the likely cause of the rise in quarrels. A packet repairs it next.
- **Built (stage 3, lane L).** English word forms by rule both ways, with 186 irregular verbs and 44 irregular nouns (1,264 forms checked, all right, after one fix: "forgetting"); the complements of 298 verbs in 613 patterns ("give" has four); one entry type for 958 words with category, class, register, level and, for 242, the MCL concept. Nothing uses them yet; the reader and composer move onto them in stage 4. One example sentence was wrong English and was corrected by hand ("I tell her about the war").
- **Built (stage 3, lane L, the inventory).** Concepts and acts are defined once, in the core, and the English module only maps words onto them; the legend reached version 2 with 51 more concepts (283), so every kind code the town models has a word, with 40 qualities. The corpus reads exactly as before (149 of 344).
- **Built (2G8, first part), and the relation (2S6).** Six invariants of the generated town hold on all 50 seeds tried. The relation between two people now also holds fear, hostility, dependency, the events lived together and the last meeting, each with its own decay; nothing reads them until 2S2.
- **Faster tests.** Tests are built at optimisation level 1: the town and headless tests run in about 7 seconds instead of 36, with the same results. Stale build folders of earlier workers (about 80) were removed from D:, which had fallen to 8 GB free.
- **The town is fed (2S9).** Nobody is hungry on a median day any more (about 25 of 30 were). Five more faults were behind it: a meal every day, not every other; a closed chest refusing the harvest; stews that did not stack; coins pooling at the inn; the one axe wearing out. The inn's takings are shared out daily as a stand-in for wages until one purse exists (3S10). Quarrels 7.2 a day against 6.8 before any of stage 2. A review afterwards found that bread bought for home is put in a closed chest that the household cannot eat from, and that the inn keeps half a day's meals as its till, not a whole day's; both are to be repaired after 2S2 and 2S3, which re-record the same hashes.
- **The composer begins (stage 4, lane L).** The clause plan's types and a language module's trait (4L2), the verb group with the twelve tense forms, do where English needs it, modals, the passive and refusals such as "is knowing" (4L3), and the noun group with articles, quantities, possessives and the pronoun chosen from the context (4L4). "cannot" is one word.
- Not done in stage 0: the owner's check at the keyboard (gameplay.md section 8).

## 2026-12-15 · A master plan: 208 packets in nine stages and three lanes

- The owner asked for one master plan made of everything agreed, to be carried out stage by stage with three agents to a stage, and first for the most granular graph that covers everything. Written as [the master plan](docs/masterplan.md); recorded as decision 46. No code was changed and no stage is started.
- Three lanes with their own crates, so that three agents never edit one file: language (`lingua`), society (minds, knowledge, the town, runs without a window), game (world, graphics, interface, sound, the probe). Nine stages, 0 to 8, each ending at a gate: ground and audits; specifications and the chat's quick fixes; MCL built, feelings on, collisions; the frame replaced; the composer and feelings in speech; the reader and the network deciding; the whole path, governance and movement; proof and training; integration and options.
- Each packet has an id, what it owns, what it needs, when it is done and where it comes from. A coverage table lists, for every requirement of the gameplay brief, every section and experiment of the Overmind brief, every section and step of the lingua brief, every packet and fault of the chat analysis and decisions 41 to 45, the packets that carry it. Twelve decisions still the owner's are listed with a default each, so that only the acceptance of the MCL specification holds a stage.
- Checked by a script: every packet named as a need or in the coverage tables exists; none needs a later stage or a later packet of its own lane; no cycle; every packet appears in the coverage tables; numbering is continuous. Not checked: whether the packets are sufficient for each requirement, their sizes, and whether the lanes are evenly loaded.

## 2026-12-15 · MCL after the owner's answers: the public MCL read, three channels, rules against a small model

- The owner answered three questions: MCL is what a person's mind says to the composer of sentences (lingua's rules or a small English model of our own; which is open); MCL replaces the frame everywhere; text stays the source of truth between people for now. The owner pointed to a public repository of a metaprompt language as "something like" MCL and asked for fuller research. Recorded as decision 45. No code was changed.
- Read the public repository (README, language note, candidates, worked examples, codec guide, working paper). It is a language of prompts for pretrained models in three parts: instruction with legend, data, answer. Its surface does not carry over, since nothing here is taught through a prompt; its principles do: the three parts (which are decision 28), the host keeping authority, answers that name a record by id, a versioned legend, and testing by pairs in which one changed fact must change the answer.
- Researched the composer question. A small network can write fluent simple English (about 8 to 28 million parameters in the study read), but that study's training text came from a large outside model. Learned generators do not by themselves say every part of a meaning record; those that work add a check of the output. With text as the source of truth a model therefore needs lingua's reader as its gate and lingua's composer as its fallback, so lingua comes first in every case. The weakest measured link is reading, where a small model may help more than in composing.
- [lingua.md](docs/lingua.md) rewritten from section 6: what MCL is here, the public MCL and what carries over, MCL proposed as legend, context and answer with a worked example, the replacement of the frame, rules against a small model with an experiment and its prediction, ten steps of work, targets, six questions.
- Not checked: listed in section 14 of that document. The agent-communication specification could not be fetched; two papers were read in part.

## 2026-12-15 · Lingua: the third brief, a review of the meaning representations, research, a proposal

- The owner gave a third brief: the language layer as a compiler between text and meaning, with a language as a plugin. With it came corrections: the layer is called lingua, it is written in Rust, the work is the language alone for now, an intermediate language must exist, and the present one is probably badly written and needs research. Recorded as decision 44. No code was changed.
- Reviewed, by reading the code: there is no single intermediate language. Five representations of meaning stand side by side (the frame, the English clause content, state keys, a claim passed beside a speech plan, two sets of acts). The frame has 20 verbs, five fixed roles and no nesting; the content names its concepts by the English lexicon and carries determiners and pronouns as meaning; the one function between them maps three verbs and is called only by tests. What is heard in the new speech therefore never becomes what memory holds.
- Researched, from public sources: Grammatical Framework, Abstract Wikipedia, the Grammar Matrix, the English Resource Grammar with Minimal Recursion Semantics, AMR and UMR, controlled English with discourse representation, VerbNet and its relatives, the dialogue-act standard, SimpleNLG, the English Grammar Profile. Conclusions: the brief's shape has precedents; writing is the easy direction and reading free text the hard one; two intermediate levels are needed (meaning, and a language's own clause plan), not one.
- Written as [lingua.md](docs/lingua.md): the brief, the state of each part, the review, the research with what to take and leave, a proposal for MCL as a table of nodes in layers, a language as a Rust module of tables within the project's rules, nine steps of work, targets, and five questions for the owner. Two errors in [overmind.md](docs/overmind.md) were corrected by this reading: the frame has 20 verbs, not 25, and does not nest.
- Not checked: the search results were read as summaries, and the sources themselves were not opened; counts quoted for outside projects (about forty languages, over 1,200 statements, 65 primes) come from those summaries. The proposal is a draft: no type of it has been written or tried against the corpus.

## 2026-12-15 · The documents cut down to the two briefs and their state

- The owner said the project has too many documents for what it does, gave the two briefs everything is planned from (the refinement of world, graphics and interface; the Overmind, MCL and GoLingua), and ordered the rest removed and new ones written that show the state of implementation.
- Removed: 51 documents under `docs/` (plans, waves, stages, studies, reviews, experiment reports). Kept beside the new ones: the chat analysis, the probe manual, the music rules the two music skills read, and the notes that sit with the baseline pictures and the art study. Nothing but `.md` files was removed, and no code was changed.
- Written: a new [foundation](docs/FOUNDATION.md) (the project on one page, the parts and their crates, the rules, the decisions with their old numbers and their present state, six open questions), [overmind.md](docs/overmind.md) (each part of the minds brief with what exists, what is off and what is missing, and six first steps) and [gameplay.md](docs/gameplay.md) (each of the thirty requirements and the steps R01 to R17 with their state).
- New decisions 41 to 43: people feel and live because each is a small local neural mind, with the feelings model on, feelings shaping what is said and how, and the speech decision written in MCL; the player types, with B2/C1 English as the aim; the documents stay these few and carry the state.
- What the state says in short: the network and the feelings model are built and off in ordinary play, where rules decide; there are two notations of meaning where one is wanted; the leader has no powers; there is no training. On the game's side the audit the brief starts with (R01) was never made, combat and light are missing, and the interface was built another way than the brief asks.
- `README.md`, `AGENTS.md` and three skills now point at the new documents. About thirty comments in code still name removed documents; they were left, since no code opens a document.
- Not checked: every state marked "not audited" or "not checked" in the two briefs; the states were read from code and from earlier pictures, and nothing was run for them.

## 2026-12-15 · Talking at B2/C1: measured, reviewed, and a graph of fixes

- The owner asked whether the typed chat keeps up, then for a full analysis so that a conversation at B2/C1 level of English works (spelling assumed correct), a review of what exists and a graph of fixes. Written as [the analysis](docs/chat-english-analysis.md); no code was changed.
- Measured: 120 sentences a B2/C1 writer would type, through the analyser and through the game by probe ([table](docs/chat-english-baseline.tsv)). The analyser reads 45, the game answers 32, 9 to 12 answers are adequate; all 24 grammar sentences get silence. At the keeper's counter seven trade lines got no reply.
- Reviewed by three smaller workers, read-only: the analyser (a cascade over 115 concepts; any "and", "if" or "who" drops the sentence), the reply path (an open line needs a greeting or "you"; questions outside trade get "I don't know"; statements get silence), and the chat on screen (filler lines, a fixed empty box, keyboard faults read from code).
- The graph: 39 packets, measure first, then quick fixes without redesign, words, a clause grammar that reduces sentences to the moves the world understands, things for villagers to say, and proof on a reserved set. Seven decisions are the owner's; the first is which session owns these files.
- Not checked: anything on a real window; the predictions (35, 55, 80 percent adequate after waves 1, 2, 3) are estimates.

## 2026-12-14 · A plan for organic speech

- The owner's specification (OS-01) and the brainstorm [brief](docs/organic-speech-brief.md) became an [implementation plan](docs/organic-speech-implementation.md): waves O00 to O11, 27 packets routed to Sonnet (medium) and Haiku (high), the coordinator holding contracts, joining code and gates, and the 42 acceptance fixtures in short form.
- The specification was written against an older public tree; the plan starts from the local checkout (`e60abf4`), where `mind`, `Chat`/`Conv`, the probe and the living world exist and `HeardSpeech` and `--speech` do not.
- Nothing is built. The owner starts it and decides the interface questions, written messages and the flour item.

## 2026-12-14 · Roads that finish, minds that choose to answer, a probe that explains itself

- The road crews now finish: a holder of a tool the crew lacks is asked first, the kit is passed around inside a step, and one road is built at a time. Done in 16 of 16 seeds in 30 days (it was 4). Paired controls (`--without axe|spade|food|wood`): without an axe, a spade or food the road is never finished (0 of 16, no phantom tiles, the ledger reconciles in all 80 runs); without wood it finishes (nothing in the road needs it). Food in the world still runs out about day 66.
- Learning from the town: kept or broken promises, returned or overdue loans and meals eaten become outcomes for the one who saw them (stable ids, credited once). The resident's own net now adds to the willingness to answer and shifts the delay; with net_max 20 it changed the delay on 6 of 24 lines (never an answer), and 0 of 24 with the Executive module masked.
- Language: negated refusals ("I won't lend it") and greetings by time of day. "I can't X" is now a refusal, not a negated offer.
- Game: `/w NAME text`, `/c`, `/s`, `/to NAME` in the chat line; the research panel's module bars show mean activation in percent; felt ends of the winter stay for the host (not yet for a player guest: the feeling stores hold residents only).
- Probe: `help`, `inventory`, `whisper NAME TEXT`; the documentation now matches the real output. Culture follow-up: 2,386 to 3,836 lived events per 30-day run and a politeness shift of 3 to 12 points in 6 of 8 seeds; the 90-day experiment (72 runs) found no norm whose gap between the settlements moves because of lived experience (the preregistered test failed), so the settlements do not yet behave differently.
- A probe playtest found 17 faults ([report](docs/playtest-1.md)); the probe-side ones are fixed, the town-side ones (questions the resident cannot ground still get the clarify reply, repeated ambient complaints, an empty inn at noon on seeds 1 and 2) are open.
- Measured honestly: [perf](docs/living-world-perf.md). Negative or open: peak memory was first read as 0; the player-guest relation after a breach is not recorded; greeting variation by time of day depends on the town passing the daypart (done in `speech.rs`).

## 2026-12-14 · The living world, built by workers, through the first playable talk

- On the owner's word the graph was built by Sonnet and Haiku workers with the coordinator joining and checking. Done: a recurrent mind per person (`mind`) taking part in choices with online learning; affect wired beside tension; episodic memory and conversation context; native English analysis and realization (`lingua::english`); objects, mutable terrain, a ledger and a daily economy (`--living on`); road projects from shared need with pledges and tool loans; *The Road to Somewhere* (`--scenario road`); spatial chat with grounded replies; free text in the game window; research mode; input-sourced save and resume; culture (first pass); a text probe server in the game. Details and numbers are in the [graph's progress table](docs/living-world-implementation.md#progress).
- Measured: net minds change 3.0 % of 436 choices and 0 with the executive module masked; held fear cuts conversation starts from 30 to 0; a road is proposed in 16 of 16 road seeds and finished in 4; a 30-day save resumes in 247 ms; the supplier experiment passed four of five preregistered hypotheses and failed H2 (7 of 16).
- Negative results kept: no cultural divergence between the two settlements in 30 days (too few lived events); most road projects are abandoned.
- Decisions L7 to L9 in §19.8. The owner set screenshots aside as the routine check; the probe replaces them.
- Nothing of this is committed. The tree is shared with other sessions; the culture follow-up was stopped mid-work by the owner's pause and is unreviewed.

## 2026-12-14 · Music review, iteration 3: against monotony

- The owner: compared with Japanese anime and game songs, the music has too few accents and inserts and sounds monotonous. A measurement of the scores showed one-bar loops in the drums, bass and bed of every theme, accent tables that repeat every bar, almost no syncopation in the leads, no tutti hits and no form. See [the music review](docs/music-review.md), iteration 3.
- Engine: new cells `Late`, `Roll`, `Grace` and `Thump`, and a variety test M8. Four workers rewrote all eight themes with phrases of 4 and 8 bars, kimes, anticipations, pickups and cuts, phrase-long accents, and 24-bar song forms for Day and Tavern. The listening example now renders two full loop passes.
- Checked: `cargo test -p audio` 58 passed, Clippy clean, `cargo test -p app-game music::` 11 passed. Not checked: listening.

## 2026-12-14 · The interface, built: world and side at 60 to 40, full screen

- The owner asked for the [interface graph](docs/ui-implementation.md) to be carried out by smaller agents, then made two rules: the left and right parts stand at 60 to 40 as a proportion, and the game runs full screen at the screen's resolution (decision 40). Later the owner asked for the smaller Sonnet model for the remaining workers.
- Built in nineteen packets plus five fixes: the crate `pane` (layout, widgets, chat, hints), the world drawn in its rectangle with one camera, new keys (W A S D walk, arrows move the side, E act, T talk, C I P R J book pages, H hints), a record of lines the character heard, said, read and saw, the side (status, focus card, book, chat with threads, composer), board, trade, register and request terms as windows over the world, a teaching mode with a key strip and a card at each first, the frame sized from the screen (1920x1080 gives 960x540 at scale 2), and a world that goes on during a talk while the person addressed waits by their patience and may leave (`TALK_LEFT`). The old full-screen screens are removed.
- Checked: pictures and digests of the game were taken first ([baseline](docs/ui-baseline/README.md)); every packet up to CLEAN kept all 21 digests; LIVE added three talking rows, each the same twice. The world is 60.00 percent of the width in 48 pictures from 640 to 1920 wide. Every digest is the same at two frame sizes and with the side's parts in another order. A scripted player pressing only keys shown on screen reaches every page, the board, a trade and a talk. Workspace 971 tests passed; one failure in `audio`, changed by another session at the time.
- Found by the [QA](docs/ui-qa-pictures.md) [parts](docs/ui-qa-tests.md) [three](docs/ui-qa-audit.md) and fixed: key strip dropping keys at 640x480, arrows shown for a one-row list, no "more" mark on long lists, a cut composer line, empty sign boxes in the first frames, and four knowledge leaks (unlearnt names in the register and on the board, another person's liking and trust on the People page, a store's keeper seen through walls).
- Still open: the owner's own play on a real monitor (a checklist is in the audit); "Enter uninvited" at a door tells what people inside think (section 9 c); the town's speech still names people in full and states the town's ranking of who is heeded; the board shows at most six notes; the old things page's item descriptions are gone; the talk pace is a provisional one sixth of the walking pace.

## 2026-12-14 · Music knowledge: chiptune craft, percussion and a signature sound

- The owner asked for all the knowledge needed to give the game a unique, characteristic sound, percussion included. Six desk-research passes (composition and adaptive music, chip hardware, tracker effects and mixing, chip and folk percussion, signature sounds, drum tables) are gathered into [the music knowledge](docs/music-knowledge.md).
- It proposes a five-habit signature sound, a chip and folk drum kit in the engine's units, groove templates per form, effect conventions, mixing targets and a seeded motif system with an originality check. New cells are proposed (retrigger, delay, grace, pitch macro, per-layer groove, chance), not implemented.
- Most drum, groove and mixing numbers are derived, marked [D]; per-frame tracker drum tables, folk percussion acoustics and where the pull falls in a shanty were not found. Not checked: any of it by ear.

## 2026-12-14 · Music review, iterations 1 and 2

- The owner: the music lacks background and accents, sounds empty, not "fancy" chiptune; wants a folk and pirate feel and something more organic. Reviewed in iterations in [the music review](docs/music-review.md), each one measured on the rendered WAV files.
- Iteration 1: 8 voices, echo, duty sweeps, delayed vibrato, limiter and master gain; all themes rewritten with arpeggio beds, busy basses, echoes, countermelodies and ornaments; the director plays each theme one level higher. Louder by 6–10 dB, but the loudness range fell to 1–4 dB.
- Iteration 2: accents, bar dynamics, swing, a human touch, legato, ghost and accented notes, variations, accordion musette; folk and pirate themes. Loudness range 6–12 dB at the game's levels; levels within 4.7 dB of each other.
- Checked: `cargo test -p audio` 53 passed, Clippy clean. `cargo test -p app-game music::` 11 passed, once another session had fixed its build. Not checked: listening.

## 2026-12-14 · Music, round 2: no more farting, fairy-tale timbres

- Coordinated four workers (three on the larger small model, one on the smallest) on the [research](docs/music-research.md) recommendations that need no change of decision 24. `synth` gained an anti-aliased pulse, wave tables, a plucked string, an FM bell, metallic noise and a filtered mix. All eight themes were rewritten: drums at MIDI 98–124, pulses at 55 or above, bass at 36 or above, longer attacks, and melodies built to the catchy checklist, with harp, music box and flute timbres.
- The theme test now checks F1–F6, so the causes of the farting cannot come back unnoticed. The coordinator's own test had capped noise at MIDI 108 against its own brief of 110–124; raised to 127 for noise.
- Checked: `cargo test -p audio` 35 passed, Clippy clean, no floating point. New WAV files in `D:/Temp/music-wav-v2` next to the old ones for comparison. Measured on the spectra: energy above 6 kHz fell in every theme. Not checked: listening, and the game with sound.

## 2026-12-14 · Music research: sampling, sources, the "farting" sound

- The owner listened: "not bad overall", but it sometimes sounds like farting, and asked for research on sampling, open sources (Wikimedia Commons) and fairy-tale, catchy and allegro material. Wrote [music research](docs/music-research.md).
- The farting has six likely causes read from the theme data. The main one: noise drums at MIDI 40-62 clock the noise at only 82-294 Hz; the coordinator's packet had asked for that range. Not confirmed by an A/B listening test.
- Three sampling routes: samples made by code (keeps decision 24), open recorded samples, public-domain melodies (both need the owner to relax decision 24). Desk research only; licences are named per source and must be checked per file.

## 2026-12-14 · Dynamic music, built

- Coordinated the [music graph](docs/music-implementation.md) with five workers on two small models and one more for the engine. `audio` now holds a six-voice synthesizer with envelopes and gain ramps, a fixed-point clock, a score format, eight original themes and `Music`, which switches themes on the beat, the bar or the phrase and plays stingers. `app-game/src/music.rs` holds a director that turns the game's situation into cues, and `main.rs` plays them.
- Checked: `cargo test -p audio` 29 passed, Clippy clean, no floating point in the crate; the director's 9 tests passed in the worker's run. `examples/listen.rs` wrote 34 WAV files; their loudness rises with intensity in every theme. `cargo test -p app-game`: 203 passed, 2 failed (`demo_tests::reading_and_walking_are_free_of_commitments` and `a_click_selects_the_same_contract_and_closes_the_same_way`, both about the book and clicks, from screen work in progress elsewhere; the music only reads the game). The director's 9 tests pass. Not yet checked: a person playing with sound, and nobody has listened to the WAV files.
- Left out: the developer overlay line and keys (DEV), `--music 0`.

## 2026-12-14 · An implementation graph for the living world

- The owner handed in a mandate for a living world: a small recurrent mind per person that learns from what it perceives, free English chat in space, real objects, mutable forest terrain, a real economy and a road the residents may build, then two settlements.
- Wrote the [living world graph](docs/living-world-implementation.md): eleven waves mapped to the mandate's F00 to F14, 37 packets, each named for Sonnet or Haiku with the files it owns and its gate. First result TALK after wave 5, full result ROAD after wave 9. Proposals L1 to L6 in §19.8 of the foundation wait for the owner.
- Nothing was built or run for this entry. The interfaces it extends (`Policy`, `Situation`, `Will`, `Weighing`, `kernel::fx::Fx`, `sim::path::bfs`) were checked against the tree. The tree holds 84 uncommitted files from earlier work; wave 0 starts after they are committed.

## 2026-12-14 · An implementation graph for the music

- The owner asked for dynamic chiptune music with eight leading motifs that move between each other smoothly or quickly. Decision 39 brings music back ahead of decision 25.
- Wrote the [music graph](docs/music-implementation.md): the eight themes, the transition table, rules M1 to M7 and twelve packets. The first result is two themes and their transitions as WAV files, which the owner listens to before the rest is built.
- Nothing was built or run for this entry. The functions the plan relies on (`audio::Synth`, `Known::recognised`, `game.conv`, the `AudioSink` port) were checked against the tree.

## 2026-12-14 · An implementation graph for the interface

- The owner made the split a rule: the left and the right part stand in the ratio 60 to 40, as a proportion of the frame and not as a size in pixels. It is recorded in the [layout](docs/ui-layout.md); it is not yet a row in the foundation.
- Wrote the [implementation graph](docs/ui-implementation.md): nineteen packets for smaller agents, with the files each owns, the order between them and what each must show. Seventeen are needed and two are optional. The first build to look at is the world in the left six tenths with an always visible side; talk with a running world comes last, so every packet before it can be compared with pictures and digests taken first.
- Nothing was built or run for this entry. The links of the document and the function names it relies on were checked against the tree; the packets themselves are untried.

## 2026-12-14 · Group conversations for One More Bowl

- Added bounded membership and turns, listener-specific hearing, source-preserving transfers and scheduled responses by firsthand witnesses. Added structured events for membership, turns and hearing, with a matching trace validator.
- In the initial headless sweep, 128 seven-day worlds on Windows each passed trace validation and strict replay. The 44-tile, 16-resident worlds logged 1,828 starts and 20 follow-up turns. This measurement precedes the rule allowing firsthand corroboration. The tests also cover private speech and an absent witness.
- A second sweep on the same seeds after firsthand corroboration logged 1,846 starts and 410 follow-up turns. All 128 chronicles passed trace validation and replay. The retained seed 127 run from before group conversations also passed replay with its original state and decision digests.
- Moving group deadlines to the minute boundary produced 1,875 starts and 435 follow-ups on the same 128 seeds, with all trace and replay checks passing. Twenty-five conversations had at least three distinct speakers. This sweep preceded reserving an open seat for the player.
- The later 128-world sweep with public bystanders and related topic changes passed strict replay and trace validation for every world. It contained 1,861 conversations, 457 follow-up turns, 43 conversations with three or more speakers and 36 with a change of topic. The player input test reads as a separate fixture at the square in seed 122.
- The first integrated game build passed 1,024 scripted endings for each demo length with matching repeated runs. A rendered release walkthrough at seed 122 used the board and ordinary keys to join, address a resident, retell a claim and leave. Its public chronicle contains 428 events with zero faults. A private walkthrough in an earlier build reached only the primary addressee.
- Refined player hearing by using the game adapter's room and distance data, and wrapped each roster label within its column. The extracted Windows package produced 422 events for a public turn with two listeners and 421 for a private turn with one listener. Both logs passed trace validation. The executable measured 916,480 bytes and the archive measured 488,013 bytes. Strict all-target and all-feature Clippy passed after the headless configuration and trace parser cleanup.
- Skipped response scoring for listeners who cannot take the next turn. Windows comparison on 24 seven-day worlds, eight seeds each at 16, 96 and 200 residents, produced byte-identical logs and run records before and after the change in all cases. With four parallel processes, median observed elapsed times were 0.034 to 0.034 seconds, 0.501 to 0.484 seconds and 2.506 to 2.409 seconds. These timings include process startup and output under concurrent load. The rebuilt package archive measured 488,086 bytes. Extracted game checks reproduced the public and private walkthroughs byte for byte and validated one ending of each length. The all-feature workspace suite passed 546 tests with six ignored.
- The streaming validator now frees a group's membership and turn history when the group ends. It keeps the closed ID to reject further events or a duplicate start. Windows peak working set on the same 643,738-event chronicle was 19.64 MiB before and 5.25 MiB after, one release process per build. Both reported zero faults. On a second 201,574-event chronicle it was 8.08 and 5.41 MiB, also with zero faults.
- Large-world cost is seed dependent. In the 200-resident, 14-day release runs, seed 1 produced 749,731 events with group conversation and 132,373 in a control without it. Its 10,028 group starts led to 140,622 hearing events. Another enabled seed, 2, produced 201,574 total events and 21,117 group hearing events. Both enabled runs passed trace validation and strict replay. The large-world stress workload is distinct from the 16-resident demo workload.
- The final Windows walkthrough launcher feeds the opening keys before the first frame. Its 400-event startup chronicle passed validation and the rendered frame displayed the join option. The archive is 488,240 bytes and the executable is 916,480 bytes. The two demo sweeps from that archive produced 2,048 completed sessions with matching repeated runs. The current trace checker validated all 5,205,578 events. The last combined workspace suite passed 547 tests with six ignored. The subsequent standalone test distinguishing a relay from an independent firsthand witness also passed.
- All 32 of the 200-resident, 128-tile, 14-day release stress runs finished and replayed strictly. The final streaming validator independently checked all 11,923,106 events with zero faults. There were 138,903 starts, 143,707 turns and 1,890,287 hearing events. The batch ran four concurrent processes and took 734.213 seconds including replay. Individual simulation elapsed times ranged from 3.451 seconds to 235.785 seconds under that load, with a median of 4.880 seconds.

## 2026-12-14 · One More Bowl playable rehearsal and week

- Integrated the [first playable build](docs/demo-play.md) under [Foundation §19.6](docs/FOUNDATION.md#19-decisions). The square takes housing agreements and signed evidence. A paid hour can cover a real farm absence. Dinner and morning close once. The existing free-play entry point remains available.
- The workers covered language references, evidence, optional accounts, active approaches, route changes, payments, housing, farm coverage, strict input, trace checks and batch tooling. Integration joined the clock, reviews, signed accounts, clarification, notices, input, menus, story scenes and chronicle. The first Gavin regression failed before the role correction. New tales initially moved unrelated decision draws and caused two headless regressions. Separating the counters restored both original tests.
- On Windows x86-64 with Rust 1.99.0, the locked offline baseline had 458 passing tests and six ignored. The final default workspace suite passed 532 with six ignored. The final all-features run passed 532 with six ignored, then rustdoc ran out of temporary space for overmind. Rerunning the entire all-features documentation suite with TEMP and TMP on D succeeded. Strict all-target and all-feature Clippy passed on the final source. Python 3.14.7 passed 38 tests. Eight driver comparisons matched 10,907 shared events and causes.
- The [verification report](docs/demo-play.md#evidence-from-this-wave) gives scripts and counts. Across 3,264 completed logs, the trace checker reported zero faults. A further 192 immediate optional actions were unavailable. The 128 passive worlds replayed with the new v2 envelope. The historical v1 archive passed its offline integrity check. Current replay rejected the old envelope as intended.
- The release game measured 886,272 bytes against the soft 500,000-byte target. A local ZIP with the executable, two launchers and a play guide measured 471,447 bytes. Checked the extracted game with a scripted week. Inspected rendered frames. No hands-on playtest or audio review was performed. No external runtime dependency was added.

## 2026-12-14 · Implementation graph for the sealed demo

- Added the [implementation graph](docs/demo-implementation.md) as proposal S in Foundation §19.2 and linked it from the scenario design. Each packet names the source modules, implementation work and acceptance checks. The first target is one playable evening. Paid substitution is an optional branch.
- Compared the plan with the 20 local Cargo packages and rechecked the existing 128-run batch offline. Checked the graph's 16 packets and 23 edges for cycles, matched packet headings and verified dependency order with and without paid work. Checked local links and anchors. This documentation pass changed no Rust, ran no new game simulations and did not render the diagram in a Mermaid viewer.

## 2026-12-14 · A layout for the interface, as a proposal and a prototype

The owner asked what could make the game more attractive to look at, and then for a layout: the world on about 60 percent of the screen, the character's side always visible on the right, with a permanent chat in threads, hints for a teaching mode, and widgets that can be moved. Nothing in the game's crates was changed. The decisions are not yet entered in the foundation; they wait for the owner in [ui-layout.md](docs/ui-layout.md), section 9.

- [ui-study.md](docs/ui-study.md) compared building the interface in-house with outside libraries, with prototypes and measured sizes. It recommends an own crate, `pane`.
- [ui-layout.md](docs/ui-layout.md) is the proposal: a 960x540 frame, a table that places every widget, the chat's threads and source marks, the keys (W A S D walk, arrows move the side's cursor, the mouse everywhere), hints, and talk in a world that does not stop.
- [ui-layout-groundwork.md](docs/ui-layout-groundwork.md) lists, by file and line, what the new frame, the living talk and the new keys touch in the existing crates. [ui-feeds.md](docs/ui-feeds.md) lists where the chat, the hints, the status strip and the focus card would get their content, and three places where today's screens show more than the character knows.
- The prototype `spikes/ui-pane`, outside the workspace, now holds the layout solver, the widgets, and models of the chat, the hints, the keys and a person's wait, and a program that draws the proposed screen. Its library tests: 71 passed, 0 failed, run by the coordinator after the last change. The twelve pictures in [docs/ui-layout/](docs/ui-layout/) were drawn twice from the final build; the second run gave the same files.
- A second worker reviewed the new modules by reading and named ten defects; nine were fixed with tests, one is listed as open. A third went through the pictures with the `ui-review` checklist; what still fails is listed in section 10 of the layout document.
- Found on the way: one second at the player's desk is one game minute, so a talk in a running world costs the town's time, and a person's wait has to be counted in game minutes.
- Four skills for agents were added in `.claude/skills/`: `ui-shot`, `ui-review`, `ui-widget` and `packet`.

Not done and not checked: nothing was built at 960x540 in the game; no widget reads the game's real state; the sizes the study gives for the outside libraries were not measured again; the pictures were made on one Windows machine.

## 2026-12-14 · Everyday stories and changing decisions

- Revised [One More Bowl](docs/demo-one-more-bowl.md) and added proposal R to Foundation §19.2. Removed drinking and fatigue from the production requirements. Proposed a first playable evening with two possible hosts, local stories and a chance to reconsider a plan. The seven-day setting remains a proposal.
- Rechecked the same local Windows batch offline and followed the recorded causes of 156 vacancy notices through the proposed ending. Of 93 linked to conversation or a notice, 51 carried dates before the simulation started. Traced both versions reaching Kana in seed 1. This was an analysis of existing logs. No new game rules were implemented or playtested.

## 2026-12-14 · A proposed ending for the sealed demo

- Added [One More Bowl](docs/demo-one-more-bowl.md) as a design proposal under Foundation §19.2 Q. It covers the opening, winter arrangements, competing shifts, witness accounts, recovery after losing work and an optional later conflict at the kiln. No game rules changed.
- Ran one Windows bulk batch on seeds 1–128 with 16 residents, size 44, seven days and four workers. All 128 chronicles, decision replays and the offline batch check passed. By the seventh evening 24 towns had resolved the boar trouble and 23 had recorded a completed request. Followed the causes of the vacancy in seed 1 and the ambiguous report in seed 127. The proposed player paths have only been explored on paper.

## 2026-12-14 · Verified batch exports, recovery and throughput

The second integration wave followed [section 19.5](docs/FOUNDATION.md#19-decisions). Three workers owned the routing, standing, streaming validator, decision exports, archive and comparison modules in separate packets. The coordinator integrated the shared structural checks, profile, batch scheduler and offline checks, and ran the comparisons. The [batch guide](docs/batch-runs.md) and [samples](docs/batch-measurements.csv) describe the workloads, inputs and timing spread.

- The original raw decision verifier accepted a dropped, reordered or duplicated complete row. The new run format binds the ordered rows to the parameters and final state. The verifier regenerates the simulation and compares each choice. Legacy single-row replay remains available.
- On Windows x86-64, Intel Core i5-12600K, Rust 1.99.0, one final run each in debug, release and debug with all reference features passed 458 tests and ignored six. Workspace Clippy passed with warnings denied in both feature configurations. The Windows incremental cache fell back to copying files. The Python 3.14.7 suite passed 30 tests with the real-binary integration enabled. Scripted driver comparison again matched 10,868 shared events on eight seeds. No manual window, audio or cross-platform test was performed.
- Three paired runs per workload matched on the 16-world season and on three 200-person worlds over two days. The retained reference and optimized same-profile comparison also passed three 16-world pairs. The full export sweep verified 192 worlds at four worker counts. A 112-day log check used 4.25 MB peak working set compared with 26.58 MB previously. Times were measured on a shared desktop.
- The archive test restored 115 identical files and then recovered four damaged decision files in a separate copy. A second archive from the documented build path also restored byte for byte. Six CLI probes covered both lighter modes, a singleton, the maximum seed, 200 people and map size 128. Twelve additional 30-day runs compared six output modes on seeds 1 and 2. Daily results and terminal hashes agreed per seed. The seed-1 chronicle matched the previous integration digest.
- The size-oriented Windows game executable measured 765,952 bytes. The provisional 500,000-byte target remains advisory under decision 38. The two bulk tools are built separately.

## 2026-12-14 · Stage 6 integration and bulk runs

Three workers handled evidence and perception, exchange and replay, and timeline primitives, chronicle checks and the batch runner. The coordinator integrated the two drivers, session state, output handling and recovery, reviewed the changes, and compared the built programs. [The repair plan](docs/repair-plan.md#working-tree-results) gives commands, timing tables, binary hashes and limits. [Decision 38](docs/FOUNDATION.md#19-decisions) permits exceeding the package target for now. Decisions 33–37 are back in the decision table.

- Windows x86-64 on an Intel Core i5-12600K, Rust 1.99.0. One initial debug workspace run passed 388 tests with six ignored. The initial probes reproduced two missed mornings and equal hashes for different inventory selections. The final debug and release workspace runs each passed 434 tests with six ignored and zero failures. Clippy passed across all targets with warnings denied. Cargo reported a hard-link fallback in its incremental cache. Four Python tests passed, including failure quarantine.
- One comparison across eight seeds confirmed the same 10,868 shared events and causes in scripted play and the headless driver after fixing incident attribution. A release smoke run replayed 315 town choices and six conversation decisions. Separate scripted runs verified the three-day warp, distinct news sources, invalid paths, overlapping output paths, a truncated chronicle and an unsupported record version.
- On the final release pair, one 16-world batch per mode produced identical chronicles, decision files and daily output. A 30-day repeat matched. Earlier tests timed two series of 48 batches each on a shared desktop and compared 112-day memory use. No manual window or audio evaluation, cross-platform replay, physical disk failure or training-set review was performed.
- The final Windows game executable measured 767,488 bytes. This is 267,488 bytes above the provisional reference. The headless runner and analysis tools are separate.

## 2026-12-14 · Stage 6 repair plan

The [dependency graph and acceptance tests](docs/repair-plan.md) cover time, knowledge, exchanges, reliable output, replay and batching. Section 19.2 records the proposal. This review changed documentation only.

On an isolated copy matching `cd34eb7`, one Windows x86-64 debug workspace run with Rust 1.99.0 passed 354 tests and ignored 5. Separate probes reproduced future knowledge, lost sources, a missed payment, incomplete decision inputs and an effect of bubble crowding on learning a name. Eight seeds over two days produced identical chronicles per seed in one serial and one four-process batch. No new performance timing was taken. The plan records the cases and limits, including work in progress outside that snapshot.

## 2026-12-14: stage 6, wave C and the player's book: people who process, a town that lives without the window

**Built** ([docs/stage6-meaning.md](docs/stage6-meaning.md)):

- **`crates/town`, new** (one worker on the larger model): the town's social life left the game binary. Talk between townspeople, the passing on of news, the board's entries and the loop of a person now run in a core crate that the game and the headless runner both drive, and that reports what it did for the chronicle.
- **Drives and what presses on them:** safety (anxiety, lost health, the trouble), food (low stores, working a farm), belonging (few friends), regard (low standing), curiosity (few beliefs). Weights come from temperament through the seed and, with a bias per intent, are the person's own small vector, part of the state.
- **Intents,** a closed set of eight, each one line and a chronicle kind of its own (`INTEND`), caused by what was learnt: `tell`, `warn kin`, `avoid p15 until:d65`, `ask`, `post`, `request wants(..) reward:N`, `offer`, `nothing`. Rules choose by a score with a seeded draw, behind a trait (`Will`) that a network can take later.
- **Carrying out:** errands in the simulation to a person or a place; a place avoided is not worked, and a farm hand who stays away costs the stores a point a day; posts and requests are walked to the board, which now names its authors and rewards.
- **The boar attacks people** near the wild; they get away or are hurt.
- **What concerns oneself or one's kin, and what one saw, wears slowly.**
- **What the player knows** (one small worker): a person is "a stranger", or "a smith" once seen at work, until greeted; a name heard in talk or read on the board is a name without a face. Tab opens a book with five sections: things, self, requests, journal (each belief as a sentence, with its source, day and sureness, marked when worn), people. The mouse walks the player to what is clicked and acts there, chooses menu rows, goes back on the right button and scrolls with the wheel. A portrait shows in the corner beside someone.

**Checked by the coordinator:** `cargo test --workspace` passes 354 tests; `cargo clippy --workspace` gives no warnings. A town of 16 people run for ten days without a window (seed 3) gave the same chronicle twice: 4,491 events, no fault found by `trace check`, four attacks by the boar, 472 intents of all eight kinds (285 of them "nothing"), board entries with authors. The chain of the stage was read in it: Cas attacked near a field and away, Cas tells Kavin, Kavin intends to avoid the place, to warn kin and to post, and a board entry by Kavin follows. In the game, the same keys gave the same chronicle twice with no fault, and four screenshots were looked at: the street with a stranger's portrait, the journal, the people section, the board. The workers' code was not read line by line.

**Known flaws:**

- **Everyone posts the same request.** On the first morning five farm hands each post "wants someone to kill the boar" with a reward of 3 to 10 coins. A second person with the same wish should add to the first request.
- **In the game the board shows six entries and no request among them,** while the town posts them as entries 7 and up.
- The whole chain appears in six of eight seeds; in two, nobody got away with kin left to tell.
- Requests mostly follow the ruined fields, not the attacks.
- A request cannot be taken up with its author yet; reading it only tells the player of the wish.
- "A stranger likes a stranger" is what the journal says of two unnamed people; it needs a way to tell them apart.
- Nothing lights up under the pointer, and nobody has used the mouse by hand.
- The release binary is 664,576 bytes.

## 2026-12-14: stage 6, wave B and the life on screen: every claim is a frame, and knowing less happens in play

**Built** ([docs/stage6-meaning.md](docs/stage6-meaning.md)):

- **The migration** (one worker on the larger model): `world::Claim` and `DeedKind` are gone. `lingua::Frame` is what a belief holds, what a deed claims, what an operation carries, what a topic of talk, a board entry and a chronicle line are about. A beating is `attack`, a theft `steal`, a gift `give`, the hunt `kill` of the boar, a feeling `feel`, a debt `owe`, the boar in the fields `ruin`.
- **Memory uses the frame's tools:** holding an exact frame means holding its blurrings; fragments that fit merge into one fuller belief; a heard belief blurs one step every two days from the fourth day and is dropped after twelve. Each blurring is a chronicle line of a new kind, `FADED`, bringing the kinds to 17.
- **Knowing less in play:** a bystander at the edge of earshot learns a blurred frame, by a seeded draw from distance and senses; news passed on may lose a step of a role, more often from a dull teller; the player follows the same rules.
- **Sentences from any frame:** "Someone was attacked outside the town, not long ago." "Edda wants someone to kill the boar." "Who attacked Edda?" "Perhaps a farmer stole bread." The word "office" is gone from speech.
- **Life on screen** (one small worker, drawing only): people breathe and blink out of step with one another and take steps when they walk; the boar and the squirrels move in place; signs over heads grow in, pulse and shrink away; the hour colours the world in five steps (before dawn, dawn, day, dusk, night), and windows are lit where someone inside is awake.

**Checked by the coordinator:** `cargo test --workspace` passes 330 tests; `cargo clippy --workspace` gives no warnings; the headless hash for seed 1 over three days is unchanged (`7eca6ed671f9d080`), so the migration kept behaviour there. A scripted play of a talk, a reading of the board and six game days gave the same chronicle and the same picture twice: 2,866 events, no fault found by `trace check`, 72 of them `FADED`. Tellings in it carry worn frames (`rescue(agent:a-carpenter patient:kana place:at(p8) time:d51)` where the next teller had the name). Four screenshots were looked at: day, dusk and night with lit windows, and a talk. The checks ran on a separate build, because the owner had the game open.

**Known flaws:**

- **A person forgets who quarrelled with them.** After five days Elna's memory of Fana's contempt for her had worn to "a clerk". What concerns oneself, and what one saw, should wear far more slowly. Wave C takes it.
- Speech itself is not written to the chronicle, only the frame and the operations.
- Beasts still jump from tile to tile; only their idle movement is drawn.
- The release binary is 571,904 bytes (no limit for now, decision 34).
- The worker's sample showed a sign growing from the size function, not from a running game; nobody has watched the animation move.

## 2026-12-14: stage 6, wave A: the frame of meaning, and repairs after the owner's first play

**The owner played the demo and reviewed it.** The town felt random, the talk felt like a menu, and what the world computes could not be seen. Decisions 35 to 37 in `docs/FOUNDATION.md` set the direction: meaning as a frame in a library of its own, a person as a loop that processes what reaches them, the player as a newcomer who knows only what they learnt. The plan is [docs/stage6-meaning.md](docs/stage6-meaning.md).

**Built in wave A,** by four small workers at once:

- **`crates/lingua`, new:** a frame is a concept (20 verbs) with its roles (agent, patient, thing, place, time), held as fact, denial, guess, wish or question. A role can be blurred one step at a time (a person to their kind, to someone; a place to near it, to in town or outside; a day to about then, lately, long ago). Frames can cover, merge and contradict one another, and spell to one line and parse back: `attack(agent:beast0 patient:P12 place:near(p4) time:d61)`, `wants(P12 kill(agent:someone patient:beast0))`. Nothing in the game uses it yet; that is wave B.
- **The ground:** fences form a closed ring around every field with one gate, and are drawn from their four neighbours, so there are upright pieces, corners and ends. A test over 30 seeds and four sizes shows that no walk from the square enters a building's outline. The grey palette has six shades in place of four, and water and field have patterns that read without colour.
- **Play:** a door tile now blocks the player outdoors: pushing into an open public place enters it, and a home or a shut place stops the player in front. Shift runs, and the fast mode of `--dev` speeds the player too. Meat goes to the common stores only at the store with its keeper near, or to a person. The overlay says "people listen to" and "holds the post of". Text wraps by words everywhere and is no longer cut short.
- **The window:** the platform layer reports the mouse (position in frame coordinates, both buttons, the wheel) and switches to a borderless full screen on F11, scaled by a whole number. The mouse is not used by the game yet.

**Checked by the coordinator:** `cargo test --workspace` passes 307 tests; `cargo clippy --workspace` gives no warnings; four screenshots were looked at (a fenced field with corners and a gate, the player stopped before a home's door, the grey palette, a talk with wrapped text). One scripted test of stage 3 required every early holder of the news to be an eyewitness; with the new town one witness had already told a neighbour, which is correct, so the test now asks for at least two eyewitnesses. The run key was wired through the platform by the coordinator. The workers' code was not read line by line.

**Known flaws:**

- The full screen, the feel of the mouse and a second monitor were seen by a script only, not by a person.
- The sentence builder still says "the office" in speech.
- `lingua` cannot tell whether a kind ("a farmer") fits a given person, because it does not know trades.
- The hash of the world for a seed changed with the fences (seed 1, three days: `7eca6ed671f9d080`).
- In the grey palette the player's own figure is hard to pick out.

## 2026-12-14: demo stage 5: a chronicle of every run

**Asked for by the owner:** not a save, but a record of every run that says what happened, when, in what state the world was, and why. Decisions 33 and 34 in `docs/FOUNDATION.md` record this, and that cost and size budgets are set aside for now.

**Built** ([docs/demo-stage5.md](docs/demo-stage5.md)): the contract by the coordinator, then three workers at once.

- **`crates/chronicle`:** one event is one line with a number, the game time, the place, one of 16 kinds, its fields, and up to two causes (`because:#140,#33`). The chronicle remembers which event gave each person each claim, so news passed on names where the teller got it. A read side (`Log`) gives causes, effects and a check.
- **The core crates report what they do,** with no change in behaviour: `sim` reports shocks and who they hit, reliefs, the trouble beginning and ending, stores moving and why, the day turning, and people leaving and reaching places; `know` says whether a belief is new and which held belief contradicted a claim; every applied operation carries the value before and after.
- **The journal** (`crates/app-game/src/journal.rs`) is the only place that writes events, and every change of state in the game goes through it. A normal run writes `logs/<date>_<time>_seed<N>.log` with no option; `--no-log` turns it off and `--log PATH` sets the path, also for the headless runner. Wall-clock time is in the file name only.
- **A snapshot** of the town is written at the start and every morning: mood, strain, stores, the trouble, the top of the ranking and the office holder, then every person and every relation that is not a stranger's.
- **`trace`,** a second small program, reads a log: `check`, `why FILE #N` (the chain of causes as a tree), `after FILE #N`, `who FILE NAME`, `day FILE N`, `graph FILE [#N]` (DOT text).

**Checked by the coordinator:** `cargo test --workspace` passes 269 tests; `cargo clippy --workspace` gives no warnings; the state hash is the same with and without the log (the worker's test). A scripted play of a talk, a question, a strike at the boar, a reading of the board and fourteen game days gave the same file twice: 5,712 events, 275 KB, about 400 events a game day. `trace check` found no fault in it: every event that needs a cause has one. `trace why` on the last belief gained led back through the board entry to the quarrel it reports, and for the boar to the trouble's beginning. The chronicle of a run in the real window was checked too and had no fault. The workers' code was not read line by line.

**Known flaws:**

- **Size:** the game is 522,240 bytes, above the earlier target of about 500 KB. The budget is set aside (decision 34), so nothing was cut.
- **News passed between townspeople has no situation and no operations,** only the move and what was learnt, because that talk does not go through the decision function yet.
- **Not written:** squirrels moving, and the player's tension fading.
- **Snapshots are two fifths of the file,** and people entering and leaving places most of the rest. Leaving and arriving also fire for a step aside near the player.
- Time in a line is kept to the minute, so many events of one talk share a time; the numbers give the order.
- Two people with the same first name are told apart by a number (`bedre2`).
- In the reader, a line whose text ends in a word starting with `because:` and has no causes would be read wrongly. The journal writes no such line.
- The scripted strike at the boar fled, so the chain from a kill to the next morning's board was seen in the worker's test only.

## 2026-12-14: demo stage 4: rooms, standing, and a record of every decision

**Built** ([docs/demo-stage4.md](docs/demo-stage4.md)), by two workers at once:

- **Standing is computed** (mid-size model): six rounds of whole-number arithmetic over the web of trust, in which a person's trust counts by their own standing. The generated past is wider: kin and households, years in the town, debts and favours, help and harm between neighbours and workmates. A high-standing teller is believed more, weighs more in the town's mood and can vouch for a stranger; a lie found out lowers standing. One person holds the office and writes the board.
- **Over 30 seeds** the person on top is a farmer in 11 towns, a carpenter in 4, a stall keeper in 4, an acolyte in 3, a smith in 3, and a clerk, a cook, a host, a keeper and a weaver in one each.
- **The record** (mid-size model): a situation spells as one line and `overmind::record` gives it followed by the operations chosen. `--record PATH` appends one block for every decision of a run. This is the project's MCL in both directions, and the data a network behind `Policy` will learn from.
- **Rooms** (the larger model): a door is a target and leads to a room laid out from the place's kind and the seed: shelves and a counter in the store, a bar, a hearth and tables in the tavern, a bench and an anvil in a workshop, an altar and pews in the shrine, beds, a table and a hearth at home. People the simulation holds inside stand at seeded spots and are targets. Only people in the same room overhear. Public places keep hours. Walking into a home uninvited is a deed that whoever is inside witnesses; a home is open to someone its people like.
- **Standing on screen:** the `--dev` overlay lists the five highest and marks the office holder, and a person can be asked who people listen to.
- **From stage 3:** squirrels move, health can reach zero (the player wakes at the tavern the next morning, poorer, with the town knowing), and the first blow at the boar no longer succeeds by luck on the demo's seed.

**Checked by the coordinator:** `cargo test --workspace` passes 229 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; release size is 468,992 bytes; the record of a scripted talk is the same twice; the real window opens and closes cleanly under the window script; four screenshots were looked at (the store, the tavern at 19:00, a home entered uninvited, the overlay with standing). The workers' code was not read line by line.

**Known flaws:**

- **Nobody has played any of this by hand.** Four stages were checked through scripted keys, tests and still pictures. The owner's play is the first real test.
- **The office holder is on top in none of the 30 towns.** Office and influence were meant to be separate, but "never" is as artificial as "always". The farmer leads in 37% of towns, close to the 40% limit, probably because farmers are many.
- **The size is 469 KB** against a target of about 500 KB. The next features need room made first.
- The spelling of a situation carries standing as an exact number and has no trade. It is checked field by field, not by deciding again from the spelled text.
- Walking into a home is recorded as an insult, for want of a deed kind of its own. Sleepers stand by their beds. A speech bubble cuts a long line short.

**Cost, measured** as in the entries below:

| | Target | Stage 4 | The demo, stages 1 to 4 |
|---|---:|---:|---:|
| Coordinator turns | at most 8 a stage | 6 | 26 |
| Coordinator | | $1.44 | $5.78 |
| Workers on the larger model | | $5.21 | $23.04 |
| Workers on the mid-size model | | $1.10 | $5.27 |
| Total | | $7.76 | $34.08 |
| Per 1,000 lines of Rust added | at most $2.50 | $5.50 | |
| Targets met | | turns yes, cost no | |

The cost target per line was missed in every stage of the demo. The larger worker model is most of it: it reads a great deal of existing code before it adds to it, and its share grows as the game does. The coordinator's own share stayed between one and two dollars a stage.

## 2026-12-14: demo stage 3: a notice board, and something to solve

**Built** ([docs/demo-stage3.md](docs/demo-stage3.md)), by two workers at once:

- **The trouble is state** (mid-size model): a boar ruins the fields. While it lasts the common stores fall by 3 to 5 a day, the fields see a fright on 7 days in 10 and the town's strain rises. Low stores add strain, full stores take some away, and after the trouble ends strain falls for 14 days. `Sim` gives `trouble()`, `end_trouble()`, `stores()`, `add_stores(n)`. Around a small town the forest has trails and clearings, with a lair at least 12 tiles from the square.
- **The notice board** (the larger model): a target on the square, with 6 entries by default (`--board N`, up to 12), written every morning from what is true: the trouble, what the town's talk holds strongest, how long the stores will last, opening hours. Reading an entry makes it a topic. People read it too; some do not, and some do not believe it. It posts a kill only once someone other than the killer knows of it.
- **The hunt:** a boar at the lair and a few squirrels are targets with one offer, Strike. One strike is one resolution: 3 times Body, plus twice the weapon's attack, plus a seeded draw of 0 to 19, against 34 for the boar and 20 for a squirrel. A boar that is missed runs or wounds, and armour cuts the wound. So weapons and armour now matter.
- **Who gains:** meat given at the store door goes to the common stores and eases the town; a cut given to a person warms that household. Three new operations bring the set to fifteen: `WOUND`, `TAKE`, `STORE`. One new deed kind, `Hunt`.
- **Six scripted plays pass as tests:** the board names the boar; a kill seen by two onlookers is held by at least five people within a day, strain falls and the next board tells of it; unseen, only the told know; a false claim of the kill is found out and trust falls; the store and a household reward differently; the same keys give the same hash.

**Checked by the coordinator:** `cargo test --workspace` passes 209 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; release size is 427,008 bytes; the same keys give the same operation log twice; the real window still opens and closes cleanly under the window script (closed=True exit=0); four screenshots were looked at (the board, the lair with the boar marked, the message after a strike, the board again). The workers' code was not read line by line.

**Known flaws:**

- Nobody has played it by hand. Everything above was seen through scripted keys and still pictures.
- On seed 1 at noon the first bare-handed blow kills the boar, a chance of about 1 in 20. The demo's own seed makes the hunt look easier than it is.
- Squirrels never move. Health never falls below 1.
- The headless runner cannot show the trouble, because it does not accept towns under 64 tiles.
- The size is 427 KB against a target of about 500 KB, with interiors and the generated past still to come.

**Cost, measured** as in the entry below:

| | Target | Stage 3 |
|---|---:|---:|
| Coordinator turns | at most 8 | 6 |
| Coordinator | | $1.62 |
| Worker on the larger model | | $6.61 |
| Worker on the mid-size model | | $0.80 |
| Total | | $9.04 |
| Per 1,000 lines of Rust added (1,886) | at most $2.50 | $4.79 |
| Targets met | | turns yes, cost no |

## 2026-12-14: demo stage 2: a shop, an inventory, a past

**Built** ([docs/demo-stage2.md](docs/demo-stage2.md)), by three workers at once:

- **Items and trade** (the larger model): ten items with exact effects (knife, spear, bow, leather jerkin, padded coat, calming draught, tonic, bread, meat, hide); holdings and coins for everyone; an inventory screen on Tab with the player's tension, health and skills; Trade next to Talk for anyone who keeps goods. Four new operations bring the set to twelve: `GIVE`, `PAY`, `USE`, `PRACTISE`. A payment goes through only after the goods have changed hands.
- **Price** is computed, never fixed: base value, times stock (122% for the last piece down to 82%), times how the keeper stands toward the buyer (70% for a friend to 130% for someone disliked), times the town's mood (up to 25% more). At trust of -30 or lower the keeper refuses. A won contest lowers the price.
- **The player has tension** that rises in a tense talk, halves each game hour, falls with a draught, and weakens the player's moves. **Skills grow with use.**
- **The calendar and the keepers** (mid-size model): the world starts on day 60 at 06:00, and generated deeds are dated 1 to 45 days earlier. A stall keeper stands on the square and the store keeper in the store from about 09:00 to 17:00.
- **Sentences** (mid-size model): one opener and one closer at most, no word that points at nothing, "yesterday" to "long ago", a claim used by every act, and trade lines with plurals and prices ("I want three loaves for six coins, friend.").
- **The talk was tuned:** a plain, specific, honest move now gets somewhere with about 70% of strangers.

**Checked by the coordinator:** `cargo test --workspace` passes 189 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; release size is 376,832 bytes; the same keys give the same operation log twice; four screenshots were looked at (the trade menu, the menu after a purchase with the price risen from 13 to 15 coins as stock fell, the inventory, a talk). The workers' code was not read line by line.

**Known flaws, carried into stage 3:** weapons and armour do nothing yet; haggling with a stranger nearly always fails; acts with no natural place for a claim read flat; day 60 falls on the fourth day of the third season, which nothing uses yet.

**Cost, measured** at list prices from the session's and the workers' transcripts. A stage runs from the turn that launched it to the turn before the next launch.

| | Target | Stage 1 | Stage 2 |
|---|---:|---:|---:|
| Coordinator turns | at most 8 | 7 | 9 |
| Coordinator | | $1.56 | $2.11 |
| Worker on the larger model | | $5.92 | $5.29 |
| Workers on the mid-size model | | $1.53 | $1.83 |
| Total | | $9.01 | $9.23 |
| Per 1,000 lines of Rust added | at most $2.50 | $2.92 | $5.27 |
| Targets met | | turns yes, cost no | turns no, cost no |

The stage 1 column replaces the table in the entry below, which missed the turn that launched the stage. Stage 3 uses two workers where these stages used three, because each hand-back costs the coordinator a turn.

## 2026-12-14: demo stage 1: a small town you can talk in

**The owner's direction**, from a long talk and recorded as decisions 26 to 32 in [FOUNDATION.md](docs/FOUNDATION.md#191-made-by-the-owner-2026-12-13): the world is sealed, with no outside model even in training; a person is a small changing record ("microcode") and the town's Overmind is the shared source of what people say; a decision comes out as exact operations the game executes like machine instructions, in the project's own MCL; speech is built from metadata by rules of the language; hierarchy is organic; work proceeds on a sample town with things to do; a `--dev` profile for testing.

**Built** ([docs/demo-stage1.md](docs/demo-stage1.md)), by three workers at once:

- **The slice** (the larger model): `overmind`, with eight operations (`SAY`, `TELL`, `BELIEVE`, `REL`, `TENSE`, `RUMOUR`, `REMEMBER`, `END`), a readable rules policy behind a `Policy` trait, an interpreter that clamps what breaks a limit, the town's shared talk, and a small generated past. In the game: one key acts on the nearest person, who is marked with a ring; a talk screen with a large portrait and a menu of act, topic and tone; people near may overhear and get operations of their own; `--dev` prints every executed operation; `--keys` feeds key presses before `--shot`.
- **The town** (mid-size model): towns of 40 to 48 tiles and 12 to 16 people are valid for seeds 1 to 20, and part of the working day happens on the square and at the well. At noon 9 to 15 of 16 people are outdoors over ten seeds.
- **Sentences from metadata** (mid-size model): `phrase` builds a line from roles, with several constructions per content chosen by seed, and three manners of speech by the speaker's Wits.

**Checked by the coordinator:** `cargo test --workspace` passes 165 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; release size is 340,480 bytes; the same keys give the same operation log twice; four screenshots were looked at (the town at noon, the marked target, the offer menu, the talk screen in mid-talk). The workers' code was not read line by line; the operation set was.

**Known flaws, carried into stage 2:**

- Old deeds are dated day 0, which is also today, so a person says "Today, I saved..." about something from the past.
- The weights in `talk` make a stranger resist almost everything, so the rules soften Ask. The weights need tuning against play.
- Skills do not grow yet.
- In `phrase`, openers pile up at high Wits ("Mark my words, although I cannot be certain, ..."), a few short lines use "this" with nothing to point at, and only the claim-bearing acts use a claim.
- Only people are targets.

**Cost, measured** from the stage's start to this commit, at list prices, summed from the session's and the workers' transcripts:

| | Target | Measured | Met |
|---|---:|---:|---|
| Coordinator turns | at most 8 | 6 counted, 7 with the report that follows | yes |
| Coordinator | | $0.98 | |
| Worker on the larger model (the slice) | | $5.92 | |
| Workers on the mid-size model (two) | | $1.53 | |
| Total | | $8.43 | |
| Per 1,000 lines of Rust added (3,083) | at most $2.50 | $2.73 | no |

Each worker's hand-back costs the coordinator one turn, so three workers alone take three of the eight. `scripts/session-cost.py` priced the larger worker model as the smallest one until now; its table is corrected.

## 2026-12-14: M1 wave 1: the sheet, the move, and what is known

**The owner's word of the day**, recorded as decisions 23 to 25 in [FOUNDATION.md](docs/FOUNDATION.md#191-made-by-the-owner-2026-12-13):

- The only model in the game is our own, specially built one, and it drives one thing: the neurotic network of the whole world's characters. The game calls no outside model.
- The project is as cheap as it can be and takes nothing from outside: pixels, font, tiles, sound and words come from its own code.
- Sound comes from our own generator (it exists, `crates/audio`). It is set aside for now.

Read here as: "our model" is the Overmind's net, which decides how a mind reacts, and the rule voice goes on speaking. If the owner means a model that also writes the lines, milestone M5 changes. Section 11.4, the adapters to outside models, is marked on hold; whether they stay as tools outside the game for the benchmark is the owner's to say.

**Built** ([docs/m1-wave1.md](docs/m1-wave1.md)):

- **The sheet** (`world::sheet`, the coordinator's part): seven attributes and six social skills. A skill starts from two attributes and grows with use. What a character can use at a given moment is the skill scaled by composure, which falls with the character's own tension; Nerve and Grit slow the fall. Every generated person has a sheet that fits their temperament.
- **The vocabulary of knowledge** (`world::social`, the coordinator's part): claims from a closed list, a belief with its evidence, teller and number of tellings, a deed, and a one-sided relation between two people.
- **`talk`** (a worker): the 28 acts in seven groups, tones, twelve levers, reading a move, weighing its power against the listener's resistance, the contest, and the rules that end a talk (six exchanges, two that change nothing, never the same question twice, a wall after two refusals).
- **`know`** (a worker): each mind's beliefs, who notices a deed, telling a claim on with its chain, and finding a lie out through other people.

**What the workers changed from the packet**, accepted as reasonable:

- `know`: a carrier who witnessed a thing does not lose confidence in it when someone refutes a retelling; case 2b needs a known earlier teller, or there is nobody to blame.
- `talk`: a tone's lever takes the first slot when the act pulls none; a lie with no lever still draws on Guile; "pushed" counts every noted move on the topic.

**Not done in this wave:** nothing of this is wired into the running game. No mind decides yet (`overmind`, wave 2), and there is no composer or journal on screen (wave 3). The review was the workers' own tests, the workspace's checks and a reading of the two central functions, not a line-by-line review.

**Cost, measured** from the owner's message to the commit, at list prices. The coordinator's side is summed from the session transcript's token counts; the workers' side is the change in `scripts/session-cost.py`'s running total, which also holds one blind judge of the entry below (about a cent).

| | Target | Measured | Met |
|---|---:|---:|---|
| Coordinator turns | at most 8 | 8 counted, 10 with the two that follow the count | no |
| Cost per 1,000 lines of Rust | at most $2.50 | $4.97 | no |
| Coordinator | | $5.40 | |
| Workers (two, mid-size model) | | $0.85 | |
| Total | | $6.25 | |

- 1258 lines of Rust were added: 319 by the coordinator, 939 by the workers.
- The coordinator wrote 58,910 output tokens in these turns, planning included, and that is most of its cost. The session's context had also just been rebuilt after a summary, and writing it to the cache again cost 176,164 tokens at the cache-write price.
- The first version of this entry gave figures for the whole stretch since wave 5 (50 turns, $14.68), because the script takes its intervals from the wave commits only. Those figures were wrong for this wave and are replaced here. The script still needs a way to take an arbitrary start.

- **Checked:** `cargo test --workspace` passes 137 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; no floats and no hash maps in the new crates; two headless runs of seed 2 give the same state hash; release size on stable is 239,104 bytes, unchanged in kind because the new crates are not linked into the game yet.

## 2026-12-14: five rounds of blind judging, and what they changed

The blind test of the entry below was repeated after each change, always with fresh judges on the smallest model, six towns under new random letters, and the task of splitting them into three calm and three tense. Chance is 3 of 6.

| Round | What was new | Frames per town | Judge A | Judge B |
|---|---|---|---|---|
| 1 | nothing: the build as it was | one day: midday, 17:30, 19:30 | 2 of 6 | 2 of 6 |
| 2 | voice, face and behaviour thresholds moved to the range towns occupy | same | 4 of 6 | 4 of 6 |
| 3 | a small sign over the head: a note, an exclamation mark, a bolt, a question mark | same | 4 of 6 | 4 of 6 |
| 4 | signs shown more often (content under 27%, an emotion from 33%) | three days at 17:30 | 4 of 6 | 4 of 6 |
| 5 | the stranger's effect scaled by the town's mood | same as round 4 | 4 of 6 | 4 of 6 |

- **The result plateaued at 4 of 6.** The first recalibration took the judges from below chance to above it. Nothing after that moved the count, so M0's exit test, that a newcomer can tell a town's mood without the overlay, is **not met**.
- **What did change is what the judges saw.** From round 3 they read the signs without being told what they mean, and two of them rated their confidence medium where all had said low. In round 5 a calm town was described as having no signs and only easy lines, and another as showing notes, which no earlier round produced.
- **The frames were changed after seeing results.** Round 4 samples three days where rounds 1 to 3 sampled one, because a single incident on the sampled evening decided the calmest town's reading in rounds 2 and 3. Rounds 1 to 3 and rounds 4 to 5 are therefore not directly comparable.
- **One answer is ambiguous.** In round 5, judge A's letters give 4 of 6, but its own evidence lines attach two town names to the wrong letters; read by town name its split is 6 of 6. It is counted as 4.
- **Two causes found by reading the judges' evidence**, both fixed:
  - The voice and the faces were tuned for tension between 33% and 66% while towns live between 20% and 50% (round 1).
  - The player's own presence made everyone nearby suspicious in every town alike, so the people on screen were the least representative ones (round 4). A calm town now shrugs at a stranger: the effect is nothing at a mood of 20% and full from 45%.
- **Two causes still open:**
  - An incident on screen reads as a tense town even in a calm one. That is true to the moment and wrong about the town.
  - A town whose tension is mostly irritability reads as merely grumpy.
- **Limits of the method:** ten judges, six towns, still images, a model and not a person. It finds causes well and proves nothing about a player.
- **Cost of this stretch**, from wave 5's end to here, by `scripts/session-cost.py`: 40 coordinator turns, $6.68 for the coordinator and $1.66 for workers and judges, $8.35 in all. A judge costs about a cent. The coordinator's turns were the cost again, five times the target of 8 a wave: each round of judging took two or three turns. Running total for the build: $24.49, against $50.35 for the same tokens at the coordinator's rates.
- **Checked:** `cargo test --workspace` passes 115 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; two headless runs of seed 2 over 28 days give the same state hash; release size on stable is 238,080 bytes.

## 2026-12-14: two measurements: a blind reading of the mood, and one packet on two models

**Can the mood be read from the screen?** M0's own exit test says a newcomer should tell a town's mood without the overlay. It was tried with blind judges: for six generated towns (seeds 1 to 6, day 3), three frames each (midday, 17:30, 19:30) were written with `--shot` with no overlay and stacked into one image per town under a random letter. A judge on the smallest model saw only the six images and had to split the towns into three calm and three tense. The simulation's own mood levels were 22%, 23%, 27% (calm) and 35%, 37%, 39% (tense).

| Round | Judge 1 | Judge 2 |
|---|---|---|
| Before recalibration | 2 of 6 right | 2 of 6 right |
| After recalibration | 4 of 6 right | 4 of 6 right |

- **First round: worse than chance.** The judges' evidence showed why. The voice's bands were set for tension between 33% and 66%, but towns live between 20% and 50%, so nobody ever spoke in the "high" band, and calm people remarked that "tempers run high" in any town above 25%.
- **Recalibration** to the range towns occupy: the voice's bands moved to 30% and 44% and its remarks on the town's mood to 33%; faces show an emotion from 34% and contentment under 24% (were 45% and 20%); people hurry from 38% anxiety (was 50%) and keep away from the stranger from 40% suspicion (was 55%).
- **Second round: better, not good.** Both judges misread the calmest town because an incident there happened to be on screen, and each misread one tense town. All four judges said the faces were too small to read and that they judged almost entirely by the speech bubbles. So the exit test is **not met yet**: with two judges and six towns the improvement is an indication, not a result, and a model reading a still image is not a person playing. What it points to for M1: a mood sign that reads at a glance (larger faces or a mark over the head), and more difference in who is outdoors.

**What does a packet cost on each model?** The same packet ([docs/audio-packet.md](docs/audio-packet.md), a four-voice synthesizer) was given at the same moment to a worker on the mid-size model and to one on the coordinating model, each in its own folder, with the same prompt.

| | Mid-size model | Coordinating model |
|---|---:|---:|
| Cost at list prices | $0.21 | $1.36 |
| Output tokens | 7,485 | 12,057 |
| Time | 57 s | 112 s |
| Lines of Rust | 329 | 403 |
| Its own tests | 8 pass | 10 pass |
| Clippy | clean | clean |

- This is the measured comparison that the earlier cost table lacked, for one packet: the cheaper worker cost 16% of the other. It is one packet, so it says nothing about harder ones, and the two results were not reviewed against each other line by line.
- The cheaper worker's crate was kept as `crates/audio`; the other was deleted after measuring.

**Sound is now in the game**: a step sound, a blip when someone speaks, and a slow background line that draws on darker notes as the town's mood rises. `--mute 1` turns it off. The window test passed with sound on (exit code 0). Nobody has listened to it.

- **Checked after all of this:** `cargo test --workspace` passes 115 tests with one report-only test ignored; `cargo clippy --workspace` gives no warnings; release size on stable is 237,056 bytes.

## 2026-12-14: the cost of M0 in money, and a target for M1

- [scripts/session-cost.py](scripts/session-cost.py) reads the coding session's own records, sums token usage between the commits that ended each wave, and prices it at list prices per million tokens (coordinating model 8 in, 40 out, 0.20 cache read; mid-size worker 2, 10, 0.10; smallest worker 0.10, 0.50). The price of a cache write is assumed to be twice the input price.

| Wave | Coordinator turns | Coordinator | Workers | Total | Same tokens at the coordinator's rates | Saved | Lines of Rust added |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 14 | $3.16 | $1.13 | $4.29 | $7.48 | 43% | 2,806 |
| 2 | 21 | $3.36 | $3.26 | $6.63 | $15.34 | 57% | 4,587 |
| 3 | 7 | $0.91 | $0.72 | $1.63 | $3.53 | 54% | 503 |
| 4 | 8 | $1.00 | $0.69 | $1.69 | $4.96 | 66% | 263 |
| 5 | 10 | $1.52 | $0.38 | $1.90 | $2.94 | 35% | 290 |
| this analysis | 4 | $1.30 | $0.00 | $1.30 | $1.30 | 0% | 0 |
| **Total** | 64 | $11.26 | $6.18 | **$17.44** | **$35.55** | **51%** | 8,449 |

- **Reading it.** Building M0 cost about $17 at list prices. The same token volumes on the coordinating model alone would have cost about $36, so delegation saved about half. This baseline is computed, not measured: a single model working alone would have used a different number of tokens, and no such run was made. The work ran on a subscription, so these are list-price equivalents and not a bill.
- **Where the money went.** The coordinator's share is 65% of the total, and most of it is re-reading its own context on every turn. Waves 3 and 4, with 7 and 8 turns, cost a third of what waves 1 and 2 did per wave. Wave 5 has the lowest saving because its turns were spent on the window test and on measuring, not on delegated building.
- **Target for M1**, to be measured with the same script: at most 8 coordinator turns per wave, and at most $2.50 per 1,000 lines of Rust added over the milestone (M0 came to $2.06). Tuning waves are exempt from the per-line figure and are held to $2 a wave.
- The figures cover the building only, from the first work packet on. The design conversation and the founding document before it are not included.

## 2026-12-14: M0, wave 5: four scales, a real-window test, and the cost so far

- One smaller agent built the packet in [docs/m0-wave5.md](docs/m0-wave5.md) in `crates/sim`: **groups** (a household for every shared home, a crew for every shared workplace) with a quick shared mood that pulls its members, and a slow **world mind** that drifts toward the locality, is moved by tidings from afar, and pulls the locality's resting level. Tension now exists at the four scales M0 asks for: person, group, locality and world.
- The coordinator added the group and world moods to the developer overlay and the headless runner, and stopped drawing the bubble of a speaker who has walked off the screen.
- **Checked:** `cargo test --workspace` passes 107 tests, with one report-only test ignored. `cargo clippy --workspace` gives no warnings. Two headless runs of seed 2 over 56 days gave the same state hash. Release size on stable: 233,984 bytes.
- **Measured** over 56 days: seed 2 holds a mood level of 40% to 42% with 1 to 4 people outdoors at 19:30, and seed 6 a level of 24% to 27% with 5 to 7. The towns have 18 and 17 groups, and the world mood ended at 35% and 27%.
- **The real window was driven with real keyboard messages** by [scripts/window-test.ps1](scripts/window-test.ps1): it starts the release game, posts key-down and key-up messages to its window, captures the window three times and closes it. Result, run twice: the player walked right and down (72% of the pixels changed between the first two captures and the camera followed), F2 showed the overlay, F3 caused a fright and a startled line appeared over a person, F1 switched to the dusk palette, and closing the window ended the program with exit code 0. This replaces "nobody has played it by hand" for the input path. It does not replace a person judging whether the mood reads from the screen.
- **Deviations the agent reported:** two bounds in earlier tests were loosened because of the new pulls: a shock must fade to under 25% (was 20%), and towns must differ by 10 points over the second month (was 12; measured 11).
- **Cost, measured from the session records** since the building began, before this wave: the coordinating model produced 104,000 output tokens and 1,228 of the lines of Rust; the smaller models produced 261,000 output tokens and 6,527 lines. So 84% of the code and 71% of the output tokens came from cheaper models. The largest cost on the coordinator's side was re-reading its own context: 9.3 million cached input tokens over 55 turns, about 170,000 a turn. The lesson for the next milestone: fewer coordinator turns and larger packets, and no turn that only reports status. No run without delegation was made, so there is no measured saving to state.

## 2026-12-14: M0, wave 4: moods that last, and news that is spoken

- Two smaller agents built the packets in [docs/m0-wave4.md](docs/m0-wave4.md). In `sim`: a town carries a lasting **strain** drawn from the seed that raises the level its mood returns to and changes every 6 to 14 days, and staying in for social slots and errands is now a chance that rises with a person's tension and the town's mood. In `voice` (built by the smallest model): a `Rumour` occasion, so that passing on news has a spoken line.
- The coordinator wired the rumour line into the game's bubbles and added the strain to [FOUNDATION.md, section 6.2](docs/FOUNDATION.md#62-how-it-moves).
- **Checked:** `cargo test --workspace` passes 101 tests, with one report-only test ignored. `cargo clippy --workspace` gives no warnings. Two headless runs of seed 2 over 56 days gave the same state hash. The windowed release build ran 150 frames and exited 0. Release size on stable: 229,376 bytes.
- **Measured** over 56 game days in generated towns of 30 people, sampled every eighth day. Seed 2 (troubled): mood level 38% to 43% throughout, 1 to 4 people outdoors at 19:30, quarrels rising from 3 to 12 a day as irritability rose from 20% to 41%. Seed 6 (calm): mood level 24% to 29%, 4 to 8 people outdoors at 19:30, 3 to 8 quarrels a day. The agent's table for seeds 1 to 6 gives mean levels between 24% and 41% that hold in both halves of the run.
- This closes the two weak points recorded after wave 3: moods no longer fade to one common level, and an emptier evening is a lasting sign of a tense town.
- **Deviations the agent reported:** the rule that a trouble must end when strain is above 30 points uses the mean of the three parts; gaps between strain events are 6 to 14 days where the packet said 6 to 10 on average.
- **Limits:** evenings are quiet everywhere (at most 8 of 30 people out at 19:30 even in the calm town), which may be too empty to look alive. Whether a visitor reads the mood from the screen alone has not been tried with a person. Sound is not used. The tension of the player, groups and the world mind belong to later milestones.
- **Cost of the four waves:** eleven agent runs (nine on the mid-size model, one on the smallest, one resumed for tuning), about 910,000 tokens on their side in total. No run without delegation was made to compare against.

## 2026-12-14: M0, wave 3: tension that changes behaviour

- One smaller agent built the packet in [docs/m0-wave3.md](docs/m0-wave3.md) inside `crates/sim`: the locality's mood is now a slow mind of its own with a memory of about three days; every town starts with a drawn past (calm, uneasy or troubled); news of an incident travels in contact and is forgotten after three days; people grow used to repeated incidents; a tense town has more incidents; and tension changes behaviour (staying in for social slots and errands, hurrying, keeping away from the stranger).
- The coordinator wired the new `News` happening into the game and the runner. The headless runner now also prints the mood's level, tellings, and how many people are outdoors at noon and at 19:30.
- **Checked:** `cargo test --workspace` passes 96 tests, with one report-only test ignored. `cargo clippy --workspace` gives no warnings. The windowed release build ran 120 frames and exited 0. Release size on stable: 226,304 bytes.
- **Measured** by the agent over 28 days in generated towns, seeds 1 to 6: the mood's level ranged 19–28%, 19–39%, 20–28%, 20–41%, 19–37% and 19–24%; quarrels 2.8 to 7.2 a day; incidents about one every two days. The coordinator reran seeds 2 and 6: seed 2 starts troubled at 39% and is down to about 21% by day 21; seed 6 stays between 19% and 23%.
- **Seen in one frame:** the town of seed 2 at 19:04 on day 1 had 11 of 30 people outdoors before this wave and 6 of 30 after it, and nobody stayed within reach of the player.
- **Still weak:** every town drifts back to about 20% within two to three weeks, because incidents at about one every two days do not keep a mood up. In the runner's daily counts the number of people out at 19:30 did not change from day to day (11 in seed 2, 9 in seed 6), so staying in shows on the first evening of a troubled town but is not yet a lasting sign. The tension of the player, groups, and the world mind are not built.
- A news telling has no spoken line yet: the voice needs an occasion for it.

## 2026-12-14: M0, wave 2: a town, people, tension, words

- The coordinator wrote the data model (`crates/world`) and the packets in [docs/m0-wave2.md](docs/m0-wave2.md). Four smaller agents built in parallel: `genesis` (the land, a settlement with a square, homes, a tavern, a store, a shrine, workshops and farms, names, households, routines), `sim` (an event queue, routines with path finding, tension with decay, contagion in contact, quarrels, incidents, evening relief, the locality's mood), `voice` (a rule voice that words a moment from small tables) and an extension of `present` (people with five faces, fifteen tiles, speech bubbles, a dialogue box, meters).
- The coordinator wrote the session and the view in `app-game` and the runner `app-headless`. In the game: walk with the arrows, Z talks to whoever is near, people speak in bubbles when they chat, quarrel or are startled, F2 shows the developer overlay, F3 causes a fright where the player stands, F4 runs time 60 times faster.
- **Checked:** `cargo test --workspace` passes 90 tests (kernel 27, present 24, sim 12, genesis 11, voice 6, platform-win32 4, world 3, app-game 3), and `cargo clippy --workspace` gives no warnings. The headless runner gave the same state hash in two runs of 7 game days. The windowed game ran 150 frames in the release build and exited 0. Three frames written with `--shot` were looked at: the square at noon, and the square in the evening at tile sizes 16 and 32 with people, faces, bubbles and the overlay.
- **Measured** over 28 game days in a generated town of 30 people (seed 1): about 73 calm talks and 2.6 quarrels a day, an incident about every day and a half.
- **Size:** the release build on the stable toolchain is 220,672 bytes.
- **A first tuning round was needed.** The first full run had about 175 quarrels a day and a mood that never moved. The simulation agent lowered the quarrel chance and added incidents and evening relief.
- **Not good enough yet:** the locality's mood still stays between 17% and 21% all month, with short spikes after an incident. The feedback loops of [FOUNDATION.md, section 6.3](docs/FOUNDATION.md#63-what-it-does) are not built, so tension does not yet change what people do, and a newcomer cannot yet tell one town's mood from another's. This is the main open item of M0.
- **Not checked:** nobody has played it by hand. Sound is not used by the game yet. Groups, the world mind, the player's own tension, attributes and skills, deeds and records are not started.

## 2026-12-13: M0, wave 1: a window and a walker

- The coordinator wrote the workspace, the ports in `crates/platform` and the work packets in [docs/m0-wave1.md](docs/m0-wave1.md). Three smaller agents built one crate each in parallel: `kernel` (fixed point, game time, ids, counter-based random draws, hashing), `platform-win32` (window, input, clock, audio, file storage) and `present` (canvas, an 8×8 font of our own, three palettes).
- The coordinator wrote `app-game`: endless terrain that is a pure function of the seed, a walker drawn as rows of rectangles, collision, a status strip, palette switching on F1, and the options `--seed`, `--tile`, `--scale`, `--palette`, `--frames` and `--shot`.
- **Checked:** `cargo test --workspace` passes 49 tests (kernel 27, present 13, app-game 5, platform-win32 4). `cargo clippy --workspace` gives no warnings. The game ran windowed for 90 frames in the debug build and 60 in the release build and exited 0. Two frames written with `--shot` were looked at: tile 32 with the daylight palette and tile 16 with the dusk palette, and the terrain, the walker and the text were readable in both.
- **Size:** the release build on the stable toolchain is 136,192 bytes (`sh scripts/size.sh`). It links the C runtime dynamically.
- **Not checked:** nobody has played it by hand yet, so key handling in a real session, resizing and sound are untested beyond the adapter's own smoke run. The font's digits and punctuation were seen only in the status strip.
- Known gaps: the window does not release held keys when it loses focus; the game stops while the window is being dragged.

## 2026-12-13 (later): the owner's answers

- The repository stays local. The size target is about 500 KB and approximate for now, so builds report the size and warn, and do not fail. How the release is built is deferred.
- The skill structure follows classic talk-heavy RPGs. The foundation now has seven attributes and skills built on them ([section 3.4](docs/FOUNDATION.md#34-attributes-and-skills)).
- Reputation is not tied to charisma. A reaction has three sources that stand side by side: what the character can do, what the world knows, and who the other person is ([section 3.5](docs/FOUNDATION.md#35-three-things-decide-a-reaction)).
- Knowledge of a deed starts with witnesses and becomes a record only through an institution. A record has a level from 0 to 5 that sets its reach, and some minds stay outside it ([section 7.4](docs/FOUNDATION.md#74-deeds-witnesses-and-records)). Institutions are group minds with a ledger and channels.
- This Overmind is version 2 of the earlier prototype's model. The differences are in [section 10.5](docs/FOUNDATION.md#105-what-makes-this-version-2).
- The tile size is an input of generation, 16 pixels at the least. The earlier proposal to draw the world at double size is dropped ([section 13.1](docs/FOUNDATION.md#131-screen)).
- Working rule: one coordinator, smaller agents for the building ([AGENTS.md](AGENTS.md#how-the-work-is-organised)).

## 2026-12-13: the founding document

- The owner gave the brief in conversation: a minimal 2D role-playing game as a testbed for a general social model and for a Model Context Language benchmark, at most 500 KB with the binary.
- Three sibling projects were read on disk: a social RPG prototype, the Model Context Language research and a language engine prototype. What is taken from each is in [docs/research.md](docs/research.md#2-what-is-taken-from-the-sibling-projects).
- **Language decision by measurement.** A window with a framebuffer in Go is 1,300 KB stripped. A Rust program with the window, palette framebuffer, audio, thread, child process and TCP client is 94 KB with a size-tuned nightly build and 263 KB on stable. The program and the six measured variants are in [spikes/size-probe](spikes/size-probe/README.md). Every variant was run and exited 0.
- A literature pass by web search covered social simulation in games, language models as agents, models of mood, opinion and norms, and the engineering questions. Summaries were read, not full papers. [docs/research.md](docs/research.md) marks how each item is known.
- [docs/FOUNDATION.md](docs/FOUNDATION.md) was written: the brief expanded sentence by sentence, the design, the architecture, budgets, tests, a roadmap from M0 to M6, risks, fifteen owner decisions recorded and twelve proposals awaiting confirmation.
- Side effect on the machine: the `rust-src` component was added to the nightly Rust toolchain, which the size-tuned build needs.
- Not done: no game code, no model call, no remote repository. The repository is local only until the owner names it.


## Organic speech, waves O00–O10

All speech is written. In `--speech organic` every line is one emission heard by whoever is in reach. Lines are perceived with gaps over distance and walls, and they carry a motive. A fact passes only through a line the listener understood.

What was built:
- **Chat:** a bottom dock at 15 % of the height. T opens the typing box, Enter sends, `/w` whispers, `/c` calls, and `/to NAME` addresses someone. E → Talk only opens the addressed box.
- **Knowledge:** beliefs are time-scoped, and an honest error is kept apart from a lie by a research-only audit.
- **Motives:** shortage, news, hearsay, muttering into the air, greetings and replies. Decision heads are learnt only from observed outcomes.
- **Groups:** a floor that one person holds at a time, with joining and leaving.
- **Social:** tastes, gift appraisal with suspicion, and directed trust.
- **Language:** per-resident vocabulary and cultural variants.
- **The Missing Flour slice:** a request, a price, haggling and a sale, by typing.

Checked by tests (workspace 1354 passing), by text through the probe and the speech log validator, and by preregistered runs on reserved seeds. Several of those runs gave null results; they are written down in `docs/organic-speech-*.md`.

Old speech stays the default and keeps its hashes and ui baseline. Progress and open points are in `docs/organic-speech-implementation.md`.

## 2026-12-15 Typed chat as the default interface

The player binary is organic and living by default. T opens a chat that unfolds over the foot of the frame (about 35 %, the resting dock stays 15 %), Enter sends, Esc cancels, PageUp and PageDown scroll. Addressing is by name or description in the text; unaddressed greetings are answered by context; typed buying honours the quantity. The menu talk stays for `--speech old` and the winter demo. Plan: docs/chat-interface-plan.md. Open: the ui-baseline retake (owner), `--fixture` in app-game, the remote for pushing.

## 2026-12-15 Workers start from origin/main

A worker's worktree is cut from `origin/main`, not from the local `main`. While the coordinator held main back (waiting for the 5L7 fix), two workers started 176 commits behind and one before 4L1c; each had to merge main first. Rule: push main after every merge that passes the gate; if main must be held, tell each new worker to `git merge main` first. A breaking merge is better reverted locally than held unpushed.

## 2026-12-15 Joints: one neighbour rule (2G4 in part)

`world::joint` holds the rule: a 4-bit mask of the neighbours (north 1, east 2, south 4, west 8) and its shape (alone, end, straight, corner, T, crossing). `art::joint` draws fences, walls, roads, rivers and shores from it, one arm per joined side reaching the cell edge; `studio joints <kind>` writes all 16 joints (fence: plus gate closed, gate open, broken and whole by seed). Tests: `every_mask_has_a_piece`, `every_kind_reaches_each_joined_edge_and_only_that_edge`, `the_rule_is_shared` (bits equal to `present::tiles`), `a_gate_has_two_states`, `fences_break_by_seed_in_about_one_case_of_three`. Not in play: the world has no gate tile (genesis places none, so no state hash moved), the live fence still reads its own mask in `app-game` (to move onto `world::joint` when app-game is free), and roads, walls, rivers and shores have no joins in the live game. Gates open in play: not yet, so the packet is in part.

## 2026-12-15 A pipe hid a failed merge

`merge-worker.ps1 ... | tail -3 && next` ran `next` after a conflict, because the pipe's exit code is tail's. The pre-commit hook stopped the commit of the markers. Chains that pipe the merge's output start with `set -o pipefail`.

## 2026-12-15 5G4b: the game draws its people with the art crate

`app-game` depends on `art`. `figures::person_of` (one pure function, tested) turns a world record into the crate's description; the world figure, the card's picture and the chat's 10-pixel portrait are drawn from it through `art::cache::Cache` with `asset::person_key` (new: a person as a key, round-trip tested over 200 seeds; the lod range now starts at 6 for the chat's portrait; `people::foot_row` gives the feet's row). The figure keeps its tile footprint (one tile wide, the feet on the same row; a test checks 16, 32 and 48). Equipment wielded or worn changes only its layer and shows at once in the world and on the card. Not drawn any more: the face's expression (the sign over the head stays), breath and blink; the figure's shadow is the crate's green. State hashes of five seeds unchanged (gate -Measure). `docs/ui-baseline/check.ps1`: 52 of 73 rows differ (expected, not re-recorded). Frame time, headless release, 960x540 street of seed 1: 294 us before, 294 us after (`cargo test -p app-game --release draw_bench -- --ignored --nocapture`). Left: the shadow colour on sand, `windows.rs` people list drawn through the same figure at a guessed size.

## 2026-12-16 A reformat buried a change

A worker ran rustfmt over the genesis crate: about 1000 changed lines of formatting around an 80-line change. The repository is not formatted by rustfmt. The packet skill's standing rules now forbid it; the branch was sent back to keep only its change.

## 2026-12-16 Long pipelines off

The owner asked to go by feel for now: no full gate, hash measure or 100-day run per merge; changed crates' tests only, goldens re-recorded when a pin fails, play-testing by hand. The 67 merges of the last day each waited on that chain.
