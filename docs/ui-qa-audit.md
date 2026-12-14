# Interface QA audit: Part C of packet QA

Date: 2026-12-14. Read-only audit: no code was built, run or edited. Marks: **read** = seen in code or in a picture at the place named; **inferred** = reasoned, not seen. Paths are under `crates/app-game/src/` unless another crate is named. Line numbers are from the working tree of today, which has uncommitted changes. Pictures: `docs/ui-baseline/before/` (old) and `docs/ui-baseline/split-960x540/` (new).

The rule tested is R4 of [ui-implementation.md](ui-implementation.md) and decision 37 of the foundation: a widget shows only what the character has seen, heard or read. Decision 40 sets the layout (60 to 40, full screen).

## 1. Knowledge (R4)

### 1.1 What the audit found, in short

- **Eight flags**, one fix already half done. The table is in 1.2; the values behind them are in 1.4.
- **The four leaks of [ui-feeds.md](ui-feeds.md) section 3**: all four are still there in some form (1.3).
- Most values pass. A person is worded by `Known::title` or `Known::short_label` (`known.rs`), which gives a name only once the face is tied to it. Tests in `side/mod.rs` pin this for the card and the chat. **read**.

### 1.2 Flags

| Flag | What | Where (read) | Why it is a flag |
|---|---|---|---|
| F1 | The winter register and the journal's register entry spell full names of people the player has not met. | `ending.rs:101` `winter_name` returns `person(who).name`; used in `winter_view.rs:181-203` (`register_text`), `ending.rs:114-141` (`winter_rows`), `book.rs:86-91` (journal entry). Picture `split-960x540/game-winter-register.png`: the register says "Bedre Harlley" and "Kana Brantham" while the card beside it says "You have not learnt their name." | A name the player has not learnt (decision 37). The old screen did the same (`before/game-winter-register.png`), so this is carried over, not new. |
| F2 | The board's author column draws the author's first name when the face is not known. | `windows.rs:345-347` (`person(a).name`, first word). | A name not learnt, shown before the note is read. This is leak 4 of the feeds. |
| F3 | The open list of offers says "Enter uninvited" for a home door. | `game.rs:401` picks `Offer::Intrude` from `invited()`; `room.rs:213-214` reads `minds.relation(p, player).liking >= 40` of everyone inside. The card's key label and the prompt hide it (`side/focus.rs:109-114` `word`), but the open list does not: `side/focus.rs:61` and `view.rs:515` use `label()`, which is "Enter uninvited" (`game.rs:74`). | The wording tells what the people inside think of the player. This is leak 2 of the feeds, fixed on the card, not in the list. |
| F4 | The People tab says how a person "seems to regard" the player. | `book.rs:152-168` `regard_words` reads `soc.minds.relation(who, player)` (liking, trust, familiarity). Shown through `side/book.rs:52-60`. | It is another person's inner state, worded. It needs the two to have spoken (`familiarity == 0` gives "They have not spoken with you"), but the words are the true relation, not what the player saw. This is leak 3 of the feeds. |
| F5 | A store's card reports its keeper through the walls. | `game.rs:385-390` `keeper()` accepts a keeper whose `body.inside == place` for a `Target::Store`; `side/focus.rs:47` ("..., kept by <label>"), `:72` ("Someone keeps the counter."), and `:119-137` (a Trade offer). | The player stands at the door and cannot see inside. **Inferred** that this is a leak: the code does not check sight for the inside case. Also `room::hours` (`room.rs:123-131`, `store_hours`) shows the keeper's routine as opening hours on the card before the board was read (**inferred**). |
| F6 | The developer overlay is still reachable. | `game.rs:592` (F2 toggles `overlay`), `main.rs:383` (`--dev`), `view.rs:292,314,363` (draws town mood and hidden numbers). It is off by default. This is leak 1 of the feeds. | Shows what the town computes. Acceptable as a developer tool, but a player who presses F2 sees all of it. |
| F7 | A person who leaves a talk is given a cause the player may not have seen. | `converse.rs:754-760` `talk_left`: "goes off to bed", "is wanted elsewhere", "The bell rings". The cause comes from the town's own state (`town/src/wait.rs` `Why`). The waiting sign itself ("They are listening / glance away / turn to go", `composer.rs:140-142`, `town/src/wait.rs:118-125`) is only a visible behaviour, so it passes. | "Wanted elsewhere" and "bed" are reasons the player could not read off the screen (**inferred**). |
| F8 | Spoken lines keep full names in their words, and one reply states the town's true ranking. | `converse.rs:221` `names()` is `Style::Speech` with `known: None`, which gives full names (`converse.rs:161`); the chat prints `l.text` unchanged (`side/chat.rs:177-183`). `converse.rs:645-663` `answer_town` reads `soc.ranked()` and `soc.office()` and words it as the person's view. | A name can appear in a line before the player has the name (the game calls `hear_name` after most lines, but the line is shown whole either way). **Inferred**: whether every spoken name is also learnt. The ranking is told in a person's voice, so it counts as heard; it is flagged because the order is the town's true one. |

