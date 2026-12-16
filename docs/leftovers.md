# Leftovers of the masterplan state (audit R4)

Status: 2026-12-15, audit only. No code and no masterplan row changed. Source: the state table of [masterplan.md](masterplan.md) section 6 (stages 0 to 7), with wave W in section 6a. Each "in part", "left", "not wired", "not yet", "to fix" or "to write" note was turned into one row. Packet ids are the masterplan's. Coverage by [reader-gaps.md](reader-gaps.md) is by its line ids (its table, its "Five causes" and its vocabulary and 5L3c sections).

Conventions:
- **Lane** follows the files a leftover touches, not only the packet's own lane: L = `lingua`; S = `know`, `overmind`, `town`, `sim`, `talk`, `phrase`, `voice`, `chronicle`, `mind`, `app-headless`; G = `app-game`, `pane`, `present`, `art`, `genesis`, `world`.
- **Size**: small = one module, about an hour; medium = a few modules or about a day; large = a packet of several steps.
- **Covered by** names a masterplan row not yet done whose "done when" includes the leftover, or a reader-gaps line. "none" means no row or line carries it.

## Leftovers

| packet | leftover | files | needs first | lane | size | covered by |
|---|---|---|---|---|---|---|
| 0G5 | The real-window audit (keyboard, full screen at 16:9, 16:10 and 21:9, mouse) is written as the owner's check and has not been run. | none (report) | the owner, on a real window | G | small | none |
| 1L8 | The drives' pressure and `Vector.bias` are read by the code but are missing from the input table of lingua.md 13.1. | docs/lingua.md (13.1) | none | L | small | none |
| 1S2 | Manner cells for broken, short and cut-off speech have no code (only `Said::of`), and the feeling cells the code lacks are named for 4S8 and 4S9. | docs/overmind.md (7.1), `town/src/answer.rs` | 4S8 | S | medium | 4S8, 4S10 |
| 1S9 | The name the player gives is kept by the chat, not stored in `know` as a claim about the player. | `know`, `town/src/reply.rs` | 4S7 | S | medium | 4S7 |
| 1G1 to 1G6 | No real-window check has been made; the owner's check stands for the six chat and screen packets. | none (report) | the owner, on a real window | G | small | none |
| 1G4 | The head repeats the addressee before the draft; the note says to tidy it in 2G7, but the 2G7 row (context marks) does not name it. | `app-game/src/side/say.rs` (`head_text`) | none (2G7 done) | G | small | none |
| 1G7 | The owner has not chosen one of the three layouts (OD5). | docs/ui-layouts | the owner's decision OD5 | G | small | 4G3 |
| 1G8 | 33 tests and 2 probe scripts are named "to write"; F11 and the frame time need a real window. | docs/gameplay.md (section 7), app-game and app-headless tests | the owner's window for F11 and frame time | G | medium | 8G1, 8G3 (partly) |
| 2S2 | Hostility between villagers stays rare (2 of 870 pairs on seed 1), because the town does not raise it on its own. | `town/src/reply.rs`, `overmind/src/affect.rs` | none | S | medium | W10 (6a, marked done, result still rare) |
| 2S8 | A shortage is felt only partly: food-seeking falls when the inn is empty; the difference in talk, mood and requests of the row is not shown. | `town/src/drive.rs`, `motive.rs`, `sim` | none | S | medium | none |
| 2G4 | The world has no gate tile, so the fence gates of the studio are not in play. | `world/src/lib.rs` (`Tile`), `art/src/joint.rs`, `app-game/src/view.rs` | none (2G1 done) | G | medium | none |
| 2G5 | DONE (2026-12-16): districts exist in `genesis::districts` and are tested. | `genesis/tests/town_function.rs` | none | G | small | none |
| 2G8 | The seed suite's first part is six invariants over 50 seeds; the brief's other checks (missing sprites, bad palettes, unreachable interactions, lost or doubled items, slow runs) are not in it. | `genesis` tests, `app-headless` | 2G5 (done) | G | large | 8G1 |
| 3S5 | The state claim still travels beside the plan, as a message; "I need wheat" is claimed against the work place's key, so its plan and claim differ. | `know/src/state.rs`, `town/src/admit.rs` | 4L11 (the composer's messages carry place and stock) | S | medium | named in 3S5's note as 4L11; 4L11's row does not name it |
| 3S8 | Past tense is worded only for "yesterday"; the realiser lacks it for other days. | `lingua/src/english/realize.rs` | none named | L | medium | none |
| 3G3 | Of the five faults of `apply`, one test case is wrong, and a store into a place that is not a store stays open until the record names the place. | `overmind/src/apply.rs`, `app-headless` (script) | a record that names the place (no packet) | S | small | none |
| 4L1 (with 3L3, 3S1, 3S2, 3S4, 3G1) | The frame type still exists: step 4L1h remains (`Circle::hash_into`, and town's `Notice` and conversation still hash the view); the frame's own files and converters stay (lingua.md 13.8); names remain in lingua, world, town and overmind. | `lingua/src/frame.rs`, `world/src/lib.rs`, `app-headless`, `town` | none (3L3, 3S4, 3S3, 3G1 done) | L | large | none (6L5 removes the old reader and composer, not the frame) |
| 4L8 | 10 of the 82 corpus meanings do not compose (72 of 82 do). | `lingua/src/english/constructions/` | none | L | medium | none |
| 4L10 | Three short forms do not read back and are named as gaps. | `lingua/src/english/compose.rs` | none | L | small | 5L9 |
| 4L11 | Two-word names are worded by the old realizer, because MCL names are one word; the used/lost check and the phrase forms still run on the old text. | `lingua/src/english/adapt.rs`, `english/mod.rs` | an MCL form for multi-word names (no packet) | L | medium | old text: 6L5; two-word names: none |
| 4S1 | The screen does not draw a notice's category, day or new-mark. | `app-game/src/windows.rs`, `town/src/board.rs` | 4G6 | G | medium | 4G6 |
| 4S2 (direction) | No answer to "How do I get to ...?" or "Who runs ...?", and no compass concept for "north" (MCL has `Distance`, from 5L3b). | `lingua/src/english/entry.rs`, `concepts.rs`, `town/src/answers/place.rs` | a compass and route concept in the MCL legend (no packet) | L | medium | reader-gaps 019, 027, 030, 035 |
| 4S2 (far) | "Is it far?" is unread: the reader has no quality for "far"; the entry table is not read. | `lingua/src/english/entry.rs`, `lexicon.rs` | a concept `Far` in the English enum | L | small | reader-gaps (vocabulary section), 5L7 |
| 4S3 | Answers about people are one clause, and "they" is used for people, since people have no sex in the world. | `town/src/answers/people.rs` | none | S | small | 5L5 (partly) |
| 4S4 | Kin, years in the town and likes are not modelled, so those questions get "I won't say." | `world` (person model), `genesis/src/folk.rs`, `town/src/answers/own.rs` | a model of kin and likes in `world` (no packet) | G | medium | none (reader-gaps 018 covers the word "family" only) |
| 4S5 | Weather is not modelled, so "How is the weather?" gets "I don't know."; no world or sim state carries weather. | `sim`, `world`, `town/src/answers/time.rs` | a weather state in `sim` (no packet) | S | medium | none (reader-gaps 004 is the reader's gate) |
| 4S6 | News answers: the teller's name is lost; only today's and yesterday's events are told; the composer has no "Nothing much." so the empty answer is "I don't know."; boar, quarrel, attack and kill have no words in the legend. | `town/src/answers/news.rs`, the composer, the legend | 5L7 (words); a teller kept in `know` (no packet) | S | medium | 5L7 (words only) |
| 4G4 | 43 canvas calls still draw the old 8-pixel cell, as the note lists. | `app-game` (canvas calls) | none | G | medium | none |
| 5L1, 5L2 | The chunker and the clause segmenter are not wired into the reader; the chunker lacks "rain", "spare", "gather" and "mind" as verbs and refuses stative progressives. | `lingua/src/english/chunk.rs`, `segment.rs`, `read.rs` | 5L4 | L | small | 5L4 (wiring); 5L7 (verbs, partly); reader-gaps 004, 080 (tag questions) |
| 5L8 | The 314 formulas are not wired into the reader, and the legend has no `Discourse` type. | `lingua/src/english/formula.rs`, `read.rs`, the legend | 5L4 (decides `Discourse`) | L | medium | 5L4 (named in state); 6L1 (discourse markers) |
| 5L7 | The reader reads 11 to 19 of 40 plain lines; a word known only by its class is asked about; "stole", "steal", "attacked" have no concept; "interesting" has no quality. | `lingua/src/english/general.rs`, `lexicon.rs` | new concepts in the legend | L | medium | reader-gaps (vocabulary section, 5L3c section) |
| 5L3c | Concepts the reader lacks: "mind", "interrupt", "helper", origin, "north", "interesting"; the older parser's gate on `Concept::MORE` keeps 89 words unknown (weather, hope, rain, winter), so arrive, remember and lose stay unread. | `lingua/src/concepts.rs`, `english/mod.rs` (`everything()`) | a decision on the reader's context (reader-gaps cause 1) | L | small | docs/reader-gaps.md (causes 1 and 3; 5L3c section) |
| 6G5 | On the older `hearing.talks` path, talk is never seen in the default game on seed 1. | `app-game/src/bubbles.rs` | OD11 (the owner's decision) | G | small | 6S1 |
| 7G2 | Stall awnings are not lit at night (lamps, torches and fires are 7G3's). | `present`, `app-game/src/view.rs` | none (5G1 done) | G | small | 7G3 covers lamps, torches and fires only |
| 7G5 | Visual leftovers of the developer view: its boxes draw over the F2 panel; two panels overlap at the top left; timings read 0 in shots; route dots are faint. | `app-game/src/devview.rs`, `view.rs` (`overlay`) | none | G | small | none |

Count of rows per lane: L 12, S 9, G 17 (38 rows).

## Ready now

Leftovers with no unmet need and not covered by a later row or by reader-gaps.md, grouped by lane, small first.

- **L:** 1L8 (small); 3S8 (medium; no need is named, check the realiser's time forms first); 4L8 (medium); 4L1 (large; the frame deletion, its own row).
- **S:** 4S3 (small); 2S2 (medium); 2S8 (medium).
- **G:** 1G4 (small); 2G5 (small); 7G2 (small, awnings only); 7G5 (small); 2G4 (medium, needs a gate tile in `world`, a change of the tile set); 4G4 (medium).

Not ready: 3G3 (needs a record that names the place), 3S5 and 4L11 (need each other), 4S4 and 4S5 (need a model of kin and weather), and every row covered by reader-gaps.md or a later row.

## Done in the state, but the "done when" is not clearly met

At most ten; each reason is from the state note.

1. **3G3**: "the five disagreements closed": one of the five is a wrong test case, and the store into a non-store place stays open.
2. **4L11**: "none falls back": two-word names still fall back to the old realizer.
3. **3S5**: "the side-passed claim is gone": the state still travels beside the plan; the note says so.
4. **2G5**: "tests on 50 seeds" for "districts": districts are not tested (confirmed by grep: no "district" in `crates/genesis`).
5. **2G3**: "roofs hide figures; a decoration blocks or does not by its definition": the note reports layers only.
6. **2S8**: "talk, mood and requests differ from the control": the note says "partly", with only food-seeking shown.
7. **2S9**: "over 30 and 100 days, under one in ten hungry, quarrels measured against 0S3": the note gives a median day only.
8. **1S9**: "stores the name in `know`": the chat keeps the name, not `know`.
9. **4L8**: "the worked answers of 1L10 compose": the note reports 72 of 82 corpus meanings and does not say whether 1L10's answers compose.
10. **5L7**: "unknown tokens under 2 percent": no figure is given; the probe's plain lines read 11 to 19 of 40.

Checked and met (not listed): 0G6 "no not audited left" and 0S5 "no not checked left": `docs/gameplay.md` has no "not audited" state left (only in its legend and its R01 text), and `docs/overmind.md` has no "not checked" left (only its legend).

## Five leftovers checked against the code

1. **2G4, "the world has no gate tile"**: confirmed. `grep -i gate crates/world/src` finds nothing; `Tile` (`crates/world/src/lib.rs` 58 to 72) has Fence, Wall, Door and no gate.
2. **5G1 and 5G4, "app-game does not draw with art"**: confirmed. Since closed by 5G4b (2026-12-15): `app-game` depends on `art` and draws its people with it. `crates/app-game/Cargo.toml` has no `art` dependency (only `world` among the crates matched), and `grep "art::" crates/app-game/src` finds nothing.
3. **4S5, "weather is not modelled"**: confirmed. `grep -i weather crates/*/src` finds it only in lingua's lexicon and concept rows (`general.rs` 1393 to 1408), in chat test strings and in `app-headless`'s option check; no `world`, `sim` or `town` state carries weather.
4. **2G4, "the live fence still uses its own mask in app-game"**: refuted; the note is stale. `crates/app-game/src/view.rs` 16 to 17 `fence_mask` calls `world::joint::mask_at`, and the test `the_live_fence_uses_the_shared_rule` (line 873) checks it.
5. **7G5, "F2's overlay is not gated by --dev"**: refuted; the note is stale. `crates/app-game/src/game.rs` 740 says the key does nothing without `--dev`, and `speeds_tests.rs` 112 asserts "F2 must do nothing without --dev".

## Stale notes found on the way

These state notes say "left" or "not yet", but the repository or a later note already closes them:
- 2G4 live fence mask: closed (check 4 above).
- 7G5 F2 gating: closed (check 5 above).
- 5G3 smoke's fourth frame cut at the top edge: fixed by commit c7d4b7e (its test `no_particle_frame_touches_its_cell_edge`).
- 2S9 wages standing in for the inn's takings until 3S10: closed by W9 (wages read from the ledger) and 3S10 (done).
- 3S7 adapter falls back to the old plan: closed by 4L11 for every line except two-word names.
- 2S2 "the town does not yet raise hostility": W10 marked done.
- 2G section "I1 in part" (the purse): closed by 3G2 and 3S10.
- 4S2 "no distance concept": 5L3b added `Distance`; only the compass is missing.
- 4S3, 4S4, 4S5 reader items ("What do you like?", "What time is it?", "What is X like?"): read by 5L3 and 5L3b.
- 4S6 news words ("news", "happened", "notice board", "a hand"): read by 5L3c.
- 5L3b "called" and "nearby": done by 5L3c.

## Done-when audit (2026-12-15)

Audit R6 (masterplan 6a), audit only: the ten packets of "Done in the state, but the done-when is not clearly met" above, each checked against its done-when column in section 4 of [masterplan.md](masterplan.md). Verdicts: MET, PARTLY (what is shown, what is missing) or NOT MET. Tests were run by name in a scratch target outside the repository; the figures marked "state" or "overmind.md" are recorded, not re-run. Result: 1 MET, 6 PARTLY, 3 NOT MET. Re-judged 2026-12-16: 2S8 MET at 30 days (its row below), so 2 MET, 6 PARTLY, 2 NOT MET.

| packet | done when | verdict | evidence | work item |
|---|---|---|---|---|
| 1S9 | the name comes back in a later line | MET | `s6_a_name_given_is_kept_and_used_in_the_next_greeting` (town) ok: "Ada" in the next greeting; `a_name_said_in_the_open_is_kept_by_every_hearer` (town) ok. Outside the done-when: the name is kept by the chat (`life.chat().given_name`), not in `know` as the row's text says | none |
| 2G3 | roofs hide figures; layers; a decoration blocks or does not by its definition | MET (2026-12-16) | Roofs: `a_figure_behind_a_roof_is_hidden_by_it` and `a_figure_in_front_of_a_roof_is_not_hidden_by_it` (`layer_tests.rs`) ok; the roof hides a figure behind it, so no drawing fault. Layers: `a_figure_behind_a_tree_is_hidden_by_it`, `a_figure_in_front_of_a_tree_covers_it`, `the_board_post_hides_a_figure_behind_it`, `the_tall_table_matches_the_art` ok. Decorations: `each_decoration_blocks_or_does_not_by_its_definition` (`world`, `lib.rs`) ok, a table over tuft, tree, rock, fence, gate shut and open, well, stall and bridge against `Tile::walkable` (the one definition; no definition changed). Caveat: "decoration" is still not a type in the code; the table names the kinds | none |
| 2G5 | districts, a public space, farms, services, nature; every building has an entrance, a road and room to use; tests on 50 seeds | MET | `cargo test -p genesis --test town_function`: 11 passed (the 8 below plus `every_plot_has_a_district`, `every_district_kind_is_present`, `the_centre_is_one_piece_and_plots_face_their_district`); districts Centre, Homes, Services, Farms, Nature derived from the places and the map (`district_of_place`, `district_at`), nothing stored in the world, so no state hash moves; only the centre is required to be one piece, homes and services alternate along the same streets. Earlier: 8 passed over 50 seeds (`every_building_has_an_entrance`, `every_entrance_reaches_a_road`, `every_entrance_has_room`, `all_roads_are_connected`, `there_is_a_public_space`, `farms_lie_outside_the_centre`, `services_are_present`, `some_nature_is_kept`). "district" appears nowhere in `crates/genesis` | define districts in genesis and test them in `crates/genesis/tests/town_function.rs` |
| 2S8 | with `--without food`, talk, mood and requests differ from the control | MET at 30 days (verdict of 2026-12-16, on `e5220ad`; the 100-day figures stay NOT MET, measured before the wage fix) | `crates/app-headless/tests/shortage.rs` `without_food_differs_from_the_control_slow` (ignored as slow; run with `cargo test --release -p app-headless --test shortage -- --ignored`; the margins are measured, not chosen to pass). Seeds 1 to 5, 30 days, `docs/measures/2S9.md` "2S8 on the current main": talks 45.6 against 42.6 a day (−3.0, lower on all five seeds), mood 33.8 against 34.8 (+1.0 point, higher on all five), requests 63 against 347 per mille (×5.5, higher on all five); the control has nobody hungry, the no-food arm 30 people hungry on days 2 to 25. The 100-day rows of 2S8 are unchanged and not re-run | none for 30 days; the 100-day figures (talk +0.1, mood +0.0, requests +14 percent with mixed signs) are a question for 2S9's 100-day collapse, not 2S8 |
| 2S9 | over 30 and 100 days on seeds 1 to 5, under one in ten hungry on a median day; ledger balances; quarrels measured against 0S3 | PARTLY | `the_ledger_balances_over_thirty_days` (town) ok. overmind.md section 16: seeds 1 to 5, 30 days, hungry on a median day 0, ledger 5 of 5, quarrels 7.2 a day. Not shown: the 100-day run, and the 0S3 comparison | run `scripts/gate.ps1 -Measure -Days 100` and record hunger, ledger and quarrels beside the 0S3 figure |
| 3G3 | 30 days on 5 seeds with a scripted player, totals balance; the five disagreements of `check` and `apply` closed | MET (2026-12-16) | `the_totals_balance_over_30_days_on_5_seeds` (app-headless) ok, 5.6 s. `give_of_zero_is_refused_by_both`, `equip_of_a_weapon_is_done_by_both`, `take_from_the_land_is_done_by_both`, `take_of_five_is_refused_by_both` (overmind `item_check`) ok; `item_check` 5 passed, 3 ignored. Closed: `Op::Store` now names the place (`at`); `Society.stores` (set in `from_world`) is what `apply` checks, so it refuses a store into a place that is not a store (NotAStore as in `check`). `store_into_an_inn_is_refused_by_both` (was `..._is_done_by_apply_only`, ignored) passes; the store into a real store is still done by both (`item_check` agreeing cases). Record `14,from,item,n,at`; the older 4-field form is read as a store into no place, which `apply` refuses | none |
| 4L8 | the worked answers of 1L10 compose | MET | 22 of 22 answer lines compose (`docs/bench/compose-examples.txt`, 75 of 82 overall; E15 also composes now). A07.1: a denied knowing (Not Knows by the speaker, over AsksFor) is said by its content, "I don't know where the smith is.", with any certainty; every level keeps its table hedge on a simple statement (`every_certainty_has_its_wording_of_a_statement`). A08.1: `Who.name` gives the world's name of an entity, "My name is Tomas.". `the_committed_reports_match` ok; town pins unchanged; state hashes of seeds 1 to 5 unchanged. Round trip: the 3 new lines read back as a bare "I don't know" or an Assert (not better, not worse than a gap) | none; the game passes `nobody` as `Who.name` until the town gives names |
| 4L11 | every line of a 30-day run composes; pairs of 0L2 pass; none falls back | PARTLY | `composer_passes_the_pairs_the_old_realizer_passes` (lingua) ok. The 30-day figure (0 lines differ over 8 seeds) is from the state note, not re-run. Still falls back: two-word names (MCL names are one word), and the used/lost check and phrase forms run on old text | add an MCL form for multi-word names, so the adapter words them and the old realizer leaves the name path |
| 3S5 | a state is an MCL fact; the side-passed claim is gone | PARTLY | `state_round_trips` (know) ok; `stock_adapter_reads_the_world_and_the_line_is_one_line` (town) ok. `admit` still takes `claim: Option<Claim>` beside the plan (`crates/town/src/admit.rs` 182); `Candidate.message` (`motive.rs` 196) carries the state | make `admit` read the claim only from the plan's message and drop the side parameter (needs 4L11's place and stock in the composer's messages) |
| 5L7 | unknown tokens of the development corpus under 2 percent | NOT MET | `docs/bench/unknown-tokens.txt` (written by `lingua-bench`, checked by `the_committed_reports_match`; `the_unknown_percentage_is_computed_from_the_counts` ok): 203 of 1938 tokens of the development corpus (`crates/lingua/src/english/b2c1.rs`, 344 lines) are unknown or class-only, 104 per mille (10.4 percent); 170 (88 per mille) without the class-only words. Top 20 by count: thanks (class only), last, start, as, before, best, closed, harvest, hungry, left, next, nice, since, talk, back (class only), brother, down, earlier, happened, leads. Kinds: missing words in all but the casual forms (hows, tho, rn, ty, thx, mate: misspellings and short forms); no unknown proper noun (a capitalised word inside a sentence is a name) | add the missing words to the lexicon, function words and adverbs first (as, since, before, next, down, earlier, last, best), then the qualities (hungry, closed, nice) and the verbs (start, talk, happened, leads, left); re-run `lingua-bench` and aim at under 20 per mille |

Tests run by name (all passed unless marked): `s6_a_name_given_is_kept_and_used_in_the_next_greeting`, `a_name_said_in_the_open_is_kept_by_every_hearer`, `the_ledger_balances_over_thirty_days`, `stock_adapter_reads_the_world_and_the_line_is_one_line` (town); `state_round_trips` (know); `composer_passes_the_pairs_the_old_realizer_passes` (lingua); `the_committed_reports_match` (lingua-bench); `--test town_function` (genesis, 8); `store_into_an_inn_is_done_by_apply_only -- --ignored` (overmind, failed as documented); `the_totals_balance_over_30_days_on_5_seeds` (app-headless); `a_figure_behind_a_tree_is_hidden_by_it`, `the_board_post_hides_a_figure_behind_it` (app-game). Not run: the probe, and the gate's `-Measure`.

- 5S9: `note_chain` and `ask_whom` are not called from play yet; wiring them into the asking step of `town/src/motive.rs` moves the town hash (owner: on by default or behind an option). 6S9: groups are not formed from play yet and have no headless flag.
- 7G6: the prototype setting is not in the save format (a saved prototype town reloads as ordinary) and not wired into app-headless or app-game.
- 5S8: the town does not call `feel` or `recalled` yet, the Book is not wired in, `--memory` is not saved; owner decides whether `--memory on` becomes the default (about 90 sourceless rumours in 30 days).
- 4S10: the reader cannot yet read broken or short (mannered) lines (5L10); cut-off is never chosen; self-started lines and multi-part turns are not mannered; no pin covers a rattled speaker.
- 7L6: the pairs are the generator's messages, not the town's speech (no headless log holds the MCL); docs/state/7L4.md is missing though 7L4 is done.
- 8G5: two towns: no relations, traders or news across the road (8S2); no 100-day run of two towns; people never leave their own town.
- 7S7: missing options for E-05/E-06 (plant), E-08 (remove a person), E-09 (talk off), E-10 (capacity), E-14 (integration measure); the 7S7 packet stays partial until they exist.
- 5L10: the strict round-trip gate is unmet (19,514 of 54,546 depth-two texts differ in the full run; only 12.0% of the gate sample reads back as the same MCL); left: pronouns without a referent (needs a listener context), perfect after a modal, operator roots, lexicon doubles, wh-questions over Cost; "I can start tomorrow." reads Assert not Promise.
- 4G3: OD5 is not recorded by the owner (the 60:40 default was built); folded, the strip shows both "Tab side" and "V unfold"; the prototype ui-pane does not build (platform::SCREEN_W not found).
- 7G8: the leader cannot hire or order the player (receiver answers Impossible); the errand has no drawn walk, Guard/Find/Repair are done by waiting a day.
- 6S1: what still goes through adapt (for 6L5): lossy Third(2) "it" lines (place distance, four time lines, reply welcome/how_i_am/acknowledge/understood); lines where said() drops the message for a refused name or kind; hand-built sites in reply.rs plan() helper, cost ask, buy, sleep, player_facts, context, floor, said_record; callers of speech::heard/said/plan_of/same in town and pairs/lingua-bench. 6L5 must give "it" an MCL form, make the message the realizer input, move heard to the reader message, then delete adapt and pin town-pin-said-kinds.
- 8G2 audit open items: a name said in talk shots is not learnt on the People page (1G6); the "overheard by" bystander changes between exchanges of one talk; the trade window shows the keeper's full name while the store card shows the first name.
- 6S2: `acts::reply`/`acts::start` are not called by the town (the reader gives only 16 older acts, so a heard Order or Comfort cannot be told apart in reply.rs); an `acts` option off by default would move the hash (owner). 16 of 48 lines do not read back as the same MCL act (Permit, Advise, Recommend, Deny, Report, Recall, Retell, Announce, Doubt, Praise, Introduce read as Assert; Forbid and Delegate as Request; Comfort and Cancel as Exclaim): waits for the reader.
- 8L1: the model's taste comes from the 119-line baseline file, not from play; about 61% of choices differ from the rules' pick when ON, so ON moves the hash (default off); discourse-marker phrases stay the rules'; whether the town is better with it is not measured (8L2).
- 8L2: with --lingua-choose ON exact repeats within 7 days rise by 22 to 31 per mille and wall time by about 12 percent; the lingua.md 9.1 arm experiment (A1 to A3, the owner's blind choice) is not run.
- 6S6: the thresholds for postpone (patience 70+) and bargain (ambition 55+) were tuned until one run showed all five outcomes; bargain is rare (one or two paid hires in 30 days); the effect of a refusal on the leader's trust is not modelled; the answer is shown as spelt MCL; volunteers still use Chain::answer.
- 6L6: pronoun binding follows the composer's parity (he = newest odd-id person, she = newest even-id), because the context has no sex: a convention, not knowledge; deeper sample still differs on 1,020 of 3,060 (SoThat/After/While with a perfect or past modal, lists of three or four, three-level nesting, If, Not, Wants; Says read as Report where the gate wants Announce/Assert); 34 depth-two texts with Feel and the noun relief.
