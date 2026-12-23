# Handoff: what is left to do

**Since the evening of 2026-12-23 the open work stands in the issues of the GitHub repository, as epics with sub-issues; they win over the lists below.** This file stays as the source of the exact lines and tests in its appendices. Parts 1.3, 1.6 and "Where the work is" describe the morning of that day.

State of 2026-12-23. Two parts: **Part 1, Lingua** (reading and speaking English) and **Part 2, the game world** (everything else: town, trade, work, graphics, combat, interface, minds). The appendices hold the exact lines and tests.

How sure each statement is: *measured* means a run gave the number; *read* means it comes from the code or a document and was not run; *written, not run* means the code exists and nobody has seen it work. The documents in `docs/` lag behind the code in places, so check the code before starting an item.

## 0. Start here

### Where the work is

| Thing | State |
|---|---|
| Repository | `E:\Git\unknow`, renamed on 2026-12-23 from `uknown-lingua`; older notes use the old path. Branch `main` |
| Code state | last code commit `b68d5e74`. **Not compiled or tested since `3b444619`**; several merges and a port of the music came after it |
| GitHub | safety copy of `main` pushed on 2026-12-23 to `backup/main-2026-12-23`. Work goes on in `main`; its own push is ordered for the end, after the tests |
| Old clone | `D:\Git\uknown` holds nothing that is not here. Do not work there |
| Worktrees | 5 folders `E:\Git\uknown-lingua-*`: `faults` and `fault-{words,sentences,memory,answers}`, for the current work, none with a commit that `main` lacks. The 20 old ones were removed on 2026-12-23; their branches stay |
| Left out on purpose | `cleanup/docs` (dropped by the owner), `evidence` (records), `wip/OT-*`, `wip/4S7-explore`, `wip/5L6-roles-test`, `wip/5L7-leftover` |
| Build output | outside the repository, on E: or F:. F: has about 35 GB free: stop building there below 30 |

### Rules that bind this work

