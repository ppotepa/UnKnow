//! The physical and economic side of a living town, in one owner.
//!
//! `Living` holds the objects (`Things`), the mutable terrain (`Terrain`) and the
//! ledger (`Ledger`), seeded from the generated world. Once per day `Living::day`
//! lets residents eat real food and work at their trades on real inputs with real
//! tools. Nothing refills itself: every quantity that changes is one ledger entry,
//! and `reconcile` explains the whole store by those entries.
//!
//! The daily order, which is fixed:
//!
//! 1. hunger rises for everyone (a physical need, not an emotion);
//! 2. in id order each person who is hungry enough eats one meal: food held, or lying
//!    at home or at their workplace and theirs to take, else a meal bought at the
//!    nearest tavern counter with coins (`Ledger::sell`, goods and coins together);
//!    a person with neither food nor coins stays hungry;
//! 3. the farmer harvests grain, on harvest days only, with a spade, and carries it to
//!    the tavern barrel and the farm chest (declared as an import from the fields);
//! 4. the forester (the holder of an axe) fells the nearest mature tree reachable on
//!    foot from the workshop within `FOREST_REACH` steps, hauls the wood to the tavern
//!    woodpile and the workshop, and a sapling is set where the tree stood;
//! 5. each carpenter saws wood into planks;
//! 6. the tavern cook mills grain, bakes flour with wood for fuel in the oven, and
//!    stocks the counter, where the host sells;
//! 7. terrain grows; saplings that reached full size are counted as regrown.
//!
//! Anyone who lacks an input or a tool is listed in `idle_for_lack`. Tools wear in the
//! ledger's recipes, in felling and in harvesting. A second call for the same day, or
//! an earlier one, does nothing. Each work step is chosen by a small named function
//! (`axe_holder`, `cook_of`, `seller_of`, `is_harvest_day`) so that minds can take the
//! choice over later through intents.

use crate::ledger::{Account, Ledger, No, Recipe, KINDS};
use kernel::hash::Hash64;
use kernel::{draw_below, PersonId, PlaceId};
use world::terrain::{Edit, Terrain, MATURE};
use world::things::{At, Kind, Owner, ThingId, Things};
use world::rooms::{self, Furn};
use world::{PlaceKind, Pos, Tile, World};

/// Hunger a day adds.
const RISE: u8 = 25;
/// Hunger one meal takes away.
const MEAL: u8 = 50;
/// Hunger from which a person looks for a meal.
pub(crate) const WANTS_MEAL: u8 = 25;
/// Hunger from which a person is listed as hungry (`LivingReport::hungry`, and the headless run's
/// `hungry` line of packet 2S9).
pub const HUNGRY: u8 = 60;
/// Coins a meal costs at the tavern.
const PRICE: u32 = 2;
/// Meals' worth of coins a person keeps back before buying food to take home.
const KEEP_COINS: u32 = 4;
/// Steps on foot from the workshop within which the forester looks for trees.
const FOREST_REACH: u32 = 40;
/// Grain a person is given in a month of harvests (packet 2S9). Everyone eats a meal a day, because
/// a meal is due from hunger `WANTS_MEAL` = `RISE` and a meal takes more than a day's rise; a
/// stew gives two meals for a grain and a loaf three for two, so a meal costs about 0.6 grain and
/// 18 grain a person feed a month. With a margin of a third the fields are sized from this and
/// from the number of people, not from a fixed yield, so a larger town sows more.
const GRAIN_PER_PERSON: u32 = 24;
/// Days of a month on which grain is harvested (see `is_harvest_day`).
const HARVEST_DAYS: u32 = 6;
/// Most felled trees a day: the forester cuts while the stock of wood is below `wood_target`.
const MAX_FELLS: u32 = 4;
/// Planks in the workshop from which the carpenter stops sawing: nothing uses more yet.
pub(crate) const PLANK_CAP: u32 = 12;
/// A stream of draws of this module.
const STREAM: u16 = 0x4C56;

/// What one day brought.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LivingReport {
    pub day: u32,
    pub eaten: u32,
    /// Of `eaten`, the meals taken from the household's own store at home.
    pub eaten_home: u32,
    /// Times the cook could not fire the oven for want of a place on the surfaces while the counter was short.
    pub blocked: u32,
    pub hungry: Vec<PersonId>,
    pub made: Vec<(PersonId, Recipe)>,
    pub felled: Vec<(PersonId, Pos)>,
    pub idle_for_lack: Vec<(PersonId, Kind)>,
    pub regrown: u32,
    /// People who wanted a meal, had no food of their own and could not pay the price.
    pub broke: u32,
}

/// A resource a paired control removes at day 0 (`--without`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Without {
    Axe,
    Spade,
    /// Loaves, stews and grain.
    Food,
    Wood,
}

impl Without {
    pub fn name(self) -> &'static str {
        match self {
            Without::Axe => "axe",
            Without::Spade => "spade",
            Without::Food => "food",
            Without::Wood => "wood",
        }
    }

    pub fn parse(word: &str) -> Option<Without> {
        [Without::Axe, Without::Spade, Without::Food, Without::Wood].into_iter().find(|w| w.name() == word)
    }

    fn kinds(self) -> &'static [Kind] {
        match self {
            Without::Axe => &[Kind::Axe],
            Without::Spade => &[Kind::Spade],
            Without::Food => &[Kind::Loaf, Kind::Stew, Kind::Grain],
            Without::Wood => &[Kind::Wood],
        }
    }
}

/// Objects, terrain and ledger of the town.
#[derive(Clone, Debug)]
pub struct Living {
    pub things: Things,
    pub terrain: Terrain,
    pub ledger: Ledger,
    last: Option<u32>,
    hunger: Vec<u8>,
    job: Vec<PlaceId>,
    ovens: Vec<PlaceId>,
    seen_rev: u32,
    start: Vec<(Kind, u32)>,
    /// Length of the ledger when wages were last paid: the entries after it are the day's takings.
    /// Not saved (a loaded town starts a new count at its first wage day).
    wage_mark: usize,
    /// Whether the society's coins have been taken into the ledger (`Life::one_purse`, packet 3S10).
    pub(crate) adopted: bool,
    /// Each person's coins as of the last settling: what ledger and holdings agreed on.
    pub(crate) seen: Vec<u32>,
    /// What the last day brought, for a reader who wants it after `Life::morning` (packet 6S11); not hashed, not saved.
    pub last_report: LivingReport,
    /// People who have left the town (`--remove-person`, E-08): they eat, work and cook no more.
    gone: Vec<PersonId>,
}

// --- Choices that minds will take over later -------------------------------------------

/// Who fells trees: a forester, else the warden, else a farmer.
pub fn axe_holder(world: &World) -> Option<PersonId> {
    ["forester", "warden", "farmer"]
        .iter()
        .find_map(|t| world.people.iter().find(|p| p.trade == *t).map(|p| p.id))
}

/// The recipes a tavern cook tries, in the order of the pack's `cook` lines (game.txt). The executor (`Living::cook`)
/// and the answers about what a cook is doing (`answers::making`) both read this list, so a recipe the pack adds is
/// run and told of alike. The mill, which a bake runs for its flour, is not in it unless the pack lists it.
pub(crate) fn cook_recipes() -> Vec<Recipe> {
    worldgraph::COOK_ORDER.iter().filter_map(|a| Recipe::of_activity(a)).collect()
}

/// Who cooks at a tavern: its cook, else its host, else anyone who works there.
pub fn cook_of(world: &World, job: &[PlaceId], tavern: PlaceId) -> Option<PersonId> {
    worker_of(world, job, tavern, &["cook", "host"])
}

/// Who sells at a tavern counter: its host, else its cook, else anyone who works there.
pub fn seller_of(world: &World, job: &[PlaceId], tavern: PlaceId) -> Option<PersonId> {
    worker_of(world, job, tavern, &["host", "cook"])
}

fn worker_of(world: &World, job: &[PlaceId], at: PlaceId, trades: &[&str]) -> Option<PersonId> {
    let here = |p: &&world::Person| job.get(p.id.index()) == Some(&at);
    trades
        .iter()
        .find_map(|t| world.people.iter().filter(here).find(|p| p.trade == *t).map(|p| p.id))
        .or_else(|| world.people.iter().find(|p| here(p)).map(|p| p.id))
}

/// The days of the year on which grain is harvested: the last six of every thirty.
pub fn is_harvest_day(day: u32) -> bool {
    day % 30 >= 24
}

/// Grain each farmer brings in on a harvest day: the fields are sized to the town, so that the
/// harvest days of a month together give `GRAIN_PER_PERSON` a person (packet 2S9: a fixed six
/// grain a farmer gave about a third of what thirty people eat).
pub fn harvest_yield(world: &World) -> u16 {
    let farmers = world.people.iter().filter(|p| p.trade == "farmer").count() as u32;
    let total = world.people.len() as u32 * GRAIN_PER_PERSON;
    total.div_ceil((farmers * HARVEST_DAYS).max(1)).clamp(1, u32::from(u16::MAX)) as u16
}

/// Most times the cook fires the oven in a day: one run for every two people (packet 2S9: once a
/// day fed one person in thirty). A run is a loaf run (three meals) or a stew run (two).
pub fn cook_runs(world: &World) -> u16 {
    (world.people.len() / 2).clamp(4, 60) as u16
}

/// Meals the counter is stocked up to: two days of eating, so that a day's baking can fall short
/// and the households can still buy bread to take home.
fn meals_wanted(world: &World) -> u32 {
    2 * world.people.len() as u32
}

/// Grain the tavern barrel is kept at from the farms' chests, every day: what the cook can use
/// in a day (a run of the mill takes two grain).
fn grain_keep(world: &World) -> u32 {
    2 * u32::from(cook_runs(world))
}

/// Wood the oven's pile is kept at before any goes to the saw (packet 2S7: the saw took it all):
/// a day's firing, one wood to every run of the cook.
fn wood_keep(world: &World) -> u32 {
    u32::from(cook_runs(world)) + 2
}

/// Wood the town keeps in store: three days of firing. The forester fells while it is less.
pub(crate) fn wood_target(world: &World) -> u32 {
    3 * u32::from(cook_runs(world))
}

/// Coins a person of a trade starts with when no holdings are known.
fn default_coins(trade: &str) -> u32 {
    match trade {
        "host" | "keeper" => 40,
        "cook" => 30,
        "smith" | "carpenter" => 25,
        "farmer" | "clerk" => 20,
        "warden" => 15,
        _ => 10,
    }
}

