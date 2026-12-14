# Stage 6: meaning as frames, people who process, and repairs

**Status: in work since 2026-12-14.** It follows the owner's review of the playable demo and the reading of the owner's earlier language prototype. Decisions 35 to 37 in [FOUNDATION.md](FOUNDATION.md) record the direction.

**The finding behind this stage.** The world computes a great deal that the player cannot see, and the people in it can think and speak about only four fixed kinds of claim. So the town feels random and the talk feels like a menu. The cure is in this order: a real representation of meaning, people who process what reaches them, and then showing it to the player.

The rules for packets in [demo-stage1.md](demo-stage1.md) apply. No cost figures anywhere (decision 34).

## The waves

```
  A  at the same time, four small workers
     A1 lingua      the frame of meaning, as a library on its own
     A2 ground      walls, doors, fences, the grey palette, checks on generated towns
     A3 play        doors that do not swallow the player, running, giving, plain words, wrapped text
     A4 window      the mouse and the full screen in the platform adapter
  |
  B  one worker: every claim in the game becomes a frame (memory, operations, sentences, chronicle)
  |
  C  one worker: the loop of a person (perceive, remember, weigh, intend, act), with the test
     scenario: attacked outside the town, fled, told, spread, avoided, posted
  |
  D  what the player sees: talk between townspeople in bubbles that clear as one comes near,
     a journal of what the player knows and from whom, names only once learnt, a board with
     sections and requests one must take up with their author, the mouse wired to all of it
  |
  E  later, after the owner decides: native resolution and the layered generator of all art
```

## Packet A1, the frame: new `crates/lingua`

A library that knows nothing of the game's screens or its simulation. It depends on `kernel` only. It holds what is meant; who believes it, from whom and how firmly stays in memory (`know`).

```rust
/// A participant, at some level of detail.
pub enum Ref { Unknown, Someone, Kind(u8), Person(PersonId), Beast(u8), Town }
/// A place, at some level of detail. `Wild(n)` is a compass direction from the square, 0 to 7.
pub enum Where { Unknown, Outside, InTown, Wild(u8), Near(PlaceId), At(PlaceId) }
/// A time, at some level of detail.
pub enum When { Unknown, LongAgo, Lately, About(u32), Day(u32) }
/// What is given, taken, needed, felt.
pub enum Thing { None, Item(u8), Coins(u16), Fields, Stores, Help, Work, Feeling(u8) }
/// The closed set of concepts.
pub enum Verb { Attack, Flee, Kill, Hunt, Steal, Give, Rescue, Insult, Lie, BreakPromise, Trespass,
                Quarrel, Fright, Ruin, Feel, Owe, Need, Offer, Seek, Dwell }
pub enum Role { Agent, Patient, Thing, Place, Time }
/// How the frame is held: as so, as not so, as perhaps so, as wished by someone, or as a question.
pub enum Mode { Fact, Not, Maybe, Wants(Ref), Asks(Role), AsksIf }
pub struct Frame { pub verb: Verb, pub agent: Ref, pub patient: Ref, pub thing: Thing,
                   pub place: Where, pub time: When, pub mode: Mode }
```

All of these are `Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug`. The codes in `Kind`, `Beast`, `Item` and `Feeling` are the game's own; the library names them through a trait.

- **Building:** `Frame::new(verb)` and chained setters (`.agent(r)`, `.patient(r)`, `.thing(t)`, `.at(w)`, `.on(t)`, `.mode(m)`).
- **Each verb has a signature:** which roles it takes and which it needs (`Verb::takes(role)`, `Verb::needs(role)`), and `Frame::valid()`.
- **Less detail:** `blur(role, kind_of, today) -> Frame` lowers one role by one step: a person to their kind, to someone, to unknown; a place to near it, to in town or outside, to unknown; a day to about then, to lately, to long ago, to unknown. `specificity() -> u8` counts what is still known. This one mechanism serves half-heard talk, fading memory and news worn down as it is passed on.
- **Comparing:** `covers(&other)` (this frame says the same with equal or less detail), `merge(&other) -> Option<Frame>` (two compatible fragments give one fuller frame, each role taking the more exact of the two), `contradicts(&other)` (the same thing held as so and as not so, or two frames that cannot both be so, such as two different killers of one victim).
- **Said is not so:** `asserts() -> bool` is true for `Fact` and `Not` only. A wish, a guess and a question assert nothing.
- **Spelling, the context language of the project:** one line, roles that are unknown left out.
  `attack(agent:beast0 patient:P12 place:near(p4) time:d61)`, `not(...)`, `maybe(...)`, `wants(P12 kill(agent:someone patient:beast0))`, `ask(agent attack(patient:P12))`, `askif(...)`.
  `spell()` writes ids; `parse(&str) -> Option<Frame>` reads them back exactly; `spell_named(&dyn Names)` writes short names for people to read.
- **Tests:** every verb spells and parses back; blurring never raises specificity and reaches the bottom in a bounded number of steps; a frame covers each of its blurrings; merging two blurrings of one frame gives a frame the original covers or equals; merge refuses frames that contradict; the examples above.

