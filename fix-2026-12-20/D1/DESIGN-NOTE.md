# D1 design note: professions (D-10) and recipes (D-11) from data

Analyst D1, 2026-12-20. Read-only: no repository file edited, no cargo run. Code read at `39e1cff`; the cited files are clean in the working tree. Line numbers are from CodeGraph and grep on disk. The pack format is `world/FORMAT.md`; `docs/graph.md` is the packet graph, not the format.

## 1. What is fixed in Rust today

### 1a. Professions (D-10)

| # | Place | Hard-coded | Reachable from pack data? |
|---|---|---|---|
| T1 | `crates/world/src/social.rs:45-58` `TRADES: [&str; 16]`, `kind_code`, `kind_word` | trade codes of `Who::Kind(u8)`; length is a type | No |
| T2 | `crates/lingua/src/mcl/codes.rs:12-15` `TRADES` CodeTable | MCL names; an unknown legend falls back silently to `Concept(0)` (`ladder.rs:32`) | No |
| T3 | `crates/overmind/src/spell.rs:16-19` private copy | a third list | No |
| T4 | `crates/genesis/src/folk.rs:53-79` `jobs()` | place kind to (first, later) trade; workshops alternate smith and carpenter by parity | No: genesis depends only on kernel and world |
| T5 | `folk.rs:13` `HOME_TRADES` (5), drawn at `:240` | home trades, via `Rng::pick` (= `below(len)`, `rng.rs:54`) | No |
| T6 | `folk.rs:8-11`, `:265`; `:182-190` | `STALL_KEEPER`, `STORE_KEEPER`; prototype second shift (tavern, store, shrine) | No |
| T7 | `crates/genesis/src/road.rs:122-135` | second copy of the job table | No |
| T8 | `items.rs:167-186` `stock_for`, `wanted_by`; `overmind/src/past.rs:125-129`; `app-game/src/figures.rs:185` | goods per trade (default `&[]`); trade classes; UI animation | No |

Already in data: `game.txt:381-397` has 17 `trade` lines, including `baker`; `graph_view.rs:35` and `habit.rs:317-326` answer "who makes X" from the graph. That is why ext2 answered "A ropemaker makes a rope." with no resident created. Anomaly: `kind_code("baker")` returns 0 (newcomer), `social.rs:52`. Caveat: `ext2-rust-edit.patch` replaces carpenter (`folk.rs:70`), it does not add a workplace.

### 1b. Recipes (D-11)

| # | Place | Hard-coded | Reachable from pack data? |
|---|---|---|---|
| R1 | `crates/town/src/ledger.rs:28-54` enum `Recipe` (4, `repr(u8)`), `ALL` | the set | No |
| R2 | `ledger.rs:56-87` `info()` | inputs, tool, outputs, minutes, wear per recipe | No |
| R3 | `ledger.rs:89`, `:787` `from_u8`; decode | index is persisted in saves (`Entry::Made`) | No |
| R4 | `ledger.rs:318` `make()` | `Bake` needs an oven (`No::NoTool`) | No |
| R5 | `crates/town/src/answers/frames_q.rs:206-210` `recipe_of` | activity to recipe by matching the result's output kind. `bake rolls` and `bake` both output Loaf, so `Bake` always wins | Only by output; ext5 gives "You need flour and you need wood." |
| R6 | `frames_q.rs:223-339` | needs and plans read `RecipeInfo` | Through R1 |
| R7 | `crates/town/src/living.rs:1019` order `[Bake, Stew]`; `:1024` output kind | cook schedule and outputs | No |
| R8 | `living.rs:1107-1118` `cook_once` | Bake falls back to Mill when flour is missing | No |
| R9 | `living.rs:982-984`; `crates/town/src/answers/making.rs:90-125` | Saw for the carpenter; Bake and Stew for the cook | No |
| R10 | `crates/world/src/things.rs:93`, `:216` | outputs must be one of 22 `Kind` values; a new Kind changes the save format | No |

