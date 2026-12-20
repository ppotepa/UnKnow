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
use crate::handle::{at_lot, hands, vet};
use world::things::{At, Kind, Lot, Operation, Owner, Reason, Refuse, ThingId, Things};
use world::{Pos, World};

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

/// A recipe, by its index in `worldgraph::RECIPES` (the `recipe` lines of the pack, in file order). The four
/// core recipes are 0 to 3. A save stores the index, so the pack may only append recipes after them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipe(pub u8);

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
        (usize::from(v) < worldgraph::RECIPES.len()).then_some(Recipe(v))
    }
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
}

/// Why an operation was refused. A refused operation changes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum No {
    Funds,
    Missing(Kind),
    /// No usable tool, or a recipe that needs an oven where there is none.
    NoTool,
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

/// Whether `by`, working at `at`, may use the thing `id`.
fn usable(things: &Things, id: ThingId, by: PersonId, at: At) -> bool {
    let here = match at {
        At::Room(pl, _) => Some(pl),
        _ => None,
    };
    let place_ok = match (things.root(id), at) {
        (At::Held(p), _) => p == by,
        (At::Tile(a), At::Tile(b)) => a == b,
        (At::Room(a, _), At::Room(b, _)) => a == b,
        _ => false,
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

    /// Runs a recipe for `by` working at `at`. Inputs and the tool must be held by `by`, or lie
    /// at `at` owned by `by` or by the place `at` is in. Outputs take the owner and the spot of
    /// the first input.
    pub fn make(&mut self, world: &World, things: &mut Things, r: Recipe, by: PersonId, at: At, has_oven: bool) -> Result<Vec<ThingId>, No> {
        let info = r.info();
        if info.oven && !has_oven {
            return Err(No::NoTool);
        }
        let ids = things.ids();
        let mut plan: Vec<(ThingId, u16)> = Vec::new();
        for &(kind, need) in info.inputs {
            let mut left = need;
            for &id in &ids {
                let t = things.get(id).copied().ok_or(No::Missing(kind))?;
                if t.kind == kind && usable(things, id, by, at) {
                    let take = left.min(t.qty);
                    plan.push((id, take));
                    left -= take;
                    if left == 0 {
                        break;
                    }
                }
            }
            if left > 0 {
                return Err(No::Missing(kind));
            }
        }
        let tool = match info.tool {
            None => None,
            Some(k) => Some(
                ids.iter()
                    .copied()
                    .find(|&id| things.get(id).is_some_and(|t| t.kind == k && t.condition > 0) && usable(things, id, by, at))
                    .ok_or(No::NoTool)?,
            ),
        };
        if let Some(t) = tool {
            let stand = at_lot(things, by, t);
            vet(world, things, stand, &[], Operation::Take(Lot::Thing(t, 1))).map_err(no_of)?;
        }
        let first = things.get(plan[0].0).copied().ok_or(No::Missing(info.inputs[0].0))?;
        let snap = things.clone();
        let mut made = Vec::new();
        let res = (|| {
            for &(id, q) in &plan {
                things.consume(id, q)?;
            }
            for &(kind, n) in info.outputs {
                let (each, count) = if kind.info().stacks { (n, 1) } else { (1, n) };
                for _ in 0..count {
                    let id = match things.spawn(kind, first.at, each, first.owner) {
                        Ok(id) => id,
                        Err(_) => things.spawn(kind, At::Held(by), each, first.owner)?,
                    };
                    made.push(id);
                }
            }
            Ok::<(), Refuse>(())
        })();
        if let Err(e) = res {
            *things = snap;
            return Err(No::Store(e));
        }
        if let Some(t) = tool {
            things.wear(t, info.wear);
        }
        self.record(Entry::Made {
            recipe: r,
            by,
            inputs: info.inputs.to_vec(),
            outputs: info.outputs.to_vec(),
            tool,
            minutes: info.minutes,
        });
        Ok(made)
    }

    /// Fells the mature tree at `at` with an axe held by `by`; the yield lands in `by`'s hands.
    #[allow(clippy::too_many_arguments)]
    pub fn fell(&mut self, world: &World, things: &mut Things, terrain: &mut Terrain, by: PersonId, axe: ThingId, at: Pos, day: u32) -> Result<ThingId, No> {
        match things.get(axe) {
            Some(t) if t.kind == Kind::Axe && t.at == At::Held(by) && t.condition > 0 => {}
            _ => return Err(No::NoTool),
        }
        vet(world, things, hands(by), &[], Operation::Equip(Lot::Thing(axe, 1))).map_err(no_of)?;
        let wood = terrain.yield_of(at);
        let snap = things.clone();
        let tsnap = terrain.clone();
        terrain.apply(Edit::Fell(at), day).map_err(No::Terrain)?;
        match things.spawn(Kind::Wood, At::Held(by), wood, Owner::Person(by)) {
            Ok(id) => {
                things.wear(axe, 3);
                self.entries.push(Entry::Felled { by, at, wood });
                Ok(id)
            }
            Err(e) => {
                *things = snap;
                *terrain = tsnap;
                Err(No::Store(e))
            }
        }
    }

    /// `by` eats one of `food`, which `by` must hold.
    pub fn eat(&mut self, world: &World, things: &mut Things, by: PersonId, food: ThingId) -> Result<(), No> {
        vet(world, things, hands(by), &[], Operation::Consume(Lot::Thing(food, 1))).map_err(no_of)?;
        let kind = things.get(food).ok_or(No::Store(Refuse::Missing))?.kind;
        things.consume(food, 1).map_err(No::Store)?;
        self.entries.push(Entry::Eaten { by, kind, qty: 1 });
        Ok(())
    }

    /// Food that goes bad: `qty` of `id` is gone. Only food spoils; a tool is dropped with
    /// `discard`. Decay has no actor, so this is the food test of the kind and not `check`,
    /// which judges an actor's hands and reach; food lying in a room spoils as well as held food.
    pub fn spoil(&mut self, things: &mut Things, id: ThingId, qty: u16) -> Result<(), No> {
        let kind = things.get(id).ok_or(No::Store(Refuse::Missing))?.kind;
        if !kind.info().food {
            return Err(No::Store(Refuse::Different));
        }
        self.discard(things, id, qty)
    }

    /// `qty` of `id` is gone, without a check. The entry is the spoil's: `Entry::Spoiled`.
    pub fn discard(&mut self, things: &mut Things, id: ThingId, qty: u16) -> Result<(), No> {
        let kind = things.get(id).ok_or(No::Store(Refuse::Missing))?.kind;
        things.consume(id, qty).map_err(No::Store)?;
        self.entries.push(Entry::Spoiled { kind, qty });
        Ok(())
    }

    /// Goods arrive from outside the town, declared.
    pub fn import(&mut self, things: &mut Things, kind: Kind, qty: u16, to: At, owner: Owner) -> Result<ThingId, No> {
        let id = things.spawn(kind, to, qty, owner).map_err(No::Store)?;
        self.entries.push(Entry::Import { kind, qty, to: account_of(owner) });
        Ok(id)
    }

    /// `seller` hands `qty` of `item` to `buyer` for `coins`: goods and coins move together or not at all.
    #[allow(clippy::too_many_arguments)]
    pub fn sell(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, seller: PersonId, buyer: PersonId, coins: u32, why: u32) -> Result<(), No> {
        self.transfer(world, things, item, qty, seller, buyer, Some((coins, why))).map(|_| ())
    }

    /// The actual delivered lot may be a split. A gift has no payment leg.
    pub(crate) fn gift(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, giver: PersonId, receiver: PersonId) -> Result<ThingId, No> {
        self.transfer(world, things, item, qty, giver, receiver, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn transfer(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, seller: PersonId, buyer: PersonId, payment: Option<(u32, u32)>) -> Result<ThingId, No> {
        let coins = payment.map_or(0, |(amount, _)| amount);
        let t = *things.get(item).ok_or(No::Store(Refuse::Missing))?;
        // A borrowed lot can be in the seller's hands while still belonging to its lender.
        let held_unowned = payment.is_some() && t.owner == Owner::Nobody && t.at == At::Held(seller);
        if t.owner != Owner::Person(seller) && !held_unowned {
            return Err(No::NotYours);
        }
        if qty == 0 || qty > t.qty {
            return Err(No::Store(Refuse::TooFew));
        }
        let stand = at_lot(things, seller, item);
        vet(world, things, stand, &[], Operation::Take(Lot::Thing(item, qty))).map_err(no_of)?;
        let (from, to) = (Account::Person(buyer), Account::Person(seller));
        if self.coins(from) < coins || (from != to && self.coins(to).checked_add(coins).is_none()) {
            return Err(No::Funds);
        }
        let snap = things.clone();
        let moved = (|| {
            let id = if qty == t.qty {
                things.move_to(item, At::Held(buyer))?;
                item
            } else {
                things.split(item, qty, At::Held(buyer))?
            };
            things.set_owner(id, Owner::Person(buyer))?;
            Ok::<ThingId, Refuse>(id)
        })();
        let id = match moved {
            Ok(id) => id,
            Err(e) => {
                *things = snap;
                return Err(No::Store(e));
            }
        };
        if let Some((coins, why)) = payment {
            self.record(Entry::Pay { from, to, coins, why });
        }
        let delivered = (seller.index() >= world.people.len() && buyer.index() < world.people.len()).then_some(t.kind);
        self.entries.push(Entry::Moved { id, qty, from: t.owner, to: Owner::Person(buyer), delivered });
        Ok(id)
    }

    /// Records that goods changed owner and place with no coins (a hand carried them, packet 6S11).
    pub fn record_move(&mut self, id: ThingId, qty: u16, from: Owner, to: Owner) {
        self.entries.push(Entry::Moved { id, qty, from, to, delivered: None });
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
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

fn put_account(a: Account, o: &mut Vec<u8>) {
    match a {
        Account::Person(p) => {
            o.push(0);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Account::Place(p) => {
            o.push(1);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Account::Outside => o.push(2),
        Account::Pledged => o.push(3),
    }
}

fn put_owner(w: Owner, o: &mut Vec<u8>) {
    match w {
        Owner::Nobody => o.push(0),
        Owner::Person(p) => {
            o.push(1);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Owner::Place(p) => {
            o.push(2);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
    }
}

fn put_list(v: &[(Kind, u16)], o: &mut Vec<u8>) {
    o.push(v.len() as u8);
    for &(k, n) in v {
        o.push(k as u8);
        o.extend_from_slice(&n.to_le_bytes());
    }
}

fn put_entry(e: &Entry, o: &mut Vec<u8>) {
    match e {
        Entry::Init { account, coins } => {
            o.push(0);
            put_account(*account, o);
            o.extend_from_slice(&coins.to_le_bytes());
        }
        Entry::Pay { from, to, coins, why } => {
            o.push(1);
            put_account(*from, o);
            put_account(*to, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Mint { to, coins, why } => {
            o.push(2);
            put_account(*to, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Sink { from, coins, why } => {
            o.push(3);
            put_account(*from, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Made { recipe, by, inputs, outputs, tool, minutes } => {
            o.push(4);
            o.push(recipe.0);
            o.extend_from_slice(&by.0.to_le_bytes());
            put_list(inputs, o);
            put_list(outputs, o);
            match tool {
                None => o.push(0),
                Some(t) => {
                    o.push(1);
                    o.extend_from_slice(&t.0.to_le_bytes());
                }
            }
            o.extend_from_slice(&minutes.to_le_bytes());
        }
        Entry::Felled { by, at, wood } => {
            o.push(5);
            o.extend_from_slice(&by.0.to_le_bytes());
            o.extend_from_slice(&at.x.to_le_bytes());
            o.extend_from_slice(&at.y.to_le_bytes());
            o.extend_from_slice(&wood.to_le_bytes());
        }
        Entry::Eaten { by, kind, qty } => {
            o.push(6);
            o.extend_from_slice(&by.0.to_le_bytes());
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
        }
        Entry::Spoiled { kind, qty } => {
            o.push(7);
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
        }
        Entry::Import { kind, qty, to } => {
            o.push(8);
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
            put_account(*to, o);
        }
        Entry::Moved { id, qty, from, to, delivered } => {
            o.push(if delivered.is_some() { 10 } else { 9 });
            o.extend_from_slice(&id.0.to_le_bytes());
            o.extend_from_slice(&qty.to_le_bytes());
            put_owner(*from, o);
            put_owner(*to, o);
            if let Some(kind) = delivered {
                o.push(*kind as u8);
            }
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.i..self.i.checked_add(N)?)?;
        self.i += N;
        s.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take()?))
    }
    fn kind(&mut self) -> Option<Kind> {
        KINDS.get(self.u8()? as usize).copied()
    }
    fn account(&mut self) -> Option<Account> {
        match self.u8()? {
            0 => Some(Account::Person(PersonId(self.u32()?))),
            1 => Some(Account::Place(PlaceId(self.u32()?))),
            2 => Some(Account::Outside),
            3 => Some(Account::Pledged),
            _ => None,
        }
    }
    fn owner(&mut self) -> Option<Owner> {
        match self.u8()? {
            0 => Some(Owner::Nobody),
            1 => Some(Owner::Person(PersonId(self.u32()?))),
            2 => Some(Owner::Place(PlaceId(self.u32()?))),
            _ => None,
        }
    }
    fn list(&mut self) -> Option<Vec<(Kind, u16)>> {
        let n = self.u8()?;
        (0..n).map(|_| Some((self.kind()?, self.u16()?))).collect()
    }
}

fn get_entry(r: &mut Reader) -> Option<Entry> {
    Some(match r.u8()? {
        0 => Entry::Init { account: r.account()?, coins: r.u32()? },
        1 => Entry::Pay { from: r.account()?, to: r.account()?, coins: r.u32()?, why: r.u32()? },
        2 => Entry::Mint { to: r.account()?, coins: r.u32()?, why: r.u32()? },
        3 => Entry::Sink { from: r.account()?, coins: r.u32()?, why: r.u32()? },
        4 => Entry::Made {
            recipe: Recipe::from_u8(r.u8()?)?,
            by: PersonId(r.u32()?),
            inputs: r.list()?,
            outputs: r.list()?,
            tool: match r.u8()? {
                0 => None,
                1 => Some(ThingId(r.u32()?)),
                _ => return None,
            },
            minutes: r.u16()?,
        },
        5 => Entry::Felled { by: PersonId(r.u32()?), at: Pos::new(r.i32()?, r.i32()?), wood: r.u16()? },
        6 => Entry::Eaten { by: PersonId(r.u32()?), kind: r.kind()?, qty: r.u16()? },
        7 => Entry::Spoiled { kind: r.kind()?, qty: r.u16()? },
        8 => Entry::Import { kind: r.kind()?, qty: r.u16()?, to: r.account()? },
        tag @ (9 | 10) => Entry::Moved {
            id: ThingId(r.u32()?), qty: r.u16()?, from: r.owner()?, to: r.owner()?,
            delivered: if tag == 10 { Some(r.kind()?) } else { None },
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Map, Tile};

    const P1: PersonId = PersonId(1);
    const P2: PersonId = PersonId(2);
    const HOME: PlaceId = PlaceId(1);
    const ROOM: At = At::Room(HOME, Pos { x: 2, y: 2 });

    fn town() -> World {
        genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() })
    }

    fn forest() -> Terrain {
        let mut m = Map::new(40, Tile::Grass);
        for x in 0..20 {
            m.set(Pos::new(x, 5), Tile::Tree);
        }
        Terrain::new(m)
    }

    fn dig(l: &Ledger, t: &Things) -> u64 {
        let mut h = Hash64::new();
        l.digest(&mut h);
        t.digest(&mut h);
        h.finish()
    }

    fn starts(t: &Things) -> Vec<(Kind, u32)> {
        KINDS.iter().map(|&k| (k, t.total(k))).collect()
    }

    #[test]
    fn fell_needs_an_axe_and_wears_it() {
        let world = town();
        let mut things = Things::new();
        let mut terrain = forest();
        let mut l = Ledger::new();
        let spade = things.spawn(Kind::Spade, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let p = Pos::new(3, 5);
        let (t0, th0, l0) = (terrain.clone(), things.clone(), l.clone());
        assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, spade, p, 1), Err(No::NoTool));
        assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, ThingId(99), p, 1), Err(No::NoTool));
        assert!(terrain == t0 && dig(&l, &things) == dig(&l0, &th0));
        let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let y = terrain.yield_of(p);
        assert!(y > 0 && !terrain.map().walkable(p));
        let wood = l.fell(&world, &mut things, &mut terrain, P1, axe, p, 1).unwrap();
        assert!(terrain.map().walkable(p));
        assert_eq!(things.get(wood).unwrap().qty, y);
        assert_eq!(things.get(wood).unwrap().at, At::Held(P1));
        assert!(things.get(axe).unwrap().condition < 100);
        assert_eq!(l.entries(), &[Entry::Felled { by: P1, at: p, wood: y }]);
        // The same tile again: the terrain refuses and nothing changes.
        let (t1, d1) = (terrain.clone(), dig(&l, &things));
        assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, axe, p, 1), Err(No::Terrain(world::terrain::Refuse::NotTree)));
        assert!(terrain == t1 && dig(&l, &things) == d1);
        l.reconcile(&things, &[(Kind::Axe, 1), (Kind::Spade, 1)]).unwrap_or_else(|e| panic!("{e}"));
    }

    #[test]
    fn saw_bake_and_missing() {
        let world = town();
        let mut things = Things::new();
        let mut l = Ledger::new();
        let table = things.spawn(Kind::Table, ROOM, 1, Owner::Place(HOME)).unwrap();
        let wood = things.spawn(Kind::Wood, At::On(table), 1, Owner::Place(HOME)).unwrap();
        let saw = things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let before = dig(&l, &things);
        assert_eq!(l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false), Err(No::Missing(Kind::Wood)));
        assert_eq!(dig(&l, &things), before);
        things.spawn(Kind::Wood, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let start = starts(&things);
        let out = l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(things.get(out[0]).unwrap().qty, 3);
        assert_eq!(things.get(out[0]).unwrap().kind, Kind::Plank);
        assert_eq!(things.total(Kind::Wood), 0);
        assert!(things.get(wood).is_none());
        assert!(things.get(saw).unwrap().condition < 100);
        l.reconcile(&things, &start).unwrap();
        // No saw: refused.
        things.spawn(Kind::Wood, At::Held(P2), 2, Owner::Person(P2)).unwrap();
        assert_eq!(l.make(&world, &mut things, Recipe::Saw, P2, ROOM, false), Err(No::NoTool));
        // Bake without an oven.
        things.spawn(Kind::Flour, At::Held(P2), 1, Owner::Person(P2)).unwrap();
        let d = dig(&l, &things);
        assert_eq!(l.make(&world, &mut things, Recipe::Bake, P2, ROOM, false), Err(No::NoTool));
        assert_eq!(dig(&l, &things), d);
        assert_eq!(l.make(&world, &mut things, Recipe::Bake, P2, ROOM, true).map(|v| things.get(v[0]).unwrap().qty), Ok(3));
    }

    #[test]
    fn the_core_recipes_keep_the_numbers_they_had_in_code() {
        // Written out by hand from the code before the recipes came from the pack (wave 3, X6).
        let saw = Recipe::Saw.info();
        assert_eq!(saw.activity, "saw_planks");
        assert_eq!(saw.inputs, &[(Kind::Wood, 2)]);
        assert_eq!(saw.tool, Some(Kind::Saw));
        assert_eq!(saw.outputs, &[(Kind::Plank, 3)]);
        assert_eq!((saw.minutes, saw.wear, saw.oven), (60, 2, false));
        let mill = Recipe::Mill.info();
        assert_eq!(mill.activity, "mill_grain");
        assert_eq!(mill.inputs, &[(Kind::Grain, 2)]);
        assert_eq!(mill.tool, None);
        assert_eq!(mill.outputs, &[(Kind::Flour, 1)]);
        assert_eq!((mill.minutes, mill.wear, mill.oven), (30, 0, false));
        let bake = Recipe::Bake.info();
        assert_eq!(bake.activity, "bake");
        assert_eq!(bake.inputs, &[(Kind::Flour, 1), (Kind::Wood, 1)]);
        assert_eq!(bake.tool, None);
        assert_eq!(bake.outputs, &[(Kind::Loaf, 3)]);
        assert_eq!((bake.minutes, bake.wear, bake.oven), (45, 0, true));
        let stew = Recipe::Stew.info();
        assert_eq!(stew.activity, "craft_act.cook");
        assert_eq!(stew.inputs, &[(Kind::Grain, 1), (Kind::Wood, 1)]);
        assert_eq!(stew.tool, None);
        assert_eq!(stew.outputs, &[(Kind::Stew, 2)]);
        assert_eq!((stew.minutes, stew.wear, stew.oven), (30, 0, false));
        // The indexes of the saved entries and the pack's rows agree.
        assert_eq!(Recipe::all().count(), worldgraph::RECIPES.len());
        assert_eq!(Recipe::all().nth(2), Some(Recipe::Bake));
        assert_eq!(Recipe::of_activity("bake"), Some(Recipe::Bake));
        assert_eq!(Recipe::from_u8(255), None);
        assert_eq!(Recipe::from_u8(3), Some(Recipe::Stew));
    }

    #[test]
    fn gift_records_the_split_without_a_payment() {
        let world = town();
        let mut things = Things::new();
        let mut l = Ledger::new();
        let lot = things.spawn(Kind::Grain, At::Held(P1), 3, Owner::Person(P1)).unwrap();
        let before = dig(&l, &things);
        assert_eq!(l.gift(&world, &mut things, lot, 1, P2, P1), Err(No::NotYours));
        assert_eq!(dig(&l, &things), before);
        let moved = l.gift(&world, &mut things, lot, 1, P1, P2).unwrap();
        assert_ne!(lot, moved);
        assert_eq!(things.get(lot).unwrap().qty, 2);
        assert_eq!(things.get(moved).unwrap().owner, Owner::Person(P2));
        assert!(matches!(l.entries(), [Entry::Moved { id, qty: 1, .. }] if *id == moved));
        l.sell(&world, &mut things, lot, 1, P1, P2, 0, 7).unwrap();
        assert!(matches!(&l.entries()[1..], [Entry::Pay { coins: 0, .. }, Entry::Moved { .. }]));
    }

    #[test]
    fn sell_is_atomic() {
        let world = town();
        let mut things = Things::new();
        let mut l = Ledger::new();
        l.open(Account::Person(P1), 5);
        l.open(Account::Person(P2), 3);
        let grain = things.spawn(Kind::Grain, At::Held(P1), 10, Owner::Person(P1)).unwrap();
        let d = dig(&l, &things);
        assert_eq!(l.sell(&world, &mut things, grain, 4, P1, P2, 4, 7), Err(No::Funds));
        assert_eq!(dig(&l, &things), d);
        assert_eq!(l.sell(&world, &mut things, grain, 4, P2, P1, 1, 7), Err(No::NotYours));
        assert_eq!(l.sell(&world, &mut things, grain, 11, P1, P2, 1, 7), Err(No::Store(Refuse::TooFew)));
        assert_eq!(dig(&l, &things), d);
        l.sell(&world, &mut things, grain, 4, P1, P2, 3, 7).unwrap();
        assert_eq!(l.coins(Account::Person(P1)), 8);
        assert_eq!(l.coins(Account::Person(P2)), 0);
        assert_eq!(things.get(grain).unwrap().qty, 6);
        assert_eq!(things.held_by(P2).len(), 1);
        assert_eq!(things.total(Kind::Grain), 10);
        l.reconcile(&things, &[(Kind::Grain, 10)]).unwrap();
    }

    #[test]
    fn random_operations_reconcile() {
        let world = town();
        let mut things = Things::new();
        let mut terrain = forest();
        let mut l = Ledger::new();
        let accts = [Account::Person(P1), Account::Person(P2), Account::Person(PersonId(3)), Account::Place(HOME), Account::Outside];
        for a in accts {
            l.open(a, 50);
        }
        let table = things.spawn(Kind::Table, ROOM, 1, Owner::Place(HOME)).unwrap();
        things.spawn(Kind::Wood, At::On(table), 5, Owner::Place(HOME)).unwrap();
        things.spawn(Kind::Grain, At::On(table), 5, Owner::Place(HOME)).unwrap();
        things.spawn(Kind::Saw, At::On(table), 1, Owner::Place(HOME)).unwrap();
        for p in 1..=3 {
            things.spawn(Kind::Axe, At::Held(PersonId(p)), 1, Owner::Person(PersonId(p))).unwrap();
            things.spawn(Kind::Grain, At::Held(PersonId(p)), 6, Owner::Person(PersonId(p))).unwrap();
        }
        let start = starts(&things);
        let (mut ok, mut refused, mut minted) = (0, 0, 0u64);
        let imports = [Kind::Grain, Kind::Wood, Kind::Flour, Kind::Loaf, Kind::Axe];
        for step in 0..2000u64 {
            let r = |k: u64, n: u32| kernel::draw_below(7, 3, step, k, 0, n);
            let person = PersonId(1 + r(1, 3));
            let ids = things.ids();
            let pick = ids[r(2, ids.len() as u32) as usize];
            let acct = accts[r(3, 5) as usize];
            let other = accts[r(4, 5) as usize];
            let before = (dig(&l, &things), terrain.clone());
            let res: Result<(), No> = match r(0, 10) {
                0 => l.pay(acct, other, r(5, 40), step as u32),
                1 => {
                    let c = r(5, 20);
                    l.mint(acct, c, 1);
                    minted += c as u64;
                    Ok(())
                }
                2 => l.sink(acct, r(5, 40), 2),
                3 | 4 => l.make(&world, &mut things, Recipe::ALL[r(5, 4) as usize], person, ROOM, r(6, 2) == 0).map(|_| ()),
                5 => l.eat(&world, &mut things, person, pick),
                6 => l.spoil(&mut things, pick, 1 + r(5, 3) as u16),
                7 => {
                    let at = if r(6, 2) == 0 { At::Held(person) } else { ROOM };
                    l.import(&mut things, imports[r(5, 5) as usize], 1 + r(7, 4) as u16, at, Owner::Person(person)).map(|_| ())
                }
                8 => l.sell(&world, &mut things, pick, 1 + r(5, 4) as u16, person, PersonId(1 + r(6, 3)), r(7, 30), 3),
                _ => l.fell(&world, &mut things, &mut terrain, person, pick, Pos::new(r(5, 20) as i32, 5), step as u32).map(|_| ()),
            };
            match res {
                Ok(()) => ok += 1,
                Err(_) => {
                    refused += 1;
                    assert_eq!(before.0, dig(&l, &things), "refused op changed state at {step}");
                    assert!(before.1 == terrain);
                }
            }
            if step % 100 == 0 {
                l.reconcile(&things, &start).unwrap_or_else(|e| panic!("step {step}: {e}"));
                things.check().unwrap();
            }
        }
        l.reconcile(&things, &start).unwrap();
        assert!(ok > 200 && refused > 200, "{ok} {refused}");
        let b = l.balance(&things);
        assert_eq!(b.coins_total, b.coins_declared);
        assert!(minted > 0);
        assert!(l.entries().iter().any(|e| matches!(e, Entry::Made { .. })));
        assert!(l.entries().iter().any(|e| matches!(e, Entry::Felled { .. })));
        assert!(l.entries().iter().any(|e| matches!(e, Entry::Sink { .. })));
    }

    #[test]
    fn eat_refuses_ruined_food() {
        let world = town();
        let mut things = Things::new();
        let mut l = Ledger::new();
        let loaf = things.spawn(Kind::Loaf, At::Held(P1), 2, Owner::Person(P1)).unwrap();
        things.wear(loaf, 100);
        let before = dig(&l, &things);
        assert_eq!(l.eat(&world, &mut things, P1, loaf), Err(No::Store(Refuse::Different)));
        assert_eq!(dig(&l, &things), before);
        assert!(l.entries().is_empty());
        let fresh = things.spawn(Kind::Loaf, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        l.eat(&world, &mut things, P1, fresh).unwrap();
        assert!(matches!(l.entries(), [Entry::Eaten { by: P1, kind: Kind::Loaf, qty: 1 }]));
    }

    #[test]
    fn sell_refuses_an_item_in_a_closed_chest() {
        let world = town();
        let mut things = Things::new();
        let mut l = Ledger::new();
        l.open(Account::Person(P2), 10);
        let barrel = things.spawn(Kind::Barrel, ROOM, 1, Owner::Person(P1)).unwrap();
        let grain = things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Person(P1)).unwrap();
        things.set_open(barrel, false).unwrap();
        let before = dig(&l, &things);
        assert_eq!(l.sell(&world, &mut things, grain, 2, P1, P2, 5, 0), Err(No::Store(Refuse::Closed)));
        assert_eq!(dig(&l, &things), before);
        things.set_open(barrel, true).unwrap();
        l.sell(&world, &mut things, grain, 2, P1, P2, 5, 0).unwrap();
        assert_eq!(things.get(grain).unwrap().owner, Owner::Person(P2));
    }

    #[test]
    fn spoil_refuses_a_tool_and_discard_keeps_the_entry() {
        let mut things = Things::new();
        let mut l = Ledger::new();
        let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let before = dig(&l, &things);
        assert_eq!(l.spoil(&mut things, axe, 1), Err(No::Store(Refuse::Different)));
        assert_eq!(dig(&l, &things), before);
        assert!(l.entries().is_empty());
        l.discard(&mut things, axe, 1).unwrap();
        assert!(matches!(l.entries(), [Entry::Spoiled { kind: Kind::Axe, qty: 1 }]));
        assert!(things.get(axe).is_none());
    }

    #[test]
    fn a_small_chain_is_explained() {
        let world = town();
        let mut things = Things::new();
        let mut terrain = forest();
        let mut l = Ledger::new();
        l.open(Account::Person(P1), 10);
        let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        let start = starts(&things);
        l.fell(&world, &mut things, &mut terrain, P1, axe, Pos::new(1, 5), 1).unwrap(); // 8 wood
        l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap(); // -2 wood, +3 plank
        l.import(&mut things, Kind::Grain, 4, At::Held(P1), Owner::Person(P1)).unwrap();
        l.make(&world, &mut things, Recipe::Mill, P1, ROOM, false).unwrap(); // -2 grain +1 flour
        let loaves = l.make(&world, &mut things, Recipe::Bake, P1, ROOM, true).unwrap(); // -1 flour -1 wood +3 loaf
        l.eat(&world, &mut things, P1, loaves[0]).unwrap();
        l.reconcile(&things, &start).unwrap();
        let b = l.balance(&things);
        let row = |k: Kind| b.kinds.iter().find(|r| r.0 == k).copied().unwrap();
        assert_eq!(row(Kind::Wood), (Kind::Wood, 8, 3, 5));
        assert_eq!(row(Kind::Plank), (Kind::Plank, 3, 0, 3));
        assert_eq!(row(Kind::Grain), (Kind::Grain, 4, 2, 2));
        assert_eq!(row(Kind::Flour), (Kind::Flour, 1, 1, 0));
        assert_eq!(row(Kind::Loaf), (Kind::Loaf, 3, 1, 2));
        assert_eq!((b.coins_total, b.coins_declared), (10, 10));
    }

    #[test]
    fn round_trip_and_digest() {
        let world = town();
        let mut things = Things::new();
        let mut terrain = forest();
        let mut l = Ledger::new();
        l.open(Account::Person(P1), 10);
        l.open(Account::Outside, 0);
        l.mint(Account::Place(HOME), 5, 9);
        l.pay(Account::Person(P1), Account::Outside, 4, 1).unwrap();
        l.sink(Account::Place(HOME), 2, 2).unwrap();
        let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
        l.fell(&world, &mut things, &mut terrain, P1, axe, Pos::new(0, 5), 1).unwrap();
        l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap();
        let g = l.import(&mut things, Kind::Grain, 3, At::Held(P1), Owner::Nobody).unwrap();
        l.spoil(&mut things, g, 1).unwrap();
        l.sell(&world, &mut things, g, 1, P1, P2, 0, 0).unwrap_or(());
        let mut bytes = Vec::new();
        l.encode(&mut bytes);
        let back = Ledger::decode(&bytes).unwrap();
        assert!(back == l);
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        l.digest(&mut a);
        back.digest(&mut b);
        assert_eq!(a.finish(), b.finish());
        let mut again = Vec::new();
        back.encode(&mut again);
        assert_eq!(bytes, again);
        assert!(Ledger::decode(&bytes[..bytes.len() - 1]).is_none());
        let mut c = Hash64::new();
        Ledger::new().digest(&mut c);
        assert_ne!(a.finish(), c.finish());
    }
}
