//! The ledger: one authoritative account of coins and of the physical goods in
//! `world::things::Things`. Every change is one entry in an event log; checked
//! transfers, recipes with real inputs, tools and labour, consumption and wear
//! all pass through here, and `reconcile` explains every quantity by its entries.
//! Nothing refills itself: no output without inputs, a tool and an entry.
//! Price logic is not here; `overmind::trade` stays the price.

use crate::item_words::ThingWords;
use kernel::hash::Hash64;
use kernel::id::{PersonId, PlaceId};
use std::collections::BTreeMap;
use world::terrain::{Edit, Terrain};
use crate::handle::{at_lot, hands, place_at, vet};
use world::things::{At, Kind, Lot, Operation, Owner, Reason, Refuse, ThingId, Things};
use world::{Pos, World};
mod goods;

mod codec;
#[cfg(test)]
mod recipe_tests;
use codec::{get_entry, put_entry, Reader};

/// Who holds coins.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Account {
    Person(PersonId),
    Place(PlaceId),
    /// The declared import and export partner.
    Outside,
    /// Coins an agreement holds until it is kept or broken (the rent of a winter bed).
    Pledged,
}

/// The most items in one list of a recipe: a save keeps the length in one byte (`codec`).
const MAX_LIST: usize = u8::MAX as usize;

/// A recipe, by its index in `worldgraph::RECIPES` (the `recipe` lines of the pack, in file order). The four
/// core recipes are 0 to 3. A save stores the index, so the pack may only append recipes after them. The
/// index is private: the four constants and `from_index` are the only ways to make a recipe, so there is
/// no `Recipe` that the table does not have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipe(u8);

/// The fixed numbers of a recipe, read from its row of `worldgraph::RECIPES`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RecipeInfo {
    /// The activity of the pack that the recipe is for (`recipe` line, `world/packs/core/game.txt`).
    pub activity: &'static str,
    pub inputs: &'static [(Kind, u16)],
    pub tool: Option<Kind>,
    pub outputs: &'static [(Kind, u16)],
    pub minutes: u16,
    /// Condition the tool loses per run.
    pub wear: u8,
    /// Whether a run needs an oven where it is made.
    pub oven: bool,
}

#[allow(non_upper_case_globals)]
impl Recipe {
    /// 2 Wood + Saw tool + 60 min -> 3 Plank.
    pub const Saw: Recipe = Recipe(0);
    /// 2 Grain + 30 min -> 1 Flour.
    pub const Mill: Recipe = Recipe(1);
    /// 1 Flour + 1 Wood (fuel) + 45 min -> 3 Loaf, at a place with an oven.
    pub const Bake: Recipe = Recipe(2);
    /// 1 Grain + 1 Wood + 30 min -> 2 Stew.
    pub const Stew: Recipe = Recipe(3);
    /// The four core recipes, in index order. `all` gives every recipe of the pack.
    pub const ALL: [Recipe; 4] = [Recipe::Saw, Recipe::Mill, Recipe::Bake, Recipe::Stew];

    pub fn info(self) -> RecipeInfo {
        table()[usize::from(self.0)]
    }

    /// Every recipe of the pack, in file order.
    pub fn all() -> impl Iterator<Item = Recipe> {
        (0..worldgraph::RECIPES.len()).filter_map(|i| u8::try_from(i).ok().map(Recipe))
    }

    /// The recipe of an activity of the pack, if a `recipe` line has it.
    pub fn of_activity(name: &str) -> Option<Recipe> {
        Recipe::all().find(|r| r.info().activity == name)
    }

    /// The recipe with this index, when the pack has one.
    fn from_u8(v: u8) -> Option<Recipe> {
        Recipe::from_index(v)
    }

    /// The recipe with this index, when the pack has one.
    pub fn from_index(v: u8) -> Option<Recipe> {
        (usize::from(v) < worldgraph::RECIPES.len()).then_some(Recipe(v))
    }

    /// The index a save stores: the place of the recipe among the `recipe` lines of the pack.
    pub fn index(self) -> u8 {
        self.0
    }

    /// Whether every row of the pack's recipe table can be run: the kinds it names are kinds of the code and the
    /// table holds the four core recipes and no more than 256. The `thing` lines of a pack name kinds the code
    /// must have; one that it has not is a mistake of the pack, found here when a session starts and not at the
    /// first use of the row.
    pub fn check_table() -> Result<(), String> {
        check_rows(worldgraph::RECIPES)
    }
}