fn edible(kind: Kind) -> bool {
    matches!(kind, Kind::Loaf | Kind::Stew)
}

/// The tiles of one kind of furniture in a place's room, in the order the room draws them.
fn furniture(world: &World, place: PlaceId, f: Furn) -> Vec<Pos> {
    rooms::lay(world, place).furniture.into_iter().filter(|t| t.0 == f).map(|t| t.1).collect()
}

/// A free floor tile of a place's room, by number: where goods lie that stand on no furniture.
fn spot(world: &World, place: PlaceId, n: i32) -> Pos {
    let spots = rooms::lay(world, place).spots;
    spots[n as usize % spots.len().max(1)]
}

impl Living {
    /// A person leaves the town (`--remove-person`, E-08): from now they eat, work and cook no more.
    pub fn remove_person(&mut self, who: PersonId) {
        if !self.gone.contains(&who) {
            self.gone.push(who);
        }
    }

    /// Whether a person has left the town.
    pub fn is_gone(&self, who: PersonId) -> bool {
        self.gone.contains(&who)
    }

    pub fn return_person(&mut self, who: PersonId) {
        self.gone.retain(|id| *id != who);
    }

    pub fn is_resident(&self, who: PersonId) -> bool {
        who.index() < self.hunger.len() && !self.is_gone(who)
    }

    pub fn hungry_residents<'a>(&'a self, world: &'a World) -> impl Iterator<Item = PersonId> + 'a {
        world.people.iter().map(|person| person.id).filter(move |&who| self.is_resident(who) && self.hunger(who) >= HUNGRY)
    }

    pub fn hunger_count(&self, world: &World) -> (usize, usize) {
        (self.hungry_residents(world).count(), world.people.iter().filter(|person| self.is_resident(person.id)).count())
    }

    /// Furnishes the town from the generated world. Everything spawned is logged as an
    /// import, so `reconcile` holds from the first moment.
    pub fn seed(world: &World, seed: u64) -> Living {
        // a pack's recipe that names a kind the code lacks is a mistake of the pack: stop before the first day
        if let Err(e) = Recipe::check_table() {
            panic!("the recipes of the pack cannot be run: {e}");
        }
        let n = world.people.len();
        let mut l = Living {
            things: Things::new(),
            terrain: Terrain::new(world.map.clone()),
            ledger: Ledger::new(),
            last: None,
            hunger: vec![0; n],
            job: world.people.iter().map(|p| p.work).collect(),
            ovens: Vec::new(),
            seen_rev: 0,
            start: Vec::new(),
            wage_mark: 0,
            adopted: false,
            seen: Vec::new(),
            last_report: LivingReport::default(),
            gone: Vec::new(),
        };
        for p in &world.people {
            l.ledger.open(Account::Person(p.id), default_coins(&p.trade));
            l.hunger[p.id.index()] = 10 + draw_below(seed, STREAM, p.id.0 as u64, 0, 0, 20) as u8;
        }
        for place in &world.places {
            l.furnish(world, seed, place.id, place.kind);
        }
        for p in &world.people {
            let held = match p.trade.as_str() {
                "carpenter" => vec![Kind::Saw, Kind::Hammer],
                "smith" => vec![Kind::Hammer],
                "farmer" => vec![Kind::Spade],
                _ => Vec::new(),
            };
            for k in held {
                l.put(k, At::Held(p.id), 1, Owner::Person(p.id));
            }
        }
        if let Some(who) = axe_holder(world) {
            l.put(Kind::Axe, At::Held(who), 1, Owner::Person(who));
        }
        l
    }

    fn put(&mut self, kind: Kind, at: At, qty: u16, owner: Owner) -> Option<ThingId> {
        self.ledger.import(&mut self.things, kind, qty, at, owner).ok()
    }

    /// Seeds one piece of furniture of kind `kind` at each place of the room's `f` furniture, owned
    /// by the place, and returns the things in the order the room draws them.
    fn stand(&mut self, world: &World, id: PlaceId, f: Furn, kind: Kind, limit: usize) -> Vec<ThingId> {
        let place = Owner::Place(id);
        furniture(world, id, f).into_iter().take(limit).filter_map(|p| self.put(kind, At::Room(id, p), 1, place)).collect()
    }

    fn furnish(&mut self, world: &World, seed: u64, id: PlaceId, kind: PlaceKind) {
        let place = Owner::Place(id);
        match kind {
            PlaceKind::Tavern => {
                self.ovens.push(id);
                let seller = seller_of(world, &self.job, id).map_or(place, Owner::Person);
                let tables = self.stand(world, id, Furn::Table, Kind::Table, usize::MAX);
                for _ in 0..2 {
                    if let Some(&t) = tables.first() {
                        self.put(Kind::Bowl, At::On(t), 1, place);
                    }
                    if let Some(&t) = tables.get(1) {
                        self.put(Kind::Cup, At::On(t), 1, place);
                    }
                }
                let counters = self.stand(world, id, Furn::Counter, Kind::Counter, usize::MAX);
                if let Some(&c) = counters.first() {
                    self.put(Kind::Loaf, At::On(c), 8, seller);
                }
                let barrels = self.stand(world, id, Furn::Barrel, Kind::Barrel, usize::MAX);
                if let Some(&b) = barrels.first() {
                    self.put(Kind::Grain, At::In(b), 10, place);
                }
                for &b in &barrels {
                    let _ = self.things.set_open(b, false);
                }
                self.put(Kind::Wood, At::Room(id, spot(world, id, 4)), 4, place);
                // A notebook left on a table by one of the regulars.
                let regulars: Vec<PersonId> = world
                    .people
                    .iter()
                    .filter(|p| p.routine.iter().any(|s| s.place == id) || self.job[p.id.index()] == id)
                    .map(|p| p.id)
                    .collect();
                let pool = if regulars.is_empty() { world.people.iter().map(|p| p.id).collect() } else { regulars };
                if let (Some(&t), false) = (tables.first(), pool.is_empty()) {
                    let who = pool[draw_below(seed, STREAM, id.0 as u64, 1, 0, pool.len() as u32) as usize];
                    self.put(Kind::Notebook, At::On(t), 1, Owner::Person(who));
                }
            }
            PlaceKind::Workshop => {
                // The first bench of the room is the town's work table.
                if let Some(&bench) = self.stand(world, id, Furn::Bench, Kind::Table, 1).first() {
                    self.put(Kind::Saw, At::On(bench), 1, place);
                    self.put(Kind::Hammer, At::On(bench), 1, place);
                    self.put(Kind::Plank, At::On(bench), 3, place);
                }
                self.put(Kind::Wood, At::Room(id, spot(world, id, 4)), 6, place);
            }
            PlaceKind::Store => {
                let owner = worker_of(world, &self.job, id, &["keeper", "clerk"]).map_or(place, Owner::Person);
                // A shelf at every shelf of the room; the goods lie along it, one stack to a shelf.
                let shelves = self.stand(world, id, Furn::Shelf, Kind::Shelf, usize::MAX);
                let goods = [(Kind::Lamp, 1), (Kind::Lamp, 1), (Kind::Cup, 1), (Kind::Cup, 1), (Kind::Basket, 1), (Kind::Seed, 4)];
                for (&(k, n), &shelf) in goods.iter().zip(&shelves) {
                    self.put(k, At::On(shelf), n, owner);
                }
            }
            PlaceKind::Farm => {
                let at = Pos::new(rooms::lay(world, id).w - 2, 2);
                if let Some(chest) = self.put(Kind::Chest, At::Room(id, at), 1, place) {
                    // Last season's grain: the town's share of the twenty-four days to the first
                    // harvest (day 24), divided among the farms (packet 2S9: forty grain did not
                    // last fifteen days).
                    let farms = world.places.iter().filter(|p| p.kind == PlaceKind::Farm).count().max(1) as u32;
                    let grain = (world.people.len() as u32 * GRAIN_PER_PERSON * 24 / 30).div_ceil(farms);
                    self.put(Kind::Grain, At::In(chest), grain.clamp(1, u32::from(u16::MAX)) as u16, place);
                    self.put(Kind::Seed, At::In(chest), 6, place);
                }
            }
            PlaceKind::Home => {
                let residents = world.people.iter().filter(|p| p.home == id).count() as u16;
                if residents == 0 {
                    return;
                }
                self.stand(world, id, Furn::Table, Kind::Table, 1);
                // A chest by the hearth: the room draws none, but it lies on a free floor tile.
                let at = Pos::new(rooms::lay(world, id).w - 2, 2);
                if let Some(chest) = self.put(Kind::Chest, At::Room(id, at), 1, place) {
                    self.put(Kind::Loaf, At::In(chest), 3 * residents, place);
                }
            }
            _ => {}
        }
    }

    /// Removes every thing of the kinds `what` names, each removal logged as `Spoiled`
    /// so `reconcile` still holds. Call it at day 0, before anything has happened.
    pub fn without(&mut self, what: Without) {
        for id in self.things.ids() {
            let Some(t) = self.things.get(id).copied() else { continue };
            if what.kinds().contains(&t.kind) {
                let _ = self.ledger.discard(&mut self.things, id, t.qty);
            }
        }
    }

    /// Sets a person's hunger (the dialogue lab's `need hunger=N`), clamped to 100.
    pub fn set_hunger(&mut self, who: PersonId, v: u8) {
        if let Some(h) = self.hunger.get_mut(who.index()) {
            *h = v.min(100);
        }
    }

    /// Hunger of a person, 0 (fed) to 100.
    pub fn hunger(&self, who: PersonId) -> u8 {
        self.hunger.get(who.index()).copied().unwrap_or(0)
    }

    /// True when terrain changed since the last `take_terrain_change`.
    pub fn changed_terrain(&self) -> bool {
        self.terrain.rev() != self.seen_rev
    }

    /// Like `changed_terrain`, and marks the change as seen.
    pub fn take_terrain_change(&mut self) -> bool {
        let c = self.changed_terrain();
        self.seen_rev = self.terrain.rev();
        c
    }

