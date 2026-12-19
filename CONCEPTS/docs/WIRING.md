# Wiring the concepts into the game

How the crate `worldgraph` and the files under `world/` go into the game, step by step, with the
places in the game's code as they were at commit `94f1328`; checked again at `b6b3d7d`, where a
line number may be a few lines off. It replaces `IMPLEMENTACJA-v5.md` and
`PLAN-Z19-Z26.md`, which were written for an earlier format and an earlier game. How the files are
written is in [world/FORMAT.md](../world/FORMAT.md).

The steps C1 to C9 were written, built and tested on 2026-12-19 (C2 as a test; `mcl/dict.rs` is held to the files, not made from them); see `LOG.md`. The crate and the data now live in `crates/worldgraph` and `world/`.

## What has to hold before the first step

| | How it is checked | State on 2026-12-19 |
|---|---|---|
| The crate builds and its tests pass | `cargo test --offline` in `crates/worldgraph` | done: 24 tests pass |
| The pinned results are recorded again, every difference read | `--example golden_dump -- tests/golden` | done, the differences read |
| A concept's own description leads back to it: things 95%, the rest 80% | `--example measure` | 99% and 98% |
| A stranger's description is understood | `--example measure -- <file>` | things 88% at once and 95% among the first three, the rest 80% and 90%; one measurement on 110 descriptions kept closed until then |
| The game itself is green | `scripts/gate.ps1 -Full` | done: 3,251 tests pass, none fail, 67 are ignored; the gate is ok |

## What joins the two

**Names.** `world/packs/core/game.txt` says which entry each name of the game's code means: all 356
names of the legend of messages, the 22 things, 10 items, 17 trades, 8 kinds of places, 4 beasts, the
kin and the activities of a day. `Graph::named(list, name)` reads it, `names_of` reads it backwards,
and `known_as` gives the nearest kind with a name for an entry the code has never heard of: the
bakery is a `Place`, the stag an `Animal`. An activity, an event, a state or an idea with no name of
its own has none at all; what is known of an activity then is its frame (`Graph::act_spec`).

**Numbers.** `coins`, `room`, `attack`, `defence`, `calms`, `heals`, `surface`, `opens`, `stacks` are
lines of the entries, read with `Graph::number` and `Graph::yes`. The game's own things have the
numbers the game has now; the test `the_core_pack_fits_the_game` holds them to that.

**The town.** The crate asks for people, trust and what was seen through the trait `Town`
(`src/town.rs`, nine short methods). The game implements it; the crate never sees the game's types.

**A number to save.** `NodeId` is a place in this build's files and is never written anywhere. What
is saved or sent is `Graph::key_of` (32 bits, made from the name) and is read back with `by_key`,
also for a concept renamed since (`was:`).

## What the game already holds of the same kind

Three stores in the game's code say things the files say too. Each has its step below.

| In the game | What it holds | What becomes of it |
|---|---|---|
| `crates/lingua/src/mcl/dict.rs` | nine relations over the legend's names (kind, unit, made from, sold by, made at, found at, used for, eases, opposite; 281 rows of kind alone), read by about twenty files of `lingua`, `know`, `town` and the headless tools | first held to the files by a test (C2), then made from them (C9); its functions keep their names, so no caller changes |
| `crates/town/src/repertoire.rs`, `crates/lingua/src/english/learn.rs` | a word taught to a resident, with a parent that is one of the legend's names (`coin(text, parent, …)`) | the parent may be any entry (C7); who has learnt what stays here |
| `crates/world/src/canon.rs`, `crates/genesis/src/canon.rs` | the single people, places and creatures of one world, drawn from the seed | stays in the code; the files hold kinds, the canon holds singles, joined by the name of the kind |

## The steps

Each step is one commit that leaves the game green. Until C9 everything is behind one switch, off by
default, so that no recorded hash or line moves.

**C1. The crate comes in, with no caller.** `CONCEPTS/crates/worldgraph` to `crates/worldgraph`,
`CONCEPTS/world` to `world/`; the two keep their places relative to each other, since `build.rs`
reads `../../world`. `CONCEPTS/Cargo.toml` goes away: the game's workspace takes every folder of
`crates/`. The manual becomes part of `docs/lingua.md`, with a decision in section 4 of the
foundation.