A ninth, small point. The portrait of a board author (`windows.rs:383-388`) and the card's portrait (`side/focus.rs:158-163`) draw the person's present face from `sim.tension(who).expression()`. For someone in the ring that is a trace the player can see (feeds section 3). For a board author who may be far away it is not (**inferred**). Not counted among the eight.

### 1.3 The four known leaks of ui-feeds section 3

| # | Leak in the feeds | Still there? | Evidence |
|---|---|---|---|
| 1 | Developer overlay (`view.rs:413-484` then) | **Yes**, off by default, on with F2 or `--dev`. | F6 above. **read** |
| 2 | Intrude against Enter depends on other people's liking | **Half fixed.** The card and the prompt say "Enter" (`side/focus.rs:109-114`). The open list still says "Enter uninvited". | F3 above. **read** |
| 3 | `regard_words` turns another person's true relation into words | **Yes.** | F4 above. **read** |
| 4 | Board author shown as a first name before the face is known | **Yes.** | F2 above. **read** |

### 1.4 Every value shown, with its source

Verdict: ok = from the player's own state, `Known`, the player's beliefs, the record of lines, or the world as the player is standing in it. F-number = see the flags.

#### status (`side/status.rs`, function `model`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 1 | Place (town name, or the room's name) | `status.rs:28` `world.name` / `world.place(p).name` | ok; **inferred** that a newcomer knows the town's name (the feeds left this open) |
| 2 | The ">>" mark for a quicker pace | `status.rs:32` `g.pace` | ok |
| 3 | Day number | `status.rs:19` `day_number` from `sim.now()` and the winter clock | ok |
| 4 | Hour | `status.rs:34` `sim.now().hour()` | ok |
| 5 | Minute | `status.rs:35` | ok |
| 6 | Health as a word | `status.rs:8` `health_word(soc.health[player])` | ok (own body) |
| 7 | Health as a bar | `status.rs:30` same source | ok |
| 8 | Coins | `status.rs:38` `soc.goods[player].coins` | ok |

#### focus card (`side/focus.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 9 | Title of a person | `focus.rs:44` `Known::title` | ok |
| 10 | Title of a stall with its keeper | `focus.rs:45` `short_label(keeper)` | ok (a stall keeper stands by it) |
| 11 | Title of a store with its keeper | `focus.rs:47` `keeper()` | F5 |
| 12 | Title of the board | `focus.rs:49` `world.name` | ok |
| 13 | Title of a beast | `focus.rs:50` `beasts::title` | ok (seen) |
| 14 | Title of a door ("The door of a home") | `focus.rs:51-52` place kind | ok |
| 15 | Title "The way out" | `focus.rs:53` | ok |
| 16 | The open list of offers as rows | `focus.rs:61` `g.offers(t)` labels | F3 |
| 17 | "You know them by name, <how> on day N" | `focus.rs:93` `Known::get(who).name` (`How::words`) | ok |
| 18 | "You have not learnt their name" | `focus.rs:96` | ok |
| 19 | "First seen on day N" | `focus.rs:98-99` `Acquaintance::face` | ok |
| 20 | "Seen at work as a <trade>, day N" | `focus.rs:101-102` `Acquaintance::trade` (set only when seen: `known.rs:207-221`) | ok |
| 21 | "Goods are sold here." | `focus.rs:66` constant | ok |
| 22 | Store hours | `focus.rs:69` `room::hours` | F5 (inferred part) |
| 23 | Counter kept / not kept | `focus.rs:72` `keeper()` | F5 |
| 24 | "A way in." | `focus.rs:75` constant | ok |
| 25 | Number of notices pinned | `focus.rs:77` `board.notes.len()` | ok (a public board; **inferred**) |
| 26 | "A wild animal. It may hurt you." | `focus.rs:80` constant | ok |
| 27 | "Back out to <town>." | `focus.rs:81` `world.name` | ok |
| 28 | Key labels T and E with a "+N" | `focus.rs:119-137` `offers()`, `word()` | ok |
| 29 | Portrait of a person: look | `focus.rs:160` `person(who).look` | ok (visible) |
| 30 | Portrait of a person: face | `focus.rs:161` `sim.tension(who).expression()` | ok when in the ring (feeds section 3) |
| 31 | The character's own card: health word | `focus.rs:142` | ok |
| 32 | "Nobody and nothing is within reach." | `focus.rs:143` | ok |
| 33 | Winter day of span and the bell's time | `focus.rs:146` `w.clock` | ok (told by the demo; **inferred**) |
| 34 | The character's portrait and face | `focus.rs:148` `player_tension.expression()` | ok (own body) |

