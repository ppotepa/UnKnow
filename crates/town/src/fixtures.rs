//! Fixtures: small reproducible towns for the organic-speech slices
//! (docs/overmind.md, wave O05, packet F1).
//!
//! `flour` is the Missing Flour scene: six people at the inn at noon of the second day. The
//! keeper is short of the staple the inn bakes with. Everything the residents know comes from
//! what they saw or did on the first day, which this module plays out through the same checked
//! ledger and the same belief store the town uses; no belief is written that its holder could not
//! have. A lawful path to the need being met exists (the farmer holds the staple and the keeper has
//! coins) but nothing makes it happen.
//!
//! Core rules hold: integers only, no clock, no files, no hash maps.

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::state::Stability;
use overmind::{Persona, Society};
use sim::Sim;
use world::rooms;
use world::things::{At, Kind, Owner};
use world::{Activity, Params, PlaceKind, Pos, Sheet, Skill, Slot, Temperament, World};

use crate::handle::Stand;
use crate::ledger::Recipe;
use crate::living::Living;
use crate::motive::{person_key, place_key};
use crate::{domain_hash, Board, Life};

/// The staple the keeper is short of: the material the town bakes bread from. The town has a
/// flour of its own (`Kind::Flour`, milled from grain); the speech layer calls it "wheat". A
/// later change of item is this one line.
pub const STAPLE: Kind = Kind::Flour;

/// The seed and size of the generated world the fixture dresses.
pub const SEED: u64 = 1;
pub const SIZE: u16 = 44;

/// The cast, by person number.
pub const KEEPER: PersonId = PersonId(0);
pub const FARMER: PersonId = PersonId(1);
pub const STRANGER: PersonId = PersonId(2);
pub const SMITH: PersonId = PersonId(3);
pub const GOSSIP: PersonId = PersonId(4);
pub const CHILD: PersonId = PersonId(5);
/// The visitor, when one is present: the first number after the townsfolk.
pub const PLAYER: PersonId = PersonId(6);

/// Coins per unit the farmer paid the stranger on day 1, and what the stranger asks now.
pub const PAID: u32 = 2;
pub const ASKED: u32 = 4;
/// What the farmer would take per unit from a neighbour she likes.
pub const FARMER_PRICE: u32 = 3;
/// Quantities of the history.
pub const STRANGER_BROUGHT: u16 = 9;
pub const FARMER_BOUGHT: u16 = 6;
/// What the keeper baked with on day 1.
pub const USED: u16 = 4;

/// Minutes after 06:00 of day 1 at which the events of the history happen.
const DELIVERY: u32 = 10;
const KEEPER_LOOKS: u32 = 30;
const SALE: u32 = 60;
const COOKING: u32 = 120;
const KEEPER_SEES_RESULT: u32 = 150;
/// Noon of day 2, 30 hours after the start; the keeper looks over the shelves just before.
const NOON2: u32 = 30 * 60;
const KEEPER_SEES_NOW: u32 = NOON2 - 20;

/// The places of the scene.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Where {
    pub inn: PlaceId,
    pub forge: PlaceId,
    pub square: PlaceId,
    pub farm: PlaceId,
    pub farmer_home: PlaceId,
    pub child_home: PlaceId,
    pub keeper_home: PlaceId,
    /// Where the stranger lodges: a place that no one else in the cast calls home.
    pub outsider_home: PlaceId,
}

/// The built scene: the pieces a driver owns.
pub struct Flour {
    pub sim: Sim,
    pub soc: Society,
    pub board: Board,
    pub life: Life,
    pub at: Where,
    pub player: Option<PersonId>,
}

impl Flour {
    /// The domain digest of the scene as built.
    pub fn hash(&self) -> u64 {
        domain_hash(&self.sim, &self.soc, &self.life, &self.board)
    }
}

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

fn first(world: &World, kind: PlaceKind, n: usize) -> PlaceId {
    world.places.iter().filter(|p| p.kind == kind).nth(n).or_else(|| world.places.iter().find(|p| p.kind == kind)).map_or(PlaceId(0), |p| p.id)
}

