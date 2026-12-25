//! The inside of every building (decision 467): levels, rooms, the way between levels and the furniture, drawn from
//! the seed and the place. The plan is `world::built`; this module fills it.
//!
//! A building is tried several times over, each time with draws of its own, until everything it cannot do without has
//! found room; later tries ask for less (smaller things, no second room). Everybody of a household has a bed of their
//! own, but a married couple shares one and the youngest may have a cradle: `least_size` tells the layout how much ground that
//! takes. So the lattice alone decides
//! what fits, and a house of three tiles by three and one of seven by five are made by the same rules.
//!
//! `plan` divides a level into rooms, `links` puts stairs and hatches, `draft` keeps a level in which every place to
//! stand stays joined to the door, `fit` puts single pieces and groups, `furnish` says what each kind of place has,
//! `windows` opens the outer walls last, and `check` lists what is wrong with a building.

#[cfg(test)]
mod bed_tests;
pub mod check;
mod draft;
mod fit;
mod furnish;
mod links;
mod plan;
mod sizes;
#[cfg(test)]
mod tests;
mod windows;

use kernel::{stream, PersonId};
use world::built::{Building, Cell, FixtureKind, Level, Link, Rect, FINE};
use world::{Person, Place, PlaceKind, World};

use crate::rng::Rng;
use draft::Draft;
use fit::Fitter;
use furnish::Sleeper;
use links::Way;
use sizes::Make;

/// How often a building is tried.
const TRIES: u64 = 40;
/// Marks the runs of draws of this module: no other subject of the generator is so great.
const SUBJECT: u64 = 1 << 40;

/// What a try asks for.
#[derive(Clone, Copy)]
struct Ask {
    storey: bool,
    cellar: bool,
    /// A second room on the ground floor.
    split: bool,
    small: bool,
}

/// One try at a building, with what it lacks (weighted) and what was left out for want of room.
struct Made {
    building: Building,
    missing: u32,
    left: Vec<FixtureKind>,
}

/// The tiles a home is at least wide and deep, so that everybody of a household of `people` has a bed in it,
/// though nobody is married: the sizes were found by building homes of every size with doors everywhere.
pub(crate) fn least_size(people: usize, tile_cm: u16) -> (i32, i32) {
    let (wide, deep) = match people {
        0..=3 => (360, 360),
        4 => (440, 360),
        5 => (620, 360),
        6 => (720, 480),
        // only where several households share a home
        _ => (880 + 120 * (people as i32 - 7) / 2, 480),
    };
    let tiles = |cm: i32| (cm + i32::from(tile_cm) - 1) / i32::from(tile_cm);
    (tiles(wide).max(3), tiles(deep).max(3))
}

/// The buildings of a world, one for each indoor place, in the order of the places. The world's places, people and
/// bios must stand; nothing else of it is read.
pub(crate) fn raise(world: &World) -> Vec<Building> {
    raise_counted(world).into_iter().map(|(b, _)| b).collect()
}

/// As `raise`, each building with the things left out of it.
fn raise_counted(world: &World) -> Vec<(Building, Vec<FixtureKind>)> {
    world.places.iter().filter(|p| p.indoor).map(|p| House::of(world, p).made()).map(|m| (m.building, m.left)).collect()
}

/// A place to build on and who will use it.
struct House<'a> {
    seed: u64,
    tile: i32,
    place: &'a Place,
    residents: Vec<&'a Person>,
    /// The trades worked here, each once, in the order of the people.
    trades: Vec<&'a str>,
    /// Pairs of residents married to each other.
    married: Vec<(PersonId, PersonId)>,
    /// 0 poor, 1 like most, 2 rich.
    wealth: u8,
    storey: bool,
    cellar: bool,
}