/// `Recipe::check_table` for any rows.
fn check_rows(rows: &[worldgraph::RecipeRow]) -> Result<(), String> {
    if rows.len() < Recipe::ALL.len() || rows.len() > 256 {
        return Err(format!("the pack has {} recipes; the code names the first {} and a save names one by a byte", rows.len(), Recipe::ALL.len()));
    }
    for row in rows {
        let names = row.inputs.iter().chain(row.outputs.iter()).map(|&(name, _)| name).chain(row.tool);
        for name in names {
            if kind_of(name).is_none() {
                return Err(format!("the recipe `{}` names the kind `{name}`, which is no kind of thing in the code (world::things::Kind)", row.activity));
            }
        }
    }
    Ok(())
}

/// The recipes as `RecipeInfo`, one per row of `worldgraph::RECIPES`, built once on first use. The slices of
/// the rows are leaked once, so they are `'static` like the rows are.
fn table() -> &'static [RecipeInfo] {
    static TABLE: std::sync::OnceLock<Vec<RecipeInfo>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        worldgraph::RECIPES
            .iter()
            .map(|row| RecipeInfo {
                activity: row.activity,
                inputs: pairs(row.inputs),
                tool: row.tool.map(named),
                outputs: pairs(row.outputs),
                minutes: row.minutes,
                wear: row.wear,
                oven: row.oven,
            })
            .collect()
    })
}

/// The kind a name of the pack stands for: the lowercase form of `Kind::graph_name` (`wood`, `flour`).
fn kind_of(name: &str) -> Option<Kind> {
    KINDS.into_iter().find(|k| k.graph_name().eq_ignore_ascii_case(name))
}

/// `kind_of`, for a name that must be a kind. The data is checked where it is read: an unknown name is a
/// mistake of the pack and stops the program at the first use, with the name.
fn named(name: &str) -> Kind {
    kind_of(name).unwrap_or_else(|| panic!("the recipe table names no kind `{name}`"))
}

fn pairs(list: &[(&str, u16)]) -> &'static [(Kind, u16)] {
    let v: Vec<(Kind, u16)> = list.iter().map(|&(name, n)| (named(name), n)).collect();
    Box::leak(v.into_boxed_slice())
}

/// Every kind, in discriminant order.
pub const KINDS: [Kind; 22] = [
    Kind::Table,
    Kind::Shelf,
    Kind::Counter,
    Kind::Barrel,
    Kind::Chest,
    Kind::Basket,
    Kind::Bowl,
    Kind::Cup,
    Kind::Loaf,
    Kind::Stew,
    Kind::Grain,
    Kind::Flour,
    Kind::Seed,
    Kind::Wood,
    Kind::Plank,
    Kind::Axe,
    Kind::Saw,
    Kind::Hammer,
    Kind::Spade,
    Kind::Notebook,
    Kind::Key,
    Kind::Lamp,
];

/// One change of the ledger.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Entry {
    Init { account: Account, coins: u32 },
    Pay { from: Account, to: Account, coins: u32, why: u32 },
    Mint { to: Account, coins: u32, why: u32 },
    Sink { from: Account, coins: u32, why: u32 },
    Made { recipe: Recipe, by: PersonId, inputs: Vec<(Kind, u16)>, outputs: Vec<(Kind, u16)>, tool: Option<ThingId>, minutes: u16 },
    Felled { by: PersonId, at: Pos, wood: u16 },
    Eaten { by: PersonId, kind: Kind, qty: u16 },
    Spoiled { kind: Kind, qty: u16 },
    Import { kind: Kind, qty: u16, to: Account },
    /// Visitor deliveries retain the kind even after the recipient has used up the lot.
    Moved { id: ThingId, qty: u16, from: Owner, to: Owner, delivered: Option<Kind> },
    /// Goods taken without the owner's leave: no sale and no gift.
    Taken { id: ThingId, qty: u16, from: Owner, by: PersonId },
    /// One new thing from its maker, out of `wood` pieces of wood.
    Crafted { by: PersonId, wood: u16, kind: Kind },
}

/// Why an operation was refused. A refused operation changes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum No {
    Funds,
    Missing(Kind),
    /// No usable tool, or a recipe that needs an oven where there is none.
    NoTool,
    /// A recipe the ledger will not run: it takes nothing (no first input to give its product an owner and a
    /// spot), makes nothing, or has a list of more than 255 items, which a save cannot keep.
    BadRecipe,
    NotYours,
    Store(Refuse),
    Terrain(world::terrain::Refuse),
}

/// The books at one moment.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Balance {
    /// Per kind with any activity or stock: made+imported+felled, eaten+spoiled+used as input, on hand.
    pub kinds: Vec<(Kind, i64, i64, u32)>,
    pub coins_total: u64,
    pub coins_declared: u64,
}

/// Coins per account and the event log.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Ledger {
    coins: BTreeMap<Account, u32>,
    entries: Vec<Entry>,
}

impl Entry {
    /// What this pair actually handed over, even if a visitor's lot has since been used up.
    pub(crate) fn delivery(&self, from: PersonId, to: PersonId, things: &Things) -> Option<Kind> {
        match self {
            Entry::Moved { id, from: Owner::Person(f), to: Owner::Person(t), delivered, .. } if (*f, *t) == (from, to) => {
                delivered.or_else(|| things.get(*id).map(|x| x.kind))
            }
            _ => None,
        }
    }
}