fn slots(list: &[(u16, Activity, PlaceId)]) -> Vec<Slot> {
    list.iter().map(|&(minute, activity, place)| Slot { minute, activity, place }).collect()
}

/// The generated world with its six people recast: who they are, where they live and work, and
/// where each of them is from 06:00 of day 1 to noon of day 2. The routines are the whole of the
/// placing: at noon the keeper works at the inn, the farmer, the stranger and the gossip sit in
/// it, the smith is at the forge and the child is at home.
pub fn flour_world() -> (World, Where) {
    flour_scene(false)
}

/// The same scene with the farmer out of earshot (`far`): she works at the farm all day and is
/// not in the inn at noon.
pub fn flour_scene(far: bool) -> (World, Where) {
    let mut world = genesis::generate(&Params { seed: SEED, size: SIZE, people: 6, ..Params::default() });
    let at = Where {
        inn: first(&world, PlaceKind::Tavern, 0),
        forge: first(&world, PlaceKind::Workshop, 0),
        square: first(&world, PlaceKind::Square, 0),
        farm: first(&world, PlaceKind::Farm, 0),
        keeper_home: first(&world, PlaceKind::Home, 0),
        farmer_home: first(&world, PlaceKind::Home, 1),
        child_home: first(&world, PlaceKind::Home, 1),
        outsider_home: first(&world, PlaceKind::Well, 0),
    };
    let night = |home| [(1200, Activity::Home, home), (1320, Activity::Sleep, home)];
    // The three who talk in the square in the morning of day 1 and sit in the inn at noon.
    let square_then_inn = |home| {
        let mut v = vec![(360, Activity::Social, at.square), (660, Activity::Social, at.inn), (1080, Activity::Social, at.square)];
        v.extend(night(home));
        slots(&v)
    };
    let recast = |w: &mut World, who: PersonId, trade: &str, age: u8, home: PlaceId, work: PlaceId, routine: Vec<Slot>| {
        let p = &mut w.people[who.index()];
        p.trade = trade.to_string();
        p.age = age;
        p.home = home;
        p.work = work;
        p.routine = routine;
    };
    let keeper = slots(&[(360, Activity::Work, at.inn), (1200, Activity::Home, at.keeper_home), (1320, Activity::Sleep, at.keeper_home)]);
    recast(&mut world, KEEPER, "host", 41, at.keeper_home, at.inn, keeper);
    let farmer = if far { slots(&[(360, Activity::Work, at.farm), (1200, Activity::Home, at.farmer_home), (1320, Activity::Sleep, at.farmer_home)]) } else { square_then_inn(at.farmer_home) };
    recast(&mut world, FARMER, "farmer", 47, at.farmer_home, at.farm, farmer);
    recast(&mut world, STRANGER, "trader", 38, at.outsider_home, at.square, square_then_inn(at.outsider_home));
    let smith = slots(&[(360, Activity::Work, at.forge), (1200, Activity::Home, at.keeper_home), (1320, Activity::Sleep, at.keeper_home)]);
    recast(&mut world, SMITH, "smith", 44, at.keeper_home, at.forge, smith);
    recast(&mut world, GOSSIP, "weaver", 52, at.keeper_home, at.square, square_then_inn(at.keeper_home));
    let child = slots(&[(360, Activity::Home, at.child_home), (1320, Activity::Sleep, at.child_home)]);
    recast(&mut world, CHILD, "child", 9, at.child_home, at.child_home, child);
    (world, at)
}

fn advance_to(sim: &mut Sim, start: GameTime, minute: u32) {
    let target = start.plus(u64::from(minute) * GameTime::MINUTE);
    let seconds = target.0.saturating_sub(sim.now().0);
    sim.advance(seconds as u32);
}

/// Builds the Missing Flour scene at noon of day 2, with the visitor present or not.
pub fn flour(with_player: bool) -> Flour {
    flour_with(with_player, SEED, false)
}