    /// Coins paid in the whole run, grouped for the trace: into a host from others, out of a host to
    /// others, and all other payments, as (count, coins) each.
    pub fn pay_summary(&self, world: &World) -> [(u32, u64); 3] {
        let hosts: Vec<PersonId> = self.ovens.iter().filter_map(|&t| seller_of(world, &self.job, t)).collect();
        let mut out = [(0u32, 0u64); 3];
        for e in self.ledger.entries() {
            if let crate::ledger::Entry::Pay { from, to, coins, .. } = e {
                let i = match (from, to) {
                    (Account::Person(f), Account::Person(t)) if hosts.contains(t) && !hosts.contains(f) => 0,
                    (Account::Person(f), Account::Person(t)) if hosts.contains(f) && !hosts.contains(t) => 1,
                    _ => 2,
                };
                out[i].0 += 1;
                out[i].1 += u64::from(*coins);
            }
        }
        out
    }

    /// One line of the food chain for the headless run's trace (packet S): food for sale at the taverns,
    /// food at homes and in hands, grain at the tavern barrel and elsewhere, flour, wood, the host's
    /// coins, the coins of the poorest and of the median person, how many cannot pay a meal.
    pub fn trace(&self, world: &World) -> String {
        let (mut sale, mut home, mut held, mut other) = (0u32, 0u32, 0u32, 0u32);
        let (mut g_bar, mut g_farm, mut g_other, mut flour, mut wood) = (0u32, 0u32, 0u32, 0u32, 0u32);
        for id in self.things.ids() {
            let Some(t) = self.things.get(id) else { continue };
            let q = u32::from(t.qty);
            let root = self.things.root(id);
            let tavern = |pl: PlaceId| world.place(pl).kind == PlaceKind::Tavern;
            match t.kind {
                Kind::Loaf | Kind::Stew => match root {
                    At::Room(pl, _) if tavern(pl) && matches!(t.at, At::On(_)) && matches!(t.owner, Owner::Person(_)) => sale += q,
                    At::Room(pl, _) if world.people.iter().any(|p| p.home == pl) => home += q,
                    At::Held(_) => held += q,
                    _ => other += q,
                },
                Kind::Grain => match root {
                    At::Room(pl, _) if tavern(pl) => g_bar += q,
                    At::Room(pl, _) if world.people.iter().any(|p| p.work == pl && p.trade == "farmer") => g_farm += q,
                    _ => g_other += q,
                },
                Kind::Flour => flour += q,
                Kind::Wood => wood += q,
                _ => {}
            }
        }
        let mut coins: Vec<u32> = world.people.iter().map(|p| self.ledger.coins(Account::Person(p.id))).collect();
        let total: u32 = coins.iter().sum();
        let host = world.people.iter().filter_map(|p| (p.trade == "host").then(|| self.ledger.coins(Account::Person(p.id)))).max().unwrap_or(0);
        coins.sort_unstable();
        let broke = coins.iter().filter(|&&c| c < PRICE).count();
        let hungry = self.hungry_residents(world).count();
        format!(
            "sale {sale} home {home} held {held} other {other} | grain barrel {g_bar} farms {g_farm} else {g_other} flour {flour} wood {wood} | coins {total} host {host} min {} med {} broke {broke} | hungry {hungry}",
            coins.first().copied().unwrap_or(0),
            coins.get(coins.len() / 2).copied().unwrap_or(0)
        )
    }

    /// Whether the objects and the ledger agree with each other and with themselves.
    pub fn reconcile(&self) -> Result<(), String> {
        self.things.check().map_err(|e| e.to_string())?;
        self.ledger.reconcile(&self.things, &self.start)
    }

    /// Lets one day pass. See the module comment for the order.
    pub fn day(&mut self, world: &World, day: u32, _seed: u64) -> LivingReport {
        let mut rep = LivingReport { day, ..LivingReport::default() };
        if self.last.is_some_and(|d| d >= day) {
            return rep;
        }
        self.last = Some(day);
        for person in &world.people {
            if self.is_resident(person.id) {
                let hunger = &mut self.hunger[person.id.index()];
                *hunger = hunger.saturating_add(RISE).min(100);
            }
        }
        self.meals(world, day, &mut rep);
        self.harvest(world, day, &mut rep);
        self.fell_trees(world, day, &mut rep);
        self.saw_planks(world, &mut rep);
        self.cook(world, &mut rep);
        self.pay_wages(world, day);
        let before = self.mature();
        self.terrain.grow(day);
        rep.regrown = self.mature().saturating_sub(before);
        rep.hungry = self.hungry_residents(world).collect();
        self.last_report = rep.clone();
        rep
    }

