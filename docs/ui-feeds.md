# Where the side panel gets its content

Research, 2026-12-14. Read-only; nothing was built or run. **read** = seen in the file at the line given; **inferred** = reasoned, not seen. Paths are under `crates/app-game/src/` unless another crate is named.

## 1. What feeds the chat

Columns: text = the exact sentence exists as a string; frame = only a `lingua::Frame` or other structure.

| Event in the game | Produced by | Text or frame | Thread | Mark |
|---|---|---|---|---|
| The player's line | `exchange_with` sets `Conversation::said` ("You: ...") from `player_line`/`words`, converse.rs:329-334, 391, 400; greeting leaves it empty (332) | text; the `Move` (act, tone, topic Frame) is also at hand (298) | the person's | said |
| The person's reply | `Conversation::line`, converse.rs:335-339; "..." when no reply | text; reply claim in `ex.reply()` | the person's | told (read: `How::Told`, 341) |
| Notices inside a talk | "(You already asked that.)" 315; "(They keep their name to themselves.)" known.rs:260 | text only | the person's | happened |
| Who overheard the player's talk | `Conversation::overheard`, converse.rs:357 | ids only, no sentence | person's thread, as a note | happened |
| Passer-by remark, bubble | `Game::say` game.rs:706 -> `line` 590 -> `voice.line_named`; `Bubble{who,text,until}` 84; every 200 frames 775-785, and on Talk, Startle, News in `prejot` 816-824; `chat`/`repeat`/`greet_up` 727-753 | text only; `Occasion` (voice lib.rs:13) is the sole tag; no Frame | Here | overheard (inferred) |
| Townspeople's talk, near | `speak_town` bubbles.rs:208 words a `What::Told`; `hear_town` 224 makes a `Talk` (50) holding both `claim: Frame` and `sentence` | text and frame | Here | overheard |
| ... middle band | `shown` 259 -> `partial` 135: seeded word loss, gaps as "..."; belief is `minds.lower` 287 | text (partial) | Here | overheard |
| ... far band | `Band::Far` bubbles.rs:36; `shown` returns "" (263); grey bubble 342 | nothing: no words exist for the player | Here, one line "too far to hear" | overheard |
| Notice board read | `read_note` board.rs:98; `Note{id,section,claim:Option<Frame>,text,read,author,backers}` town/board.rs:83-94 | text (`note.text`) and frame | Board | read |
| Trade lines | `trade_words` shop.rs:86 via `phrase::say_trade`; stored in `said`/`line` (converse.rs:331, 336) | text; `Deal{seller,buyer,item,count,coins}` is structure | the keeper's | said / told |
| Wares and bid rows | `wares` shop.rs:35, `bids` 65 (stages `Wares`, `Bid`, converse.rs:24-27) | menu text ("buy bread (3) 4c"), not speech | none; composer only | n/a |
| Request terms | `offer_terms` request.rs:76, `accept_terms` 93, `terms_words` 120, shown via `after_terms` 109 | text; `Answer` (town/report.rs:78) and request id `u32` | the author's or backer's | said / told |
| Request settled, paid, void | `request_lines` request.rs:150-166 reads state; `town_settle` 130 reports | text only in the book; nothing is pushed to the player (not found) | Here (proposed) | happened |
| Toast | `say_toast` wild.rs:94; one slot `Game::toast` game.rs:152, 240 frames, a new one overwrites. Callers: game.rs:646, room.rs:177, 258, 300, wild.rs:138-146, 247, 297 | text only | Here | happened |
| Beast attack seen | `learn_from` game.rs:568-573 (not in a room, within `SIGHT` 6 tiles) -> `witness` 552 | frame (`attack_frame` town/happen.rs:20); words come later from `phrase::plain` (book.rs:109) | Here | happened |
| Quarrel or fright seen | `learn_from` 575-584 (`Happening::Talk`, `Incident`) | frame only | Here | happened |
| Player is hurt, falls | `struck` wild.rs:122-146 (toast only); `fall` room.rs:263 (toast 300) | text only; no belief written (not found) | Here | happened |

