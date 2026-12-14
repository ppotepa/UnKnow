# Interface · implementation graph

**A plan, 2026-12-14. Nothing in it is built in the game.** It turns the [layout proposal](ui-layout.md) into packets that a coordinator hands to smaller agents, in an order given by a graph. The prototype it starts from is described in [section 10 of the layout](ui-layout.md#10-what-exists-as-a-prototype); what the existing code needs is in the [groundwork](ui-layout-groundwork.md) and the [feeds](ui-feeds.md). Decisions are in [Foundation §19](FOUNDATION.md#19-decisions).

**The owner's rule (2026-12-14).** The screen is a left part and a right part in the ratio 60 to 40. It is a proportion, not a size in pixels: the world takes six tenths of the frame's width and the character's side the rest, whatever the frame is.

**First result — SPLIT.** The game runs as today, with the world drawn in the left six tenths and an always visible side on the right. Old screens still open over it.

**Full result — CLEAN, LIVE and QA.** Status, what is in the ring, the book, the chat with its threads and the composer live in the side. The board and trade are windows over the world. The old full-screen screens are gone. The world goes on while the player chooses a line, and the person addressed waits for a time.

## Progress

| Packet | State (2026-12-14) | Checked by the coordinator |
|---|---|---|
| BASE | done: 20 pictures and 21 digests in [ui-baseline](ui-baseline/README.md), with `check.ps1` | each taken twice, identical |
| PANE | done: `crates/pane` with `FrameSurface` and the layout solver | 16 tests, Clippy clean; the example's pictures equal the prototype's |
| KIT | done: widgets, models, chat and hints in `crates/pane` | 60 tests, Clippy clean; pictures at 640x480 and 960x540 looked at. Open: chat marks need a legend; the layout leaves the chat and things page mostly empty |
| VIEW | done: `screen.rs`, one camera, world layers placed in `screen.world` | app-game 137 tests; `check.ps1` all rows same |
| KEYS | done: new keys in `platform`, the Windows adapter and both script readers; walk keys still act as arrows | same run; `Key::Text` removed |
| LOG | done: `lines.rs`, a record of what the character heard, said, read and saw; in no hash | same run. Not yet recorded: toasts set directly in group talk, the player's own lines in a group |
| SPLIT | done: `side/` with one model per widget; `--layout whole|split|FILE`, split by default | app-game 144 tests; all 21 digests the same with either layout; pictures looked at |
| FRAME | done: required since the owner's answer of 2026-12-14. Full screen by default; frame = screen size divided by a whole scale `max(1, height / 540)` (1920x1080 gives 960x540); `--windowed`; `--size WxH` for shots | workspace 650 tests; digests equal at 640x480, 960x540 and 1280x720; pictures at 960x540 looked at. The old full-screen screens stay 640x480, centred. The prototype in `spikes/` no longer builds against the new `Frame` |
| FOCUS | done: status and focus card; the world's corner portrait is gone when the side shows | app-game 149 tests; all rows same |
| CHAT | done: threads, today's lines, wheel scrolling, unread marks; the margin marks were replaced by readable text | app-game 158 tests; all rows same. Keys for the chat come with SAY |
| HINT | done: `hints.rs`, thirteen firsts with a card each, the prompt by the ring and a key strip; H turns it all off | app-game 189 tests; all rows same. At 640x480 the strip drops the book letters |
| BOOK | done: `focus.rs` (who holds the keys) and the book as docked tabs. With the split layout the arrows move the side's cursor and W, A, S, D walk; `--layout whole` keeps the old keys | same run; all rows same. The book and chat do not pause the world. Enter on people, requests and journal does nothing yet |
| WIN | done: `windows.rs`; board, trade, request terms and the register's menu are windows inside the world, as tall as their rows | app-game 190 tests; the same hash with either layout for board, shop and the seven seed-1 demo scripts |
| SAY | done: `side/composer.rs`; a talk and a group talk run in the side, the reply lands in the person's thread, Tab moves between composer and chat | app-game 200 tests; the 21 baseline scripts and a talk give the same hash with either layout. Workspace 698 tests pass; one failure in `audio`, changed by another session at the same time |
| CLEAN | done: the full-screen talk, book, board and shop screens and `--layout whole` are removed; every key word on screen comes from one function per window; new picture baseline at 960x540 and 640x480, the old pictures kept in `ui-baseline/before/` | workspace 814 tests, 0 failed; digests unchanged. Open: at 640x480 a hint card can cover a sign; the item descriptions of the old things page are gone |
| LIVE | done: `town/src/wait.rs`, `sim/src/hold.rs`; the person addressed is held and waits by their patience, then leaves with the record `TALK_LEFT` (cause: the player's last line); a slow line can be brushed off. The clock runs at one sixth of the walking pace while a talk is open (`wait::DESK_SECOND`, the coordinator's provisional answer to section 9 b). Trades still pause the world | workspace 905 tests, 0 failed; the 21 baseline digests unchanged (none of those scripts talks); three talking rows in `digests-live.csv`, each the same twice; trace check clean on a chronicle with `TALK_LEFT` |
| QA | done in three parts by smaller workers: [pictures](ui-qa-pictures.md), [tests](ui-qa-tests.md), [knowledge audit and old against new](ui-qa-audit.md) | The world is 60.00 percent of the width in all 48 pictures (640 to 1920 wide, seeds 1 and 2). Every digest row is the same at two frame sizes and with a swapped table. A player pressing only shown keys reaches every page, the board, a trade and a talk. Workspace 948 tests. Found: two key-strip faults, board rows with no "more" mark, a cut composer line, blank boxes and a black figure at seed 2, and eight knowledge flags |
| FIX | done: five small packets for the faults QA found: the key strip wraps instead of dropping keys; arrows only for lists of two rows or more; "more" marks and scrolling in every window; the composer never cuts a line; signs seen in the first frames draw whole; flags F1, F2, F4 and F5 of the audit. F3 waits for the owner (section 9 c). F6 is the developer overlay, by design. F7 and F8 are in the town's speech, outside this graph | workspace 971 tests (one failure in `audio`, another session's); digests unchanged; 22 baseline pictures re-recorded, each change explained by a fix, then `check.ps1` all rows same |