    /// Which places may spare goods for a hand to carry (packet 6S11): the stores of homes and
    /// farms. Never a store or shop (its stock is for sale), a tavern (its oven's inputs and its
    /// counter), a workshop (recipe inputs and tools) or any place with an oven.
    fn may_spare(&self, world: &World, p: PlaceId) -> bool {
        !self.ovens.contains(&p) && world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm))
    }

    /// A real transfer (packet 6S11): `qty` of `kind` leaves a place that holds it in surplus and
    /// lands at `to`, as one ledger move between owners (not an import). Only stackable goods, only
    /// from places that `may_spare` them, and the source keeps `keep`. Returns how many moved, 0 when no place can spare any.
    pub fn transfer_goods(&mut self, world: &World, kind: Kind, qty: u16, to: PlaceId, keep: u16) -> u16 {
        let spots = world::rooms::lay(world, to).spots;
        let Some(&pos) = spots.get(4 % spots.len().max(1)) else { return 0 };
        let mut best: Option<(u16, ThingId, PlaceId)> = None;
        for id in self.things.ids() {
            let Some(t) = self.things.get(id).copied() else { continue };
            if t.kind != kind || !t.kind.info().stacks {
                continue;
            }
            let (Owner::Place(src), At::Room(root, _)) = (t.owner, self.things.root(id)) else { continue };
            if src != root || src == to || !self.may_spare(world, src) {
                continue;
            }
            let spare = t.qty.saturating_sub(keep);
            if spare > 0 && best.is_none_or(|b| spare > b.0) {
                best = Some((spare, id, src));
            }
        }
        let Some((spare, id, src)) = best else { return 0 };
        let take = qty.min(spare);
        let whole = self.things.get(id).is_some_and(|t| take >= t.qty);
        let snap = self.things.clone();
        let at = At::Room(to, pos);
        let moved = if whole { self.things.move_to(id, at).map(|_| id) } else { self.things.split(id, take, at) };
        let moved = moved.and_then(|m| self.things.set_owner(m, Owner::Place(to)).map(|_| m));
        match moved {
            Ok(m) => {
                self.ledger.record_move(m, take, Owner::Place(src), Owner::Place(to));
                take
            }
            Err(_) => {
                self.things = snap;
                0
            }
        }
    }

    fn mature(&self) -> u32 {
        self.terrain.trees().iter().filter(|t| t.size == MATURE).count() as u32
    }

    // --- Eating ------------------------------------------------------------------------

    fn meals(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        for p in &world.people {
            if !self.is_resident(p.id) {
                continue;
            }
            if self.hunger(p.id) < WANTS_MEAL {
                self.provision_home(world, p, day);
                continue;
            }
            let own = self.eat_own(world, p);
            if own.is_some() || self.buy_meal(world, p, day) {
                let h = &mut self.hunger[p.id.index()];
                *h = h.saturating_sub(MEAL);
                rep.eaten += 1;
                rep.eaten_home += u32::from(own == Some(true));
            } else if self.ledger.coins(Account::Person(p.id)) < PRICE {
                rep.broke += 1;
            }
            self.provision_home(world, p, day);
        }
    }

    /// The closed containers around a thing, innermost first; `None` when the chain is broken.
    fn closed_around(&self, id: ThingId) -> Option<Vec<ThingId>> {
        let mut closed = Vec::new();
        let mut cur = self.things.get(id).map(|t| t.at);
        for _ in 0..16 {
            match cur {
                Some(At::In(p)) | Some(At::On(p)) => {
                    let t = self.things.get(p)?;
                    if t.kind.info().openable && !t.open {
                        closed.push(p);
                    }
                    cur = Some(t.at);
                }
                _ => return Some(closed),
            }
        }
        None
    }

    /// Takes one of a food stack into the hands of `who`.
    fn take_one(&mut self, id: ThingId, who: PersonId) -> Option<ThingId> {
        let t = *self.things.get(id)?;
        if t.qty > 1 {
            self.things.split(id, 1, At::Held(who)).ok()
        } else {
            self.things.move_to(id, At::Held(who)).ok()?;
            Some(id)
        }
    }

    /// A person eats what they hold, or what lies at home or at work and is theirs to take. A
    /// closed container of their own home does not hide food from them: they open it, take one and
    /// close it again, as the shop's keeper does (packet W9: the bread bought for the household was
    /// shut in the home chest and nobody ate it). Gives `Some(true)` when the meal came from home.
    fn eat_own(&mut self, world: &World, p: &world::Person) -> Option<bool> {
        let work = self.job[p.id.index()];
        let found = self.things.ids().into_iter().find(|&id| {
            let Some(t) = self.things.get(id) else { return false };
            if !edible(t.kind) {
                return false;
            }
            let Some(closed) = self.closed_around(id) else { return false };
            match self.things.root(id) {
                At::Held(w) => w == p.id && closed.is_empty(),
                At::Room(pl, _) if pl == p.home || pl == work => {
                    (closed.is_empty() || pl == p.home)
                        && match t.owner {
                            Owner::Person(o) => o == p.id,
                            Owner::Place(o) => o == pl,
                            Owner::Nobody => true,
                        }
                }
                _ => false,
            }
        })?;
        let at_home = matches!(self.things.root(found), At::Room(pl, _) if pl == p.home);
        let closed = self.closed_around(found).unwrap_or_default();
        for &c in &closed {
            let _ = self.things.set_open(c, true);
        }
        let one = self.take_one(found, p.id);
        for &c in &closed {
            let _ = self.things.set_open(c, false);
        }
        self.ledger.eat(world, &mut self.things, p.id, one?).ok().map(|_| at_home)
    }

    fn buy_meal(&mut self, world: &World, p: &world::Person, day: u32) -> bool {
        match self.buy_food(world, p, day) {
            Some(bought) => self.ledger.eat(world, &mut self.things, p.id, bought).is_ok(),
            None => false,
        }
    }

    /// Buys one food thing at the nearest tavern counter; it is then in the buyer's hands.
    fn buy_food(&mut self, world: &World, p: &world::Person, day: u32) -> Option<ThingId> {
        if self.ledger.coins(Account::Person(p.id)) < PRICE {
            return None;
        }
        let from = world.place(p.home).entry;
        let mut best: Option<(u32, ThingId, PersonId)> = None;
        for id in self.things.ids() {
            let Some(t) = self.things.get(id) else { continue };
            let (Owner::Person(seller), At::On(_)) = (t.owner, t.at) else { continue };
            if !edible(t.kind) || seller == p.id {
                continue;
            }
            let At::Room(pl, _) = self.things.root(id) else { continue };
            if world.place(pl).kind != PlaceKind::Tavern {
                continue;
            }
            let d = from.steps_to(world.place(pl).entry);
            if best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, id, seller));
            }
        }
        let (_, item, seller) = best?;
        self.ledger.sell(world, &mut self.things, item, 1, seller, p.id, PRICE, day).ok()?;
        self.things.held_by(p.id).into_iter().find(|&i| self.things.get(i).is_some_and(|t| edible(t.kind)))
    }

    /// A person who has eaten and has coins to spare buys one more meal at the counter and sets it
    /// in the chest at home, so that a household holds a meal for each of its members and the
    /// tavern is not the only kitchen (packet 2S9). Only the counter's surplus over a day's
    /// eating is sold this way, so that nobody goes hungry for it.
    fn provision_home(&mut self, world: &World, p: &world::Person, day: u32) {
        if self.ledger.coins(Account::Person(p.id)) < PRICE * KEEP_COINS {
            return;
        }
        let residents = world.people.iter().filter(|q| q.home == p.home).count() as u32;
        let Some(chest) = self.find_at(Kind::Chest, p.home) else { return };
        let at_home = |l: &Living| l.total_at(Kind::Loaf, p.home) + l.total_at(Kind::Stew, p.home);
        let on_sale = |l: &Living| l.ovens.iter().map(|&t| l.for_sale(t)).sum::<u32>();
        if at_home(self) >= residents || on_sale(self) <= world.people.len() as u32 {
            return;
        }
        let Some(bought) = self.buy_food(world, p, day) else { return };
        let _ = self.things.set_open(chest, true);
        let kept = self.carry(bought, u16::MAX, At::In(chest), Owner::Place(p.home));
        let _ = self.things.set_open(chest, false);
        if !kept {
            // No room: it is eaten, as it would have been at the counter.
            let _ = self.ledger.eat(world, &mut self.things, p.id, bought);
        }
    }

    // --- Moving and tidying stacks -------------------------------------------------------

    /// Folds a new stack into an equal one lying at the same spot, if there is one.
    fn absorb(&mut self, id: ThingId) -> ThingId {
        let Some(t) = self.things.get(id).copied() else { return id };
        if !t.kind.info().stacks {
            return id;
        }
        let other = self.things.ids().into_iter().find(|&o| {
            o != id && self.things.get(o).is_some_and(|u| u.kind == t.kind && u.at == t.at && u.owner == t.owner && u.condition == t.condition)
        });
        match other {
            Some(o) if self.things.merge(id, o).is_ok() => o,
            _ => id,
        }
    }

    /// Moves `qty` of a stack to `to` under `owner`, joining a stack that is already there.
    fn carry(&mut self, id: ThingId, qty: u16, to: At, owner: Owner) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        let moved = if qty < t.qty { self.things.split(id, qty, to).ok() } else { self.things.move_to(id, to).ok().map(|_| id) };
        let Some(m) = moved else { return false };
        if self.things.set_owner(m, owner).is_err() {
            return false;
        }
        self.absorb(m);
        true
    }

    fn find_at(&self, kind: Kind, place: PlaceId) -> Option<ThingId> {
        self.things.ids().into_iter().find(|&id| {
            self.things.get(id).is_some_and(|t| t.kind == kind) && matches!(self.things.root(id), At::Room(p, _) if p == place)
        })
    }

    fn total_at(&self, kind: Kind, place: PlaceId) -> u32 {
        self.things
            .ids()
            .into_iter()
            .filter_map(|id| self.things.get(id))
            .filter(|t| t.kind == kind && matches!(self.things.root(t.id), At::Room(p, _) if p == place))
            .map(|t| t.qty as u32)
            .sum()
    }

    /// Food lying on a surface of a tavern: the only food that can be bought there (a loaf in the
    /// barrel is not for sale, packet W9), and owned by a person: `buy_food` buys only from one.
    fn for_sale(&self, tavern: PlaceId) -> u32 {
        self.things
            .ids()
            .into_iter()
            .filter_map(|id| self.things.get(id))
            .filter(|t| edible(t.kind) && matches!(t.owner, Owner::Person(_)) && matches!(t.at, At::On(_)) && matches!(self.things.root(t.id), At::Room(p, _) if p == tavern))
            .map(|t| u32::from(t.qty))
            .sum()
    }

    // --- Work --------------------------------------------------------------------------

    fn harvest(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        self.supply_grain(world);
        if !is_harvest_day(day) {
            return;
        }
        let yield_each = harvest_yield(world);
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "farmer" && !gone.contains(&p.id)) {
            let spade = self.tool_of(p.id, Kind::Spade);
            let Some(spade) = spade else {
                rep.idle_for_lack.push((p.id, Kind::Spade));
                continue;
            };
            let Ok(grain) = self.ledger.import(&mut self.things, Kind::Grain, yield_each, At::Held(p.id), Owner::Person(p.id)) else { continue };
            self.things.wear(spade, 1);
            let farm = self.job[p.id.index()];
            if let Some(&tavern) = self.ovens.first() {
                if let Some(barrel) = self.find_at(Kind::Barrel, tavern) {
                    let _ = self.things.set_open(barrel, true);
                    let need = grain_keep(world).saturating_sub(self.total_at(Kind::Grain, tavern)).min(u32::from(yield_each)) as u16;
                    if need > 0 {
                        self.carry(grain, need, At::In(barrel), Owner::Place(tavern));
                    }
                    let _ = self.things.set_open(barrel, false);
                }
            }
            if let Some(chest) = self.find_at(Kind::Chest, farm) {
                if self.things.get(grain).is_some() {
                    // What the barrel did not take is shut in the farm chest, which must be opened
                    // for it (packet 2S9: the closed chest refused it and the farmers kept it in hand).
                    let _ = self.things.set_open(chest, true);
                    self.carry(grain, u16::MAX, At::In(chest), Owner::Place(farm));
                    let _ = self.things.set_open(chest, false);
                }
            }
        }
    }

    /// Every day a farm sends grain from its chest to the tavern barrel, so that the barrel holds
    /// `grain_keep` (packet 2S7: grain reached the oven only on harvest days, so the oven stood
    /// idle for three weeks of four while grain piled up at the farms).
    fn supply_grain(&mut self, world: &World) {
        let Some(&tavern) = self.ovens.first() else { return };
        let Some(barrel) = self.find_at(Kind::Barrel, tavern) else { return };
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "farmer" && !gone.contains(&p.id)) {
            let need = grain_keep(world).saturating_sub(self.total_at(Kind::Grain, tavern));
            if need == 0 {
                return;
            }
            let farm = self.job[p.id.index()];
            let Some(chest) = self.find_at(Kind::Chest, farm) else { continue };
            let _ = self.things.set_open(chest, true);
            let pile = self.find_at(Kind::Grain, farm);
            if let Some(pile) = pile {
                let qty = self.things.get(pile).map_or(0, |t| u32::from(t.qty)).min(need) as u16;
                let _ = self.things.set_open(barrel, true);
                self.carry(pile, qty, At::In(barrel), Owner::Place(tavern));
                let _ = self.things.set_open(barrel, false);
            }
            let _ = self.things.set_open(chest, false);
        }
    }

    fn tool_of(&self, who: PersonId, kind: Kind) -> Option<ThingId> {
        self.things.held_by(who).into_iter().find(|&id| self.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
    }

    /// The nearest mature tree that someone standing on a walkable tile within
    /// `FOREST_REACH` steps of `from` can reach.
    pub(crate) fn nearest_tree(&self, from: Pos) -> Option<Pos> {
        let map = self.terrain.map();
        let size = map.size();
        if !map.walkable(from) {
            return None;
        }
        let mut seen = vec![false; (size * size) as usize];
        let mut queue = vec![(from, 0u32)];
        seen[(from.y * size + from.x) as usize] = true;
        let mut i = 0;
        while i < queue.len() {
            let (at, d) = queue[i];
            i += 1;
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let q = Pos::new(at.x + dx, at.y + dy);
                if !map.contains(q) {
                    continue;
                }
                if map.get(q) == Tile::Tree {
                    let mature = self.terrain.trees().binary_search_by_key(&q, |t| t.pos).is_ok_and(|k| self.terrain.trees()[k].size == MATURE);
                    if mature {
                        return Some(q);
                    }
                } else if map.walkable(q) && d < FOREST_REACH && !seen[(q.y * size + q.x) as usize] {
                    seen[(q.y * size + q.x) as usize] = true;
                    queue.push((q, d + 1));
                }
            }
        }
        None
    }

    /// The forester's axe. A worn-out axe is replaced by one the traders bring (a declared import,
    /// the old one spoiled): nobody makes axes in the town, and without a new one the wood, and
    /// the oven, would fail after thirty-four trees (packet 2S9). An axe that was never held is
    /// not replaced.
    fn axe_of(&mut self, who: PersonId) -> Option<ThingId> {
        if let Some(axe) = self.tool_of(who, Kind::Axe) {
            return Some(axe);
        }
        let worn = self.things.held_by(who).into_iter().find(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Axe))?;
        self.ledger.discard(&mut self.things, worn, 1).ok()?;
        self.ledger.import(&mut self.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).ok()
    }

    /// The forester fells mature trees, up to `MAX_FELLS` a day, while the town holds less wood than
    /// `wood_target` (packet 2S9: one tree a day left the oven short when thirty people eat).
    fn fell_trees(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        let Some(who) = axe_holder(world) else { return };
        if self.gone.contains(&who) {
            return;
        }
        for _ in 0..MAX_FELLS {
            if self.things.total(Kind::Wood) >= wood_target(world) {
                return;
            }
            let Some(axe) = self.axe_of(who) else {
                rep.idle_for_lack.push((who, Kind::Axe));
                return;
            };
            if !self.fell_one(world, who, axe, day, rep) {
                return;
            }
        }
    }

    /// Fells the nearest tree and hauls its wood: to the oven first, the rest to the workshop.
    fn fell_one(&mut self, world: &World, who: PersonId, axe: ThingId, day: u32, rep: &mut LivingReport) -> bool {
        let Some(tree) = self.nearest_tree(world.place(self.job[who.index()]).entry) else { return false };
        let Ok(wood) = self.ledger.fell(world, &mut self.things, &mut self.terrain, who, axe, tree, day) else { return false };
        rep.felled.push((who, tree));
        // A sapling takes the place of the tree.
        let _ = self.terrain.apply(Edit::Plant(tree), day);
        let qty = self.things.get(wood).map_or(0, |t| t.qty);
        if let Some(&tavern) = self.ovens.first() {
            // The oven comes first: its pile is filled up to `wood_keep` before the saw gets any.
            let need = wood_keep(world).saturating_sub(self.total_at(Kind::Wood, tavern)).min(u32::from(qty)) as u16;
            if need > 0 {
                let at = At::Room(tavern, spot(world, tavern, 4));
                self.carry(wood, need, at, Owner::Place(tavern));
            }
        }
        let shop = world.people.iter().filter(|p| p.trade == "carpenter").map(|p| self.job[p.id.index()]).next();
        let shop = shop.or_else(|| world.places.iter().find(|p| p.kind == PlaceKind::Workshop).map(|p| p.id));
        if let Some(shop) = shop {
            if self.things.get(wood).is_some() {
                let at = At::Room(shop, spot(world, shop, 4));
                self.carry(wood, u16::MAX, at, Owner::Place(shop));
            }
        }
        true
    }

    fn saw_planks(&mut self, world: &World, rep: &mut LivingReport) {
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "carpenter" && !gone.contains(&p.id)) {
            let shop = self.job[p.id.index()];
            // Wood the oven lacks goes back to it from the workshop before anything is sawn.
            if let Some(&tavern) = self.ovens.first() {
                let need = wood_keep(world).saturating_sub(self.total_at(Kind::Wood, tavern));
                if let Some(pile) = self.find_at(Kind::Wood, shop).filter(|_| need > 0) {
                    let qty = self.things.get(pile).map_or(0, |t| u32::from(t.qty)).min(need) as u16;
                    let at = At::Room(tavern, spot(world, tavern, 4));
                    self.carry(pile, qty, at, Owner::Place(tavern));
                }
            }
            if self.total_at(Kind::Plank, shop) >= PLANK_CAP {
                continue;
            }
            let at = At::Room(shop, spot(world, shop, 4));
            match self.ledger.make(world, &mut self.things, Recipe::Saw, p.id, at, false) {
                Ok(ids) => {
                    rep.made.push((p.id, Recipe::Saw));
                    for id in ids {
                        self.absorb(id);
                    }
                }
                Err(No::Missing(k)) => rep.idle_for_lack.push((p.id, k)),
                Err(No::NoTool) => rep.idle_for_lack.push((p.id, Kind::Saw)),
                Err(_) => {}
            }
        }
    }

    /// The tavern cook fires the oven up to `cook_runs` times a day while the counter holds fewer
    /// meals than `meals_wanted` (two days of eating), alternating loaves (mill, then bake) and
    /// stew, and never beyond what the barrel and the woodpile hold: a run that lacks an input
    /// ends the day's cooking (packet 2S9: one bake a day fed one person in four).
    fn cook(&mut self, world: &World, rep: &mut LivingReport) {
        let cooks = cook_recipes();
        for tavern in self.ovens.clone() {
            let Some(cook) = cook_of(world, &self.job, tavern) else { continue };
            if self.gone.contains(&cook) {
                continue;
            }
            let Some(seller) = seller_of(world, &self.job, tavern) else { continue };
            let at = At::Room(tavern, spot(world, tavern, 3));
            let barrels: Vec<ThingId> =
                self.things.ids().into_iter().filter(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Barrel) && self.find_root(i) == tavern).collect();
            for &b in &barrels {
                let _ = self.things.set_open(b, true);
            }
            let wanted = meals_wanted(world);
            let max_runs = cook_runs(world);
            let mut runs = 0u16;
            let mut lacking = None;
            let mut blocked = 0u32;
            while runs < max_runs && self.for_sale(tavern) < wanted {
                // The list is turned by the run count, so with two recipes the first one alternates from run to run, as before.
                let mut order = cooks.clone();
                let turn = if order.is_empty() { 0 } else { runs as usize % order.len() };
                order.rotate_left(turn);
                let mut done = false;
                for r in order {
                    // The oven is not fired when no surface can take the output: a free place, or a
                    // stack of the same food to join (packet W9: the loaves fell into the barrel).
                    let out = r.info().outputs[0].0;
                    if self.room_for_food(tavern) < 1 && self.stack_on_surface(tavern, out, seller).is_none() {
                        blocked += 1;
                        continue;
                    }
                    match self.cook_once(world, rep, cook, seller, tavern, at, r) {
                        Ok(()) => {
                            done = true;
                            break;
                        }
                        Err(k) => lacking = lacking.or(k),
                    }
                }
                if !done {
                    break;
                }
                runs += 1;
            }
            rep.blocked += blocked;
            if runs == 0 {
                if let Some(k) = lacking {
                    rep.idle_for_lack.push((cook, k));
                }
            }
            for &b in &barrels {
                let _ = self.things.set_open(b, false);
            }
        }
    }

    /// The surfaces of a tavern that can carry food for sale, the counter first.
    fn surfaces(&self, tavern: PlaceId) -> Vec<ThingId> {
        let on: Vec<ThingId> = self
            .things
            .ids()
            .into_iter()
            .filter(|&i| self.things.get(i).is_some_and(|t| matches!(t.kind, Kind::Counter | Kind::Table)) && self.find_root(i) == tavern)
            .collect();
        let (counters, tables): (Vec<ThingId>, Vec<ThingId>) = on.into_iter().partition(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Counter));
        counters.into_iter().chain(tables).collect()
    }

    /// Free places for new stacks on the surfaces of a tavern.
    pub(crate) fn room_for_food(&self, tavern: PlaceId) -> usize {
        self.surfaces(tavern)
            .into_iter()
            .filter_map(|s| self.things.get(s).map(|t| (s, t.kind.info().capacity as usize)))
            .map(|(s, cap)| cap.saturating_sub(self.things.contents(s).len()))
            .sum()
    }

    /// A stack of `kind` for sale from `seller` on a surface of the tavern that new food can join.
    fn stack_on_surface(&self, tavern: PlaceId, kind: Kind, seller: PersonId) -> Option<ThingId> {
        self.surfaces(tavern).into_iter().flat_map(|s| self.things.contents(s)).find(|&o| {
            self.things.get(o).is_some_and(|u| u.kind == kind && u.owner == Owner::Person(seller) && u.condition == 100)
        })
    }

    /// Sets food just made on a surface of the tavern for the seller: it joins a stack of the same
    /// food even when the surface is full, else takes a free place (packet W9: a full counter
    /// refused loaves that would have merged; packet 2S9: the rest goes to the tables).
    fn serve(&mut self, tavern: PlaceId, id: ThingId, seller: PersonId) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        if t.condition == 100 && self.things.set_owner(id, Owner::Person(seller)).is_ok() {
            if let Some(o) = self.stack_on_surface(tavern, t.kind, seller).filter(|&o| o != id) {
                if self.things.merge(id, o).is_ok() {
                    return true;
                }
            }
        }
        for s in self.surfaces(tavern) {
            if self.carry(id, u16::MAX, At::On(s), Owner::Person(seller)) {
                return true;
            }
        }
        false
    }

    /// One run of the oven: bread (milling the flour first if there is none) or stew, the food
    /// set on the counter for the seller. Gives the kind that was missing, if one was, when it cannot be done.
    #[allow(clippy::too_many_arguments)]
    fn cook_once(&mut self, world: &World, rep: &mut LivingReport, cook: PersonId, seller: PersonId, tavern: PlaceId, at: At, r: Recipe) -> Result<(), Option<Kind>> {
        let mut res = self.ledger.make(world, &mut self.things, r, cook, at, true);
        if r == Recipe::Bake && matches!(res, Err(No::Missing(Kind::Flour))) {
            match self.ledger.make(world, &mut self.things, Recipe::Mill, cook, at, true) {
                Ok(ids) => {
                    rep.made.push((cook, Recipe::Mill));
                    for id in ids {
                        self.absorb(id);
                    }
                    res = self.ledger.make(world, &mut self.things, Recipe::Bake, cook, at, true);
                }
                Err(e) => res = Err(e),
            }
        }
        match res {
            Ok(ids) => {
                rep.made.push((cook, r));
                for id in ids {
                    if !(self.things.get(id).is_some_and(|t| edible(t.kind)) && self.serve(tavern, id, seller)) {
                        self.absorb(id);
                    }
                }
                Ok(())
            }
            Err(No::Missing(k)) => Err(Some(k)),
            Err(_) => Err(None),
        }
    }

    /// Each innkeeper keeps a till of a day's meals for the whole town (everyone eats daily, so
    /// `PRICE` for each person) and pays the day's takings above it out as wages, in equal shares to
    /// every other resident, in id order (packet 2S9: the coins of every meal ended in one pocket,
    /// 520 of 630 by day 60, and by day 9 people could no longer pay). Packet W9: only the day's
    /// takings are shared, not the host's whole balance, and the till is `PRICE * people`. The coins
    /// move by `Ledger::pay`, so their sum does not change.
    fn pay_wages(&mut self, world: &World, day: u32) {
        let others = world.people.len().saturating_sub(1) as u32;
        let till = PRICE * world.people.len() as u32;
        for tavern in self.ovens.clone() {
            let Some(host) = seller_of(world, &self.job, tavern) else { continue };
            let from = Account::Person(host);
            let takings = self.takings(host, world);
            let pay = self.ledger.coins(from).saturating_sub(till).min(takings);
            if others == 0 || pay == 0 {
                continue;
            }
            // Every coin of the pay goes out: equal shares, and the coins left by the division, one
            // each, to the residents from a different starting place every day (packet S: shares
            // were `pay / others`, so a day's takings under 29 coins paid nothing, the host kept all
            // of them, and by day 60 held 690 of the town's 706 coins while nobody could buy bread).
            let (share, extra) = (pay / others, (pay % others) as usize);
            let others_list: Vec<PersonId> = world.people.iter().filter(|p| p.id != host).map(|p| p.id).collect();
            let start = day as usize % others_list.len();
            for (k, &p) in others_list.iter().cycle().skip(start).take(others_list.len()).enumerate() {
                let coins = share + u32::from(k < extra);
                if coins > 0 {
                    let _ = self.ledger.pay(from, Account::Person(p), coins, day);
                }
            }
        }
        self.wage_mark = self.ledger.entries().len();
    }

    /// Coins customers paid `who` since the last wages, read from the ledger entries after
    /// `wage_mark` and independent of their `why` (a talk sale records a counter, not the day).
    /// Payments from the hosts themselves are wages, not takings.
    fn takings(&self, who: PersonId, world: &World) -> u32 {
        let hosts: Vec<PersonId> = self.ovens.iter().filter_map(|&t| seller_of(world, &self.job, t)).collect();
        self.ledger
            .entries()
            .iter()
            .skip(self.wage_mark)
            .map(|e| match e {
                crate::ledger::Entry::Pay { from: Account::Person(f), to, coins, .. } if *to == Account::Person(who) && *f != who && !hosts.contains(f) => *coins,
                _ => 0,
            })
            .sum()
    }

    fn find_root(&self, id: ThingId) -> PlaceId {
        match self.things.root(id) {
            At::Room(p, _) => p,
            _ => PlaceId(u32::MAX),
        }
    }

    // --- Digest and save ---------------------------------------------------------------

    pub fn digest(&self, h: &mut Hash64) {
        h.bytes(b"living").u8(self.adopted as u8).u8(self.last.is_some() as u8).u32(self.last.unwrap_or(0)).u32(self.seen_rev).u32(self.wage_mark as u32);
        h.u32(self.hunger.len() as u32).bytes(&self.hunger);
        for j in &self.job {
            h.u32(j.0);
        }
        h.u32(self.ovens.len() as u32);
        for o in &self.ovens {
            h.u32(o.0);
        }
        h.u32(self.seen.len() as u32);
        for &c in &self.seen {
            h.u32(c);
        }
        h.u32(self.start.len() as u32);
        for &(k, n) in &self.start {
            h.u8(k as u8).u32(n);
        }
        self.things.digest(h);
        self.terrain.digest(h);
        self.ledger.digest(h);
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(3);
        out.push(self.last.is_some() as u8);
        out.extend_from_slice(&self.last.unwrap_or(0).to_le_bytes());
        out.extend_from_slice(&self.seen_rev.to_le_bytes());
        out.extend_from_slice(&(self.hunger.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.hunger);
        for j in &self.job {
            out.extend_from_slice(&j.0.to_le_bytes());
        }
        out.extend_from_slice(&(self.ovens.len() as u32).to_le_bytes());
        for o in &self.ovens {
            out.extend_from_slice(&o.0.to_le_bytes());
        }
        out.extend_from_slice(&(self.start.len() as u32).to_le_bytes());
        for &(k, n) in &self.start {
            out.push(k as u8);
            out.extend_from_slice(&n.to_le_bytes());
        }
        out.extend_from_slice(&(self.wage_mark as u32).to_le_bytes());
        out.push(self.adopted as u8);
        out.extend_from_slice(&(self.seen.len() as u32).to_le_bytes());
        for c in &self.seen {
            out.extend_from_slice(&c.to_le_bytes());
        }
        for blob in [blob(|o| self.things.encode(o)), blob(|o| self.terrain.encode(o)), blob(|o| self.ledger.encode(o))] {
            out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            out.extend_from_slice(&blob);
        }
    }

    pub fn decode(b: &[u8]) -> Option<Living> {
        let mut r = Rd { b, i: 0 };
        // Version 1 had no wage mark: wages then count from the end of the loaded ledger.
        let version = r.u8()?;
        if !(1..=3).contains(&version) {
            return None;
        }
        let has_last = match r.u8()? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let last = r.u32()?;
        let seen_rev = r.u32()?;
        let n = r.u32()? as usize;
        let hunger = r.take(n)?.to_vec();
        let mut job = Vec::new();
        for _ in 0..n {
            job.push(PlaceId(r.u32()?));
        }
        let mut ovens = Vec::new();
        for _ in 0..r.u32()? {
            ovens.push(PlaceId(r.u32()?));
        }
        let mut start = Vec::new();
        for _ in 0..r.u32()? {
            let k = *KINDS.get(r.u8()? as usize)?;
            start.push((k, r.u32()?));
        }
        let mark = if version >= 2 { Some(r.u32()? as usize) } else { None };
        // Before version 3 the society's coins were a second purse: they are taken in at the first settling.
        let (adopted, seen) = if version >= 3 {
            let adopted = match r.u8()? {
                0 => false,
                1 => true,
                _ => return None,
            };
            let mut seen = Vec::new();
            for _ in 0..r.u32()? {
                seen.push(r.u32()?);
            }
            (adopted, seen)
        } else {
            (false, Vec::new())
        };
        let len = r.u32()? as usize;
        let things = Things::decode(r.take(len)?)?;
        let len = r.u32()? as usize;
        let terrain = Terrain::decode(r.take(len)?)?;
        let len = r.u32()? as usize;
        let ledger = Ledger::decode(r.take(len)?)?;
        if r.i != b.len() {
            return None;
        }
        let wage_mark = match mark {
            Some(m) if m <= ledger.entries().len() => m,
            Some(_) => return None,
            None => ledger.entries().len(),
        };
        let l = Living { things, terrain, ledger, last: has_last.then_some(last), hunger, job, ovens, seen_rev, start, wage_mark, adopted, seen, last_report: LivingReport::default(), gone: Vec::new() };
        l.reconcile().ok()?;
        Some(l)
    }
}