## Packet A2, the ground: `crates/genesis`, `crates/present`, `crates/world/src/lib.rs`, and tile drawing in `crates/app-game/src/view.rs`

- **Fences join.** A fence tile is drawn from its four neighbours: runs across, runs up and down, the four corners, ends, T-joins, a crossing. Fields are fenced all the way round with a gate where the path enters.
- **No way into a wall.** Over seeds 1 to 30 and sizes 40 to 64: walking from the square never reaches a tile inside a building's outline other than its door tile; every door can be reached; nothing walkable is cut off.
- **The grey palette reads.** In every palette water, grass, path and field differ in brightness and in pattern, not in hue alone. A test compares the brightness of each pair.
- Screenshots of a fenced field, a street of houses and the grey palette, looked at.

## Packet A3, play: `crates/app-game` (not the tile drawing in `view.rs`)

- **Doors.** Walking into the door of an open public place enters it. Walking into any other door stops the player in front of it, and Z offers what can be done there. The player is never drawn inside a wall.
- **Speed.** Shift runs. In `--dev`, the fast mode also speeds the player.
- **Giving has a taker.** Meat goes to the common stores at the store only, or to a person. A door is not a taker.
- **Plain words on screen.** No "standing" and no "office" in what the player reads: say who people listen to and who holds which post.
- **Text wraps** in every box and bubble, by words, and nothing is cut with dots.
- Tests for each, and screenshots looked at.

## Packet A4, the window: `crates/platform`, `crates/platform-win32`

- **The mouse:** its position in frame coordinates (after scaling and bars), the left and right buttons as pressed, held and released, and the wheel.
- **The full screen:** F11 or a call switches between the window and a borderless full screen, with the frame scaled by a whole number and centred, bars around it.
- The game is not changed in this packet beyond what is needed to compile; wave D wires the mouse in. The window script still passes.

## Wave A is done (2026-12-14)

See the entry in `LOG.md`. Wave B and a side packet run next, at the same time.

## Packet B, every claim becomes a frame: `crates/world`, `crates/know`, `crates/overmind`, `crates/phrase`, `crates/chronicle`, `crates/app-game`, `crates/app-headless`

- `world::Claim` goes; `lingua::Frame` takes its place in beliefs, deeds, operations, topics, the board, the journal and the chronicle's index. Deeds and incidents map to verbs.
- **Memory uses the frame's own tools:** a person who holds an exact frame also holds its blurrings; two compatible fragments merge into one fuller belief; contradiction comes from the frame, with the game's extra rules beside it.
- **Knowing less happens in play:** a bystander at the edge of earshot learns a blurred frame; news passed on may lose a role, more often from a dull teller; a memory blurs before it is dropped.
- **The sentence builder says any frame,** in every mode and at every level of detail: "Someone was attacked outside the town, not long ago."
- The existing tests pass, changed only where they name the old type. The same keys give the same chronicle twice.

## Packet L, life on screen: `crates/present`, drawing in `crates/app-game/src/view.rs` and `beasts.rs`

- People breathe and blink when they stand, and step when they walk. Beasts move too.
- The signs over heads pop in, pulse gently and fade out.
- The hour of the game colours the world: dawn, day, dusk and night, changing by steps, with lit windows at night. The palette key stays for `--dev`.
- Drawing only: the state of the game and its hash do not change.

## Waves B and L are done (2026-12-14)

See the entry in `LOG.md`. Wave C and a first part of wave D run next, at the same time.

## Packet C, a person processes: new `crates/town`, `crates/overmind`, `crates/know`, `crates/sim`, and the joins in `crates/app-game` and `crates/app-headless`

- **The town's social life leaves the game binary.** Talk between townspeople, the passing on of news and the writing of the board are produced in `crates/app-game` today, so a run without a window has none of it. They move into a core crate, `crates/town`, that both binaries drive and that reports what it did for the chronicle.
- **Drives.** Each person has five: safety, food, belonging, regard, curiosity. Their pressure comes from the person's state and the town's; their weights come from temperament through the seed. The weights, with a bias per intent, are the person's own small vector.
- **Weighing.** Every frame a person newly learns, and every blurring or merge of one, is weighed against the drives: a threat near oneself, one's kin or one's work presses on safety; a want one could fill presses on food or regard; a slight to a friend on belonging.
- **Intents,** a closed set: tell someone, warn one's own, avoid a place, go and ask, post a notice, ask for help, offer work or goods, do nothing. The choice is a score of pressure, weight and fit, with a seeded draw. An intent is written in one line and is a chronicle line of its own kind, caused by what was learnt. Rules compute it now; the same door takes a network later.
- **Carrying out.** An intent changes what the person does: where they go, whom they seek, what they say, what they post. A place avoided is a place not worked.
- **Beasts can attack people** who are near the wild, so the town has something to react to without the player.
- **What concerns oneself wears slowly:** frames about oneself or one's kin, and what one saw, keep their detail far longer.
- **The test of the stage,** without a window and without the player: a person is attacked outside the town and gets away; they remember where; back in town they tell their own first; the news spreads and wears; some people avoid the place; a warning is posted; someone posts a request with a reward. Every link is found in the chronicle by its causes.