1. All code first, then **one** round of compiling, tests and benchmark (the owner's order for the constructions plan).
2. Heavy commands only through `scripts/slot.ps1`. Only the coordinator runs the full town tests.
3. **Write no new reader of English.** The readers were replaced in several waves and the old ones never removed; that is the double work to end.
4. Repair the cause, not the line. A sentence written into the code does not count.
5. An honest "I don't know." beats a wrong answer. Do not invent knowledge the world lacks.
6. Goldens and pins are re-recorded once, by the coordinator, after every difference is explained.
7. No file over 600 lines. No outside crates. Simulation deterministic: no floats, clock or threads in the core.
8. At the end everything goes to `main` and is pushed. No force push. Delete no worktree, branch or build folder without asking.

### Order

```mermaid
flowchart LR
  L1[1.1 open code changes] --> L4[1.4 older readers removed]
  L2[1.2 flagged replies] --> L4
  L3[1.3 failing tests] --> L4
  L4 --> T[1.6 the one round: build, tests, talks]
  T --> P[push main]
  T --> W1[2.1 see the game run]
  W1 --> W2[2.2 trade and work]
  W1 --> W3[2.3 graphics]
  W1 --> W4[2.4 combat and beasts]
  W2 --> W5[2.5 living economy]
  W2 --> W6[2.6 interface]
  W5 --> W8[2.8 minds and towns]
```

Lingua comes first: nothing of the game can be judged until the code compiles again.

---

# Part 1. Lingua

**Aim.** All English as constructions with exchangeable parts, one description for reading and speaking. Example: `[what a | it is a]? QUALITY THING [today]?` means "THING has QUALITY", so every known word that fits works at once.

**Progress: 55 % of the plan, 45 % left.** Only finished and checked work counts.

| Part of the plan | Weight | Done |
|---|---|---|
| Stage 0, first round of repairs | 5 | 100 % |
| Engine: shared parts, parts with meaning, checks, swap test | 25 | 60 % |
| Families: words | 12 | 50 % |
| Families: sentences | 12 | 50 % |
| Families: memory | 12 | 60 % |
| Families: answers | 12 | 50 % |
| Review and merge of the four lanes | 4 | 100 % |
| The one round of build, tests and talks | 10 | 40 % |
| Older readers removed | 5 | 30 % |
| Expectations, documents, report | 3 | 10 % |

### How a line is read today

`read_older` in `crates/lingua/src/english/read/reading.rs`: names → recall → peel → reference → lead → shape → `first::constructions` → older readers. Rows are in `languages/en/constructions/*.ron`, shared parts in `languages/en/parts/*.ron`. Of 1,893 different talk lines (*measured* before the last merges):

| Read by | Lines |
|---|---|
| constructions, in some order | 1,716 |
| only an older reader | 119 (appendix A) |
| nothing | 58 (appendix B) |

## 1.1 Open code changes

### A. Engine and joins (coordinator's files)

| # | What | Where |
|---|---|---|
| A1 | Written, not run: a person settled for a pronoun also goes into the message | `english/read/bound.rs` |
| A2 | "How about 2 coins?" is a counter offer: a form `Counter` and one move | `town/src/speech/interpret.rs`, `binding` |
| A3 | Written, not run: "I can bring wood tomorrow." is a promise | `english/graph/meaning.rs` |
| A4 | "Is there a doctor here?" must not answer "I don't know healer."; "Is there any porridge?"; the test `rules_and_no_minds_keep_the_eight_lines` | town answers |
| A5 | An overheard line with gaps ("Vamon gave ... ... yesterday.") must be refused, not read | reader |
| A6 | "Would you buy it?" after a sale; "What news is there?"; the test of facts told in a row | `english/port/back.rs`, `read/joined.rs`, `topics.rs` |
| A7 | "What about that?", "What can I do there?", "Would you like to buy this?", "Could I have a drink?", "Fancy a drink?", "I am confused.", "im hungry lol", "Can you tell me a secret?" | rows and bindings |
| A8 | Needless "Which one?": when the talk has one thing, job or place in focus, "it", "that" and "there" mean it ("Is it far?", "Can you do it cheaper?", "Do you like it?", "That is wrong.") | reference and focus |
| A9 | A **count reader**: a bare number ("Two.", "Five bags.", "What about three?") binds to the thing on offer. Asked for by two lanes | reader, `Lot` |
| A10 | A fixed value for the place of the talk ("here"), for "Have I been here before?" | graph |

### B. Sentences

- "How are you?" as Be with a state, the same in every spelling ("how are you??", "how r u").
- "Wait." and "Stay." kept apart.
- Self-correction: "Two, sorry, three loaves."
- "Deal, but for four coins."; "I have nowhere to go."; "If I bought flour, ..."; "What if I sold you flour?"
- "I just arrived." must fit the readers in `answers/news.rs`, `player_facts.rs` and `reply/told.rs`.
- Helpers such as "Is it late?" read alike alone and inside a question.
- A mistyped word is respelled before the line is given up ("I am lokking for work.").

### C. Memory: what the player said of themself

- Asked back rightly: "Where am I from?" (today: "I don't know your house."), "What do I do?", "What is my name?" after a surname.
- Family and life: "Do you have any brothers or sisters?", "When were you born?", "Have you ever been in love?"
- "Say that again." and "Repeat that." repeat the **whole** last line.
- "hey, i'm kael, whats up"; "I am well, thank you."; "I need work." kept as a need.
- Recall with "just" and "a moment ago".

### D. Words

- 319 rows have no declared other direction (reading and speaking). Goal: both, unless marked input-only with a reason.
- 60 rows whose wording is "said by" another row: check that each is needed.
- Wrong English the engine itself can say, for example "How much is apples?".
- Missing nouns with a concept: city, village, hill, miller, soldier, hunter, wife, husband, son, daughter, reason, number, horse, colour, business.
- Missing others: alone, tall, forever, raining, born, learn, guide, month, bored, confused.
- 15 concepts of an old branch that `main` lacks: Lead, Drink, Walk, Sit, Show, Agree, Prefer, Rely, Repeat, Keep, Spare, Bother, Appreciate, Interrupt, Afford.
- Five words dropped from a shelved change and absent from the list `ASKED` in `english/adapt.rs`: Well, Mill, Lamp, Knife, Spear. Test "Where is the mill?" and "Do you have a knife?" before adding them.
- A new **concept** still needs Rust (`Concept`); a new word for an old concept needs only data.

### E. Answers

- Insults and moods: "You are a fool.", "Idiot.", "Shut up.", "I am bored.", "You seem upset."
- About the game and the world outside it: "Are you a robot?", "Are you real?", "Is this a game?", "What is the internet?". A resident does not know these things and should say so in character.
- "Do you speak my language?", "Can you guide me?", "Wish me luck." (today silence).
- Paying: "How would you like to be paid?", "Can I pay with eggs?", "Give it to me on credit."

### F. Limits on file size

Over 600 lines, to be split: `chart-1.ron` 669, `turns-b-1.ron` 642, `requests-1.ron` 639, `turns-a-1.ron` 638, `chart-0.ron` 629, `turns-b-2.ron` 617 (all in `languages/en/constructions/`), `crates/lingua/src/english/speech.rs` 609.

## 1.2 Replies marked as wrong

*Measured* in round 13: 178 of 3,252 turns, in 111 talks (appendix C). A mark can itself be wrong: many are "nonsense" lines where asking back is right, and there the expectation is to be changed, not the engine.

| Group | Repair |
|---|---|
| Needless "Which one?" | A8 |
| "Sorry, what do you mean?" to a plain line | missing row or word: B, D, E |
| Player's own facts asked back | C |
| Silence ("Hello?", "Here you go.", "Forget it.", "Two, sorry, three loaves.") | each needs an answerer or a stated reason |
| Nonsense ("Asdf qwerty.", "lol", "???") | accept asking back as right |

## 1.3 Tests that fail

*Measured*, before the last merges: 52 language tests failed, 44 of them new against the known list; 45 town tests failed, 18 new. After merge `3b444619` a filtered town run gave 277 passed and 21 failed, 15 new. Names in appendix D. The 62 failures known from before are in `E:\uknown-lingua-evidence\faults-2026-12-22\base-reds.tsv`.

For each: decide whether the **test** holds an old wording or the **engine** is wrong. Say which in the commit.

## 1.4 Remove the older readers

This is what ends the repeated work. In this order, one reader to a commit:

1. Give rows to the 119 lines of appendix A. The small readers first: `about` (1 line), `recall` (2), `worldread` (3), `peel` (5), `reference` (6), `respelled` (8), then `plain` (94).
2. After each reader reaches zero lines, switch it off, compare all talk lines, then delete its code.
3. Join the 65 examples that stand in two rows, mostly `answers-1c` with `turns-b-2` (15) and `answers-1` with `turns-a-2` (5).
4. Look at the 112 groups of rows with the same meaning (315 rows beyond the first of each). Most are different wordings and stay; true copies go.
5. A reader that cannot go without loss stays, with its reason in the report.

Then the old writer: packets 6L5, 6L7, 6L8 and 6L9 of `docs/packets.tsv` (the old realizer still words what the composer lacks).

## 1.5 Speaking

- Every family in both directions; the shapes in `constructions/simple*.rs` and `joined*.rs` move to rows, and `constructions/spoken.rs` becomes the main author.
- Every changed wording of a reply goes on a list for the owner. None changes silently.

## 1.6 The one round at the end

1. `cargo check` of the workspace, all targets. Expect type errors: much was merged unseen.
2. Tests side by side in two slots: `lingua`, `lingua-compiler`, `town`, `app-headless` (the last takes about 40 minutes), then the rest of the workspace. Compare with the known 62.
3. All 1,028 talks with `scripts/check-talk.py --suite all`; list better and worse.
4. The coordinator's hidden paraphrases. **They stay out of the repository and workers do not see them.**
5. The swap test (`lingua en test --swap`) and the speak check (`--speak-check`).
6. Reading time before and after: at most 10 % slower.
7. `lingua-bench --check` (9 checks failed on the base) and `gate.ps1 -Full`.
8. The held-out set, **once**.
9. A short talk in the game itself.

Tools: `F:\Build\uknown-lingua\lingua-check\` (`chk.sh`, `next2.sh`, `talks4.sh`, `reds.py`, `fails.py`, `who.sh`, `progress.py`).

## 1.7 Close

- Expectations into `docs/dialogs/all.txt`; loosened ones counted apart (26 of the first drop in marked replies came only from loosening).
- `docs/lingua.md` 22.24; decision 381 in `docs/FOUNDATION.md`; `LOG.md`.
- Goldens once, each difference explained.
- Delete the temporary `crates/lingua/examples/tmpcontent.rs` in the `faults` worktree.
- Report to the owner in Polish: numbers before and after, what was not repaired and why, changed wordings.
- Push `main`.

## 1.8 Lingua after this plan

| Packet | What |
|---|---|
| 6L1, 6L2 | B2 and C1 constructions in both directions: mixed conditionals, deduction, reported speech, inversion, clefts, ellipsis |
| 6L3, 6L4 | A language profile for each person: vocabulary, accuracy, wordiness, and errors that fit the level |
| 4S11, 7L1, 7L2, 7L3 | Measures: the corpus in the game, the reserved set, 60 exchanges graded by the owner, ten long plays |
| 7L7 | Optional: a misspelt word is read and the reply shows the right one (partly built as respelling) |
| 8L3 | A small model as the reader's helper; it never decides |
| 8L4 to 8L6 | Optional: a second language, a text format for language modules, an invented language |

---

# Part 2. The game world

**Aim.** A living town that can be watched and played. Residents need, work, trade, remember and compete without the player; the player can do every social act by mouse or by typed English over the same state.

**Where it stands.** Most of the machinery exists. Much of it was written without being run or looked at, so the first task is to look.

## 2.1 First: see the game run

| # | Task | Done when |
|---|---|---|
| W1 | Build `app-game` after Part 1 and start it | it starts, one day passes |
| W2 | Pictures with the skill `ui-shot`: village at noon, forest edge, street at night, dusk, rain, snow, inside the tavern | each looked at against the `ui-review` list |
| W3 | Re-record picture and world goldens once, after the pictures are judged | differences listed |
| W4 | Frame time in a window at 960x540 and 1920x1080 | 95th percentile within 33 ms (decision 347) |
| W5 | Hear the music: default volume went from 255 to 101 and steps from 120 to 60 in the port. Its tests may disagree with the newer day theme | the owner's ear, skill `music-listen` |
| W6 | The owner's check at the keyboard, `docs/gameplay.md` section 8 (full screen, mouse, zoom) | filled in; no record of a run was found |

**Repairs from the owner's playtest: written, to be confirmed in play.** Found in the code: the story of a payment and "+20"; preview and actions on the board; giving a request back; the followed place and the way to it on the map; minimap; a pause between blows (36 frames) and marks of a hit; Talk first in the menu; a reply held with dots; colours by price in the trade window; descriptions of items; several requests on the first day; the leader on by default.
Not confirmed: that two squirrels no longer share a tile, that bubbles avoid people and windows, that toasts show beside the window that caused them.

## 2.2 Trade and work

From the owner's review G01 to G25. Compiled and partly green on 2026-12-21: G01 to G10, G18, G21.

**Gaps in what is built**
- A discount for a lot can be refused by the town's rules (`overmind/src/rules.rs`).
- A resident who takes an offer does not carry out the delivery.
- Menu rows Directions and Known are not wired; marks under Alt need an Alt key in `platform::Key`.
- "trade a knife for the coat" needs the concept of a swap.
- No pictures were taken of the trade window, the board or the menu.

**Not built, or built only in part**

| Item | What is wanted | What exists |
|---|---|---|
| G11 Inspect things | look at any item: use, numbers, worth, who made it | descriptions in the trade window |
| G12 Player's journal | jobs, promises both ways, debts, rumours with their source, things to verify | a journal page, transaction records |
| G13 Book of residents | card of a known person: where found, hours, last meeting, what is owed, what you know and from whom; trust in words, never as a number | focus card with portrait |
| G14 Finding known places | mark a place, last known whereabouts of a person, being led there | followed place and route on the map |
| G15 Services by trade | smith repairs and makes, healer heals, innkeeper gives a bed, carpenter builds, guard hears reports | trades and recipes in files |
| G16 Orders to make | "Can you make me a spear?" becomes a real order with material and a date | recipes in the ledger, no order |
| G17 Reservations and deposits | keep a thing, pay part, collect, cancel, refund | stock reserved by the keeper only |
| G19 Residents compete for work | an ignored notice is done by someone else, who is asked first next time | one shared work item with a status |
| G20 Living economy | 2.5 | |
| G22 Marks over people | work, trade, needs help, on hover or a held key; never always on | hint ring |
| G23 Contracts between towns | posted in one town, done in another | `CityId` exists, one town |
| G24 Notices and consequences | the player sees what an act changed | toasts, payment story |
| G25 Whole-play tests | a play from need to payment, by mouse and by words, same result | parts in `qa_tests/gameplay.rs` |

Each act needs its **words** too: the row in Lingua and the button must change the same state.

## 2.3 Graphics

**In `main`:** 128 colours; tree species with growth, seasons and sway; buildings from their owners; yard props; worn paths; people from trade, purse, age, health and kin; light as a layer with shadows from silhouettes; lamps, moon, hearths, candles; rain, snow, fog, chimney smoke, leaves; foam and lights on water.

**The three domains never started**

| Domain | Work |
|---|---|
| 3 Beasts | a simple skeleton; gait, idle breath and pawing (lost when the art changed), attack, flight, death; young and old |
| 4 Trees and bark | trunks, bark, crowns with depth. The test `no_crown_has_a_checker` was red |
| 5 Rain | layers of rain, wet ground, puddles, lamps mirrored on wet ground |

**Small gaps**
- No sparks from the forge, steam from a kettle or dust from running.
- Shelves do not show the shop's stock.
- The tavern roof above its lanterns still glows a little; pools of lamplight are grainy and slightly square at the edge.
- The pictures of `art::particles` (sparks, dust and others) are not drawn by the game, which uses only two helpers of that file: wire them in or remove them. Remove old drawing in `present/src/tiles.rs` that generators replaced.
- Gates stand only at farm fields.
- Night costs most of the frame budget at 1920x1080.

**Wider requirements** (`docs/gameplay.md`, rows 2 to 5, 21 and 22): interface scale apart from the world; a contrast test for each new palette; equipment visible on the figure at once; a font sheet.

## 2.4 Combat and beasts

- Hunting knows two beasts, boar and squirrel. Deer and wolf have names but no hunt. "There are wolves nearby." has nothing behind it.
- A fight that reads from start to end: target, wind-up, hit, damage, state, end. Poses for attack, defend, hit, stunned and death exist and are used; the enemy's portrait and shown health do not.
- What a wound means for the player: health exists (0 to 100), but healing by a healer, rest and defeat need a design.
- Beasts must not share a tile; every carcass stays visible.
- Fights between people, and the guard's part in them, are not designed.

## 2.5 The living economy

Aim: this chain happens **without** the player. The miller lacks grain → posts a transport job → the baker asks for flour → the merchant raises the price → someone delivers → the evening talk is about it.

| # | Task |
|---|---|
| E1 | Jobs from needs: lack of material, absent worker, illness, broken tool, too many orders, lost thing, message to carry, public work. Today: opening requests, the leader's tasks, the winter shift, offers in talk |
| E2 | One life of a job: need → can I do it myself → offer → publish by talk, board or go-between → bargain → assign → do → check → pay → remember |
| E3 | Prices follow stock, demand, cost of making, custom and hour |
| E4 | Residents buy from the player and approach the player with an offer |
| E5 | A shortage is felt in talk, mood and requests, not only in food (leftover of 2S8) |
| E6 | Weather acts on the world: walking, farm work, mood (leftover of 4S5) |
| E7 | One rule for who counts as resident in meals, hunger and reports (F5 of the architecture review) |
| E8 | 100 days on ten seeds without a player as a regression (8S4, about six minutes; the owner decides whether it goes into the gate) |

## 2.6 Interface

- **Board:** each paper with place, hours, pay, items needed, deadline, whether taken; actions Ask about, Save for later, Make an offer.
- **Bubbles:** keep off people, cards and each other; time on screen by length.
- **Interface scale** apart from the zoom.
- **Speeds and developer view:** panels overlap at the top left; route dots are faint.
- **Mouse:** a full check in a real window was never recorded.
- **Saving:** no save or load was found in `app-game`; only the headless tool saves. A player cannot keep a game. Needs a design: when, how many, what happens to an old save.
- **Start and end:** no title screen or settings were found. The ending is the winter register (`ending.rs`).

## 2.7 The world in files

The manual is `world/FORMAT.md`; steps C1 to C9 are in `docs/lingua.md` 22.17.

- Trades, workplaces, recipes and many prices already come from `world/packs/core`.
- Left: the items a person counts and trades are still a Rust list of twelve (`world::items::Item`). Aim: a new item, trade or recipe by adding lines.
- Prices of things the game did not have were proposals and wait for the owner's eye.
- Every new thing needs an entry, words, a picture, a price, and a use.
- Item names and their inflection leave the `world` crate (F3 of the review).

## 2.8 Minds, town and towns

| Packet | What is left |
|---|---|
| 7S1 | thinking less often far from the player: one seed is outside the margin (+5.7 % quarrels) |
| 7S7 | experiments not run: a rumour, false information, a lost person, no talk |
| 8S1 | a council compared with one leader in a living town; a vote that can stop an order |
| 8S2 | **two towns**: relations, traders, news that crosses. Needed by G23 |
| 8S3 | the final report: does the network earn its place |
| 8S5 | speed of minds at 32 and 200 people |
| 4S4 | names of kin are never said; "How long have you lived here?" is said awkwardly |
| 4S6 | news without the teller's name; only today and yesterday |
| 2S2 | hostility between residents stays rare |

Memory and telling a day (proposal at the end of `docs/overmind.md`): only own arrivals are remembered so far; actions, witnessed events and unfinished stories are left.

## 2.9 Architecture and safety

The review of 2026-12-18 (`docs/masterplan.md` 8.4) lists packets A1 to Z3 and records no status for each. **Check the code before starting any.** Most useful for the world:

- B3, B5: no purchase from a price the player did not see; replay compares goods, coins and promises.
- E1: a quote or hearsay never becomes a witnessed fact.
- F4: check sizes of minds and town before indexing.
- G4: mouse capture in a real window.
- A2: `scripts/merge-worker.ps1` must match a worktree exactly and never force removal.

## 2.10 Tests the world still needs

`docs/gameplay.md` section 7 names acceptance tests "to write". No test of these names exists (appendix E); another test may cover some. Also wanted: a seed suite for missing pictures, unreachable acts, lost or doubled items and slow runs (requirement 27).

Red outside Lingua and town before this work, among others: hash and digest pins of `app-headless`, `profile`, `golden` and `reports`. Judge each once.

Release size: about 5.7 MB against a target of 500 KB that is only a direction (decision 38).

---

# 3. Decisions for the owner

| # | Question | Recommendation |
|---|---|---|
| 1 | Resume the four Sonnet agents for Part 1? | yes |
| 2 | Safety copy on a side branch | done on 2026-12-23: `backup/main-2026-12-23` |
| 3 | The old worktrees and `E:\Git\uknown-lingua-wt` are removed (2026-12-23). Remove the build folders of those worktrees on the build drives too? | yes |
| 4 | Remove the old suite files now that all talks are in one file? | yes, after the round |
| 5 | Should every resident know where the smith is? | yes for public places, no for homes |
| 6 | What comes first in the world: trade and work, or graphics? | trade and work: it has the most open gaps |
| 7 | How far may the network decide instead of the rules? | keep the rules as a check until 8S3 |
| 8 | Saving: free, or only when sleeping? | open |
| 9 | Is an automatic payment with a story right, or must the player return to the author? | keep it, and see it in play |

# 4. Where to read more

| Topic | Place |
|---|---|
| Aims, rules, decisions | `docs/FOUNDATION.md` |
| Constructions: how to write one | `E:\uknown-lingua-evidence\faults-2026-12-22\CONSTRUCTIONS.md` |
| Lanes, packets and reports of Part 1 | the same folder: `RULES.md`, `packets\`, `plans2\`, `reports2\` |
| World, graphics, interface | `docs/gameplay.md` |
| Graphics plan and pictures | `E:\uknown-lingua-evidence\fidelity-2026-12-21\` |
| Playtest | `E:\uknown-lingua-evidence\playtest-2026-12-21\RAPORT.md` |
| Trade and work wave | `E:\uknown-lingua-evidence\gameplay-g-2026-12-21\` |
| Minds and town | `docs/overmind.md` |
| All packets with their state | `docs/packets.tsv` |
| What was done, by day | `LOG.md` |

---

# Appendices

Made from the last measured runs. The code changed afterwards, so some entries may already be repaired.

## A. The 119 lines read only by an older reader

Lines without their end ("I want") are typed that way on purpose.

**about (1):** `I used to be a soldier.`

**recall (2):** `Did you see me this morning?` · `What do people say about me?`

**worldread (3):** `Inn.` · `Bread.` · `new in town`

**peel (5):** `Sorry, could you repeat that?` · `Do you buy grain? And what do you pay for it?` · `Hello. Are you Wina?` · `Do I come here often?` · `Hello, I am a trader and I sell salt.`

**reference (6):** `Why not?` · `I will take the cheaper one.` · `Is there a cheaper one?` · `Can I buy bread or meat?` · `Do you know the smith or the farmer?` · `How much is the second one?`

**respelled (8):** `how r u` · `hellp` · `hw are you` · `do u have bred` · `plz help me` · `wher do you live` · `can i hav som bread` · `gimme bread`

**plain (94):** `I want` · `Where is` · `Say that again, please.` · `I only need it until tomorrow.` · `Are you lying to me?` · `And the store?` · `And the well?` · `And the inn?` · `Where is the Ember Plow inn?` · `I wonder how many loaves you have.` · `Repeat that.` · `Could you repeat that?` · `Pardon?` · `And you?` · `What about tomorrow?` · `Do you like the zorbling?` · `Can you flibber the bread?` · `Sorry, what I meant was hello.` · `What is quantum chromodynamics?` · `Thanks for the talk.` · `What would you call me?` · `Who is your father?` · `When were you born?` · `I'd like a loaf of bread.` · `What about three?` · `Could you guide me?` · `I want to learn.` · `What are your thoughts on the war?` · `What do you do for fun?` · `Do you have any hobbies?` · `What is your favourite colour?` · `You are very helpful.` · `Do you speak my language?` · `Say that again.` · `Can you say it again?` · `I wonder what your name is.` · `I like turtles.` · `What is two plus two?` · `Are you a robot?` · `Is this a game?` · `hmm` · `Tell me a joke.` · `What is quantum physics?` · `Where is the moon?` · `Do you like pizza?` · `Do you have a phone?` · `What is the internet?` · `What is your favourite game?` · `My dog is sick.` · `Can you make me a knife?` · `Why is the sky blue?` · `I want a zorbleberry.` · `How much would you give me for a hide?` · `How much would you give me for a notebook?` · `Today I'm exhausted.` · `Yes, please.` · `Can you make me a table?` · `Watch out, there are wolves nearby.` · `The inn is closed forever.` · `Give me` · `Can I buy` · `Where is the zorb?` · `It is not your fault.` · `Good morning to you all.` · `Allow me to introduce myself. I am Mira.` · `I should introduce myself. My name is Kael.` · `I came from the east road.` · `I've come a long way.` · `I come from a small town.` · `My family is from Varn.` · `I came here from the north with my cart.` · `I am bored.` · `I sold my horse.` · `I live alone.` · `I don't drink.` · `I am Mira's brother.` · `I'm Mira, from the coast.` · `I'm new here and I need work.` · `I just arrived and I'm looking for a room.` · `hey, i'm kael, whats up` · `im hungry lol` · `How long have you lived here?` · `Are you real?` · `What is your favorite color?` · `Can you repeat that?` · `Who will kill the boar?` · `I am well too. And you, are you busy?` · `What about your family?` · `I have time.` · `Where can I get some?` · `Who would know?` · `Is The Ember Plow far?` · `The mayor is Kana.` · `I am lokking for work.`

## B. The 58 lines nothing reads

`Where is the` · `I wonder if I can borrow your hammer.` · `Five bags.` · `Tomorrow?` · `What if I sold you flour?` · `If I bought it, would you deliver it?` · `Who asked you to bring the bread?` · `I will buy the` · `If I bought flour, would you deliver it?` · `And the cheese?` · `And a jug of ale?` · `He is tall and wears a green coat.` · `Please.` · `Please, I have nowhere to go.` · `Asdf qwerty zxcv.` · `Do you have any brothers or sisters?` · `Are you from around here?` · `Have you had enough sleep?` · `You seem upset.` · `How would you like to be paid?` · `Shut up.` · `Idiot.` · `Do you know what I mean?` · `Would you mind telling me what you do?` · `i want to by bread` · `Asdf qwerty.` · `blah blah` · `The moon is made of cheese.` · `What is the meaning of life?` · `...` · `???` · `!!!` · `lol` · `How do I get to London?` · `I like trains.` · `zork blat quux.` · `blat zork quux.` · `How is business today?` · `I went to` · `How often do I come here?` · `Have you heard of dragons?` · `I work as a miller.` · `I'm from around here.` · `My village is two days away.` · `I left my home last month.` · `Where I come from, there is no bread.` · `I came to sell my goods.` · `I'm the one who called.` · `A crossbow is a kind of bow.` · `I am a good hunter.` · `What happens when we die?` · `What did I ask you first?` · `In the forest.` · `How long have you done that?` · `Well, I need bread and a lamp.` · `How do I get to The Ember Plow?` · `What can I do at The Ember Plow?` · `I don't believe you.`

## C. The 178 turns marked as wrong (164 different)

Line, reply, talk in `docs/dialogs/all.txt`; `+n` more talks or turns with the same pair.

- `Why the clerk?` → `What do you mean about the clerk?` (conv-d04, +1)
- `What did I ask you?` → `You have not asked me anything yet.` (conv-d12)
- `When did I buy it?` → `I don't remember that.` (conv-d20)
- `Would you take three coins?` → `What do you mean?` (conv-c05)
- `How much did I pay?` → `I don't remember.` (conv-c05)
- `Who are you and what do you do?` → `I am a smith. My name is Alta Garr. I am a smith.` (complex-x33)
- `Hello, who are you and do you work at the forge?` → `Good morning. I am a smith. My name is Alta Garr. Yes, I work at Jorl Forge.` (complex-x49)
- `My name is Ada and I am 30.` → `Nice to meet you, Ada. I am Wina Drayley.` (exchange-w01)
- `I would like to buy something.` → `I sell baskets, candles and cups.` (exchange-w10b)
- `Five bags.` → `Sorry, what do you mean?` (exchange-w10b)
- `What about that?` → `Which one?` (exchange-w17)
- `Do you have any bread?` → `Go away, I'm sleeping.` (exchange-w18a)
- `Where is the shop near the inn?` → `The store is Sarner Goods.` (exchange-x12)
- `Where is the shop near the inn?` → `Well, the store is Sarner Goods.` (exchange-x12a)
- `I said he didn't steal it.` → `Sorry, what do you mean?` (exchange-x14)
- `Deal, I accept.` → `I see.` (graph-b02, +1)
- `Who asked you to bring the bread?` → `Sorry, what do you mean?` (graph-i01)
- `Two, sorry, three loaves.` → *silence* (graphx-c12)
- `Three, sorry, two loaves.` → *silence* (graphx-c13)
- `And the cheese?` → `What do you mean, cheese?` (basic-thread-cheaper, +1)
- `Two.` → `Sorry, what do you mean?` (basic-thread-ellipsis)
- `Can I have two?` → `Sorry, what do you mean?` (basic-thread-them)
- `Can you do it for less?` → `Sorry, what do you mean?` (basic-trade-bargain)
- `He is tall and wears a green coat.` → `What do you mean, tall?` (basic-gossip-where)
- `Please.` → `What do you mean?` (basic-refuse-free)
- `Please, I have nowhere to go.` → `What do you mean, nowhere?` (basic-refuse-hard)
- `Do you like the zorbling?` → `What do you mean, zorbling?` (basic-unknown-noun)
- `Can you flibber the bread?` → `What do you mean, flibber?` (basic-unknown-verb, +1)
- `I mean, can you slice it?` → `Sorry, what do you mean?` (basic-unknown-verb)
- `Asdf qwerty zxcv.` → `What do you mean, qwerty zxcv?` (basic-unknown-gibberish, +1)
- `What is quantum chromodynamics?` → `What do you mean, quantum chromodynamics?` (basic-unknown-hard)
- `I can start tomorrow.` → `What?` (basic-long-mixed)
- `What would you call me?` → `What do you mean, call?` (basic-name-later)
- `Do you have any brothers or sisters?` → `Sorry, what do you mean?` (gaps-id-family, +1)
- `When were you born?` → `What do you mean, born?` (gaps-id-age)
- `Are you from around here?` → `Sorry, what do you mean?` (gaps-id-origin)
- `Would you like some bread?` → `Sorry, what do you mean?` (gaps-feel-hungry)
- `Do you want to rest?` → `Sorry, what do you mean?` (gaps-feel-tired)
- `Have you had enough sleep?` → `Sorry, what do you mean?` (gaps-feel-tired)
- `You seem upset.` → `What do you mean, seem?` (gaps-feel-sad)
- `How long does it take to walk there?` → `Which one?` (gaps-place-far)
- `Would you like to buy this?` → `What do you mean?` (gaps-goods-sell)
- `Can you do it cheaper?` → `Which one?` (gaps-goods-bargain)
- `Is that your best price?` → `Which one?` (gaps-goods-bargain)
- `What about three?` → `Which one?` (gaps-goods-bargain)
- `It costs too much.` → `Sorry, what do you mean?` (gaps-goods-bargain)
- `Make it cheaper.` → `Sorry, what do you mean?` (gaps-goods-bargain)
- `Here you go.` → *silence* (gaps-goods-pay)
- `Can I pay with eggs?` → `Sorry, what do you mean?` (gaps-goods-pay)
- `How would you like to be paid?` → `Sorry, what do you mean?` (gaps-goods-pay)
- `Can I have it for free?` → `Which one?` (gaps-goods-gift)
- `Can you give it to me for nothing?` → `Which one?` (gaps-goods-gift)
- `Give it to me on credit.` → `Which one?` (gaps-goods-gift)
- `Could I have a drink?` → `Sorry, what do you mean?` (gaps-req-give)
- `Could you guide me?` → `What do you mean, guide?` (gaps-req-come)
- `I want to learn.` → `What do you mean, learn?` (gaps-req-teach)
- `Can you tell me a secret?` → `Sorry, what do you mean?` (gaps-req-tell)
- `What do you do for fun?` → `What?` (gaps-opin-prefer)
- `What is your favourite colour?` → `What do you mean, colour?` (gaps-opin-prefer)
- `Is it true that the smith is leaving?` → `What do you mean?` (gaps-town-gossip)
- `Shut up.` → `What do you mean, up?` (gaps-insult)
- `You are a fool.` → `Which word?` (gaps-insult)
- `Idiot.` → `Sorry, what do you mean?` (gaps-insult)
- `Look at this.` → `Sorry, what do you mean?` (gaps-cmd)
- `Do not move.` → `Sorry, what do you mean?` (gaps-cmd)
- `Do you know what I mean?` → `What do you mean?` (gaps-meta-understand)
- `I am confused.` → `What do you mean, confused?` (gaps-meta-notunderstand)
- `Forget it.` → *silence* (gaps-meta-ok)
- `i want to by bread` → `Sorry, what do you mean?` (gaps-typo)
- `Asdf qwerty.` → `What do you mean, qwerty?` (gaps-nonsense)
- `blah blah` → `What do you mean, blah blah?` (gaps-nonsense)
- `The moon is made of cheese.` → `Say it another way?` (gaps-nonsense)
- `What is the meaning of life?` → `Which word?` (gaps-nonsense)
- `Are you a robot?` → `Sorry, what do you mean?` (gaps-nonsense)
- `...` → `Sorry, what do you mean?` (gaps-nonsense)
- `???` → `Sorry, what do you mean?` (gaps-nonsense)
- `!!!` → `Sorry, what do you mean?` (gaps-nonsense)
- `lol` → `I lost you there.` (gaps-nonsense)
- `hmm` → `Sorry, what do you mean?` (gaps-nonsense)
- `Tell me a joke.` → `Sorry, what do you mean?` (gaps-nonsense)
- `What is quantum physics?` → `What do you mean, quantum physics?` (gaps-nonsense-2)
- `Do you like pizza?` → `What do you mean, pizza?` (gaps-nonsense-2)
- `What is the internet?` → `What do you mean, internet?` (gaps-nonsense-2, +1)
- `How do I get to London?` → `Sorry, what do you mean?` (gaps-nonsense-2)
- `I like trains.` → `What do you mean, trains?` (gaps-nonsense-2)
- `Can you sharpen this?` → `Which one?` (gaps-body)
- `Hello?` → *silence* (oc-asleep)
- `Why is the sky blue?` → `What do you mean, sky blue?` (of-ladder-last-rung)
- `Can I buy it?` → `Which one?` (of-repair-which-and-who)
- `zork blat quux.` → `What do you mean, zork blat quux?` (of-repair-short-line-named)
- `zork blat quux.` → `Say it another way?` (of-repair-short-line-named)
- `blat zork quux.` → `Which word?` (of-repair-short-line-named)
- `Do you want the meat?` → `Sorry, what do you mean?` (owner-boar-told)
- `I'll bring it back tomorrow.` → `Which one?` (reach-promise-6)
- `Here, this is for you.` → `Which one?` (reach-not-in-world-3)
- `I'll pay you to cut wood.` → `Sorry, what do you mean?` (reach-not-in-world-6)
- `Watch out, there are wolves nearby.` → `Sorry, what do you mean?` (reach-not-in-world-8)
- `What is he like?` → `Sorry, what do you mean?` (focus-coref-person-smith)
- `How is business today?` → `What do you mean, business?` (focus-listening-long-talk)
- `The inn is closed forever.` → `What do you mean, forever?` (focus-contradiction-probe)
- `It costs too much.` → `Which one?` (grammar-whole-lines)
- `blah blah` → `Say it another way?` (grammar-noise)
- `How much is the second one?` → `Which one?` (memory-the-second-one)
- `Have you heard of dragons?` → `Sorry, what do you mean?` (v4-canon-dragons-elder)
- `My surname is Vale.` → `I see.` (v4-intro-intro-b)
- `What is my name?` → `I told you already: your name is Oren.` (v4-intro-intro-b)
- `What do I do?` → `You are a builder.` (v4-intro-intro-c, +1)
- `What do I do?` → `I told you already: you are a smith.` (v4-intro-intro-c)
- `What do I do?` → `I told you already: you are a trader.` (v4-intro-intro-c)
- `What do I do?` → `You work at timber.` (v4-intro-intro-c)
- `What do I do?` → `I told you already: you work at the mill.` (v4-intro-intro-c)
- `What do I do?` → `Like I said, you work at the mill.` (v4-intro-intro-c)
- `What do I do?` → `You don't have jobs.` (v4-intro-intro-c)
- `Where am I from?` → `You come from a town.` (v4-intro-intro-d, +1)
- `Where am I from?` → `I don't know your house.` (v4-intro-intro-d, +2)
- `Where am I from?` → `I told you already: I don't know your house.` (v4-intro-intro-d)
- `I'm from around here.` → `Sorry, what do you mean?` (v4-intro-intro-d)
- `Where am I from?` → `Like I said, I don't know your house.` (v4-intro-intro-d)
- `My village is two days away.` → `Sorry, what do you mean?` (v4-intro-intro-d)
- `Where am I from?` → `I told you already: you come from a town.` (v4-intro-intro-d, +1)
- `I left my home last month.` → `What do you mean, month?` (v4-intro-intro-d)
- `Where am I from?` → `I told you already: you come from the forest.` (v4-intro-intro-d)
- `Where I come from, there is no bread.` → `Sorry, what do you mean?` (v4-intro-intro-d)
- `Where am I from?` → `Like I said, you come from a town.` (v4-intro-intro-d)
- `I came to sell my goods.` → `What is a goods?` (v4-intro-intro-e)
- `I am bored.` → `What do you mean, bored?` (v4-intro-intro-f)
- `I'm cold and hungry.` → `Sorry, what do you mean?` (v4-intro-intro-f)
- `I sold my horse.` → `What is a horse?` (v4-intro-intro-g)
- `I live alone.` → `What do you mean, alone?` (v4-intro-intro-h)
- `I don't drink.` → `Sorry, what do you mean?` (v4-intro-intro-h)
- `I'm the one who called.` → `What do you mean by that?` (v4-intro-intro-h)
- `I'm new here and I need work.` → `Sorry, what do you mean?` (v4-intro-intro-i)
- `What do I do?` → `I told you already: you are a baker.` (v4-intro-intro-i)
- `What do I do?` → `Like I said, you are a baker.` (v4-intro-intro-i)
- `im hungry lol` → `What do you mean, lol?` (v4-intro-intro-j)
- `What is a crossbow?` → `You told me a crossbow is a kind of bow.` (v4-learning-crossbow)
- `Fancy a drink?` → `What?` (v4-learning-fancy)
- `Hi, what is your name?` → `Good morning. I don't know you.` (v4-name-name-refused)
- `What will you do tomorrow?` → `I will work at Woldley Farm tomorrow.` (v4-time-tomorrow)
- `Can you make it cheaper?` → `Which one?` (probe-single-4-08)
- `I am a good hunter.` → `What do you mean, hunter?` (probe-single-5-09)
- `Are you real?` → `What do you mean, real?` (probe-single-9-02)
- `What is two plus two?` → `What do you mean, plus?` (probe-single-9-04)
- `What is your favorite color?` → `What do you mean, color?` (probe-single-9-11)
- `What is the meaning of life?` → `What do you mean, meaning?` (probe-single-9-13)
- `What happens when we die?` → `What do you mean, die?` (probe-single-9-15)
- `Have you ever been in love?` → `What do you mean, love?` (probe-single-9-16)
- `Do you like it?` → `Which one?` (probe-threads-1, +1)
- `What did I ask you first?` → `What do you mean, first? / Anyway, which one?` (probe-threads-1)
- `Where is it?` → `Which one?` (probe-threads-2)
- `Who needs it?` → `Which one?` (probe-threads-2)
- `Do you want anything?` → `Sorry, what do you mean?` (probe-mem-22)
- `How long have you done that?` → `Sorry, what do you mean?` (probe-more-6)
- `Is it hard?` → `Which one?` (probe-more-6)
- `Well, I need bread and a lamp.` → `Sorry, what do you mean?` (probe-parts-17)
- `Is it far?` → `Which one?` (probe-place-follow-1)
- `What can I do there?` → `Which one?` (probe-place-follow-1)
- `How do I get to The Ember Plow?` → `Sorry, what do you mean?` (probe-place-follow-2)
- `What can I do at The Ember Plow?` → `Sorry, what do you mean?` (probe-place-follow-2)
- `I don't believe you.` → `Sorry, what do you mean?` (probe-stance-1, +1)
- `That is wrong.` → `Which one?` (probe-stance-2)
- `It is raining.` → `What do you mean, raining?` (probe-statements-13)
- `Is it raining?` → `What do you mean, raining?` (probe-weather-05)
- `Wish me luck.` → *silence* (probe-wishes-05)

## D. Tests that failed and are not on the known list

**Language, round 13 (44 new of 52 failed):**

- `do_you_buy_grain_asks_whether_the_addressee_buys_and_what_you_buy_asks_the_good`
- `english::adapt::said_tests::what_a_visitor_types_with_wait_is_still_read_as_stay`
- `english::attach_tests::a_person_after_to_or_from_is_not_a_movement_end_and_the_flat_place_stays`
- `english::attach_tests::a_person_and_a_place_take_the_role_the_table_names`
- `english::attach_tests::the_built_in_arms_are_unchanged`
- `english::composer_tests::composer_says_the_lines_of_the_town`
- `english::composer_tests::composer_says_the_second_words_of_items`
- `english::composer_tests::idiom_wordings_of_the_bare_acts_read_back_as_the_same_act`
- `english::constructions::b2_tests::every_case_reads_back_as_the_same_mcl`
- `english::constructions::b2_tests::stressed_and_linked_lines_read_as_the_plain_line`
- `english::constructions::intro_tests::a_hedge_between_subject_and_verb_is_no_part_of_the_clause`
- `english::constructions::intro_tests::an_introduction_that_joins_two_facts_keeps_both_in_the_order_said`
- `english::coverage::matrix_report`
- `english::coverage::reserved::offer_r3`
- `english::dialogue_shapes_a_tests::the_town_and_the_one_asked_are_asked_about`
- `english::dialogue_shapes_b_tests::news_in_other_words_and_a_lower_price_and_more_shapes_are_read`
- `english::dialogue_shapes_b_tests::small_questions_read_as_the_line_they_ask`
- `english::dialogue_shapes_b_tests::what_a_kind_is_like_asks_to_be_told_about_it`
- `english::families::oracle_tests::a_told_shortage_is_a_located_negative_have_with_no_holder`
- `english::families::tests::verbs_with_a_valency_and_no_concept_are_pinned`
- `english::gameplay_sentences::service_can_you_make_me_a_spear`
- `english::graph::complete::tests::corrects_an_unknown_word_only_when_the_player_supplies_a_near_spelling`
- `english::graph::tests::a_line_no_reader_reads_is_read_as_its_canonical_line`
- `english::graph::tests::a_perception_a_state_or_a_movement_stays_a_statement`
- `english::intents_tests::casual_spellings_read_as_the_words_they_stand_for`
- `english::intents_tests::punctuation_and_case_do_not_change_the_reading`
- `english::port::back::tests::a_pronoun_is_the_entity_the_conversation_names_as_the_older_route_names_it`
- `english::read::joined::tests::what_is_told_in_a_row_is_read_one_by_one_and_joined`
- `english::read::respell::tests::the_five_slips_read_as_the_lines_typed_right`
- `english::recall_tests::an_asking_with_just_or_a_moment_ago_reads_as_the_plain_one`
- `english::roles_tests::will_you_with_a_state_is_a_question_of_the_future`
- `english::speech::tests::projected_question_helpers_preserve_the_standalone_readings`
- `english::tests::a_row_of_the_table_that_reads_beside_what_is_written_differs_only_by_the_typed_ends_of_a_movement`
- `english::tests::analyze_after_realize_keeps_the_meaning`
- `english::tests::existential_no_with_a_named_place_is_a_told_lack_there_and_not_the_speakers_own_stock`
- `english::tests::parse_table`
- `english::tests::quantity_words_are_read_on_the_thing`
- `english::tests::refusals_round_trip_with_the_negation_kept`
- `english::tests::the_road_status_is_asked_and_answered`
- `english::topics::tests::the_questions_of_the_news_are_read`
- `english::vocab_tests::hear_use_and_wash_are_events`
- `english::worldread::tests::a_word_of_an_entry_is_read_as_the_entry_and_not_by_its_class`
- `english::worldread::tests::questions_of_what_is_keep_their_reading`
- `inventory_tests::qualities_read_before_a_noun_and_after_is`

**Town, round 13 (18 new of 45 failed):**

- `answers::asked_tests::repeat_says_the_last_line_again_and_the_reasoned_one_shorter`
- `answers::followup::tests::subject::a_pronoun_bound_to_a_person_answers_as_the_name_does`
- `answers::followup::tests::subject::a_question_about_she_is_not_answered_about_the_resident`
- `chain::tests::located::through_the_held_lines_a_told_lack_of_the_inn_stands_against_a_persons_bread`
- `hear::tests::each_refusal_has_a_case`
- `overhear::tests::a_blurred_line_keeps_the_facets_that_came_through_and_the_rest_unknown`
- `player_facts::tests::a_claim_told_to_a_villager_is_held`
- `player_facts::tests::the_reader_reads_the_card_lines`
- `reply::denial_reply_tests::typed_denials_with_another_tense_or_modality_are_not_restated_as_earlier`
- `speech::tests::clarification::and_you_is_answered_as_the_question_it_repeats`
- `speech::tests::delivery::the_eight_lines_at_the_inn_get_grounded_answers`
- `speech::tests::exchange::s4_how_are_you_is_answered_from_need_or_mood_and_thanks_and_apology_rightly`
- `speech::tests::quotes::counter_offer_accepted_moves_both_atomically`
- `speech::tests::quotes::the_cheaper_one_is_the_bread_not_the_newest_quote`
- `speech::tests::settlement::a_kept_promise_teaches_plus_one_to_the_one_promised_and_a_broken_one_minus_one`
- `speech::tests::settlement::a_promise_is_kept_or_broken_by_what_was_handed_over`
- `speech::tests::unknown_thing::a_question_of_existence_or_of_being_is_never_a_stock_denial`
- `speech::tests::unknown_thing::a_thing_nobody_here_holds_is_answered_by_the_event_of_the_line`

## E. Acceptance tests named in `docs/gameplay.md` and not found (27)

- `a_chat_line_shows_its_speakers_portrait` in `crates/app-game/src/side/chat.rs`
- `a_fight_reads_from_start_to_end` in `crates/app-game/src/wild.rs`
- `a_wider_frame_shows_more_world_at_one_tile_size` in `crates/app-game/src/screen.rs`
- `camera_leads_a_walk` in `crates/app-game/src/screen.rs`
- `developer_view_lists_six_things_and_ordinary_play_has_none` in `crates/app-game/src/main.rs`
- `drawn_activity_is_the_probe_activity` in `crates/app-game/src/view.rs`
- `each_speed_is_set_alone` in `crates/app-game/src/main.rs`
- `equipping_changes_the_figure_on_the_next_frame` in `crates/app-game/src/side/book.rs`
- `every_asset_category_has_a_sheet` in `crates/art/src/tests.rs`
- `every_door_passes_both_ways` in `crates/app-game/src/collision_tests.rs`
- `every_fence_joint_has_a_sheet` in `crates/present/src/tiles.rs`
- `every_figure_layer_is_drawn` in `crates/art/src/tests.rs`
- `every_item_has_name_icon_category_and_use` in `crates/app-game/src/side/book.rs`
- `every_state_has_frames_that_differ` in `crates/present/src/sprite.rs`
- `every_widget_takes_its_sizes_from_one_scale` in `crates/pane/src/widgets.rs`
- `font_sheet_shows_every_glyph_and_size` in `crates/present/src/font.rs`
- `interface_keeps_its_scale_when_the_zoom_changes` in `crates/app-game/src/screen.rs`
- `light_stops_at_a_wall` in `crates/present/src/palette.rs`
- `one_definition_per_object_kind` in `crates/app-game/src/layer_tests.rs`
- `reading_noting_and_accepting_are_three_actions` in `crates/app-game/src/windows.rs`
- `shadow_length_follows_the_hour` in `crates/present/src/palette.rs`
- `studio_draws_any_asset_by_seed` in `crates/art/src/tests.rs`
- `thirty_two_portraits_differ` in `crates/art/src/tests.rs`
- `typewriter_reveals_letters_and_a_key_skips_them` in `crates/app-game/src/side/chat.rs`
- `w7_acting_at_bare_floor_says_nothing_of_a_counter` in `crates/app-game/src/collision_tests.rs`
- `walks_and_pointer_agree_with_the_picture` in `crates/app-game/src/collision_tests.rs`
- `zoom_moves_in_whole_steps` in `crates/app-game/src/screen.rs`
