# Wave 3 · professions and recipes from data (audit D-10, D-11) · shared specification

Read first: `D1\DESIGN-NOTE.md` (this folder's sibling), `world/FORMAT.md` section "Professions and recipes", `docs/FOUNDATION.md` decision 299, `COMMON2.md` (rules; here too: workers do NOT run cargo, the lead compiles).
Every default must reproduce today's behaviour exactly (same order, same RNG draws), so saves and goldens do not move.

## 1. The lines in `world/packs/core/game.txt` (the generic form `list name = target`, no spaces in `name` or `target`)
```
trade baker = baker                       (exists; the order of the `trade` lines is the code order, core first)
workplace Square   = stallkeeper/stallkeeper
workplace Tavern   = host/cook
workplace Store    = keeper/clerk
workplace Shrine   = warden/acolyte
workplace Workshop = smith/smith,carpenter/carpenter
workplace Farm     = farmer/farmer
home 1 = weaver
home 2 = potter
home 3 = tailor
home 4 = cooper
home 5 = basketmaker
recipe saw  = wood*2>plank*3;tool=saw;minutes=60;wear=2
recipe mill_grain = grain*2>flour*1;minutes=30
recipe bake = flour*1,wood*1>loaf*3;minutes=45;oven
recipe stew = grain*1,wood*1>stew*2;minutes=30
cook 1 = bake
cook 2 = stew
```
- `workplace KIND = first/later[,first/later ...]`: KIND is a `PlaceKind` name; the nth place (from 0) of that kind takes pair `n % k`. `first` and `later` are the trades of the first and the later shift; both are names of `trade` lines.
- `home N = trade`: the home trades in order of N (1-based, written in order).
- `recipe ACTIVITY = in*n,in*n>out*n[;tool=KIND][;minutes=M][;wear=W][;oven]`: ACTIVITY is the id of an activity entry in the pack (find the real ids of the four core recipes in `world/packs/core/concepts/80-activities.txt`; the names above are the intended ones: if an id differs, use the id that exists and say so). KIND names are the lowercase names of `world::things::Kind` (flour, wood, loaf, grain, saw, plank, stew ...). `minutes` default 0, `wear` default 0, `oven` is a flag.
- `cook N = ACTIVITY`: the order in which a cook tries recipes (an activity that has a `recipe` line).
- The numbers above are copied from `crates/town/src/ledger.rs` `Recipe::info()`; the data must give the same numbers.

## 2. Generated into `worldgraph` (from `OUT_DIR`, public; B1a writes, everyone else only reads)
```rust
// crates/worldgraph/src/lib.rs
pub const TRADES: &[&str];                  // `trade` names in file order: "newcomer","host",...,"basketmaker","baker" (17)
pub const TRADE_CONCEPTS: &[&str];          // the target concept id of each, same order: "newcomer","innkeeper",...
pub const WORKPLACES: &[(&str, &[(&str, &str)])];   // (PlaceKind name, [(first, later), ...])
pub const HOME_TRADES: &[&str];             // in order
pub struct RecipeRow { pub activity: &'static str, pub inputs: &'static [(&'static str, u16)],
    pub tool: Option<&'static str>, pub outputs: &'static [(&'static str, u16)],
    pub minutes: u16, pub wear: u8, pub oven: bool }
pub const RECIPES: &[RecipeRow];            // in file order: saw, mill_grain, bake, stew are indexes 0..3
pub const COOK_ORDER: &[&str];              // activities in order
// crates/worldgraph/src/tables.rs   (pub mod tables; also #[path]-included by build.rs)
pub fn generate(src: &crate::source::Source) -> String;   // the Rust text of the consts above, from a parsed Source
```
`generate` is pure so a test can feed it extra lines (a `ropemaker` trade, a `rolls` recipe) and read the text back.

## 3. Consumers (read the consts above, never the file)
```rust
// crates/world/src/roster.rs (new; G1)
pub fn workplace(kind: PlaceKind, nth: usize) -> Option<(&'static str, &'static str)>;  // (first, later); nth from 0
pub fn home_trades() -> &'static [&'static str];
// crates/world/src/social.rs (C1): TRADES stays the name of a slice: pub fn trades() -> &'static [&'static str]
//   kind_code(trade) / kind_word(k) keep their signatures; unknown trade -> 0.
// crates/town/src/ledger.rs (L1)
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Recipe(pub u8);
impl Recipe { pub const Saw: Recipe = Recipe(0); pub const Mill: Recipe = Recipe(1); pub const Bake: Recipe = Recipe(2); pub const Stew: Recipe = Recipe(3);
    pub fn info(self) -> RecipeInfo;               // RecipeInfo gains `pub activity: &'static str` and `pub oven: bool`
    pub fn all() -> impl Iterator<Item = Recipe>;  // 0..RECIPES.len()
    pub fn of_activity(name: &str) -> Option<Recipe>; }
```
`RecipeInfo.inputs/outputs` today are `&'static [(Kind, u16)]` (Copy struct): L1 may make them owned `Vec` (drop `Copy`) or convert the generated rows once into a `OnceLock`/`static` table; choose what compiles with the least change at the call sites and name it. Saved `Entry::Made` stores the recipe index: unchanged.