#### book (`side/book.rs` `model`, words from `book.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 35 | Things: item name and count | `side/book.rs:51` `inventory()` | ok |
| 36 | Things: "(on)" for wielded or worn | `side/book.rs:50` `held.wielded`, `held.worn` | ok |
| 37 | People: a name known without a face | `book.rs:120` `person.name` when `a.name` and not `linked` | ok (a name the player holds) |
| 38 | People: where that name came from | `book.rs:121` `How::words` | ok |
| 39 | People: title of a person | `book.rs:127` `Known::title` | ok |
| 40 | People: "You met them on day N" | `book.rs:129` `a.face.day` | ok |
| 41 | People: "The name: <how>" | `book.rs:131` | ok |
| 42 | People: how they regard you | `book.rs:134` `regard_words` | F4 |
| 43 | People: "You know: <belief>" (up to two) | `book.rs:135-141` the player's own beliefs | ok |
| 44 | People: "... and N more in your journal" | `book.rs:143` | ok |
| 45 | Requests: the wish as a sentence | `request.rs:181` `phrase::plain` of the player's claim | ok |
| 46 | Requests: terms, with whom, reward, state | `request.rs:172-179` `Request::terms_of(player)` | ok (the player's own deal) |
| 47 | Requests: "Reward: N coins. Ask <author> to take it up." | `request.rs:189-190` `r.reward()`, `names.seen(r.author)` | ok (the reward is posted; **inferred**) |
| 48 | Requests: how it was learnt | `request.rs:191` `learnt_line` | ok |
| 49 | Journal: winter register entry with host name | `book.rs:86-91` `winter_name(host)` | F1 |
| 50 | Journal: a story heard | `book.rs:93-96` `life.tales.heard(player)` | ok |
| 51 | Journal: belief sentence | `book.rs:76` `phrase::plain` with `mind_names()` | ok |
| 52 | Journal: how learnt, day, how sure, "worn" | `book.rs:44-63` `learnt_line`, `sure` | ok |
| 53 | Self: health word | `book.rs:173-178` | ok |
| 54 | Self: coins | `book.rs:187` | ok |
| 55 | Self: nerves | `book.rs:188` `player_tension.anxiety` banded | ok (own body) |
| 56 | Self: temper | `book.rs:189` | ok |
| 57 | Self: "feel of others" | `book.rs:190` | ok |
| 58 | Self: six skills as poor/fair/good/keen | `book.rs:192-202` `sheet.skill` banded | ok |
| 59 | Which tab is open | `side/book.rs:36` | ok |

#### chat (`side/chat.rs`, record in `lines.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 60 | Thread title (a person) | `chat.rs:70-76` `speaker` -> `short_label` | ok |
| 61 | Thread title "Group" | `chat.rs:83` | ok |
| 62 | Line day and minute | `chat.rs:185-186` `Line::day`, `second` | ok |
| 63 | Line speaker | `chat.rs:187` `speaker(g, p)` | ok |
| 64 | Line text | `chat.rs:177-183` `Line::text` (the sentence made at `converse.rs:386-388`, `bubbles.rs:302`, `board.rs:117`, `game.rs:667,824`, `wild.rs:95`, `side/say.rs:354-392`) | F8 |
| 65 | "(too far to hear)" with no words | `chat.rs:179`; `bubbles.rs:287` pushes empty text | ok |
| 66 | "Read:" and "Saw:" prefixes | `chat.rs:180-181` | ok |
| 67 | Source mark (said, told, overheard, read, happened, hint) | `chat.rs:166-174` | ok |
| 68 | Link to a journal entry | `chat.rs:190`, `Entries::of` (the player's beliefs) | ok |
| 69 | Unread mark on a thread | `chat.rs:280-282` `State::seen` | ok |
| 70 | "Earlier days: N lines" | `chat.rs:196-206` `Lines::earlier` | ok |
| 71 | "xN" for repeats | `chat.rs:233-259` `runs` | ok |
| 72 | Composer idle text "T to talk" | `chat.rs:296` constant | ok |

#### composer (`side/composer.rs`) and the free line (`side/say.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 73 | "Exchange N of 6" | `composer.rs:138` `c.talk.exchanges()` | ok |
| 74 | The waiting sign | `composer.rs:140-142` `life.waiting().mood` through `wait::sign` | ok (visible behaviour, `wait.rs:118`); see F7 for the cause |
| 75 | "overheard by <people>" | `composer.rs:143-145` `c.overheard`, `mind_names().seen` | ok |
| 76 | Group members | `composer.rs:130-136` `names.seen` | ok |
| 77 | The question per stage | `composer.rs:102-123` | ok |
| 78 | "You have N coins" at the wares | `composer.rs:119` own coins | ok |
| 79 | Chips: groups, acts, tones | `converse.rs:459-463` constants | ok |
| 80 | Chips: topics (people, claims, "who do people heed?") | `converse.rs:471-508` `known_people` (named only), the player's beliefs | ok; the reply is F8 |
| 81 | Chips: requests the person answers for | `request.rs:30-38`, only those in the player's beliefs (`request.rs:19`) | ok |
| 82 | Chips: wares, prices, bids | `shop.rs:35-80` keeper's goods and prices, own purse | ok (what a keeper offers at the counter) |
| 83 | Chips: terms rows | `request.rs:41-52` | ok |
| 84 | "n/N" cursor count | `composer.rs:273-275` | ok |
| 85 | Help keys | `composer.rs:25,27` constants | ok |
| 86 | Free line text and the player's words | `side/say.rs:354` | ok (own words, living world only) |
| 87 | "X turns to look at you" | `side/say.rs:360-380` `Reach::Attentive`, `short_label` | ok (visible) |
| 88 | Replies heard | `side/say.rs:384-396` `heard` for the player only | ok |
| 89 | What lies on a table or shelf | `side/say.rs:435-470` `handle::visible` from where the player stands | ok |

#### hints (`hints.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 90 | The 13 card texts | `hints.rs:61-75` constants (13 values, counted as one row) | ok |
| 91 | When a card fires | `hints.rs:176-218` `firsts`: target, `Known`, the lines record, player's health, coins, items, beliefs, named count, the hour | ok |
| 92 | The key strip pairs | `hints.rs:272-328` `strip_pairs` from `focus` and the open window | ok |
| 93 | The prompt by the ring | `hints.rs:353-370` offers from `side/focus.rs:119` | ok; F3 does not reach it |
| 94 | Which side widget pulses | `hints.rs:244-249` | ok |

#### windows (`windows.rs`, `winter_view.rs`)

| # | Value | Source | Verdict |
|---|---|---|---|
| 95 | Board title with the town name | `windows.rs:173` `world.name` | ok |
| 96 | Board note text | `windows.rs:163` `board.notes[i].text` | ok (posted in public; the old screen did the same) |
| 97 | Board read mark | `windows.rs:351` `n.read` | ok |
| 98 | Board author, a portrait if the face is known | `windows.rs:340-343` `Known::get(a).face` | ok |
| 99 | Board author, a first name if the face is not known | `windows.rs:345-347` | F2 |
| 100 | Board tab labels and counts | `notices.rs:15-18` `tab_label` | ok |
| 101 | Board read hint | `notices.rs:60-67` | ok |
| 102 | Trade title with the keeper | `windows.rs:177` `face_label` | ok |
| 103 | Trade head: the player's line, the reply, "Overheard by ..." | `windows.rs:180-189` `c.said`, `c.line`, `c.overheard` | ok |
| 104 | Trade rows | same as 82 | ok |
| 105 | Register date, day of span | `winter_view.rs:178` clock | ok |
| 106 | Register goal with the host's name | `winter_view.rs:181-183` `winter_name` | F1 |
| 107 | Register pack (bread, coins, "Filing takes 5 min") | `winter_view.rs:185-186` | ok |
| 108 | Register story: who stops beside you | `winter_view.rs:190` `short_label` | ok |
| 109 | Register story: the reply | `winter_view.rs:193,201` `w.reply` | ok |
| 110 | Register story: "go N west and N south" | `winter_view.rs:195-199` | ok (the square's place is the demo's own; **inferred**) |
| 111 | Register story: the worker's case, with names | `winter_view.rs:203` `winter_name` of worker, witness | F1 |
| 112 | Register rows with names | `ending.rs:135-141` `winter_name` | F1 |
| 113 | Window key words | `windows.rs:66-75`, `winter_view.rs:164-171` | ok |

Values audited: **113 rows**, numbered 1 to 113 with no gap (counted by script). Row 90 holds the 13 card texts as one, so there are 125 separate strings. Rows with a flag: 11, 16, 22 (part), 23, 42, 49, 64, 99, 106, 111, 112.

#### the record (`lines.rs`)

The record holds seven fields per line: day, second, thread, source, speaker (an id), text, claim (`lines.rs:46-55`). It is in no hash and no rule reads it (`lines.rs:2-4`, **read**). The model never reads another person's mind. Every sentence enters through one of the calls listed under row 64. A sentence made from the world's state (a toast, a witnessed attack) is stored as the character was shown it.

## 2. Old against new

The old pictures are 640x480 screens; the new are 960x540 with the side. "New place" names where the thing is now.

| Old screen | What a player could read or do | New place | State |
|---|---|---|---|
| Street | Header: town, day, hour, health number | Status: town, day, hour, health bar and word, coins (`split-960x540/game-street.png`) | moved |
| Street | Corner portrait with the person's description | Focus card: portrait, title, what is known | moved |
| Street | Expression mark on the portrait (a note for "content") | Not in the side; the face is drawn, the small mark is not (**read**: `view::mark` has no caller in `side/`) | gone |
| Street | Footer "Z act, Tab your things" | Key strip at the foot of the world, and the prompt by the ring | moved |
| Street | Walk with arrows | W, A, S, D walk; arrows move the side's cursor (`focus.rs:3-5`) | changed |
| Things | Coins | Status and Self page | moved |
| Things | "In hand" and "Worn" lines | Only "(on)" after the item (`side/book.rs:51`) | partly gone |
| Things | List of items, Z to use | Things tab; Enter or a click uses the item (`side/book.rs:109-118`) | moved |
| Things | **Item description line** ("use it: health +5; worth about 2 coins") | **Gone.** The text was `things.rs` `does()`. It is deleted from the tree (`git show HEAD:crates/app-game/src/things.rs` has it; `item.effect()` is read now only in `wild.rs:103-104`). `split-960x540/game-book.png` shows rows with no description. **read** | **gone** |
| Things | Large portrait of the character | The "You" card, when nothing is in the ring (`side/focus.rs:141-155`) | moved, smaller |
| Things | Meters for anxiety, irritability, suspicion | Self page, three words (`book.rs:188-190`); no numbers | changed |
| Things | Health meter | Status bar | moved |
| Things | Skill numbers (read 47 ...) | Self page, poor/fair/good/keen; numbers gone | changed |
| Self | Own state in words | Self tab, same words | moved |
| Requests | Requests taken up and heard | Requests tab; empty says "Nothing yet." | moved |
| Journal | Beliefs with their sources | Journal tab; empty says "Nothing yet." | moved |
| People | People met, with what is known | People tab; the page counter "1/2" is not in the picture (**inferred**: scroll replaces it) | moved |
| Board | Four section tabs with counts | Board window, same tabs and counts | moved |
| Board | Notes, read mark, Z to read | Window rows, E to read; also a line in the Board thread | moved |
| Board | Notes with no author column | New author column (face or first name, see F2) | added |
| Shop | Keeper's large portrait and name | Trade window title "Trade with <name>"; no portrait; the card shows the store | partly gone |
| Shop | "a stranger to them" (what the keeper thinks of you) | Not shown | gone, and rightly (it was another mind) |
| Shop | "exchange 1 of 6" | Only in a talk's composer, not in the trade window (**inferred** from `windows.rs:176-193`) | gone for trade |
| Shop | Keeper's greeting, wares, prices, "1/8" count | Window head, rows; the count is not drawn (**inferred**) | moved; count gone |
| Shop | Small "you" badge with your face | Not shown in the window | gone |
| Talk | Person's large portrait and name | Focus card | moved |
| Talk | "a stranger to them" / "knows you" | Replaced by the waiting sign "They are listening." | changed |
| Talk | "exchange N of 6", "Overheard by ..." | Composer's note line | moved |
| Talk | Reply box | Chat thread of that person | moved |
| Talk | Verbs Ask, Tell, Regard, Press; topics; tones | Composer chips (plus Leave) | moved |
| Talk | "1/5" count, help line | Composer count and help | moved |
| Talk | Leave with X | Esc, or the Leave chip | moved |
| Winter register | Banner with the bowl picture | Window title "One More Bowl" only; the bowl drawing is not in the new window (**read**: `split-960x540/game-winter-register.png`) | gone |
| Winter register | Goal, pack, story, nine rows, keys | Register window, same words | moved |
| Winter pack | "Open your pack and journal" | Opens the Things tab in the side | moved |
| Winter scenes | Public bench, first light, The End (still life and text) | Same, drawn inside the world's part | moved |
| Ring offers | List of offers by the ring | Same list over the world, with its keys | moved |
| Group talk | Not in the old pictures (README of the baseline says it was not reached) | Composer and Group thread | not compared |

**The old things page's item descriptions are gone.** Open gap, also named in [ui-implementation.md](ui-implementation.md) (CLEAN row). **read**.

Also gone and not asked for: the old one-line help at the foot of each full screen ("Left/Right section, Up/Down choose"). The key strip replaces it for what works now (`hints.rs:272-328`).

## 3. The owner's five-minute playtest

Start the game the usual way, without `--windowed` and without `--living`. Do not press F2 (it shows hidden numbers).

1. **Full screen.** The game fills the monitor with the world on the left (six tenths) and the side on the right (four tenths); text is sharp, no stretched pixels. (**inferred** from `screen.rs` and the FRAME row.)
2. **F11.** It leaves full screen for a window, and F11 again returns. The 60 to 40 split holds both times.
3. **Walk.** Hold W, A, S, D and the player moves. Press an arrow: the player does not move; the Things list in the side gets a red cursor.
4. **E and T.** Stand by a person. A ring and a prompt "T Talk" appear; the card names them by their look ("You have not learnt their name"). T opens a talk; E opens a list of offers when something other than a person is in the ring.
5. **The talk.** The composer fills the foot of the side; arrows choose, E says, the reply lands in a thread named after the person. Tab moves between composer and chat; Esc steps back.
6. **A silent wait.** After the greeting say nothing for up to a minute. The line above the question changes to "They glance away.", then "They turn to go.", then a line "X has waited long enough and walks away." and the talk closes. The town keeps moving, slowly.
7. **Book pages.** Press C, I, P, R and J in turn (walking, no talk open). Each opens its tab: Self, Things, People, Requests, Journal. Enter on a thing uses it. Look for the item description: it is not there.
8. **Tab.** From the world, Tab goes to the book, again to the chat, again back to the world. The strip at the foot changes with it.
9. **Board.** Walk to the board, press E. A window opens with four tabs. Arrows choose, E reads, Esc closes. Check the author column: a first name by a note, for someone you have not met, is leak F2.
10. **A trade.** At a stall or store open the list with E and choose Trade. The window lists wares with prices; choose one. Coins in the status drop and a card says "You bought something"; the item is in Things (I).
11. **H.** The strip at the foot, the prompt by the ring and the cards all vanish; H again brings them back.
12. **Names.** Throughout, a person you have not greeted must be called by their look in the card, the chat and the People tab; if a full name shows early, note where (F1 to F8).

## 4. Not checked

- Nothing was built or run. Pictures are the baseline files only; none was taken by this audit.
- The 640x480 pictures (`split-640x480/`) were not looked at.
- A group talk was not compared: the old baseline has no picture of one.
- `pane` widget internals (what a widget draws from a model) were not read; only the models and the code that builds them.
- Whether names in spoken lines are always learnt (F8) and whether a newcomer knows the town's name were not decided.
- The text of `view.rs` ring prompts and `hover.rs` labels was not audited; they are not in the packet's file list.
- Line numbers drift with the uncommitted tree; the function names are the stable pointer.