### Packet C as built (2026-12-14)

- `crates/town` holds `Life` (each person's vector, plans and posted entries, the days for the board), driven through `Ctx { sim, soc, board }` by `happening`, `tick` (every 5 minutes) and `morning`. It returns `Report`s, each with a mark and up to two `Cause`s; the journal (`app-game/src/scribe.rs`, shared with the headless runner) turns them into chronicle lines. The intent's choice is behind the trait `Will`; `Rules` is the hand-written one.
- Intents: `tell`, `warn kin`, `avoid pN until:dN`, `ask`, `post`, `request wants(...) reward:N`, `offer`, `nothing`, written as the new chronicle kind `INTEND` (18 kinds).
- `sim` has errands to a person or place, places avoided until a day (a farm hand who avoids their farm costs the stores a point a day, `why:unworked`), and the boar's prowl: a person outdoors within 3 steps of the wild, between 7 and 19, at most once a day, is attacked and gets away or is hurt.
- Decisions where the packet was silent: kin are the household plus the two best-liked; a person keeps fresh news for their kin while they mean to warn them; hearsay wears in telling as if the teller had two points of Wits less per hand it passed through; a request is made for a beast that threatens oneself, one's kin or one's work, the reward a third of one's coins, at most 15; the ruin of fields is not a reason to avoid a place or post a warning (the board writes it already).
- The stage test (`app-headless/src/stage.rs`) runs seeds 1 to 8 for ten days; six show the whole chain (in two no one got away with kin left to tell), five are required.

## Packet D1, what the player knows: `crates/app-game` (the player's book, names, the mouse)

- **Names are learnt.** A person is "a stranger", or what can be seen of them (their work, when seen at it), until the player learns the name: by greeting them, by being told who someone is, or from the board. A name heard without a face is known as a name only.
- **The player's book** replaces the inventory screen, on Tab, with five sections: things, self, requests, journal, people. The journal lists what the player learnt, from whom, when and how sure, worn as memory wears; people lists who is known and what is known of each. It shows the player's knowledge, never the state of the world.
- **The mouse:** click a person or a thing to walk up and act; click a row of a menu to choose it; right click goes back; the wheel scrolls lists. Keys keep working.
- **A portrait in the corner** when the player stands by someone or strikes a beast.

## Wave C and packet D1 are done (2026-12-14)

See the entry in `LOG.md`. Three packets run next, at the same time.

## Packet D2, the board as the town's exchange, and requests one can take up: `crates/town`, `crates/overmind`, `crates/app-game` (board, talk)

- **One wish, many backers.** A person who wishes what is already posted adds their coins to that request and is listed as backing it.
- **Sections:** news and warnings; work; requests; goods wanted and offered. Each entry has its author, its day and the event it follows from. The board holds as many as the town posts, and old ones come down when their cause is gone.
- **Taking up a request** is a talk with its author: the terms are agreed (the reward can be bargained), it shows in the player's book, and the author remembers. Doing the thing, and being known to have done it, ends it; the reward is paid by the backers; claiming it falsely is a lie like any other. Townspeople can take up requests too.
- **The book's requests section** shows what was read, what was taken up, with whom and on what terms.

## Packet D3, hearing the town: `crates/app-game` (view, bubbles, overhearing)

- **Talk between townspeople is seen.** Far away, a grey bubble with moving dots; nearer, some of the words; close, the sentence. How near is near enough depends on the player's senses and on the kind of talk.
- **What the player overhears enters the journal** as the frame they caught, worn by distance like anyone's.
- **What is said is written to the chronicle** as words too.
- **The pointer shows what it is over,** and two unnamed people can be told apart ("a tall stranger in red").

## Packet E0, a study of the art: new `crates/art`, not used by the game yet

- **Native sizes compared:** the same small scene (two people, a house, a tree, a fenced field, water, a portrait) drawn at four native sizes, each shown at the whole-number scale that fills a common screen, as pictures for the owner to choose from.
- **A layered generator** as a first form: a tree of kinds (ground, plants, buildings, people, beasts, things, effects), each part drawn from a seed in layers with colour variants; a person's portrait and their figure in the world come from the same description, and what they wear and carry shows on both.
- A written note of what each size costs and gives.

## After these



- **B** replaces `world::Claim` with `lingua::Frame` everywhere it is used (242 places today), keeping behaviour: the existing tests pass, and the sentences read at least as well. Then the sentence builder says blurred frames ("someone was attacked outside the town").
- **C** gives each person drives (safety, food, belonging, standing, curiosity), a weighing of each new frame against them, and a closed set of intents (tell someone, avoid a place, go and ask, post a notice, ask for help, trade, nothing). Rules first, behind the same `Policy` door; one shared weighing function for the town and a small vector per person that experience changes come after, trained on the chronicle.
- **D** and **E** as in the graph above.
