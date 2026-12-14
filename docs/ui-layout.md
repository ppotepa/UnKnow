# Interface layout: the world on the left, the player's side on the right

**Status: a proposal, 2026-12-14.** It follows the [interface study](ui-study.md) and the owner's answers of the same day. Nothing here is built in the game. A prototype outside the workspace draws it as pictures and models its rules; section 10 says what exists. The order in which it would be built, as packets for smaller agents, is the [implementation graph](ui-implementation.md). The decisions at the end are not yet entered in [FOUNDATION.md](FOUNDATION.md); if they are confirmed, sections 3.1, 3.2 and 13.5 of the foundation change with them.

**The idea.** The world takes about 60 percent of the screen, on the left. The right side belongs to the player's character and stays visible: who they are, what they carry and know, and a permanent record of what was said, in threads. Everything is a widget placed by a table, so a thing can be moved by changing one line.

Decision 37 holds for every widget: it shows what the character has seen, heard or read, never the state of the world.

## 1. The frame

The owner's answer: the target is a screen 1080 pixels high, and sizes may be computed as proportions. Later the same day the owner made it a rule: the left and the right part stand in the ratio 60 to 40, and that is a proportion of the frame, not a size in pixels. The two frames below are examples of that one rule.

| Frame | World (60 %) | Side (40 %) | Note |
|---|---|---|---|
| 640x480, today | 384 px: 12 x 15 tiles of 32 | 256 px: about 40 letters a line | too narrow for a town and for talk |
| 960x540, shown at scale 2 | 576 px: 18 x 17 tiles of 32 | 384 px: about 60 letters a line | fills 1920x1080 with no bars |

Proposed: the frame becomes 960x540 and every rectangle is cut from the frame's size, so another frame needs no new coordinates. The letter counts assume the project's font spaced by each glyph's ink, as in the study; they are estimates, not measurements.

## 2. The layout as a table

```
root     = split across 60/40      [world, side]
world    = layers                  [view, bubbles, prompt, hint card, toasts, key strip]
side     = split down              [status (2 lines), focus (fixed), book (45 %), chat (55 %)]
book     = tabs                    [self, things, people, requests, journal]
chat     = stack                   [threads (1 line), lines (the rest), composer (as tall as it needs)]
floating = windows over the world  [board, trade, person, request, options, developer]
```

In the prototype the same table is text that a program reads (`layout::DEFAULT`); a length is a share, pixels (`px`) or lines of text (`l`):

```
root  = row     world:60 side:40
world = layers  view bubbles prompt hint toasts keys
side  = column  status:2l focus:96px book:45 chat:55
book  = tabs    self things people requests journal
chat  = column  threads:1l lines:1 composer:4l
```

The picture `swapped` in [ui-layout/](ui-layout/) is this table with one line changed to `side = column status:2l focus:96px chat:55 book:45`.

```
+------------------------------------+----------------------------+
| WORLD                              | Dunmere . day 61 . 12:00   |  status
| +- hint -------------+             | health ####- . 40 coins    |
| | Grey bubble: too   |             +----------------------------+
| | far to hear.       |             | [face] a grey-haired       |  focus
| +--------------------+             |        stranger in yellow  |
|            o   O <- ring           | [T] Talk  [E] Trade        |
|            +----------+            +----------------------------+
|            | [T] Talk |            | Self|Things|People|Req|Jrnl|  book
|            | [E] Trade|            | 1 x loaf of bread          |
|            +----------+            | 2 x hide                   |
|                                    +----------------------------+
|                                    | Here|Malin|Kan|Board|Hints |  chat
|                                    | Kan to Alta (overheard): ..|
|                                    | You: Good day.             |
+------------------------------------+ Malin: Good day.           |
| WASD walk . E act . T talk . ...   | > Ask  Tell  Regard  Press |  composer
+------------------------------------+----------------------------+
```

## 3. The widgets

| Widget | Shows | Reads today's |
|---|---|---|
| status | town, day, hour, health, coins, the character's nerves in a word | the strip drawn in `view.rs` |
| focus | whoever or whatever is in the ring: face, name or description, what is known of them, the actions offered with their keys. With no target, the character. | `game::Target`, `game::Offer`, `known::Acquaintance`, `portrait.rs`, `looks.rs` |
| book: self | state in words, skills, promises, what is known about the character | `book.rs` |
| book: things | carried, in hand, worn; an item opens use and give | `book.rs`, `things.rs` |
| book: people | each person known; a person opens what is known and how it was learnt, and a link to their thread | `known.rs` |
| book: requests | read, taken up, done; a request opens its terms, backers and author | `request.rs` |
| book: journal | what was learnt, from whom, when, how sure; an entry opens the person | `jot.rs` |
| chat | threads, lines, composer (section 4) | `converse.rs`, `bubbles::Hearing`, `notices.rs` |
| prompt | the actions the target offers, by the ring | `game::OfferMenu` |
| key strip | the keys that work now | new |
| hint card | one tip, once (section 6) | new |
| board (floating) | the notice board with its four sections | `notices.rs`, `board.rs` |
| trade (floating) | both sides' goods and the price | `shop.rs` |

