# Chat interface plan: a normal typed chat, as in an online game

Status: plan, 2026-12-15. Owner request: pressing T opens a chat box that unfolds, the player types, Enter sends. The chat is the dock at the foot (15 % of the height). Nothing is clicked to talk. The rest of the interface is polished later.

## 1. What is wrong today (found in code, not guessed)

| # | Finding | Where |
|---|---|---|
| F1 | A plain launch runs `living` off and `speech old`, so `say.on` is false. T then calls `talk_to_nearest`, which opens the old topic menu ("Exchange 1 of 6"). The new chat is reachable only with `--living on --speech organic`. | `main.rs` session, `game.rs` `key_side`, `converse.rs` `begin_talk` |
| F2 | Even when on, the box does not unfold. `side/mod.rs` carves one text row (`font.line + 8`) out of the dock's lines area, leaving 3 to 4 history lines in 72 px. | `side/say.rs` `box_height`, `side/mod.rs` `draw` |
| F3 | The resting dock shows thread tabs (Here / Board / Hints) and "Nothing yet.", not a chat. | `pane::widgets::threads`, `lines` |
| F4 | Hints still teach the old way: "Press T to talk to them", ring tag "T Talk", strip "T talk" only when someone is near. | `hints.rs` CARDS and `strip_pairs`, `side/focus.rs` `offers`, `pane/hints.rs` |
| F5 | The old talk path stays in normal play: `Offer::Talk` in the E menu, `begin_talk` callers (28), the topic composer. | `game.rs`, `converse.rs`, `side/composer.rs` |
| F6 | The stream is hard to read: "Saw: ... turns to look at you" lines, a speaker label cut to "a broad middle-aged balding stranger in..:", no colour per channel. | `side/chat.rs`, `pane::widgets::ent` |
| F7 | No click on the dock opens typing; no visible hint that T opens a chat. | `side/mod.rs` `click` |

## 2. Target

- A plain launch is the chat game: organic speech and living on. `--speech old`, `--living off` and `--demo` stay for tests and the winter register. Headless defaults stay old, so hash goldens do not move.
- The resting dock is one stream of what was said, heard and read, with a faint line "Press T to chat" when empty.
- T (or a click on the dock) opens the chat: the dock grows upward over the world to about 35 % of the height with roughly ten history lines and an input row. Enter sends and folds it back. Esc folds it back and drops the draft. The world keeps running; the player does not walk while typing.
- With someone in reach, T opens "Say to NAME:". Typing `/to`, Backspace on an empty line, or Tab switches to open "Say:". `/w`, `/c`, `/s` stay.
- The old topic menu, "T Talk" tag and "Exchange n of 6" panel are gone outside the winter demo. E still offers Trade, Enter, Read, Give, Strike, Leave.

## 3. Packets (Haiku, high) and the graph

```
U4 default switch ──┬─> U5 retire old talk path ──┐
                    └─> U6 unfolding dock ────────┼─> U7 stream polish ─> U8 typed-buy check ─> U9 baseline + plain-launch gate
                                                  ┘
```

At most 3 workers at once. Each worker builds only into `D:\Temp\<packet>` and never commits. The coordinator reviews each diff, runs the gate, and updates this table and LOG.md.

| Packet | Goal | Owns (only these files) | Needs | Done when |
|---|---|---|---|---|
| U4 | Player binary defaults to organic + living; `--speech old` / `--living off` restore the old. Scripts and docs that assumed the old default say the flags. | `app-game/src/main.rs`, `scripts/probe.ps1`, `docs/probe.md`, `docs/living-world-play.md`, `docs/ui-baseline/check.ps1` (flags only) | none | A flagless probe session shows T opening the typing line and a typed question answered; `check.ps1` still "all rows same" |
| U5 | Retire the old talk path in normal play: T no longer calls `talk_to_nearest`; `Offer::Talk` removed from the E menu outside the demo; hints and strip say "T chat"; `First::Person` and `First::Talk` texts changed; the ring card and prompt drop "T Talk". | `app-game/src/game.rs` (key_side, offers), `hints.rs`, `side/focus.rs`, `pane/src/hints.rs`, `converse.rs` (begin_talk), `talk_tests.rs`, `qa_tests.rs` | U4 | Old paths reachable only with `--speech old` or the demo; tests updated; no "T talk" text left in the default build |
| U6 | The dock unfolds while typing and folds back; a click on the dock opens typing; the resting dock hides the tab row and shows "Press T to chat". | `app-game/src/side/say.rs` (box height, head, hints), `side/mod.rs` (dock layout, click), `screen.rs` (dock rects), `pane/src/layout.rs` only if needed | U4 | At 640x480 and 960x540 the open chat shows at least 8 history lines and the input row with typed text; no overlap with the status or focus card |
| U7 | Stream polish: colour or dim per channel, drop or dim "Saw:" look lines, short speaker form, PgUp/PgDn scroll, `/to` `/w` `/c` hints in the box, Board and Hints move out of the dock (Hints to H, Board to the Journal) once the owner agrees. | `app-game/src/side/chat.rs`, `lines.rs`, `pane/src/chat.rs`, `pane/src/widgets.rs` (`lines`, `threads`, `ent`) | U5, U6 | Stream is readable at both sizes; state tests for scroll and filtering |
| U8 | Typed buying works with the new chat at a stall and a store ("I'll take two loaves"), and the Trade windows are not needed to buy. | tests only: `app-game/src/organic_tests.rs` | U5 | A probe or test buys by text and the purse changes |
| U9 | Retake the ui-baseline (owner approval) and run the full gate with a flagless launch. | `docs/ui-baseline/**`, `LOG.md`, this document | U7, U8 | `cargo test --workspace`, `--features probe`, `check.ps1`, flagless probe session all clean |