/// Applies the coin effect of one entry; false when it would go negative.
fn apply_coin(m: &mut BTreeMap<Account, u32>, e: &Entry) -> bool {
    match *e {
        Entry::Init { account, coins } | Entry::Mint { to: account, coins, .. } => {
            let c = m.entry(account).or_default();
            match c.checked_add(coins) {
                Some(v) => *c = v,
                None => return false,
            }
        }
        Entry::Sink { from, coins, .. } => {
            let c = m.entry(from).or_default();
            if *c < coins {
                return false;
            }
            *c -= coins;
        }
        Entry::Pay { from, to, coins, .. } => {
            let f = m.entry(from).or_default();
            if *f < coins {
                return false;
            }
            *f -= coins;
            let t = m.entry(to).or_default();
            match t.checked_add(coins) {
                Some(v) => *t = v,
                None => return false,
            }
        }
        _ => {}
    }
    true
}

fn account_of(o: Owner) -> Account {
    match o {
        Owner::Person(p) => Account::Person(p),
        Owner::Place(p) => Account::Place(p),
        Owner::Nobody => Account::Outside,
    }
}

/// Whether `by`, working at `at`, may use the thing `id`. A matter of the place, not of an arm's reach: a run of work
/// takes a while, and whoever does it fetches what it needs from the store room and the cellar of the building.
fn usable(world: &World, things: &Things, id: ThingId, by: PersonId, at: At) -> bool {
    let here = place_at(world, at);
    let place_ok = match things.root(id) {
        At::Held(p) => p == by,
        root => root == at || (here.is_some() && place_at(world, root) == here),
    };
    if !place_ok {
        return false;
    }
    if things.root(id) == At::Held(by) {
        return true;
    }
    let mut cur = Some(id);
    for _ in 0..64 {
        let Some(c) = cur.and_then(|c| things.get(c)) else { break };
        match c.owner {
            Owner::Person(p) if p == by => return true,
            Owner::Place(p) if Some(p) == here => return true,
            _ => {}
        }
        cur = match c.at {
            At::In(p) | At::On(p) => Some(p),
            _ => None,
        };
    }
    false
}