The pack already has the activities: `world/packs/core/concepts/80-activities.txt:140` `bake` (material at `:144`), `:148` `mill_grain`, `:427` `sell`. The numbers (counts, minutes, wear, oven) are not in the data, and `schema.txt` has no recipe numbers.

## 2. Principles

- **One table, generated at build time.** `worldgraph/build.rs:60-75` embeds all of `world/` with `include_str!` and stops on a mistake, so a generated `const` keeps determinism with no runtime I/O. `Names` is a `BTreeMap` (`game.rs:25-31`), so code order needs a file-order vector.
- **A recipe is identified by its activity, not its output. Defaults reproduce exactly** (same order, same RNG draws), so goldens hold.
- **Size.** Estimate only (no build): a new line costs its bytes, about 20 B per trade and 100 B per recipe; under 2 KB in all. Decision 38 allows more than 500 KB.
- **Kinds stay closed** (R10): a data recipe makes only existing Kinds.

## 3. Order of steps (each leaves the game building)

| Step | Change | Packet | Goldens moved (predicted) | Tests |
|---|---|---|---|---|
| A | Drop the `spell.rs` copy; list-agreement test | P1 | none | `codes.rs:95,106,117`; `social.rs:397,440`; `overmind/tests/spell_diff.rs` |
| B | `build.rs` emits `TRADES` (file order) and `TRADE_NAMES`; `baker` = code 16 | P1 | none (codes 0-15 unchanged) | as A; `items.rs:204` as pattern |
| C | `workplace`/`home` lines; genesis takes a `Roster`; defaults reproduce `jobs()` and `HOME_TRADES` | P2 | none if identical; `genesis-small/large` (`genesis/src/lib.rs:470-482`) for an added workplace | `genesis/tests/character.rs:34`, `two_towns.rs:48`, `prototype_town.rs`, `old_fields.rs`; `road.rs:489-511` |
| D | `road.rs` job table from the roster | P2 | none if identical | `road.rs:489-511` |
| E | Ropemaker as data only | data | `genesis-small/large`; town and UI digests (`docs/ui-baseline/digests*.csv`) | ext2 rerun |
| F | Recipe identity by activity | P3 | none | `frames_q.rs:525,540,548` |
| G | `RECIPES` from data; core consts 0-3 | P4 | none (saves unchanged) | `ledger.rs:945` and `round_trip_and_digest`, `saw_bake_and_missing`, `fell_needs_an_axe_and_wears_it`, `a_small_chain_is_explained` |
| H | Cook order, outputs and oven from data | P5 | none if order kept | `living.rs:1379,1429,1450,1484,1526,1543,1616,1781,1858` |
| I | `rolls` end to end, with a chat line | P6 | none | `scripts/check-talk.py` fixtures |

Still Rust afterwards: the Mill fallback (R8), the saw and task choice (R9), the Kind set (R10). The goldens listed are the ones the code names; the coordinator's `-Full` run with `UPDATE_GOLDEN=1` settles the real moves. A saved `Made` entry stores the recipe index, so pack text after core may only append, as with `was:` in FORMAT.md.

## 4. Proposed packets

Step 0 (coordinator, before any packet, rule 2): a dated FOUNDATION section 4 decision, a mechanism section in `world/FORMAT.md`, updates to `docs/lingua.md:803` and `docs/overmind.md:560`. Models: Sonnet for Rust packets, Haiku for P6. Order: P1, P2 (both touch `build.rs`, same owner, sequential), then P3, P4, P5, then P6.

**P1 Trade codes from one table.** Owned: `crates/worldgraph/build.rs`, `crates/worldgraph/src/game.rs`, `crates/world/src/social.rs`, `crates/lingua/src/mcl/codes.rs`, `crates/overmind/src/spell.rs`.
```rust
// worldgraph, generated from the `trade` lines of game.txt, in file order
pub const TRADES: &[&str];
pub const TRADE_NAMES: &[&str];          // capitalised, the MCL legend names
// world::social: signatures unchanged; unknown trade -> 0 (now tested)
pub fn kind_code(trade: &str) -> u8;
pub fn kind_word(k: u8) -> &'static str;
// lingua::mcl::codes
pub(super) const TRADES: CodeTable = CodeTable { fallback: "Person", names: worldgraph::TRADE_NAMES };
```
Also a build check that each trade has a legend line.