Findings that shape the chat:
- Text is made in three places and thrown away: `Conversation::said`/`line` are overwritten each exchange (converse.rs:329), `Bubble` expires (game.rs:787), `toast` is one slot. A chat must copy the text at the moment it is made; nothing keeps a log of lines today (inferred from the structs above).
- A bubble is not the record. `say_line` (game.rs:714) learns the name (717) even when `room_to_speak` (699) refuses the bubble. Hook `say_line`, not the `bubbles` list.
- `Occasion::Addressed` is not used in app-game (only voice tests). The reply to the player comes from `converse.rs`, not from `Game::say`.

### What the journal keeps today

There are two things called "journal".
1. **The book's Journal tab** is the player's beliefs: `journal_entries` book.rs:116 over `soc.minds.beliefs(player)`. Identity is the claim `Frame` (a request: `same_wish`, request.rs:23). Each belief has `evidence`, `teller`, `via`, `acquired` (read: `learnt_line` 77). Overheard sources are looked up by `Hearing::of(&claim)` (bubbles.rs:106; `Overheard{claim,from,mark}` 73).
2. **The chronicle** (`journal.rs`, written by `jot.rs`) is a developer log keyed by `EventId`. It is on only when a log is kept (main.rs:213, 224; `--no-log` turns it off). Every `jot` returns `None` when off (jot.rs:48-55). The chat must not need it. `Talk::event` is an `Option` for this reason (bubbles.rs:66).

Rows that leave a book entry: near and middle overheard talk (belief added, bubbles.rs:293-296, key claim + `mark`); notice read (113-117, only if the board note has a claim and the player did not hold it; key claim, `note.id`); witnessed attack, quarrel, incident (game.rs:560-563, only if not `has_seen`); a person's reply that carries a claim (inferred: overmind applies the Tell; converse.rs:340-355 only learns names). Rows with no entry: far talk, passers-by bubbles (only a name fact in `Known`, `How::Overheard`), toasts, trade lines (inferred: `jot_exchange` writes the chronicle only), requests (they live in `life.requests`, shown by `request_lines`, key request id), the player being hurt.

## 2. What can trigger a hint

There is no game-side event queue. The only events are `sim::Happening` (sim/lib.rs:142) and `town::Report` with a `mark` (town/report.rs:174), drained in `prejot` (game.rs:804). Every moment below except where noted must be **derived** by comparing state between frames (inferred).

| Hint | Where it can be seen |
|---|---|
| First grey bubble | `catch_up` bubbles.rs:269-277: `caught` goes from `Out` to `Far` (line 276). Drawn only if `draw_talks` 322 finds room. Derived. |
| First stranger | `refresh_known` known.rs:193-203 calls `Known::met` (119) for someone within 3 tiles; stranger = `face` set and `!recognised` (114). Or `Target::Person(p)` with `!known.recognised(p)`. Derived. |
| First sight of the board | `Game::target()` game.rs:321 returns `Target::Board`; the board drawn on screen: `board.at` view.rs:310. No event. Derived. |
| First request | Read: `read_note` with `note.section == Section::Requests` (board.rs:98; hint line notices.rs:200). Offered: `request_rows` request.rs:30 non-empty. Taken up: `offer_terms` 76. Derived; the last is a call that can set a flag. |
| First night | `sim.now().hour()` outside 6..21 (game.rs:555 `dark`); `pal::windows_lit` view.rs:358. Derived. |
| First target in the ring | `g.target()` goes `None` -> `Some` (game.rs:306); ring drawn at view.rs:293-308. Derived. |
| First journal entry | `soc.minds.beliefs(player).len()` goes 0 -> 1; added at game.rs:561-563, bubbles.rs:294, board.rs:115. Derived. |

Further triggers from what the game does (up to eight):
1. First name learnt: `Known::hear_name` known.rs:125 / `introduce` 131 set `Acquaintance::name` from `None`. Game-side wrapper `hear_name` 225.
2. A name refused on greeting: `after_greeting` known.rs:258-261 (`said` carries the "keep their name" line).
3. First trade of a person seen: `Known::trade_seen` known.rs:139 (sets `trade` once).
4. First trade by the player: `begin_trade` converse.rs:228, stage `Wares` (364), first `make_offer` 285.
5. Being hurt: player's `soc.health` falls; sources `struck` wild.rs:144 (`Blow::Wounded`), `fall` room.rs:263. Villagers only in `attacked` town/happen.rs:63.
6. A shut door: `push_door` game.rs:643-648 and `enter` room.rs:175-178 (toast).
7. Entering a home uninvited: `intrude` room.rs:224, toast 258.
8. First sentence overheard whole: `Overheard` pushed at bubbles.rs:296. First kill carried: `carrying` set wild.rs:175.