**State at the end of 2026-12-14.** Every packet of the graph is done except DOCK (optional) and the owner's own play. Nothing is committed.

Decision 40 in the foundation records the owner's rule for the split and the full screen. Proposal L4 of foundation 19.8 (free English text as the main way to talk) would change SAY's composer when the owner accepts it; the chat and its record of lines are where that text would go.

## 1. Rules the whole graph keeps

| | Rule | How it is checked |
|---|---|---|
| R1 | Every rectangle is cut from the frame's size by the layout table. No widget, window, camera or clamp names a frame size or a pixel position of the frame. | A search for frame-size numbers in `app-game` finds none outside tests of the frame itself. Pictures at four frame widths pass the [review checklist](../.claude/skills/ui-review/SKILL.md). |
| R2 | The layout decides nothing the character knows and nothing the town does. | The same scripted play at two frame sizes and with two layout tables gives the same domain digest and the same session digest. |
| R3 | Until the packet LIVE, time passes exactly as it does today: the world waits while something other than the world has the keys, and a committed line or deed costs its game time, as [group conversations](group-conversations.md) have it. LIVE is the one packet that changes what a play means, and it comes last so that every packet before it can be compared with BASE. | Before LIVE, scripted plays give the digests of BASE whatever the number of frames spent in the side. |
| R4 | A widget shows only what the character has seen, heard or read (decision 37). | Each widget's model is built by one function that reads the player's own state, `Known`, beliefs and the record of lines. No model reads another person's mind or the town's totals. |
| R5 | A widget draws and answers the pointer from the same rectangle and is told by its caller whether it has the keys. | The widget tests of `pane`: nothing drawn outside the rectangle, the same input gives the same picture. |
| R6 | `pane` is integers only, with no outside crates, clock, files or threads. | Clippy and the crate's tests. |

## 2. Build order

An arrow means the upstream packet's interface and tests must be in the tree before the downstream packet is integrated. Branches with no arrow between them can be built at the same time. Dotted arrows are optional extensions.