/// The scene with its own history taking `seed` (the cast and the shortage stay the same; the
/// household's hunger, the furnishing draws and the minute the gossip sees the sale vary) and,
/// when `far`, the farmer out of earshot of the inn. `flour_with(p, SEED, false)` is `flour(p)`.
pub fn flour_with(with_player: bool, seed: u64, far: bool) -> Flour {
    let (world, at) = flour_scene(far);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut living = Living::seed(sim.world(), seed);
    // A few minutes of difference in when the gossip's glance lands on the farmer's new stock.
    let glance = if seed == SEED { 0 } else { kernel::draw_below(seed, 0xF10, 4, 0, 0, 20) };
    let start = sim.now();
    let at_min = |m: u32| start.plus(u64::from(m) * GameTime::MINUTE);
    let room = |world: &World, place: PlaceId, n: usize| {
        let spots = rooms::lay(world, place).spots;
        At::Room(place, spots[n % spots.len().max(1)])
    };
    // The history is played with the town's own meetings off, so that nothing is heard that
    // this module did not stage; they are on again from the scene's first moment.
    sim.set_incidents(false);
    sim.set_tidings(false);
    sim.set_contact(false);
    let inn_spot = room(sim.world(), at.inn, 3);
    let see = |soc: &mut Society, who: PersonId, key, value: i32, minute: u32| {
        soc.minds.observe_state(who, key, value, at_min(minute), at_min(minute), Stability::Mutable);
    };
    let inn_stock = |living: &Living, kind| crate::admit::world_stock(&living.things, kind, crate::admit::Holder::Place(at.inn));

    // 06:10 A load of wood comes to the inn.
    advance_to(&mut sim, start, DELIVERY);
    if let Some(wood) = living.things.ids().into_iter().find(|&i| living.things.get(i).is_some_and(|t| t.kind == Kind::Wood && t.owner == Owner::Place(at.inn))) {
        let place = living.things.get(wood).map(|t| t.at).unwrap_or(inn_spot);
        let _ = living.ledger.import(&mut living.things, Kind::Wood, 4, place, Owner::Place(at.inn));
    }
    // The stranger arrives with grain-flour to sell: declared as an import, held and owned by him.
    let _ = living.ledger.import(&mut living.things, STAPLE, STRANGER_BROUGHT, At::Held(STRANGER), Owner::Person(STRANGER));

    // 06:30 The keeper looks over the inn's stores.
    advance_to(&mut sim, start, KEEPER_LOOKS);
    for kind in [STAPLE, Kind::Grain, Kind::Wood] {
        see(&mut soc, KEEPER, place_key(kind, at.inn), inn_stock(&living, kind), KEEPER_LOOKS);
    }

    // 07:00 In the square the farmer buys flour from the stranger, in front of the gossip.
    advance_to(&mut sim, start, SALE);
    let lot = living.things.held_by(STRANGER).into_iter().find(|&i| living.things.get(i).is_some_and(|t| t.kind == STAPLE));
    if let Some(lot) = lot {
        let _ = living.ledger.sell(sim.world(), &mut living.things, lot, FARMER_BOUGHT, STRANGER, FARMER, u32::from(FARMER_BOUGHT) * PAID, 1);
    }
    let held = |living: &Living, who: PersonId| -> i32 {
        living.things.held_by(who).into_iter().filter_map(|i| living.things.get(i)).filter(|t| t.kind == STAPLE).map(|t| i32::from(t.qty)).sum()
    };
    let (farmer_has, stranger_has) = (held(&living, FARMER), held(&living, STRANGER));
    see(&mut soc, FARMER, person_key(STAPLE, FARMER), farmer_has, SALE);
    see(&mut soc, STRANGER, person_key(STAPLE, STRANGER), stranger_has, SALE);
    see(&mut soc, STRANGER, person_key(STAPLE, FARMER), farmer_has, SALE);
    see(&mut soc, GOSSIP, person_key(STAPLE, FARMER), farmer_has, SALE + glance);

    // 08:00 The keeper works: mills grain, stews, bakes with the flour; everything is used up.
    advance_to(&mut sim, start, COOKING);
    let barrels: Vec<_> = living.things.ids().into_iter().filter(|&i| living.things.get(i).is_some_and(|t| t.kind == Kind::Barrel && root_place(&living, i) == Some(at.inn))).collect();
    for &b in &barrels {
        let _ = living.things.set_open(b, true);
    }
    let world = sim.world().clone();
    let cook = |living: &mut Living, recipe: Recipe, times: u16| {
        for _ in 0..times {
            let _ = living.ledger.make(&world, &mut living.things, recipe, KEEPER, inn_spot, true);
        }
    };
    cook(&mut living, Recipe::Mill, USED);
    cook(&mut living, Recipe::Stew, 2);
    cook(&mut living, Recipe::Bake, USED);
    let counter = living.things.ids().into_iter().find(|&i| living.things.get(i).is_some_and(|t| t.kind == Kind::Counter && root_place(&living, i) == Some(at.inn)));
    for id in living.things.ids() {
        let Some(t) = living.things.get(id).copied() else { continue };
        if matches!(t.kind, Kind::Loaf | Kind::Stew) && root_place(&living, id) == Some(at.inn) && matches!(t.at, At::In(_)) {
            if let Some(c) = counter {
                let _ = living.things.move_to(id, At::On(c));
            }
            let _ = living.things.set_owner(id, Owner::Person(KEEPER));
        }
    }
    for &b in &barrels {
        let _ = living.things.set_open(b, false);
    }

    // 08:30 The keeper sees what is left.
    advance_to(&mut sim, start, KEEPER_SEES_RESULT);
    for kind in [STAPLE, Kind::Grain, Kind::Wood] {
        see(&mut soc, KEEPER, place_key(kind, at.inn), inn_stock(&living, kind), KEEPER_SEES_RESULT);
    }

    // The next day, shortly before noon, the keeper looks again.
    advance_to(&mut sim, start, KEEPER_SEES_NOW);
    for kind in [STAPLE, Kind::Grain, Kind::Wood] {
        see(&mut soc, KEEPER, place_key(kind, at.inn), inn_stock(&living, kind), KEEPER_SEES_NOW);
    }
    advance_to(&mut sim, start, NOON2);
    let mut dropped = Vec::new();
    sim.drain(&mut dropped);
    sim.set_incidents(true);
    sim.set_tidings(true);
    sim.set_contact(true);

    // Who likes whom. The society seeds relations only by direct values, so these are set so:
    // the farmer and the keeper have long known each other and get on.
    soc.minds.adjust(FARMER, KEEPER, 40, 45, 25);
    soc.minds.adjust(KEEPER, FARMER, 40, 40, 25);

    let board = Board::on_square(sim.world());
    let mut life = Life::new(&sim, &mut soc);
    life.seed = seed;
    life.living = Some(living);
    life.adopt_ledger(&mut soc);
    let player = with_player.then_some(PLAYER);
    if let Some(who) = player {
        let tile = sim.world().place(at.inn).entry;
        life.set_visitors(vec![Stand { who, place: Some(at.inn), tile: Pos::new(tile.x, tile.y) }], 20);
    }
    Flour { sim, soc, board, life, at, player }
}

