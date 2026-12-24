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
//!    the store and the stall buy grain and have it baked, worn things are replaced from their makers;
//! 7. terrain grows; saplings that reached full size are counted as regrown.
//!
//! Anyone who lacks an input or a tool is listed in `idle_for_lack`. Tools wear in the
//! ledger's recipes, in felling and in harvesting. A second call for the same day, or
//! an earlier one, does nothing. Each work step is chosen by a small named function
//! (`axe_holder`, `cook_of`, `seller_of`, `is_harvest_day`) so that minds can take the
//! choice over later through intents.

mod save;

mod work;

mod eating;

mod setup;
pub(crate) use setup::loose;
use setup::{LOOSE_MADE, LOOSE_WOOD};

mod transfer;

mod shops;

mod taken;
pub(crate) use taken::Taken;

mod wear;

use crate::handle::{lies_at, place_at};
use crate::ledger::{Account, Ledger, No, Recipe, KINDS};
use kernel::hash::Hash64;
use kernel::{draw_below, PersonId, PlaceId};
use world::terrain::{Edit, Terrain, MATURE};
use world::things::{At, Kind, Owner, ThingId, Things};
use world::built::{FixtureKind, RoomUse};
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
/// Coins a meal costs at a counter.
const PRICE: u32 = 2;
/// Coins a keeper, a maker or a farmer keeps before takings are passed on.
const OTHER_TILL: u32 = 30;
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

fn edible(kind: Kind) -> bool {
    matches!(kind, Kind::Loaf | Kind::Stew)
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
            let (root, lies) = (self.things.root(id), lies_at(world, &self.things, id));
            let tavern = |pl: PlaceId| world.place(pl).kind == PlaceKind::Tavern;
            match t.kind {
                Kind::Loaf | Kind::Stew => match lies {
                    Some(pl) if tavern(pl) && matches!(t.at, At::On(_)) && matches!(t.owner, Owner::Person(_)) => sale += q,
                    Some(pl) if world.people.iter().any(|p| p.home == pl) => home += q,
                    _ if matches!(root, At::Held(_)) => held += q,
                    _ => other += q,
                },
                Kind::Grain => match lies {
                    Some(pl) if tavern(pl) => g_bar += q,
                    Some(pl) if world.people.iter().any(|p| p.work == pl && p.trade == "farmer") => g_farm += q,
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
        self.stock_shops(world, day);
        self.upkeep(world, day);
        self.pay_wages(world, day);
        let before = self.mature();
        self.terrain.grow(day);
        rep.regrown = self.mature().saturating_sub(before);
        rep.hungry = self.hungry_residents(world).collect();
        self.last_report = rep.clone();
        rep
    }

    // --- Eating ------------------------------------------------------------------------

    // --- Moving and tidying stacks -------------------------------------------------------

    // --- Work --------------------------------------------------------------------------

    // --- Digest and save ---------------------------------------------------------------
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
mod tests;

#[cfg(test)]
mod outputs_tests;
#[cfg(test)]
#[path = "living/plan_tests.rs"]
mod plan_tests;

#[cfg(test)]
mod wear_tests;