fn blob(f: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
    let mut v = Vec::new();
    f(&mut v);
    v
}

struct Rd<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.i..self.i.checked_add(n)?)?;
        self.i += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}

/// How many of `kind` were eaten by `who` so far, by the entries.
#[cfg(test)]
fn eaten_by(l: &Living, who: PersonId) -> u32 {
    l.ledger.entries().iter().map(|e| match e {
        crate::ledger::Entry::Eaten { by, qty, .. } if *by == who => *qty as u32,
        _ => 0,
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Entry;
    use world::Params;

    fn gen(seed: u64, size: u16, people: u16) -> World {
        genesis::generate(&Params { seed, size, people, ..Params::default() })
    }

    fn town(seed: u64) -> World {
        gen(seed, 44, 16)
    }

    fn total_food(l: &Living) -> u32 {
        l.things.total(Kind::Loaf) + l.things.total(Kind::Stew)
    }

    /// Removes every thing of the given kinds from the store, with entries.
    fn strip(l: &mut Living, kinds: &[Kind]) {
        for id in l.things.ids() {
            let Some(t) = l.things.get(id).copied() else { continue };
            if kinds.contains(&t.kind) {
                l.ledger.discard(&mut l.things, id, t.qty).unwrap();
            }
        }
    }

    fn made(l: &Living, r: Recipe) -> usize {
        l.ledger.entries().iter().filter(|e| matches!(e, Entry::Made { recipe, .. } if *recipe == r)).count()
    }

    #[test]
    fn seeding_furnishes_every_tavern_and_reconciles() {
        for seed in 1..=3 {
            let w = town(seed);
            let l = Living::seed(&w, seed);
            l.reconcile().unwrap();
            let taverns: Vec<_> = w.places.iter().filter(|p| p.kind == PlaceKind::Tavern).collect();
            assert!(!taverns.is_empty());
            for t in taverns {
                let table = l.things.ids().into_iter().find(|&i| {
                    l.things.get(i).is_some_and(|x| x.kind == Kind::Table) && matches!(l.things.root(i), At::Room(p, _) if p == t.id)
                });
                let table = table.expect("a table in the tavern");
                assert!(!l.things.contents(table).is_empty());
                let book = l.things.contents(table).into_iter().filter_map(|i| l.things.get(i)).find(|x| x.kind == Kind::Notebook).expect("a notebook on the table");
                match book.owner {
                    Owner::Person(p) => assert!(p.index() < w.people.len()),
                    o => panic!("notebook owned by {o:?}"),
                }
            }
        }
    }

    #[test]
    fn every_surface_stands_where_the_room_has_furniture_and_holds_its_own_things() {
        for seed in 1..=3 {
            let w = town(seed);
            let l = Living::seed(&w, seed);
            for id in l.things.ids() {
                let t = l.things.get(id).unwrap();
                let At::Room(place, at) = t.at else { continue };
                let furn = match t.kind {
                    Kind::Table => &[Furn::Table, Furn::Bench][..],
                    Kind::Counter => &[Furn::Counter],
                    Kind::Shelf => &[Furn::Shelf],
                    Kind::Barrel => &[Furn::Barrel],
                    _ => continue,
                };
                let lay = rooms::lay(&w, place);
                assert!(lay.furniture.iter().any(|&(f, p)| p == at && furn.contains(&f)), "{:?} at {at:?} of place {} stands on no furniture", t.kind, place.0);
            }
            // What lies on a table lies in the room of that table, on its tile.
            for id in l.things.ids() {
                if let At::On(s) = l.things.get(id).unwrap().at {
                    assert!(matches!(l.things.get(s).unwrap().at, At::Room(..)), "on a surface that stands nowhere");
                }
            }
        }
    }

    #[test]
    fn ten_days_keep_every_book() {
        for seed in 1..=3 {
            let w = town(seed);
            let mut l = Living::seed(&w, seed);
            let coins = l.ledger.balance(&l.things).coins_total;
            for d in 1..=10 {
                l.day(&w, d, seed);
                l.reconcile().unwrap_or_else(|e| panic!("seed {seed} day {d}: {e}"));
                let b = l.ledger.balance(&l.things);
                assert_eq!(b.coins_total, coins);
                assert_eq!(b.coins_total, b.coins_declared);
                l.things.check().unwrap();
                for id in l.things.ids() {
                    let t = l.things.get(id).unwrap();
                    assert!(t.qty > 0 && t.condition <= 100);
                }
            }
        }
    }

    #[test]
    fn food_is_eaten_and_only_made_food_replaces_it() {
        let w = town(1);
        // Without grain or fuel nothing can be baked, and food only falls.
        let mut l = Living::seed(&w, 1);
        strip(&mut l, &[Kind::Wood, Kind::Grain, Kind::Flour]);
        let mut prev = total_food(&l);
        let mut falling = false;
        for d in 1..=5 {
            let rep = l.day(&w, d, 1);
            let now = total_food(&l);
            assert!(now <= prev);
            falling |= now < prev;
            assert!(rep.eaten > 0 || now == prev);
            assert!(rep.made.iter().all(|&(_, r)| r == Recipe::Saw));
            prev = now;
            l.reconcile().unwrap();
        }
        assert!(falling);
        assert_eq!(made(&l, Recipe::Bake), 0);
        // With grain and fuel the cook mills and bakes; the loaves come from Made entries only.
        let mut l = Living::seed(&w, 1);
        let start = total_food(&l);
        let mut eaten = 0;
        for d in 1..=5 {
            eaten += l.day(&w, d, 1).eaten;
        }
        assert!(made(&l, Recipe::Mill) > 0 && made(&l, Recipe::Bake) > 0);
        assert_eq!(total_food(&l), start + 3 * made(&l, Recipe::Bake) as u32 + 2 * made(&l, Recipe::Stew) as u32 - eaten);
        l.reconcile().unwrap();
    }

    /// Packet 2S7: the saw used to take every piece of wood, the oven went cold after about a
    /// month and grain piled up. Over 100 days bread is baked in every week, on three seeds.
    #[test]
    fn bread_is_baked_every_week_for_a_hundred_days() {
        for seed in 1..=3u64 {
            let w = town(seed);
            let mut l = Living::seed(&w, seed);
            let mut week = [0u32; 15];
            for d in 1..=100u32 {
                let rep = l.day(&w, d, seed);
                week[((d - 1) / 7) as usize] += rep.made.iter().filter(|&&(_, r)| r == Recipe::Bake).count() as u32;
            }
            l.reconcile().unwrap();
            assert!(week[..14].iter().all(|&n| n > 0), "seed {seed}: bakes by week {week:?}");
        }
    }

    /// The default town of the headless run: 30 people on a map of 96.
    fn default_town(seed: u64) -> World {
        genesis::generate(&Params { seed, ..Params::default() })
    }

    /// Hungry people (hunger 60 or more) at the end of each of `days` days, and the ledger's state.
    fn hungry_by_day(seed: u64, days: u32) -> Vec<usize> {
        let w = default_town(seed);
        let mut l = Living::seed(&w, seed);
        let mut out = Vec::new();
        for d in 1..=days {
            let rep = l.day(&w, d, seed);
            out.push(rep.hungry.len());
            l.reconcile().unwrap_or_else(|e| panic!("seed {seed} day {d}: {e}"));
            let b = l.ledger.balance(&l.things);
            assert_eq!(b.coins_total, b.coins_declared, "seed {seed} day {d}");
        }
        out
    }

    fn median(mut v: Vec<usize>) -> usize {
        v.sort_unstable();
        v[v.len() / 2]
    }

    /// Packet 2S9: with nothing missing about 25 of 30 people stood at hunger 60 or more from day 6.
    /// Now the town feeds itself: on the median day fewer than one in ten is hungry.
    #[test]
    fn the_town_feeds_itself_for_thirty_days() {
        for seed in 1..=5u64 {
            let hungry = hungry_by_day(seed, 30);
            assert!(median(hungry.clone()) < 3, "seed {seed}: hungry by day {hungry:?}");
        }
    }

    /// The same over 100 days: stores carry over from one harvest to the next.
    #[test]
    fn the_town_feeds_itself_for_a_hundred_days() {
        for seed in 1..=3u64 {
            let hungry = hungry_by_day(seed, 100);
            assert!(median(hungry.clone()) < 3, "seed {seed}: hungry by day {hungry:?}");
        }
    }

    #[test]
    fn without_an_axe_nothing_is_felled_and_the_saw_runs_dry() {
        let w = gen(2, 64, 30);
        assert!(w.people.iter().any(|p| p.trade == "carpenter"), "needs a carpenter");
        let carpenters: Vec<PersonId> = w.people.iter().filter(|p| p.trade == "carpenter").map(|p| p.id).collect();
        let mut bare = Living::seed(&w, 2);
        strip(&mut bare, &[Kind::Axe]);
        let mut idle = false;
        for d in 1..=10 {
            let r = bare.day(&w, d, 2);
            assert!(r.felled.is_empty());
            idle |= r.idle_for_lack.iter().any(|&(p, k)| k == Kind::Wood && carpenters.contains(&p));
            bare.reconcile().unwrap();
        }
        assert!(idle, "the carpenter never ran short of wood");
        assert_eq!(bare.terrain.rev(), 0);
        assert!(!bare.changed_terrain());

        let mut with = Living::seed(&w, 2);
        let mut felled = 0;
        for d in 1..=10 {
            felled += with.day(&w, d, 2).felled.len();
            with.reconcile().unwrap();
        }
        assert!(felled > 0);
        assert!(with.terrain.rev() > 0);
        assert!(with.changed_terrain());
        assert!(with.take_terrain_change());
        assert!(!with.changed_terrain());
        assert!(made(&with, Recipe::Saw) > made(&bare, Recipe::Saw));
    }

    #[test]
    fn a_person_without_food_or_coins_stays_hungry_and_hunger_falls_only_by_eating() {
        let w = town(3);
        let mut l = Living::seed(&w, 3);
        let who = w.people.iter().find(|p| p.trade != "host" && p.trade != "cook").unwrap().id;
        let coins = l.ledger.coins(Account::Person(who));
        l.ledger.sink(Account::Person(who), coins, 0).unwrap();
        // Strip this person's own food: everything at home and in their hands.
        let home = w.person(who).home;
        for id in l.things.ids() {
            let Some(t) = l.things.get(id).copied() else { continue };
            if edible(t.kind) && matches!(l.things.root(id), At::Room(p, _) if p == home) {
                l.ledger.discard(&mut l.things, id, t.qty).unwrap();
            }
        }
        let mut prev: Vec<u8> = w.people.iter().map(|p| l.hunger(p.id)).collect();
        let mut ate_before: Vec<u32> = w.people.iter().map(|p| eaten_by(&l, p.id)).collect();
        let mut last = l.hunger(who);
        for d in 1..=8 {
            let rep = l.day(&w, d, 3);
            // The day's wage is taken back: this person never holds a coin.
            let paid = l.ledger.coins(Account::Person(who));
            l.ledger.sink(Account::Person(who), paid, 0).unwrap();
            assert!(l.hunger(who) >= last);
            last = l.hunger(who);
            if d >= 3 {
                assert!(rep.hungry.contains(&who));
            }
            for p in &w.people {
                let now = l.hunger(p.id);
                let ate = eaten_by(&l, p.id);
                if now < prev[p.id.index()] {
                    assert!(ate > ate_before[p.id.index()], "hunger of {:?} fell without a meal", p.id);
                }
                prev[p.id.index()] = now;
                ate_before[p.id.index()] = ate;
            }
        }
        assert!(l.hunger(who) >= HUNGRY);
    }

    #[test]
    fn save_round_trip_and_same_seed_same_digest() {
        let run = |seed: u64| {
            let w = town(seed);
            let mut l = Living::seed(&w, seed);
            for d in 1..=10 {
                l.day(&w, d, seed);
            }
            l
        };
        let (a, b) = (run(4), run(4));
        let dig = |l: &Living| {
            let mut h = Hash64::new();
            l.digest(&mut h);
            h.finish()
        };
        assert_eq!(dig(&a), dig(&b));
        assert_ne!(dig(&a), dig(&run(5)));
        let mut bytes = Vec::new();
        a.encode(&mut bytes);
        let back = Living::decode(&bytes).expect("decodes");
        assert_eq!(dig(&back), dig(&a));
        let mut again = Vec::new();
        back.encode(&mut again);
        assert_eq!(bytes, again);
        bytes.truncate(bytes.len() - 1);
        assert!(Living::decode(&bytes).is_none());
        // A second call for the same day does nothing.
        let mut c = run(4);
        let before = dig(&c);
        let w = town(4);
        let rep = c.day(&w, 10, 4);
        assert_eq!(rep.eaten, 0);
        assert_eq!(dig(&c), before);
    }

    /// Fills every free place of the surfaces of a tavern with cups.
    fn fill_surfaces(l: &mut Living, tavern: PlaceId) {
        for s in l.surfaces(tavern) {
            let cap = l.things.get(s).unwrap().kind.info().capacity as usize;
            while l.things.contents(s).len() < cap {
                l.ledger.import(&mut l.things, Kind::Cup, 1, At::On(s), Owner::Place(tavern)).unwrap();
            }
        }
    }

    fn host_of(w: &World, l: &Living) -> PersonId {
        seller_of(w, &l.job, l.ovens[0]).unwrap()
    }

    #[test]
    fn only_a_resident_can_eat_the_loaf_they_hold() {
        let w = town(1);
        let mut l = Living::seed(&w, 1);
        let who = w.people[0].id;
        strip(&mut l, &[Kind::Loaf, Kind::Stew]);
        let loaf = l.ledger.import(&mut l.things, Kind::Loaf, 1, At::Held(who), Owner::Person(who)).unwrap();
        l.set_hunger(who, WANTS_MEAL);
        for person in &w.people {
            l.remove_person(person.id);
        }

        assert_eq!(l.day(&w, 1, 1).eaten, 0);
        assert_eq!(l.hunger_count(&w), (0, 0));
        assert_eq!(l.hunger(who), WANTS_MEAL);
        assert_eq!(l.things.get(loaf).unwrap().qty, 1);

        l.return_person(who);
        assert_eq!(l.day(&w, 2, 1).eaten, 1);
        assert!(l.things.get(loaf).is_none());
        assert_eq!(l.hunger(who), WANTS_MEAL.saturating_add(RISE).min(100).saturating_sub(MEAL));
        l.reconcile().unwrap();
    }

    /// Packet W9: the bread bought for a household lay shut in the home chest and nobody ate it.
    /// A person opens the closed chest of their own home, takes a loaf and closes it again.
    #[test]
    fn home_bread_is_eaten() {
        let w = town(1);
        let mut l = Living::seed(&w, 1);
        strip(&mut l, &[Kind::Loaf, Kind::Stew]);
        let p = w.people.iter().find(|p| w.people.iter().filter(|q| q.home == p.home).count() >= 1).unwrap();
        l.hunger.fill(0);
        let coins = l.ledger.coins(Account::Person(p.id));
        l.ledger.sink(Account::Person(p.id), coins, 0).unwrap();
        let chest = l.find_at(Kind::Chest, p.home).expect("a chest at home");
        l.things.set_open(chest, true).unwrap();
        l.ledger.import(&mut l.things, Kind::Loaf, 2, At::In(chest), Owner::Place(p.home)).unwrap();
        l.things.set_open(chest, false).unwrap();
        l.hunger[p.id.index()] = 50;
        let mut rep = LivingReport::default();
        l.meals(&w, 1, &mut rep);
        assert_eq!(rep.eaten, 1);
        assert_eq!(rep.eaten_home, 1, "the household's bread was not eaten");
        assert_eq!(l.total_at(Kind::Loaf, p.home), 1);
        assert!(!l.things.get(chest).unwrap().open, "the chest is closed again");
        assert_eq!(l.hunger(p.id), 0);
        l.reconcile().unwrap();
    }

    /// Packet W9: everyone eats daily, so the till is a meal's price for each person.
    #[test]
    fn the_till_holds_a_day_of_meals() {
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let host = host_of(&w, &l);
        let till = PRICE * w.people.len() as u32;
        assert_eq!(till, 2 * 30);
        let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
        l.ledger.mint(Account::Person(buyer), 300, 1);
        l.ledger.pay(Account::Person(buyer), Account::Person(host), 300, 1).unwrap();
        l.pay_wages(&w, 1);
        let kept = l.ledger.coins(Account::Person(host));
        assert!(kept >= till && kept < till + 29, "the host keeps {kept}, the till is {till}");
        l.reconcile().unwrap();
    }

    /// Packet W9: the host paid out the whole balance above the till, the coins they began with
    /// included. Only the day's takings are shared.
    #[test]
    fn wages_are_the_days_takings() {
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let host = host_of(&w, &l);
        let others = w.people.len() as u32 - 1;
        let total = l.ledger.balance(&l.things).coins_total;
        // Rich in coins on day 1 but nothing taken: nothing is paid out.
        l.ledger.mint(Account::Person(host), 500, 0);
        let before: Vec<u32> = w.people.iter().map(|p| l.ledger.coins(Account::Person(p.id))).collect();
        l.pay_wages(&w, 1);
        let after: Vec<u32> = w.people.iter().map(|p| l.ledger.coins(Account::Person(p.id))).collect();
        assert_eq!(before, after, "wages were paid out of coins that were not takings");
        // Then 100 coins are taken: a share of them, and not more, is paid out.
        let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
        l.ledger.mint(Account::Person(buyer), 100, 2);
        l.ledger.pay(Account::Person(buyer), Account::Person(host), 100, 2).unwrap();
        let host_before = l.ledger.coins(Account::Person(host));
        l.pay_wages(&w, 2);
        let paid = host_before - l.ledger.coins(Account::Person(host));
        assert_eq!(paid, 100, "every coin taken is paid out, none is lost to the division");
        assert!(paid % others != 0, "the test must cover coins left over by the division");
        assert_eq!(l.ledger.balance(&l.things).coins_total, total + 600);
        l.reconcile().unwrap();
    }

    /// Packet S: a day's takings under one coin for each resident used to pay nothing and stay with
    /// the host, who by day 60 held nearly all the town's coins. Now every coin is paid out.
    #[test]
    fn small_takings_are_paid_out_too() {
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let host = host_of(&w, &l);
        l.ledger.mint(Account::Person(host), 500, 0);
        l.pay_wages(&w, 1);
        let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
        l.ledger.mint(Account::Person(buyer), 10, 2);
        l.ledger.pay(Account::Person(buyer), Account::Person(host), 10, 2).unwrap();
        let host_before = l.ledger.coins(Account::Person(host));
        l.pay_wages(&w, 2);
        assert_eq!(host_before - l.ledger.coins(Account::Person(host)), 10);
        l.reconcile().unwrap();
    }

    /// Packet W9: stews stack, so the counter does not fill with them and the oven keeps working
    /// while there is demand.
    #[test]
    fn the_counter_does_not_fill_with_stews() {
        for seed in 1..=3u64 {
            let w = default_town(seed);
            let mut l = Living::seed(&w, seed);
            let tavern = l.ovens[0];
            let wanted = meals_wanted(&w);
            let mut blocked = 0;
            for d in 1..=30u32 {
                blocked += l.day(&w, d, seed).blocked;
                let stacks = l.surfaces(tavern).into_iter().flat_map(|s| l.things.contents(s)).filter(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Stew)).count();
                assert!(stacks <= 2, "seed {seed} day {d}: {stacks} stacks of stew");
                l.reconcile().unwrap();
            }
            assert_eq!(blocked, 0, "seed {seed}: the cook skipped a firing for want of a place");
            let _ = wanted;
        }
    }

    /// Packet W9: a sale made in talk (its `why` is not the day) is in the day's takings, and what
    /// one host pays another as wages is not.
    #[test]
    fn a_talk_sale_is_in_the_days_takings() {
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let host = host_of(&w, &l);
        let tavern = l.ovens[0];
        let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
        l.ledger.mint(Account::Person(buyer), 50, 0);
        let loaf = l.surfaces(tavern).into_iter().flat_map(|s| l.things.contents(s)).find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
        let owner = l.things.get(loaf).unwrap().owner;
        l.things.set_owner(loaf, Owner::Person(host)).unwrap();
        let _ = owner;
        l.ledger.sell(&w, &mut l.things, loaf, 1, host, buyer, 50, 3).unwrap();
        assert_eq!(l.takings(host, &w), 50);
        l.reconcile().unwrap();
    }

    /// The wage mark is saved: a sale made before a save is in the takings after a load.
    #[test]
    fn takings_survive_a_save() {
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let host = host_of(&w, &l);
        let tavern = l.ovens[0];
        let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
        l.ledger.mint(Account::Person(buyer), 50, 0);
        let loaf = l.surfaces(tavern).into_iter().flat_map(|s| l.things.contents(s)).find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
        l.things.set_owner(loaf, Owner::Person(host)).unwrap();
        l.ledger.sell(&w, &mut l.things, loaf, 1, host, buyer, 50, 3).unwrap();
        let mut bytes = Vec::new();
        l.encode(&mut bytes);
        let back = Living::decode(&bytes).expect("decodes");
        assert_eq!(back.takings(host, &w), l.takings(host, &w));
        assert_eq!(back.takings(host, &w), 50);
    }

    /// Packet W9: what one host pays another as wages is not takings.
    #[test]
    fn wages_between_hosts_are_not_takings() {
        // The towns have one tavern: a second oven is made of the workshop, staffed by its worker.
        let w = default_town(1);
        let mut l = Living::seed(&w, 1);
        let second = w.places.iter().find(|p| p.kind == PlaceKind::Workshop).unwrap().id;
        let worker = w.people.iter().find(|p| l.job[p.id.index()] == second).expect("a worker at the workshop").id;
        l.ovens.push(second);
        let hosts: Vec<PersonId> = l.ovens.iter().filter_map(|&t| seller_of(&w, &l.job, t)).collect();
        assert_eq!(hosts.len(), 2);
        assert!(hosts.contains(&worker));
        assert_ne!(hosts[0], hosts[1]);
        l.ledger.pay(Account::Person(hosts[1]), Account::Person(hosts[0]), 10, 5).unwrap();
        assert_eq!(l.takings(hosts[0], &w), 0, "{hosts:?}");
        l.reconcile().unwrap();
    }

    /// Packet W9: with the surfaces full the loaves fell into the barrel and were never sold. They
    /// now join the stack on the counter, and nothing is baked when there is no place for it.
    #[test]
    fn baked_bread_reaches_the_counter() {
        let w = town(1);
        let mut l = Living::seed(&w, 1);
        let tavern = l.ovens[0];
        fill_surfaces(&mut l, tavern);
        assert_eq!(l.room_for_food(tavern), 0);
        let before = l.for_sale(tavern);
        let mut rep = LivingReport::default();
        l.cook(&w, &mut rep);
        assert!(made(&l, Recipe::Bake) > 0, "nothing was baked");
        assert!(l.for_sale(tavern) > before);
        for id in l.things.ids() {
            let t = l.things.get(id).unwrap();
            if edible(t.kind) && l.find_root(id) == tavern {
                assert!(matches!(t.at, At::On(_)), "{:?} of the tavern lies off the counter: {:?}", t.kind, t.at);
            }
        }
        l.reconcile().unwrap();
        // With no loaf on the counter to join and no free place, the oven is left cold.
        let mut l = Living::seed(&w, 1);
        strip(&mut l, &[Kind::Loaf, Kind::Stew]);
        fill_surfaces(&mut l, tavern);
        let mut rep = LivingReport::default();
        l.cook(&w, &mut rep);
        assert_eq!(made(&l, Recipe::Bake) + made(&l, Recipe::Stew), 0);
        assert_eq!(l.things.total(Kind::Loaf) + l.things.total(Kind::Stew), 0);
        l.reconcile().unwrap();
    }

    /// Prints the figures of packet W9 (run with `--ignored --nocapture`).
    #[test]
    #[ignore]
    fn measure_the_food_chain() {
        for seed in 1..=5u64 {
            let w = default_town(seed);
            let mut l = Living::seed(&w, seed);
            let (mut hungry, mut eaten, mut home) = (Vec::new(), 0, 0);
            for d in 1..=30u32 {
                let r = l.day(&w, d, seed);
                hungry.push(r.hungry.len());
                eaten += r.eaten;
                home += r.eaten_home;
                l.reconcile().unwrap();
            }
            let e = |k: Kind| l.ledger.entries().iter().map(|x| match x { crate::ledger::Entry::Eaten { kind, qty, .. } if *kind == k => *qty as u32, _ => 0 }).sum::<u32>();
            let host = host_of(&w, &l);
            let b = l.ledger.balance(&l.things);
            println!("MEASURE seed {seed}: hungry median {} max {} eaten {eaten} loaves {} stews {} home {home} host coins {} coins {}/{}", median(hungry.clone()), hungry.iter().max().unwrap(), e(Kind::Loaf), e(Kind::Stew), l.ledger.coins(Account::Person(host)), b.coins_total, b.coins_declared);
        }
    }

    #[test]
    fn without_removes_every_thing_of_the_kind_and_reconcile_holds() {
        for (w, kinds) in [(Without::Axe, vec![Kind::Axe]), (Without::Spade, vec![Kind::Spade]), (Without::Food, vec![Kind::Loaf, Kind::Stew, Kind::Grain]), (Without::Wood, vec![Kind::Wood])] {
            let world = genesis::generate(&world::Params { seed: 1, size: 48, people: 12, ..world::Params::default() });
            let mut l = Living::seed(&world, 1);
            assert!(kinds.iter().any(|&k| l.things.total(k) > 0), "{}: something to remove", w.name());
            l.without(w);
            for k in kinds {
                assert_eq!(l.things.total(k), 0, "{}", w.name());
            }
            assert_eq!(l.reconcile(), Ok(()), "{}", w.name());
        }
    }
}