```mermaid
flowchart TD
    BASE["BASE · Pictures and digests of today"]
    API["API · Regions, models, keys, lines"]
    PANE["PANE · The library as a crate"]
    KIT["KIT · Widgets and their models"]
    VIEW["VIEW · The world in a rectangle"]
    KEYS["KEYS · Walking apart from the cursor"]
    LOG["LOG · A record of lines"]
    SPLIT["SPLIT · Two parts, 60 to 40"]
    FOCUS["FOCUS · Status and what is in the ring"]
    BOOK["BOOK · The book as docked tabs"]
    CHAT["CHAT · Threads and lines"]
    SAY["SAY · Talk in the composer"]
    WIN["WIN · Board and trade as windows"]
    HINT["HINT · Prompt, key strip, cards"]
    CLEAN["CLEAN · Remove the old screens"]
    QA["QA · Ratios, digests, a person playing"]
    FRAME["FRAME · Another frame size"]
    LIVE["LIVE · A world that runs during talk"]
    DOCK["DOCK · Move widgets while playing"]
    BASE --> API
    API --> PANE
    API --> VIEW
    API --> KEYS
    API --> LOG
    PANE --> KIT
    KIT --> SPLIT
    VIEW --> SPLIT
    SPLIT --> FOCUS
    SPLIT --> BOOK
    SPLIT --> CHAT
    SPLIT --> WIN
    KEYS --> BOOK
    KEYS --> SAY
    KEYS --> WIN
    KEYS --> HINT
    LOG --> CHAT
    CHAT --> SAY
    FOCUS --> HINT
    FOCUS --> CLEAN
    BOOK --> CLEAN
    SAY --> CLEAN
    WIN --> CLEAN
    HINT --> CLEAN
    CLEAN --> LIVE
    CLEAN --> QA
    LIVE --> QA
    SPLIT -.-> FRAME
    FRAME -.-> QA
    CLEAN -.-> DOCK
```