impl<'a> House<'a> {
    fn of(world: &'a World, place: &'a Place) -> House<'a> {
        let residents: Vec<&Person> = world.people.iter().filter(|p| p.home == place.id).collect();
        let mut trades: Vec<&str> = Vec::new();
        for p in world.people.iter().filter(|p| p.work == place.id) {
            if !trades.contains(&p.trade.as_str()) {
                trades.push(&p.trade);
            }
        }
        let married = world.couples(place.id);
        let mut rng = Rng::new(world.params.seed, stream::GENESIS, SUBJECT | u64::from(place.id.0) << 8 | 0xff);
        // a store or a tavern feeds its people better than a field does
        let better = residents.iter().any(|p| matches!(world.place(p.work).kind, PlaceKind::Store | PlaceKind::Tavern));
        let wealth = match place.kind {
            PlaceKind::Home => [0, 1, 1, 2][rng.below(4) as usize].max(u8::from(better)),
            _ => 1 + rng.below(2) as u8,
        };
        let third = [rng.below(3) == 0, rng.below(3) == 0];
        let (storey, cellar) = match place.kind {
            PlaceKind::Tavern => (true, true),
            PlaceKind::Store => (false, true),
            PlaceKind::Home => (third[0], third[1]),
            PlaceKind::Shrine => (false, false),
            _ => (false, third[1]),
        };
        House { seed: world.params.seed, tile: i32::from(world.params.tile_cm), place, residents, trades, married, wealth, storey, cellar }
    }

    /// The first try that lacks nothing, or else the one that lacks least.
    fn made(&self) -> Made {
        let mut best: Option<Made> = None;
        for k in 0..TRIES {
            let mut rng = Rng::new(self.seed, stream::GENESIS, SUBJECT | u64::from(self.place.id.0) << 8 | k);
            let home = self.place.kind == PlaceKind::Home;
            let ask = Ask {
                // who finds no bed on the ground gets a storey
                storey: self.storey && k < 32 || home && k >= 3 && k % 4 != 3,
                cellar: self.cellar && (k < 24 || !home),
                split: k % 3 != 2,
                small: k >= 6,
            };
            let made = self.build(&mut rng, ask);
            if made.missing == 0 {
                return made;
            }
            if best.as_ref().is_none_or(|b| made.missing < b.missing) {
                best = Some(made);
            }
        }
        best.expect("a building was tried")
    }

    fn sleepers(&self) -> Vec<Sleeper> {
        // the youngest sleeps in a cradle while small enough
        let child = self.residents.iter().min_by_key(|p| (p.age, p.id)).filter(|p| p.age < 3).map(|p| p.id);
        let single = self.residents.iter().filter(|p| Some(p.id) != child && !self.married.iter().any(|&(a, b)| a == p.id || b == p.id)).count();
        let mut out = vec![Sleeper::Two; self.married.len()];
        out.extend(vec![Sleeper::One; single]);
        out.extend(child.map(|_| Sleeper::Child));
        out
    }

    fn build(&self, rng: &mut Rng, ask: Ask) -> Made {
        let (place, tile, wealth) = (self.place, self.tile, self.wealth);
        let (c, kind) = (place.corner, place.kind);
        let home = kind == PlaceKind::Home;
        let cells = Rect::new(c.x * FINE, c.y * FINE, (c.x + place.width) * FINE, (c.y + place.height) * FINE);
        let make = match wealth {
            _ if ask.small || cells.width().min(cells.height()) <= sizes::cells(360, tile) => Make::Small,
            2 => Make::Good,
            _ => Make::Plain,
        };
        let outer = plan::outer_door(rng, place, cells);
        let front = plan::front(place);
        let door = Cell::new((outer.cells.x0 + outer.cells.x1 - 1) / 2, (outer.cells.y0 + outer.cells.y1 - 1) / 2);
        // a home whose beds go above has the ground for living
        let split = ask.split && !(home && ask.storey);
        let rooms = plan::ground(rng, kind, plan::inside(cells), outer, split && kind != PlaceKind::Shrine, tile);
        let level = |nr: i8, cells: Rect, plan: plan::Plan| Level { nr, cells, rooms: plan.rooms, openings: plan.openings, fixtures: Vec::new(), stations: Vec::new() };
        let mut ground = Draft::new(level(0, cells, rooms), door, tile);
        let (mut missing, mut left): (u32, Vec<FixtureKind>) = (0, Vec::new());
        let order: Vec<usize> = (0..ground.level.rooms.len()).collect();
        // the way down starts behind the main room, but nobody goes through a bedroom to it
        let behind: Vec<usize> = if home { vec![0] } else { order.iter().rev().copied().collect() };

        let up = if ask.storey { links::stairs(&mut ground, rng, &order, make, false) } else { None };
        if ask.storey && up.is_none() {
            missing += 4;
            left.push(FixtureKind::Stairs);
        }
        let mut down = None;
        if ask.cellar {
            if !home && kind != PlaceKind::Workshop {
                down = links::stairs(&mut ground, rng, &behind, make, true);
            }
            if down.is_none() {
                down = links::hatch(&mut ground, rng, &behind, make);
            }
            if down.is_none() {
                missing += if home { 1 } else { 4 };
                left.push(FixtureKind::Hatch);
            }
        }

        let mut levels = Vec::new();
        let mut sleepers = self.sleepers();
        let adults = self.residents.iter().filter(|p| p.age >= 16).count();
        let mut finish = |rng: &mut Rng, d: Draft| {
            let (mut level, mut l) = d.done();
            left.append(&mut l);
            if level.nr >= 0 {
                windows::add(rng, &mut level);
            }
            levels.push(level);
        };
        let mut furnish = |rng: &mut Rng, d: Draft, with: &mut dyn FnMut(&mut Fitter)| {
            let mut fit = Fitter { d, rng, make, wealth, missing: 0 };
            with(&mut fit);
            missing += fit.missing;
            fit.d
        };

        // ways whose other end found no room, and the links of the others
        let mut cut = Vec::new();
        let (mut below, mut over) = (None, None);
        if let Some(way) = down {
            let need = Rect::new(way.low.x - 1, way.low.y - 1, way.low.x + 2, way.low.y + 2);
            let need = if way.kind == FixtureKind::Stairs { around(need, way.floor) } else { need };
            let under = plan::cellar(rng, cells, need, tile);
            let plan = plan::Plan { rooms: vec![world::built::Room { cells: plan::inside(under), purpose: world::built::RoomUse::Store }], openings: Vec::new() };
            let mut d = Draft::new(level(-1, under, plan), way.low, tile);
            match arrive(&mut d, &way) {
                Some(far) => below = Some(way.link(-1, far)),
                None => cut.push(way.kind),
            }
            let most = if kind == PlaceKind::Tavern { FixtureKind::Barrel } else { FixtureKind::Crate };
            let d = furnish(rng, d, &mut |fit| furnish::stock(fit, 0, most));
            finish(rng, d);
        }
        let mut above = None;
        if let Some(way) = up {
            let wanted = if home { sleepers.len().clamp(1, 3) as i32 } else { rng.range(2, 4) };
            let open = home && rng.percent(30);
            let plan = plan::storey(rng, plan::inside(cells), way.floor, way.wall, wanted, open, tile);
            let mut d = Draft::new(level(1, cells, plan), way.high, tile);
            match arrive(&mut d, &way) {
                Some(far) => over = Some(way.link(0, far)),
                None => cut.push(way.kind),
            }
            above = Some(furnish(rng, d, &mut |fit| furnish::storey(fit, home, &mut sleepers, adults)));
        }
        let ground = furnish(rng, ground, &mut |fit| match kind {
            PlaceKind::Home => furnish::home(fit, &mut sleepers, self.residents.len(), adults, up.is_some(), &self.trades),
            PlaceKind::Tavern => furnish::tavern(fit, front),
            PlaceKind::Store => furnish::store(fit, front),
            PlaceKind::Shrine => furnish::shrine(fit, front),
            _ => furnish::workshop(fit, &self.trades),
        });
        finish(rng, ground);
        if let Some(d) = above {
            finish(rng, d);
        }
        missing += 4 * cut.len() as u32;
        left.append(&mut cut);
        // a way that was cut leads nowhere and is no link, should the best try be one with such a way
        let links: Vec<Link> = below.into_iter().chain(over).collect();
        let (dx, dy) = front.step();
        let step = world::Pos::new(place.entry.x + dx, place.entry.y + dy);
        Made { building: Building { place: place.id, levels, links, door, step }, missing, left }
    }
}

/// The box of cells that holds a box of cells and a box of units.
fn around(cells: Rect, units: Rect) -> Rect {
    let (from, to) = (Cell::of(units.x0, units.y0), Cell::of(units.x1 - 1, units.y1 - 1));
    Rect::new(cells.x0.min(from.x), cells.y0.min(from.y), cells.x1.max(to.x + 1), cells.y1.max(to.y + 1))
}

/// The other end of a way: a flight of stairs takes floor there too, a ladder none. False when the level has no room
/// for the flight, or the cell one steps off it onto is cut off; else the flight put here, none for a ladder.
fn arrive(d: &mut Draft, way: &Way) -> Option<Option<u16>> {
    let mut far = None;
    if way.kind == FixtureKind::Stairs {
        let room = d.level.rooms.iter().position(|r| r.cells.holds(way.floor.x0.div_euclid(world::built::CELL), way.floor.y0.div_euclid(world::built::CELL))).unwrap_or(0);
        if !d.put(room, way.kind, way.floor, way.facing, way.seed, &[]) {
            return None;
        }
        far = Some(d.level.fixtures.len() as u16 - 1);
    }
    let here = if d.level.nr < 0 { way.low } else { way.high };
    d.hold(here);
    d.joined(here).then_some(far)
}