Single-owner files: `game.rs`, `side/say.rs`, `side/mod.rs`, `pane/src/widgets.rs` each belong to one packet at a time. U5 and U6 run in parallel because their file sets do not overlap. U7 starts only after both are merged.

## 4. Verification (state first, pictures only for layout)

1. Flagless probe session: walk to a person, T, type a line, Enter. Read the state as text: the line sits in the stream, the box folded, an answer arrived.
2. Tests: `cargo test --workspace` and `cargo test -p app-game --features probe`.
3. Pictures only for U6, U7 and U9: 640x480 and 960x540, through ui-shot and the ui-review checklist, with typed text in the box.
4. Winter demo digest rows unchanged.

## 5. Risks

- Changing the default moves every flagless screenshot and probe script. U4 fixes the scripts first.
- Removing `Offer::Talk` touches 28 `begin_talk` callers; most are tests that need `--speech old` set explicitly.
- An overlay dock must not change the simulation or any hash; it is a draw-only change.

## 6. Owner decisions still open

1. Organic and living as the default of the player binary (recommended: yes).
2. Where Board and Hints go once the dock is one stream (recommended: Hints on H, Board in the Journal).
3. Whether Enter also opens the chat (T stays).
4. Default addressee: the nearest person when one is in reach (recommended), or always open.

## 7. Progress

| Packet | Status | Notes |
|---|---|---|
| U4 | done 2026-12-15 | Worker stopped early; coordinator finished it: `speech_of`/`living_on` in `main.rs`, plus `session_with` and a test-only `session_old` so the menu-talk tests stay on old speech. Flagless probe: T opens the line, a typed line is answered. |
| U5 | done 2026-12-15 | `Game::typed_talk()`; no Talk offer in organic normal play; hints and ring say "T Chat". |
| U6 | done 2026-12-15 | `screen::open_chat` overlay at 35 %; stream is the Here thread only. Layout picture still to take. |
| U6b | done 2026-12-15 | Removed the floating key strip while typing; head "To NAME:" (cut to 16 characters), input box at least 60 % of the row, full label on a faint line above. Picture checked at 640x480. `cargo test -p app-game` 296 passed. |
| U7 | done 2026-12-15 | Merged stream, short labels, dimming, call tone; PageUp/PageDown wired by U7b (also `jot.rs` match arms). Faint ink is pale: owner to judge. |
| U8 | done 2026-12-15 | Typed buying checked by probe; found the quantity and silent-keeper defects, fixed in U11. `--fixture` is still ignored by app-game. |
| U9 | waiting for owner | Winter digest rows are all "same"; 40 pictures differ as intended (dock without tabs). Baseline not retaken without approval. |
| U10 | done 2026-12-15 | Vocatives, open greetings, "Are you looking for me?", whisper and unknown-name defects fixed. The looking question is not scored by the scheduler. |
| U11 | done 2026-12-15 | Quantity words in typed buying; an addressed keeper always answers. Gate: workspace 1418 passed, 0 failed. Commits 07d331c, ab72b16 (local; the repository has no remote). |

Gate after U4 to U6: `cargo test -p app-game` 293 passed, with `--features probe` 315 passed; `cargo test --workspace` 1351 passed, 1 failed (`town` flour follow-through, handed to a worker).

## 8. Plain language instead of commands (owner, 2026-12-15)

- Slash commands may stay as shortcuts but are neither needed nor advertised. The address comes from the text: a name, a nickname or a description at the start or end of a sentence is a vocative.
- An unaddressed "Hello" is heard by everyone in reach. Each listener decides alone whether to answer, from motive and context: a keeper answers, someone in a group asks "Are you looking for me?", a crowd gives a few answers and not a chorus, a busy or distant person stays silent.
- Defects found while testing, to fix in U10: in organic speech a whisper reaches a third person; town speech names a person the player has not learnt ("Hey there, Kan Garr."). Two tests that showed them were put on old speech meanwhile.

| U12 | partly done 2026-12-15 | Dead-code and unused-`mut` warnings removed. `--fixture` stays in `app-headless` only: the player binary would need `town/fixtures`, which pulls research code into the shipped build; if wanted, gate it behind the `probe` feature. |