**C2. One table of names.** `crates/town/src/concepts.rs` has six tables of numbers written by hand
(`mcl_of_thing`, `things_of_mcl`, `mcl_of_item`, `mcl_of_place_kind`, `TRADE_CONCEPTS`,
`mcl_of_kin`). First a test that they say what `game.txt` says, then they are made from it. The test
also goes through the game's own lists (`things::Kind`, `Item`, `TRADES`, `PlaceKind`, `CONCEPTS`),
so that a name added to the code without a line in `game.txt` fails. The same test goes through every
row of `mcl/dict.rs` and asks the files for the same fact; a row the files do not say is either added to
them or listed in the test as meant. Three differences are meant:

| In the code | In the files |
|---|---|
| the thing `Grain` is the legend's `Grain` | a heap of grain is `wheat`; `grain` is the kind |
| the thing `Stew` is the legend's `Meal` | `stew` is an entry; `Meal` is `dish`, its kind |
| the material of a basket is `Cloth` | a basket is made of reed |

**C3. The switch and the view of the town.** `"worldgraph"` at the end of `Organic::NAMES`
(`crates/town/src/features.rs:58`, the array grows to 22), with its field, `all()` and `field()`. A
new `crates/town/src/graph_view.rs` implements `Town`: the kind of a person from `named("trade", …)`,
the trust from what the listener thinks of the teller, what was seen from the memory, the place from
the routine (`Person::slot_at`).

**C4. A message can name any entry.** Today a kind is `Ent::Kind(Concept)`, one of 356 rows
(`crates/lingua/src/mcl/mod.rs:233`). A new `Ent::Entry(u32)` holds `key_of`, written from a new
version 4 (`mcl/bytes.rs`: the writer near 146, the reader near 332, the versions near 433) and
refused in earlier ones, as `Kind` and `Canon` are in version 2. One rule keeps one meaning in one
form: an entry that has a name of its own in the legend is always sent as `Kind`. `mcl/valid.rs:78`
checks that the key is known; the text form is `entry:<name>`.

**C5. The reader.** A noun the dictionary does not have is looked up in the crate's lexicon (`Lexicon::find`,
`Lexicon::at`), which also tells a noun from a verb of the same spelling. A phrase that names nothing goes to
`Graph::understand`; `verdict` says whether to take it, to ask "Do you mean X or Y?" or to say that it
was not understood. It comes after every reader there is, so a line that is read today is read the
same. Where: `english/adapt.rs:240`, `english/frame.rs:521`, `english/recall.rs:1203`.

**C6. The writer.** `Ent::Entry` is said with its word, or with `Graph::describe` for someone who has
no word for it (`Graph::knows_word`, with a draw from `kernel`). What is said must be read back as the
same message, as every line must. Where: `english/say.rs:393`.

**C7. What a person believes.** `crates/town/src/plausible.rs:33` weighs a claim against what the
listener knows; `Graph::check` gives it a score for claims about kinds and single things. A new word
that was explained goes through `Graph::learn`, which says what the definition means; the parent it
finds is given to `Repertoire::coin`, whose parent becomes the key of an entry (`key_of`) where it is a
legend name today. Who has learnt the word, from whom and when stays in the repertoire.

**C8. Questions about work.** "Who bakes here?", "What do you need to bake bread?", "Where does flour
come from?" are answered from the frames (`who_does`, `needs_line`, `origin_line`), worded by the
game's own writer. Where: `crates/town/src/answers/`, after the families that know the person asked.

**C9. The numbers.** `Item::base`, `Item::effect` (`crates/world/src/items.rs`) and `Kind::info`
(`crates/world/src/things.rs`) read the files. This is the step after which a new loaf, with a price
and a use, needs no code. It comes last because the simulation then rests on the files; with the same
numbers no hash may move. In the same step the rows of `mcl/dict.rs` are made from the files at build
time, behind the functions it has now.

## What stays in the code

- The words of grammar and play: the names marked `in_code` in `game.txt`.
- What a thing does beyond its numbers, and how it looks. A new item has a name, a price, a
  description and an effect from the files, and the picture of its nearest kind.
- The sixteen trades' routines and the demand of each trade. A new trade in the files can be talked
  about; nobody works in it until the code gives it a day.
- Sentences. The texts of `check.rs`, `frames.rs` and `links.rs` are examples of what can be said of
  the facts; the game words its own, through the writer, so that they are read back.

## Sizes and costs to watch

- The files are about 307 KB of text inside the program, 88 KB of it the hints that serve only the
  understanding of a stranger's description, against a target of about 500 KB for the whole package
  and 4.5 MB today. Whether the hints go into the game is the owner's decision before C1.
- The graph is built from that text at first use: about 50 ms in a release build and 170 ms in a debug
  one, measured on the side crate. One description is understood in about 0.3 ms.
- Everything is ordered maps and whole numbers; nothing is read from disk when the game runs.