/// The ledger's word for a refusal of `vet`.
fn no_of(r: Reason) -> No {
    match r {
        Reason::NotHeld | Reason::NotYours | Reason::OutOfReach | Reason::NoTaker => No::NotYours,
        Reason::Missing => No::Store(Refuse::Missing),
        Reason::Closed(_) => No::Store(Refuse::Closed),
        Reason::TooFew => No::Store(Refuse::TooFew),
        Reason::Refused(e) => No::Store(e),
        Reason::Ruined(_) | Reason::NotUsable | Reason::NotFood | Reason::NotEquippable | Reason::NotAStore => {
            No::Store(Refuse::Different)
        }
    }
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    pub fn open(&mut self, a: Account, coins: u32) {
        let coins = coins.min(u32::MAX - self.coins(a));
        self.record(Entry::Init { account: a, coins });
    }

    pub fn coins(&self, a: Account) -> u32 {
        self.coins.get(&a).copied().unwrap_or(0)
    }

    fn record(&mut self, e: Entry) {
        let ok = apply_coin(&mut self.coins, &e);
        debug_assert!(ok);
        self.entries.push(e);
    }

    pub fn pay(&mut self, from: Account, to: Account, coins: u32, why: u32) -> Result<(), No> {
        if self.coins(from) < coins || (from != to && self.coins(to).checked_add(coins).is_none()) {
            return Err(No::Funds);
        }
        self.record(Entry::Pay { from, to, coins, why });
        Ok(())
    }

    pub fn mint(&mut self, to: Account, coins: u32, why: u32) {
        let coins = coins.min(u32::MAX - self.coins(to));
        self.record(Entry::Mint { to, coins, why });
    }

    pub fn sink(&mut self, from: Account, coins: u32, why: u32) -> Result<(), No> {
        if self.coins(from) < coins {
            return Err(No::Funds);
        }
        self.record(Entry::Sink { from, coins, why });
        Ok(())
    }

    /// Records that goods changed owner and place with no coins (a hand carried them, packet 6S11).
    pub fn record_move(&mut self, id: ThingId, qty: u16, from: Owner, to: Owner) {
        self.entries.push(Entry::Moved { id, qty, from, to, delivered: None });
    }

    /// Records that `by` took goods that were not theirs.
    pub(crate) fn record_taken(&mut self, id: ThingId, qty: u16, from: Owner, by: PersonId) {
        self.entries.push(Entry::Taken { id, qty, from, by });
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// How many goods the entries `[from, to)` moved from one place's stock to another's (a hand's carrying, packet 6S11):
    /// the sum of the `Moved` entries between owners that are places. A range past the end counts what is there.
    pub fn moved_between_places(&self, from: usize, to: usize) -> u32 {
        let end = to.min(self.entries.len());
        self.entries.get(from..end).unwrap_or(&[]).iter()
            .map(|e| match e {
                Entry::Moved { qty, from: Owner::Place(_), to: Owner::Place(_), .. } => u32::from(*qty),
                _ => 0,
            })
            .sum()
    }

    /// (gained, lost) per kind, by the entries alone.
    fn flows(&self) -> BTreeMap<u8, (i64, i64)> {
        let mut m: BTreeMap<u8, (i64, i64)> = BTreeMap::new();
        for e in &self.entries {
            match e {
                Entry::Made { inputs, outputs, .. } => {
                    for &(k, n) in inputs {
                        m.entry(k as u8).or_default().1 += n as i64;
                    }
                    for &(k, n) in outputs {
                        m.entry(k as u8).or_default().0 += n as i64;
                    }
                }
                Entry::Crafted { wood, kind, .. } => {
                    m.entry(Kind::Wood as u8).or_default().1 += i64::from(*wood);
                    m.entry(*kind as u8).or_default().0 += 1;
                }
                Entry::Felled { wood, .. } => m.entry(Kind::Wood as u8).or_default().0 += *wood as i64,
                Entry::Import { kind, qty, .. } => m.entry(*kind as u8).or_default().0 += *qty as i64,
                Entry::Eaten { kind, qty, .. } | Entry::Spoiled { kind, qty } => m.entry(*kind as u8).or_default().1 += *qty as i64,
                _ => {}
            }
        }
        m
    }

    fn declared(&self) -> u64 {
        let mut v: i64 = 0;
        for e in &self.entries {
            match e {
                Entry::Init { coins, .. } | Entry::Mint { coins, .. } => v += *coins as i64,
                Entry::Sink { coins, .. } => v -= *coins as i64,
                _ => {}
            }
        }
        v.max(0) as u64
    }

    pub fn balance(&self, things: &Things) -> Balance {
        let flows = self.flows();
        let mut kinds = Vec::new();
        for k in KINDS {
            let (g, l) = flows.get(&(k as u8)).copied().unwrap_or((0, 0));
            let now = things.total(k);
            if g != 0 || l != 0 || now != 0 {
                kinds.push((k, g, l, now));
            }
        }
        Balance { kinds, coins_total: self.coins.values().map(|&c| c as u64).sum(), coins_declared: self.declared() }
    }

    /// Start totals plus the entries must equal what is in the store, kind by kind, and coins
    /// must equal what the entries replay to, summing to init + mint - sink.
    pub fn reconcile(&self, things: &Things, start: &[(Kind, u32)]) -> Result<(), String> {
        let flows = self.flows();
        for k in KINDS {
            let s: i64 = start.iter().filter(|(kk, _)| *kk == k).map(|&(_, n)| n as i64).sum();
            let (g, l) = flows.get(&(k as u8)).copied().unwrap_or((0, 0));
            let now = things.total(k) as i64;
            if s + g - l != now {
                return Err(format!("{}: start {s} + {g} - {l} != {now}", k.name()));
            }
        }
        let mut replay = BTreeMap::new();
        for e in &self.entries {
            if !apply_coin(&mut replay, e) {
                return Err("coins would go negative".to_string());
            }
        }
        let norm = |m: &BTreeMap<Account, u32>| m.iter().filter(|(_, &c)| c > 0).map(|(&a, &c)| (a, c)).collect::<Vec<_>>();
        if norm(&replay) != norm(&self.coins) {
            return Err("accounts differ from their entries".to_string());
        }
        let total: u64 = self.coins.values().map(|&c| c as u64).sum();
        if total != self.declared() {
            return Err(format!("coins {total} != declared {}", self.declared()));
        }
        Ok(())
    }

    pub fn digest(&self, h: &mut Hash64) {
        let mut b = Vec::new();
        self.encode(&mut b);
        h.u32(b.len() as u32).bytes(&b);
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(self.entries.len() as u32).to_le_bytes());
        for e in &self.entries {
            put_entry(e, out);
        }
    }

    pub fn decode(b: &[u8]) -> Option<Ledger> {
        let mut r = Reader { b, i: 0 };
        let n = r.u32()?;
        let mut l = Ledger::new();
        for _ in 0..n {
            let e = get_entry(&mut r)?;
            if !apply_coin(&mut l.coins, &e) {
                return None;
            }
            l.entries.push(e);
        }
        if r.i != b.len() {
            return None;
        }
        Some(l)
    }
}

#[cfg(test)]
mod retry_tests;
#[cfg(test)]
mod tests;