## 3. Focus card and status strip

### Status
- Town name: `world.name`, or the place name inside a room (view.rs:365-371). Whether a newcomer knows the town's name was not checked.
- Day and hour: `sim.now().day()+1`, `hour()`, `minute()` (view.rs:371-373).
- Health: `soc.health[player]`, 0-100, start 80 (game.rs:215). Shown as a number in `header` view.rs:374, as a meter in things.rs:58-59, as words in `self_lines` book.rs:192-197 (80+ well, 50-79 a little bruised, 25-49 hurt, else badly hurt).
- Coins: `soc.goods[player].coins` (book.rs:191, things.rs:69).
- Three tensions: `Game::player_tension` game.rs:112 (anxiety, irritability, suspicion). `self_lines` book.rs:199-209 turns each percent into three words with cut points at 25 and 50 (calm/uneasy/frayed, even/short/hot, trusting/wary/suspicious). Things page draws the same as meters (things.rs:54-57). Skills become poor/fair/good/keen at 25, 40, 55 (book.rs:213-220).

### Focus: use `Game::target()`, not `portrait::label`
`portrait::label` (portrait.rs:14) looks only at `nearest()` and `beast_in_reach()`; the ring uses `target()` (game.rs:306), which prefers a door or the board over people. The card must follow `target()`. The offers come from `Game::offers(target)` (game.rs:364), built per target, plus meat rows (387).

| Target | Offers (read) | What is known to show |
|---|---|---|
| Person | Talk; Trade if `is_keeper` (343); Give, Stores with meat | `known.title` (known.rs:166): name and trade if linked, else `looks::describe` (looks.rs:49) with trade once seen; `Acquaintance` face/name/trade with `How` and day; portrait: `view::figure` with `face(expression)` (portrait.rs:36-45); in the book, `regard_words` (book.rs:171) |
| Stall | Trade | `keeper(target)` game.rs:349; stock and prices only inside the trade (`wares` shop.rs:35) |
| Store | Enter; Trade and Stores if a keeper stands there | `world.place(id).name`; hours `hours` room.rs:123 |
| Board | Read | counts per section (notices.rs:42); text of each note is visible before reading, `read` only marks it (notices.rs:193) |
| Beast | Strike | `beasts::title` (beasts.rs:11); portrait.rs:46-49 draws it |
| Door | Enter, or Intrude | label "a door" or "the door of {name}" (hover.rs:28) |
| Exit | Leave | "the way out" (hover.rs:32) |

### Own knowledge against the world's state (decision 37, FOUNDATION.md:1030)
- The character's own: health, coins, tensions and skills (their own body); `Known` and `Acquaintance`; beliefs with their source; the face a person shows (`sim.tension(who).expression()` is drawn, a trace the player can meet); `looks::describe`.
- Leaks I found, to keep out of the new widgets: the developer overlay (view.rs:413-484: town mood, a person's tension, neuroticism, groups, trade, standing; set by `Key::Dev2` game.rs:494 or `--dev`); `Offer::Intrude` against `Enter` (game.rs:372) depends on `invited` (room.rs:213), which reads other people's liking; `regard_words` (book.rs:171) turns the other person's true relation into words, so it is accurate hidden state, worded as "seem to"; the board's author shows as a first name when the face is unknown (notices.rs:166), before the note is read. Whether the first-name case is a leak depends on how names are meant to be learnt (not decided here).

## Not checked
- `overmind` and `phrase` internals: whether the player's mind absorbs a reply's claim in `Society::exchange` (inferred only).
- Whether the player is ever told of a request being paid (`town_settle` reports were not followed into the game).
- Whether the town's name is known to a newcomer; `Section` titles; the keeper's `stock_for`; `hours` (room.rs:123) semantics.
- Mouse paths in pointer.rs; the headless and trace crates; any test that might fix the text of toasts.
- Line numbers are from the working tree on 2026-12-14, which has uncommitted changes.