A widget draws and answers the pointer from the same rectangle, has an id, a title and a smallest size, and hands back what the player chose. `pointer.rs` keeps only clicks on the world.

The focus card follows `Game::target()`, which is what the ring follows; today's corner label follows something else and ignores doors, the board and stalls. Three things the game shows today tell the player more than the character knows, and the new widgets leave them out or reword them: the difference between "Enter" and "Enter uninvited" on a door (it reads what the people inside think), the words for how a person regards the character in the book (they are the true relation), and the author's first name on a board entry before the face is known. See [ui-feeds.md](ui-feeds.md), section 3.

## 4. Chat and threads

- **Threads:** `Here` (everything near: said to the character, overheard, happenings), one per person spoken with, `Board` (what was read), `Hints`. A thread with something new carries a dot.
- **A talk happens in its thread.** The composer (group, act, topic, tone; later a typed line) is the bottom of the chat, as writing a message is. There is no separate talk screen.
- **Every line carries its source** (said, overheard, read). Choosing a line opens its entry in the journal.
- **Memory, not a transcript.** The exact words are kept for the current day. Older days fold into what the character remembers, which is the journal's worn entries. (The owner agreed, 2026-12-14.)
- The chat takes what was heard from the town's own resolution of who heard which words (step S of the [repair plan](repair-plan.md)), not from a rule of its own.
- **Nothing keeps lines today.** A talk's two lines are overwritten at each exchange, a bubble expires and the toast is one slot ([ui-feeds.md](ui-feeds.md), section 1). So the chat must copy each sentence at the moment it is made, at the one place every spoken line passes (`Game::say_line`), and from the talk, the board and the toast where those are set. It must not depend on the chronicle, which is a developer's record and can be switched off.
- A line links to the journal by the frame it carries. Lines that carry none (a passer-by's remark, a toast, a trade line, a far bubble) have nothing to open.

## 5. Input

The owner's answer: WASD, the arrow keys and the mouse all take part.

| Key | Does |
|---|---|
| W A S D | walk, always |
| arrows | move the cursor in the active widget of the side, always |
| E | act on the target; a list when it offers several things |
| T | talk to the nearest person: opens their thread and the composer |
| Enter, Esc | confirm, go back |
| Tab | move the cursor between the book and the chat |
| C, I, P, R, J | self, things, people, requests, journal |
| Shift, H | run; hints on and off |
| mouse | click a person or thing to walk and act; click any row, tab or title; wheel scrolls; drag moves a floating window |

Today the Windows adapter maps both the arrows and WASD to one set of logical keys, Z and Enter confirm, X and Esc cancel, and T is reserved for a typed line. Splitting walking from the cursor needs new logical keys in `platform` and their mapping in `platform-win32`.

## 6. Hints, while the game is in its teaching mode

1. **The prompt by the ring** names exactly what the target offers: `[T] Talk`, `[E] Trade`.
2. **The key strip** under the world changes with what can be done now.
3. **Hint cards** come once each, at a first: the first grey bubble, the first stranger, the first sight of the board, the first request, the first night. Each has an id, a condition and a shown mark, and is also written to the `Hints` thread so it can be read again.
4. **A widget pulses** when a hint is about it, for example the journal tab after a new entry.

Hints are counted in frames, use no clock, and are part of the session, not of the town.

The game has no queue of events on its own side, so most of these firsts are found by comparing the state of one frame with the last (the target went from none to some, the count of beliefs went from 0 to 1, the best band a talk was caught in went from out to far). Where each can be seen, and eight more firsts the game already has (a name learnt, a name refused, a trade, being hurt, a shut door), is in [ui-feeds.md](ui-feeds.md), section 2.

## 7. Talk in a living world

The owner's answer: when the player begins to speak, the person should wait; once something is said, they may brush the player off.

- Today the whole world waits: `Game::step` returns at once while the player chooses, talks or looks at their things (`Game::busy`, read in `crates/app-game/src/game.rs`, 2026-12-14). That changes.
- The world keeps running while the composer is open. The person addressed stops, turns and waits. Everyone else goes on.
- Their patience is a length of game time that follows from who they are and how they stand toward the character. When it runs out they leave, and that is recorded.
- After the line the person may answer, or decline to. The closed list of acts already has the words for it (`Refuse`, `Dismiss`, `TakeLeave`, `DontKnow` in `crates/talk`); whether the rules ever choose them in answer to a plain line was not read.
- This depends on the single clock of step T of the repair plan, so that the same keys at the same game times give the same talk.
- The groundwork found three things this needs: a hold on one person in `sim` (none exists; an errand can only send someone somewhere), a patience counted in game seconds and kept in the talk's state, and new recordings of the scripted talks, which today do not care how many frames a menu stays open. The rules already answer with a refusal or a dismissal, but only to pressure, a failed regard, an edgy question or a trade; nobody leaves for being kept waiting.
- **The clock decides the feel.** A frame is a sixtieth of a second and moves the town by one game second (`STEP_MICROS` in `main.rs`, `pace` in `game.rs`), so a second at the player's desk is a game minute. Ten seconds of choosing a line are ten minutes of the town's day, in which people's rounds go on. A wait must therefore be counted in game minutes, and the fast pace (sixty times quicker) cannot stay on while a talk is open. A first model of the wait, as numbers to judge, is `wait.rs` in the prototype (section 10).

## 8. Order of work

The [implementation graph](ui-implementation.md) replaces this list: it has the same steps as packets with their files, their order and what each must show. It differs in one place: the split comes before any change of the frame's size, because the ratio does not depend on it.

1. The owner confirms the decisions below.
2. The frame: `SCREEN_W` and `SCREEN_H`, and every place that assumes 640x480.
3. The crate `pane`: the prototype of section 10 moved into the workspace as a crate, after a review of its interface.
4. A mock-up of this layout with copied text, as pictures, for the owner to look at. (Done as a prototype: section 10.)
5. The keys: walking apart from the cursor, and the new letters ([groundwork](ui-layout-groundwork.md), section 3). Scripted plays that walk with arrow words are re-recorded.
6. A record of lines in the game for the chat to read, filled where each sentence is made ([feeds](ui-feeds.md), section 1).
7. One packet per widget, each fed from the game's state, in this order: status and focus; the book's tabs; chat as a record; the board; trade; hints.
8. Talk in the chat's composer with the world running, after step T of the repair plan: the hold on a person, the wait, the new recordings.
9. The old full-screen screens and the menu half of `pointer.rs` are removed.

## 9. Decisions for the owner

| | Proposed | The owner said (2026-12-14) |
|---|---|---|
| a | The interface is built in-house as `pane` (the study worded it as decision 38; that number has since been given to another decision). | not yet answered |
| b | The frame is 960x540, shown at scale 2 on a 1080-pixel screen; layout is cut from the frame's size. | 1080 high; proportions may be computed; not sure. Then: the two parts are 60 to 40 as a proportion. Then: the game runs full screen at the screen's resolution, and 60/40 is the proportion of the view and the interface within it. |
| c | WASD walks, the arrows move the side's cursor, the mouse works everywhere. | all three take part |
| d | The world runs during a talk; the person addressed waits for a time, and may decline to answer. | yes |
| e | The chat keeps exact words for the day and memory after it. | yes |

Smaller choices made while building the prototype, also for the owner to judge:

- The letters of the book's tabs are C (self), I (things), P (people), R (requests) and J (journal).
- The first arrow key pressed while walking gives the keys to the book, or to the composer when a talk is open. Esc gives them back.
- A window (board, trade) is modal for keys: while it is open, walking, T and Tab do nothing and Esc closes it. The world still runs behind it.
- While a line is being chosen in the composer, the tab letters and H do nothing.
- A person waits between 6 and 60 seconds at the player's desk, by who they are; shows unrest at six tenths of that; and each line said shortens the next wait to 85 percent. Every weight in `wait.rs` is a first guess.

Proposed wording for section 19 of the foundation, to be entered only when the owner confirms (numbers are the next free ones at that time):

> | n | The screen is two parts in the ratio 60 to 40, as a proportion of the frame whatever its size: the world on the left and the character's side on the right, always visible: status, what is in the ring, the book and the chat. Every part is a widget placed by a table, and its rectangle is cut from the frame's size. (2026-12-14) |
> | n+1 | The frame is 960x540, shown at scale 2 on a screen 1080 pixels high. (2026-12-14) |
> | n+2 | W, A, S and D walk; the arrow keys move the cursor of the side; the mouse works on everything. E acts on what is in the ring and T talks to the nearest person. (2026-12-14) |
> | n+3 | The world does not stop for a talk. The person addressed waits for a time that follows from who they are and how they stand toward the character, and may decline to answer or leave. (2026-12-14) |
> | n+4 | The chat keeps the exact words of the current day. Older days are what the character remembers, as the journal holds them. (2026-12-14) |
> | n+5 | In its teaching mode the game shows what can be done: the actions by the ring with their keys, the keys that work now, and a card at each first, once. (2026-12-14) |

## 10. What exists as a prototype

Everything below is in `spikes/ui-pane` (crate `pane`), outside the workspace, with no outside crates and no floats. None of it is wired to the game: the pictures use a captured picture of the world and text copied from the game.

| File | What it is |
|---|---|
| `lib.rs` | The study's library with a second pass on its look (rounded corners from integer masks, a dithered shadow, a calm title bar), lists that show whole rows, windows that stay inside the frame, and the pieces the layout needs: a docked panel, key caps, chips, cards, buttons. |
| `layout.rs` | The table of section 2 as text, its parser and solver. Moving a widget is a change of one line. |
| `model.rs`, `widgets.rs` | What each widget is given, as plain words, and one function per widget: status, focus, book, threads, lines, composer, hint, prompt, keys. Each draws only inside its rectangle and hands back what was chosen. |
| `chat.rs` | Threads, source marks, unread counts, and the folding of a past day. |
| `hints.rs` | The hint cards, shown once at a first, and the prompt by the ring. |
| `keys.rs` | Who has the keys, what each key does now, and the key strip derived from that, so the strip cannot show a key that does nothing. |
| `wait.rs` | How long a person waits and whether they answer a plain line, as numbers to judge. |
| `mock.rs` | The program `ui-mock`, which draws the pictures below from all of the above. |

The pictures are in [ui-layout/](ui-layout/): `walk`, `talk` and `board` at 960x540 and at 640x480; `people`, `requests`, `journal`; `swapped` (the chat above the book, by changing one line of the table); `restless` (the person addressed has waited long); `book-keys` (the book has the keys). `pane-book`, `pane-shop` and `pane-board` are the study's three screens after the look pass.

Four skills for agents came with it, in `.claude/skills/`: `ui-shot` (take the pictures), `ui-review` (a checklist of thirteen questions for every picture), `ui-widget` (the steps to add a widget) and `packet` (how the coordinator writes a work packet).

A second worker reviewed the six new modules by reading them and named ten defects; nine were fixed the same day, each with a test (a queued hint that was lost, hints switched in two places, Esc always ending a talk, overheard lines without their speaker, a word cut where it could have moved to the next line, a book page drawn cut when short of height, pulses never drawn, tests that could not fail). The tenth, that the chat's lines cannot be scrolled by key, is open.

A worker who had not built the pictures reviewed the twelve against the checklist of the `ui-review` skill. Five of its findings were fixed afterwards (the focus card offered keys that did nothing, the board's counts did not match its rows, the board's window was half empty, the people page contradicted the hint card, nothing marked the world or a window as having the keys), and the coordinator looked at the redrawn pictures. These still fail:

- At 640x480 the book's tabs other than the open one show only their icons, and the key strip takes two lines. A fix for the tabs (short labels: Req, Jrnl) passes its test at a width of 256 pixels but does not show in the pictures, where the book is a little narrower than that; it is not finished.
- With the world holding the keys the only mark is a thin accent line on the key strip, which is easy to miss (the coordinator's judgement; the book, the composer and a window carry a clear edge).
- The chat's box is mostly empty when it holds two lines, as are the requests and things pages.
- The marks before chat lines (Sa, To, Ov, Re) cannot be read without the legend. No picture shows the state under the pointer.

Known gaps in the prototype:

- The chat's lines do not scroll, by wheel or by key; rows of the book's pages cannot be clicked.
- The library's meter and chips did not fit the status strip and the thread row, so `widgets.rs` draws its own.
- The thing page of the book lists what is in hand and worn as rows, and shows no detail of the chosen item.
- The weights of the wait are untried guesses, and the words for a person's unrest are placeholders.
- The linter (`cargo clippy`) gives 8 warnings in the library and a few in the two programs, all of style (a loop that could be an iterator, a function with many arguments); none was fixed. The game's crates require a clean linter, so this is to be cleared before the prototype becomes a crate.

## Not checked

- The pictures are of a mock-up. No widget has been drawn from the game's real state, and the game still shows its old screens.
- The letter counts per line and the tile counts are arithmetic, not measurements.
- What the frame, the living talk and the new keys touch in the existing crates is listed, by file and line, in [ui-layout-groundwork.md](ui-layout-groundwork.md). It was made by reading and search; nothing was built at 960x540.