| Integration point | What can run in parallel | What must be demonstrated |
|---|---|---|
| [Baseline and contracts](#3-baseline-and-contracts) | BASE by one worker while the coordinator drafts API | Every screen of today is on a picture, and every scripted play has a recorded digest. |
| [Foundations](#4-foundations) | PANE then KIT; VIEW; KEYS; LOG. Four lanes with no shared file. | The game looks and behaves exactly as before, on the new foundations. |
| [The split](#5-the-split) | Nothing: SPLIT is one integration by the coordinator | The world is six tenths of the width at every frame size tried. Digests are those of BASE. |
| [The side](#6-the-side) | FOCUS, BOOK, CHAT and WIN at once; SAY after CHAT; HINT after FOCUS | Each widget is fed from the game's state and replaces one old screen. |
| [Closing](#7-closing) | CLEAN, then LIVE, then QA | No old screen is left. A person kept waiting leaves. A first-time player finds the keys from the screen alone. |

## 3. Baseline and contracts

### BASE

**Where** — the [ui-shot skill](../.claude/skills/ui-shot/SKILL.md) and its script, the [strict script reader](../crates/app-game/src/scenario.rs), the [demo tests](../crates/app-game/src/demo_tests.rs), the stage tests of `app-game`.

- Add named shots for the screens the script does not take yet: a talk, a group talk, the winter register, the ending, the list of offers by the ring.
- Take every shot twice at today's frame and keep the pictures in a new folder `docs/ui-baseline/`.
- Run the demo evening scripts and the stage tests that print a digest, and write the digests into a table in that folder. These are the numbers R2 and R3 compare against.

**Owns** — `.claude/skills/ui-shot/`, new `docs/ui-baseline/`. No file under `crates/`.

**Acceptance** — Two runs give identical pictures and digests. The table names the command behind every row.

### API

The coordinator's own packet. It is written as code that compiles and as a short section added to this document, before any worker starts.

**Where** — root [Cargo.toml](../Cargo.toml), new `crates/pane/` (signatures only), new `crates/app-game/src/screen.rs`, [platform keys](../crates/platform/src/lib.rs), the prototype in `spikes/ui-pane/src/`.

| Contract | Proposed shape | Invariant |
|---|---|---|
| Regions | `Screen { frame, world, side }`, solved from the layout table once per frame size. `world` is the left six tenths, `side` the rest. | R1. The only place that knows the ratio is the table. |
| Camera | One function `camera(&Game, world) -> (x, y)` and its inverse for the pointer. | Today the centre is written three times: `view.rs`, `pointer.rs` and a test in `stage6d.rs`. |
| `pane` surface | The prototype's public items after a review: `Rect`, `Painter`, `Font`, `Theme`, `Input`, `Ui`, `Desk`, `layout`, `widgets`, `model`. It draws on the game's own frame and palette. It depends on `platform` and `present` only. | R5, R6. |
| Models | In `app-game`, one function per widget: `fn status(&Game) -> pane::model::Status` and so on, in a new module `side.rs`. | R4. A model is plain words; `pane` never sees a game type. |
| Keys | New logical keys: walk (four), cursor (four), act, talk, the five tab letters, hints. Confirm, cancel, switch and run stay. | Old script words keep their meaning; an unknown word is an error in both script readers. |
| Lines | `Line { day, minute, thread, source, speaker, text, claim }`, kept by the game for the current day; older days fold. The transcript of group conversations (`GroupLine`) becomes one use of it. | Not part of any digest and read by no rule: removing the record changes no outcome. |
| Who has the keys | The prototype's `Focus` (`keys.rs`): holder, stack, `press`, `strip`. | The key strip is derived from `press`, so it cannot show a key that does nothing. |

Files that several sessions edit today are merged only by the coordinator: `game.rs`, `view.rs`, `main.rs`, `pointer.rs`, `converse.rs` and `group_conversation.rs` in `app-game`. Workers put their logic in new modules; the coordinator adds the calls.

**Acceptance** — The workspace builds with the empty crate and the new module. Each contract has at least one test that fails until its packet is done. The owner has confirmed the two choices marked in [section 9](#9-for-the-owner).

#### The contracts as written for group 2 (2026-12-14)

Written as signatures in the packets rather than as code in the tree: other sessions run the workspace's tests at the same time, and a test that fails on purpose would stop them. What was learnt while writing them:

- `Game::camera()` already exists in `pointer.rs`; `view::game` computes the same thing a second time. VIEW makes the view use the one function and gives it the world's rectangle.
- `present::Canvas` has no clipping. The world is drawn first and the side over it, so ground and people may run under the side; what must stay inside the world are the overlays placed by position (header, hint, toast, bubbles, offers, the register). VIEW adds clipping to the canvas only if a layer cannot be placed.
- The Windows adapter maps W, A, S and D to the same keys as the arrows, and T to `Key::Text`, which nothing reads. KEYS adds keys of their own; until the side exists the game treats a walk key as its arrow, so every recorded script keeps its digest.
- The transcript of group conversations is being changed by another session today, so LOG records alongside it and does not replace it yet.

```rust
// crates/app-game/src/screen.rs (VIEW)
pub(crate) struct Screen { pub frame: pane::Rect, pub world: pane::Rect, pub side: pane::Rect }
impl Screen {
    /// The world takes the whole frame and the side is empty: the game as it is today.
    pub fn whole() -> Screen;
    /// Rectangles solved from a layout table (`pane::layout`) at the frame's size.
    pub fn from_table(table: &str) -> Result<Screen, String>;
}
// Game gains `pub(crate) screen: Screen`, set to `Screen::whole()` by `Game::start`.
// Game::camera(&self) -> (i32, i32) keeps its name and centres the player in `screen.world`.
// Game::to_world(&self, x: i32, y: i32) -> Option<(i32, i32)>: a frame pixel to a world pixel, None outside `screen.world`.

// crates/platform/src/lib.rs (KEYS): new variants of Key
WalkUp, WalkDown, WalkLeft, WalkRight, // W S A D
Act,                                   // E
Talk,                                  // T, in place of Text
Page(u8),                              // C I P R J: 0 self, 1 things, 2 people, 3 requests, 4 journal
Hints,                                 // H

// crates/app-game/src/lines.rs (LOG)
pub(crate) enum Thread { Here, Person(PersonId), Group(u32), Board, Hints }
pub(crate) enum Source { Heard, Said, Read, Saw, TooFar }
pub(crate) struct Line { pub day: u32, pub second: u32, pub thread: Thread, pub source: Source,
                         pub speaker: Option<PersonId>, pub text: String, pub claim: Option<world::Frame> }
pub(crate) struct Lines { /* today's lines; earlier days as counts */ }
impl Lines {
    pub fn push(&mut self, line: Line);
    pub fn today(&self) -> &[Line];
    pub fn in_thread(&self, t: Thread) -> impl Iterator<Item = &Line>;
    pub fn threads(&self) -> Vec<Thread>;          // in order of last line
    pub fn earlier(&self) -> &[(u32, u32)];        // (day, lines) for days folded away
}
// Game gains `pub(crate) lines: Lines`. It is in no hash and no rule reads it.
```

## 4. Foundations

### PANE

**Where** — from `spikes/ui-pane/src/lib.rs` and `layout.rs` to new `crates/pane/src/`. [present](../crates/present/src/lib.rs) supplies the canvas, palette and font.

- Move the library and the layout solver. Draw on the game's frame, with the game's palette, in place of the prototype's own buffer.
- Clear the eight linter warnings the prototype has. Keep its tests.
- Add an example program that draws the study's three screens, so the look can be compared with the prototype's pictures.

**Owns** — `crates/pane/` except `widgets.rs` and `model.rs`.

**Acceptance** — `cargo test -p pane` and Clippy are clean. The example's pictures match the prototype's, or each difference is named and wanted. The size of the game's program before and after is reported.

### KIT

**Where** — from `spikes/ui-pane/src/widgets.rs` and `model.rs` to `crates/pane/src/`.

- Move the nine widget functions and their models.
- Close the gaps the reviews found: tabs keep a label at a narrow side; chat lines scroll by key and wheel; a row of a book page can be clicked; the status meter and the thread chips use the library's own pieces; a window is as tall as its rows.

**Owns** — `crates/pane/src/widgets.rs`, `crates/pane/src/model.rs`.

**Acceptance** — For side widths from 200 to 520 pixels in steps: nothing is drawn outside a widget's rectangle, no text is cut, every option of the composer is visible. The same input gives the same picture.

### VIEW

**Where** — [view](../crates/app-game/src/view.rs), [pointer](../crates/app-game/src/pointer.rs), [bubbles](../crates/app-game/src/bubbles.rs), [hover](../crates/app-game/src/hover.rs), [portrait](../crates/app-game/src/portrait.rs), [interior](../crates/app-game/src/interior.rs), [winter view](../crates/app-game/src/winter_view.rs), the click test in [stage6d](../crates/app-game/src/stage6d.rs), new `crates/app-game/src/screen.rs`.

- Everything that belongs to the world is drawn into `screen.world` and clipped to it: ground, people, bubbles, the ring, toasts, the hover label.
- The camera and the pointer use the one function of API. The test that hard-codes the centre uses it too.
- In this packet `world` is still the whole frame, so nothing changes on screen.

**Owns** — `screen.rs`, and the drawing functions of the files above as separate edits handed to the coordinator for `view.rs` and `pointer.rs`.

**Acceptance** — Pictures are those of BASE, byte for byte, and so are the digests. A test sets `world` to the left six tenths and checks that no world layer touches a pixel outside it and that a click on a tile still finds that tile. Hearing already goes by steps between tiles, not by the screen; a test pins that.

### KEYS

**Where** — [platform](../crates/platform/src/lib.rs), [the Windows adapter](../crates/platform-win32/src/lib.rs), every reader of keys in `app-game` (game, group conversation, book, notices, shop, converse, ending, pointer), the script words in [main](../crates/app-game/src/main.rs) and [scenario](../crates/app-game/src/scenario.rs), the key names in [jot](../crates/app-game/src/jot.rs), new `crates/app-game/src/focus.rs` from the prototype's `keys.rs`.

- W, A, S and D map to walk; the arrows map to cursor; E, T, C, I, P, R, J and H get their keys. Z, X, Enter, Esc, Tab and Shift keep theirs.
- While the old screens exist, a menu accepts walk keys as cursor keys, so play feels as before.
- Script words: the old ones keep their meaning. New words name the new keys. The developer reader stops skipping unknown words.
- `Focus` decides who has the keys. In this packet it has two holders, the world and "an old screen".

**Owns** — `focus.rs`, the key map and its tests in `platform-win32`. Edits to `platform`, `game.rs`, `main.rs` and `scenario.rs` go through the coordinator.

**Acceptance** — Every recorded script gives the digest of BASE. Arrows no longer walk; W, A, S and D no longer move a cursor once a screen has moved to the side. The adapter's key test covers every new key.

### LOG

**Where** — new `crates/app-game/src/lines.rs`; the places a sentence is made, from [the feeds](ui-feeds.md#1-what-feeds-the-chat): `Game::say_line`, the exchange in [converse](../crates/app-game/src/converse.rs), reading in [board](../crates/app-game/src/board.rs), the toast in [wild](../crates/app-game/src/wild.rs), witnessed happenings in `Game::learn_from`, and [group reports](../crates/app-game/src/group_conversation.rs).

- One record of what the character heard, said, read and saw, each line with its source, thread, speaker and the frame it carries, if any.
- The group transcript reads from it. The words of a talk too far to hear leave a line that says so, without words.
- The current day is kept word for word; at the turn of a day the past day folds to a count and a link to the journal.
- A person is stored by identity and worded as the character knows them when the line is drawn.

**Owns** — `lines.rs`. The one-line calls at each source go through the coordinator.

**Acceptance** — In a scripted evening every sentence that was shown in a bubble, a talk, the board or a toast is in the record once, with the right source. Digests are those of BASE with the record on and with it compiled out.

## 5. The split

### SPLIT

The coordinator integrates this one. It is the first build to look at.

**Where** — `view::game`, `screen.rs`, new `crates/app-game/src/side.rs`, the layout table of `pane`.

- `screen` is solved from the table: `root = row world:60 side:40`. The world is drawn into its rectangle; the side is drawn by `pane` from models that may still be nearly empty.
- The old header strip, hint line and toast move inside the world's rectangle.
- Old screens open as before, over the whole frame.

**Acceptance** — At frame widths of 640, 800, 960 and 1280 the world's width is six tenths of the frame within one pixel, and the side is the rest. Digests are those of BASE at each of them. The pictures pass the review checklist. The owner looks at it before the side is filled.

## 6. The side

Each packet here replaces one old screen with a widget fed by a model in `side.rs`, and each can be built by one worker. The coordinator adds the call and removes the old entry point.

### FOCUS

**Where** — `view::header`, `Game::target` and `Game::offers` in [game](../crates/app-game/src/game.rs), [known](../crates/app-game/src/known.rs), [looks](../crates/app-game/src/looks.rs), [portrait](../crates/app-game/src/portrait.rs).

- Status: place, day, hour, health as a word and a bar, coins.
- Focus card: follows `Game::target()`. A name only when it is known; otherwise the description. The offers are the ones whose key works now.
- Leave out what the character cannot know: see [the feeds, section 3](ui-feeds.md#3-focus-card-and-status-strip).

**Acceptance** — Every kind of target has a card. With nothing in the ring the card shows the character. No picture shows another person's state as a number.

### BOOK

**Where** — [book](../crates/app-game/src/book.rs), [things](../crates/app-game/src/things.rs), [known](../crates/app-game/src/known.rs), [request](../crates/app-game/src/request.rs).

- Five docked tabs: self, things, people, requests, journal. The lines come from the functions that word them today.
- A letter opens its tab and gives the book the keys; the arrows choose a row; Enter acts on it (use, give, open the person or the entry).

**Acceptance** — Everything the old book could do can be done in the side, by keys and by the pointer. The old full-screen book no longer opens.

### CHAT

**Where** — `lines.rs`, `side.rs`, the widgets `threads` and `lines`.

- Threads: Here, one per person or group spoken with, Board, Hints. A thread with new lines carries a mark; the open one never does.
- A line with a frame opens its journal entry.

**Acceptance** — What was heard in play can be read back, in order, for the current day. Nothing appears in a thread that the record does not hold.

### SAY

**Where** — the stages of a talk in [converse](../crates/app-game/src/converse.rs), the controls in [group conversation](../crates/app-game/src/group_conversation.rs), `view::talk_screen`, `view::group_talk_screen`, `view::composer`.

- T opens the person's or the group's thread and gives the composer the keys. The stages of a talk (group, act, topic, tone) are rows of the composer. The reply arrives as a line in the thread.
- Time passes as today: a committed line costs its game time; choosing costs none.
- Esc steps back one stage and, at the first stage, takes leave.

**Acceptance** — Every scripted talk, one to one and in a group, gives the digest of BASE through the new controls. The world stays visible during a talk. The two full-screen talk screens no longer open.

### WIN

**Where** — [notices](../crates/app-game/src/notices.rs), [shop](../crates/app-game/src/shop.rs), [winter view](../crates/app-game/src/winter_view.rs), [request terms](../crates/app-game/src/request.rs), the windows of `pane` (`Desk`).

- The notice board, trade, the winter register and the terms of a request are windows inside the world's rectangle, as tall as their rows. A window takes the keys when it opens and Esc closes it.
- What is read on the board also lands in the Board thread.
- Three workers can take board, trade, and register with terms; the files are separate.

**Acceptance** — A window is wholly inside the world at every frame width tried. The side stays readable beside it. The scripted demo evening, which reads the register and files a statement, gives the digest of BASE.

### HINT

**Where** — `view::ring`, `view::offers`, `view::hint`, `focus.rs`, from the prototype's `hints.rs` to new `crates/app-game/src/hints.rs`.

- The prompt by the ring names what the target offers, with the keys. The key strip is `Focus::strip()`.
- A card at each first, once, found by comparing one frame's state with the last ([the feeds, section 2](ui-feeds.md#2-what-can-trigger-a-hint)). Each card is also a line in the Hints thread. H turns the teaching mode off and on; it is on for now.

**Acceptance** — Starting a new game and touching no key but those shown on screen, a script reaches a talk, the board and the book. With hints off no card, prompt text or pulse is drawn, and the digests do not change.

## 7. Closing

### CLEAN

**Where** — `view.rs`, `pointer.rs`, [present::ui](../crates/present/src/ui.rs), the documents.

- Remove the full-screen talk, book and board drawing, the menu half of `pointer.rs`, and the helpers of `present::ui` nothing calls.
- Update sections 3.1, 3.2 and 13.5 of the foundation, the keys in the README, and the skills that name old screens.
- The folders under `spikes/` that the study made are removed only if the owner says so.

**Acceptance** — R1's search is empty. The workspace builds without warnings about unused code from the old screens.

### LIVE

The owner's answer of 2026-12-14: when the player starts to speak, the person should wait, and once something is said they may brush the player off.

**Where** — `Game::busy` and `Game::step` in [game](../crates/app-game/src/game.rs), the errands of [sim](../crates/sim/src/errand.rs), the turns of [group conversations](group-conversations.md), the answers in [overmind's rules](../crates/overmind/src/rules.rs), from the prototype's `wait.rs` to new `crates/town/src/wait.rs`, the script readers.

- The world runs while the composer has the keys. The person addressed stops and turns; everyone else goes on. This needs a hold on one person in `sim`, which does not exist: an errand can only send someone somewhere.
- The wait is a length of game time that follows from who the person is and how they stand toward the character. It is kept in the town's state and in its digest. When it runs out the person leaves, and that is an event with a cause in the chronicle.
- After a line the person may answer or decline to. The rules gain "kept waiting" as a reason.
- One second at the desk is one game minute, so the pace during a talk is a choice for the owner ([section 9](#9-for-the-owner), b). The fast pace cannot stay on while a talk is open.
- A script now says when each key falls. The scripted talks are recorded again, and the old and new digests are listed side by side with the reason for each difference.

**Owns** — `crates/town/src/wait.rs`. Edits to `sim`, `game.rs` and the rules go through the coordinator, in step with the [repair plan](repair-plan.md).

**Acceptance** — The same keys at the same game times give the same talk, twice. A patient friend at leisure waits longer than a wary stranger at work, by the table in `wait.rs`. A person kept past their wait leaves, and the player can see why from the screen. Walking away from a talk costs what it costs today. The demo evening can still be finished by a script that never talks.

### QA

| Group | Input | Required result |
|---|---|---|
| Ratio | Frame widths 640, 800, 960, 1280; three seeds | World is six tenths of the width within one pixel. Checklist passes on every picture. |
| Sameness | Each recorded script at two frame sizes and with the `swapped` table | The same domain and session digest. |
| Old against new | The pictures of BASE beside the new ones | Everything a player could read or do before can be read or done now. A list of what moved where. |
| Knowledge | Every widget's model, by reading | No value from another person's mind or the town's totals (R4). |
| Keys | A script that uses only keys shown on screen | Reaches a talk, a trade, the board, every tab. No shown key does nothing. |
| Waiting | The same talk with a short, a long and an overlong pause before each line; eight kinds of person | The order of patience is the one in the table of `wait.rs`. Leaving has a recorded cause. Two runs agree. |
| A person | First-time player, no developer overlay | Can say what each part of the side is for and how to talk, without being told. |

## 8. How the coordinator runs it

- **One packet, one worker, one set of files.** A packet is written with the [packet skill](../.claude/skills/packet/SKILL.md) and names the files the worker owns. A worker never commits and never edits a file it does not own.
- **The coordinator** owns API, SPLIT, the merges into the six shared files, the workspace manifest and the documents. It reruns each worker's tests itself and looks at the pictures.
- **Every packet that draws** ends with pictures from the [ui-shot skill](../.claude/skills/ui-shot/SKILL.md) at two frame widths and the [review checklist](../.claude/skills/ui-review/SKILL.md). A widget packet follows the [ui-widget skill](../.claude/skills/ui-widget/SKILL.md).
- **A second worker reviews** each lane before it is integrated, by reading the code and by looking at the pictures. In the prototype this found fifteen faults the builders had missed.
- **Other work in the tree.** The [demo graph](demo-implementation.md) and the [repair plan](repair-plan.md) edit `app-game` and `town` at the same time. Before a merge into a shared file the coordinator reads its current state; a packet is never written from line numbers.
- **Build folders** are outside the repository, one per worker.

| Group | Packets | Workers | Handoff |
|---|---|---|---|
| 1 | [BASE](#base), [API](#api) | one small worker; the coordinator | Pictures and digests first; the contracts are drafted meanwhile and merged after them. |
| 2 | [PANE](#pane), [VIEW](#view), [KEYS](#keys), [LOG](#log) | four, one lane each | Nothing visible changes; digests of BASE. |
| 3 | [KIT](#kit) | one, with a reviewer | The widgets pass at every side width. |
| 4 | [SPLIT](#split) | the coordinator | The first build with two parts. The owner looks. |
| 5 | [FOCUS](#focus), [BOOK](#book), [CHAT](#chat), [WIN](#win) | up to six (WIN takes three) | Each replaces one old screen. |
| 6 | [SAY](#say), [HINT](#hint) | two | Talk in the composer; the teaching mode. |
| 7 | [CLEAN](#clean) | one | No old screen left. |
| 8 | [LIVE](#live) | two (the hold in `sim`; the wait in `town`), with a reviewer | Talk with a running world; the talks recorded again. |
| 9 | [QA](#qa) | the coordinator with a reviewer | The table of QA filled. |

Optional, in any group after its arrow:

- **FRAME** — choose another frame size, or let the frame take the window's shape. By R1 this is a change in `platform` and the Windows adapter only; the groundwork lists the tests that pin 640 by 480.
- **DOCK** — the player moves widgets while playing, by editing the table through the interface. The table is kept by the adapter, not by the core.

## 9. For the owner

| | Question | Proposed |
|---|---|---|
| a | Is the interface built in-house as the crate `pane`? | Yes. The [study](ui-study.md) measured the alternatives. |
| b | In LIVE, how fast does the town's clock go while a talk is open? At today's pace, twenty seconds of choosing a line are twenty minutes of the town's day. | A sixth of the walking pace while the composer has the keys: a line chosen in twenty seconds costs about three game minutes, close to what a committed line costs today. |
| c | The door's two offers, "Enter" and "Enter uninvited", tell the player what the people inside think. One word for both? | Yes, "Enter"; what follows shows whether one was welcome. |
| d | May the study's folders under `spikes/` be removed at CLEAN? | Keep `spikes/ui-pane` until QA, remove the others. |

## Not checked

- No packet has been tried. The file lists come from reading the tree on 2026-12-14, and several of those files changed during that day.
- Whether `pane` can draw on the game's canvas and font without changes to `present` was not tried.
- The digests of BASE do not exist yet; until they do, "the same digest" is a promise, not a measurement.
- How much the game's program grows with `pane` was measured only for the first prototype, in the study.