**P2 Workplaces and home trades in data.** Owned: `crates/worldgraph/build.rs` (after P1), `crates/world/src/lib.rs`, `crates/genesis/src/folk.rs`, `crates/genesis/src/road.rs`, `world/packs/core/game.txt`.
```rust
// world (genesis depends on world, so it can call this)
pub struct Roster {
    pub workplaces: &'static [(PlaceKind, &'static str, &'static str)],
    pub home: &'static [&'static str],
}
pub fn roster() -> Roster;               // from worldgraph's WORKPLACES and HOME_TRADES
// genesis: generate() keeps its signature
pub fn people_in(seed: u64, places: &[Place], sizes: &[u8], families: &[String],
                 prototype: bool, roster: &Roster) -> Vec<Person>;
```
Rule: the nth workshop takes entry `n % k` of its kind's list, which reproduces smith and carpenter. Draws stay the same (`pick` is `below(len)`).

**P3 Recipes keyed by activity.** Owned: `crates/town/src/ledger.rs`, `crates/town/src/answers/frames_q.rs`.
```rust
pub struct RecipeInfo {
    pub activity: &'static str,          // new
    pub inputs: Vec<(Kind, u16)>, pub tool: Option<Kind>,
    pub outputs: Vec<(Kind, u16)>, pub minutes: u16, pub wear: u8,
}
// frames_q.rs
fn recipe_of(g: &Graph, act: GraphNode) -> Option<Recipe> {
    let name = g.act_spec(act)?.0;       // frames.rs:31
    Recipe::ALL.into_iter().find(|r| r.info().activity == name)
}
```

**P4 Recipe table from data.** Owned: `crates/worldgraph/build.rs` (after P2), new `crates/worldgraph/src/recipes.rs`, `world/schema.txt`, `80-activities.txt` (numbers on `bake`, `mill_grain`, `saw`), `crates/town/src/ledger.rs`.
```rust
// worldgraph, generated; core four first
pub struct RecipeRow { pub activity: &'static str, pub inputs: &'static [(&'static str, u16)],
    pub tool: Option<&'static str>, pub outputs: &'static [(&'static str, u16)],
    pub minutes: u16, pub wear: u8, pub oven: bool }
pub const RECIPES: &[RecipeRow];
// town::ledger: call sites keep `Recipe::Bake` etc.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipe(pub u8);
#[allow(non_upper_case_globals)]
impl Recipe { pub const Saw: Recipe = Recipe(0); pub const Mill: Recipe = Recipe(1);
    pub const Bake: Recipe = Recipe(2); pub const Stew: Recipe = Recipe(3);
    pub fn info(self) -> RecipeInfo; pub fn all() -> impl Iterator<Item = Recipe>;
    pub fn of_activity(name: &str) -> Option<Recipe>; }
```

**P5 Cook schedule and oven from data.** Owned: `crates/town/src/living.rs`, `crates/town/src/answers/making.rs`.
```rust
// worldgraph game.txt `cook` lines give the order; town::living reads them through
pub fn cook_recipes() -> Vec<Recipe>;   // Recipe::of_activity over the `cook` list
// cook(): today's alternation becomes list.rotate_left(runs % len)
// output kind: r.info().outputs[0].0, replacing living.rs:1024
```

**P6 Tests and fixtures** (Haiku; after P3, P4). Owned: new `crates/worldgraph/tests/trades_and_recipes.rs`; the `scripts/check-talk.py` fixtures. Tests: `every_trade_has_a_legend`, `every_workplace_kind_exists`, and a rolls chat line that gets the rolls answer.

## 5. Open points

- Golden moves and sizes are predicted from the code, not run or built.
- A new product still needs a Rust Kind (R10), a separate decision.
- `cn()` (`ladder.rs:32`) maps an unknown legend to `Concept(0)` silently; add a build check for every list, not only trades.