fn root_place(living: &Living, id: world::things::ThingId) -> Option<PlaceId> {
    match living.things.root(id) {
        At::Room(p, _) => Some(p),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admit::{world_stock, Holder};
    use crate::ledger::{Account, No};
    use world::Evidence;

    fn noon2(f: &Flour) -> GameTime {
        f.sim.now()
    }

    #[test]
    fn the_scene_stands_where_it_should() {
        let f = flour(true);
        assert_eq!(noon2(&f).hour(), 12);
        assert_eq!(noon2(&f).day(), sim_start_day() + 1);
        let stands = crate::speech::resident_stands(&f.sim);
        let place = |w: PersonId| stands[w.index()].place;
        for w in [KEEPER, FARMER, STRANGER, GOSSIP] {
            assert_eq!(place(w), Some(f.at.inn), "{w:?}");
        }
        assert_eq!(place(CHILD), Some(f.at.child_home));
        assert_eq!(place(SMITH), Some(f.at.forge));
        let near = |a: PersonId, b: PersonId| (stands[a.index()].tile.x - stands[b.index()].tile.x).abs().max((stands[a.index()].tile.y - stands[b.index()].tile.y).abs());
        assert!(near(KEEPER, FARMER) <= 5);
        assert!(f.life.living().is_some());
        assert_eq!(f.life.living().unwrap().reconcile(), Ok(()));
    }

    fn sim_start_day() -> u64 {
        let (w, _) = flour_world();
        Sim::new(w).now().day()
    }

    #[test]
    fn flour_fixture_beliefs_come_from_observation() {
        let f = flour(false);
        let now = f.sim.now();
        let kinds = [STAPLE, Kind::Grain, Kind::Wood];
        let mut found: Vec<(u32, u16, u32)> = Vec::new();
        for who in 0..=6u32 {
            for kind in kinds {
                for p in 0..=6u32 {
                    if let Some(v) = f.soc.minds.state(PersonId(who), person_key(kind, PersonId(p)), now) {
                        found.push((who, kind as u16, p));
                        assert!(v.evidence >= Evidence::Witnessed || v.teller.is_some(), "stock belief without a root");
                        assert!(v.held_at <= v.learnt_at && v.learnt_at <= now, "belief from the future");
                    }
                }
                for place in f.sim.world().places.iter().map(|p| p.id) {
                    if let Some(v) = f.soc.minds.state(PersonId(who), place_key(kind, place), now) {
                        found.push((who, kind as u16, 1000 + place.0));
                        assert!(v.evidence >= Evidence::Witnessed || v.teller.is_some(), "stock belief without a root");
                        assert!(v.held_at <= v.learnt_at && v.learnt_at <= now, "belief from the future");
                    }
                }
            }
        }
        let flour = STAPLE as u16;
        let inn = 1000 + f.at.inn.0;
        let mut expect = vec![
            (KEEPER.0, flour, inn), (KEEPER.0, Kind::Grain as u16, inn), (KEEPER.0, Kind::Wood as u16, inn),
            (FARMER.0, flour, FARMER.0),
            (STRANGER.0, flour, STRANGER.0), (STRANGER.0, flour, FARMER.0),
            (GOSSIP.0, flour, FARMER.0),
        ];
        found.sort();
        expect.sort();
        assert_eq!(found, expect, "exactly the beliefs the history gave");
        // The keeper believes the inn has none, and has it from its own eyes, lately.
        let key = place_key(STAPLE, f.at.inn);
        let v = f.soc.minds.state(KEEPER, key, now).expect("the keeper looked");
        assert_eq!(v.value, Some(0));
        assert_eq!(v.evidence, Evidence::Witnessed);
        assert!(now.since(v.held_at) <= 30 * GameTime::MINUTE);
        // And it is true.
        assert_eq!(world_stock(&f.life.living().unwrap().things, STAPLE, Holder::Place(f.at.inn)), 0);
        // The child has no belief about the staple anywhere; nor has the smith.
        for who in [CHILD, SMITH] {
            assert!(found.iter().all(|e| e.0 != who.0), "{who:?}");
        }
        // Only the farmer, the stranger who sold it and the gossip who saw it know her stock.
        let key = person_key(STAPLE, FARMER);
        let knowers: Vec<u32> = (0..=6).filter(|&w| f.soc.minds.state(PersonId(w), key, now).is_some()).collect();
        assert_eq!(knowers, [FARMER.0, STRANGER.0, GOSSIP.0]);
        assert_eq!(f.soc.minds.state(FARMER, key, now).and_then(|v| v.value), Some(i32::from(FARMER_BOUGHT)));
        let r = |a, b| f.soc.minds.relation(PersonId(a), PersonId(b));
        assert_eq!((r(2, 0), r(0, 2)), (world::Relation::STRANGER, world::Relation::STRANGER), "the stranger and the keeper have never met");
        assert!(r(1, 0).liking > 0 && r(0, 1).liking > 0, "the farmer and the keeper like each other");
        // The keeper does not know the farmer carries any: that is for someone to say.
        assert!(f.soc.minds.state(KEEPER, key, now).is_none());
    }

    #[test]
    fn flour_fixture_is_deterministic() {
        for with_player in [false, true] {
            let (a, b) = (flour(with_player), flour(with_player));
            assert_eq!(a.hash(), b.hash());
        }
        assert_ne!(flour(false).hash(), flour(true).hash());
    }

    #[test]
    fn flour_fixture_lawful_path_exists() {
        let f = flour(true);
        let l = f.life.living().unwrap();
        // The farmer holds enough, the keeper has the coins, and the town's own transfer accepts
        // the sale; it is tried on copies and nothing is done.
        let lot = l.things.held_by(FARMER).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == STAPLE)).expect("the farmer holds some");
        assert_eq!(l.things.get(lot).unwrap().qty, FARMER_BOUGHT);
        let price = 2 * FARMER_PRICE;
        assert!(l.ledger.coins(Account::Person(KEEPER)) >= price);
        let (mut things, mut ledger) = (l.things.clone(), l.ledger.clone());
        assert_eq!(ledger.sell(f.sim.world(), &mut things, lot, 2, FARMER, KEEPER, price, 9), Ok(()));
        // The stranger's three are a second, dearer path.
        let spare = l.things.held_by(STRANGER).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == STAPLE)).expect("the stranger has three");
        assert_eq!(l.things.get(spare).unwrap().qty, STRANGER_BROUGHT - FARMER_BOUGHT);
        let (mut things, mut ledger) = (l.things.clone(), l.ledger.clone());
        assert_eq!(ledger.sell(f.sim.world(), &mut things, spare, 2, STRANGER, KEEPER, 2 * ASKED, 9), Ok(()));
        // And it is not guaranteed: the keeper holds no belief that the farmer has any.
        assert!(f.soc.minds.state(KEEPER, person_key(STAPLE, FARMER), f.sim.now()).is_none());
        // The scene itself is untouched by the check.
        assert_eq!(l.reconcile(), Ok(()));
    }

    #[test]
    fn t33_no_stock_or_no_coins_rejects_atomically() {
        let f = flour(false);
        let l = f.life.living().unwrap();
        let before = (l.things.clone(), l.ledger.clone());
        let same = |things: &world::things::Things, ledger: &crate::ledger::Ledger| {
            let (mut a, mut b) = (kernel::Hash64::new(), kernel::Hash64::new());
            things.digest(&mut a);
            before.0.digest(&mut b);
            a.finish() == b.finish() && ledger.entries() == before.1.entries() && ledger.coins(Account::Person(KEEPER)) == before.1.coins(Account::Person(KEEPER)) && ledger.coins(Account::Person(FARMER)) == before.1.coins(Account::Person(FARMER))
        };
        let lot = l.things.held_by(FARMER).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == STAPLE)).unwrap();
        // The keeper has none to give: a sale by the keeper of what the keeper does not hold.
        let (mut things, mut ledger) = (l.things.clone(), l.ledger.clone());
        assert_eq!(ledger.sell(f.sim.world(), &mut things, lot, 1, KEEPER, FARMER, 3, 9), Err(No::NotYours));
        assert!(same(&things, &ledger));
        // More than the seller holds.
        assert_eq!(ledger.sell(f.sim.world(), &mut things, lot, FARMER_BOUGHT + 1, FARMER, KEEPER, 3, 9), Err(No::Store(world::things::Refuse::TooFew)));
        assert!(same(&things, &ledger));
        // A buyer without the coins: the child has none to spare.
        let (mut things, mut ledger) = (l.things.clone(), l.ledger.clone());
        let poor = ledger.coins(Account::Person(CHILD)) + 1;
        assert_eq!(ledger.sell(f.sim.world(), &mut things, lot, 1, FARMER, CHILD, poor, 9), Err(No::Funds));
        assert!(same(&things, &ledger));
        // A payment without the coins moves nothing either.
        let rich = ledger.coins(Account::Person(KEEPER)) + 1;
        assert_eq!(ledger.pay(Account::Person(KEEPER), Account::Person(FARMER), rich, 9), Err(No::Funds));
        assert!(same(&things, &ledger));
        assert_eq!(l.reconcile(), Ok(()));
    }
}
