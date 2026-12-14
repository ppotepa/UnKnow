# Log

What was done in this project, newest first.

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
