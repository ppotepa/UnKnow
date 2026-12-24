//! Who is together with whom, and how far apart two people are.
//!
//! Out of doors two people are together when they are near. In a building they are together when they are on one level
//! and see each other: in one room, or through a doorway that stands open. An arch always stands open, a door only
//! while somebody is in the doorway, as in the simulation (`sim::Sim::close`). A wall, a shut door or a floor between
//! them parts them, however few steps it is. Talk, hearing and what a resident notices of others all ask here.

use kernel::PlaceId;
use world::built::{Building, Cell, UNIT};
use world::things::Stand;
use world::World;

/// The people about and the buildings they are in, as one looks at who is together.
#[derive(Clone, Copy, Debug)]
pub struct Sight<'a> {
    /// The buildings of the world, sorted by place.
    pub built: &'a [Building],
    /// Everybody whose standing in a doorway keeps its door open.
    pub stands: &'a [Stand],
}

/// How far apart two people are, in tiles along the longer axis: from tile to tile out of doors, from position to
/// position in a building, a part of a tile counting as a whole one, so that "within n tiles" is never more than that.
pub fn gap(a: &Stand, b: &Stand) -> i32 {
    if a.place.is_some() && a.place == b.place {
        let far = (a.x - b.x).abs().max((a.y - b.y).abs());
        return (far + UNIT - 1) / UNIT;
    }
    let (p, q) = (a.tile(), b.tile());
    (p.x - q.x).abs().max((p.y - q.y).abs())
}

impl<'a> Sight<'a> {
    pub fn of(world: &'a World, stands: &'a [Stand]) -> Sight<'a> {
        Sight { built: &world.built, stands }
    }

    fn building(&self, place: PlaceId) -> Option<&'a Building> {
        self.built.binary_search_by_key(&place, |b| b.place).ok().map(|i| &self.built[i])
    }

    /// Whether nothing parts two people: both are out of doors, or they see each other on one level of one building.
    /// Out of doors the distance alone decides, so ask `together` there.
    pub fn sees(&self, a: &Stand, b: &Stand) -> bool {
        a.place == b.place && a.place.is_none_or(|place| self.sees_spot(a, place, b.level, (b.x, b.y)))
    }

    /// Whether somebody sees a position on a level of a building from where they stand in it.
    pub fn sees_spot(&self, who: &Stand, place: PlaceId, level: i8, at: (i32, i32)) -> bool {
        if who.place != Some(place) {
            return false;
        }
        let stands_in = |door: &world::built::Opening| {
            self.stands.iter().any(|s| {
                let c = Cell::of(s.x, s.y);
                s.place == Some(place) && s.level == level && door.cells.holds(c.x, c.y)
            })
        };
        self.building(place).is_some_and(|b| b.sees((who.level, who.x, who.y), (level, at.0, at.1), stands_in))
    }

    /// Whether two people are together, no more than `tiles` apart.
    pub fn together(&self, a: &Stand, b: &Stand, tiles: i32) -> bool {
        gap(a, b) <= tiles && self.sees(a, b)
    }
}

/// A spot out of sight in the building `of` is in: over or under them, on another level. For tests.
#[cfg(test)]
pub(crate) fn elsewhere(world: &World, of: Stand, who: kernel::PersonId) -> Stand {
    let b = of.place.and_then(|p| world.building(p)).expect("in a building");
    let level = b.levels.iter().map(|l| l.nr).find(|&nr| nr != of.level).expect("another level");
    Stand { who, level, ..of }
}

/// A spot from which `of` is seen exactly `tiles` away, on their level of their building or in the open: for tests.
#[cfg(test)]
pub(crate) fn off(world: &World, of: Stand, who: kernel::PersonId, tiles: i32) -> Stand {
    let Some(place) = of.place else { return Stand { who, x: of.x + tiles * UNIT, ..of } };
    let level = world.building(place).and_then(|b| b.level(of.level)).expect("a level");
    let lattice = level.lattice(i32::from(world.params.tile_cm));
    let cells = (level.cells.y0..level.cells.y1).flat_map(|y| (level.cells.x0..level.cells.x1).map(move |x| Cell::new(x, y)));
    let spots = cells.filter(|&c| lattice.free(c)).map(|c| Stand { x: c.middle().0, y: c.middle().1, who, ..of });
    let sight = Sight::of(world, &[]);
    let found = spots.into_iter().find(|s| gap(&of, s) == tiles && sight.sees(&of, s));
    found.unwrap_or_else(|| panic!("no spot {tiles} tiles off {of:?}"))
}

/// Where something in a building is, seen from somebody else's floor of it: a fact for a line to word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Storey {
    /// On the same level.
    Here,
    Upstairs,
    /// On a lower level that is not a cellar.
    Downstairs,
    InTheCellar,
}

/// The level of a building something is on against the level `from` somebody asks from.
pub fn storey(from: i8, level: i8) -> Storey {
    match level.cmp(&from) {
        std::cmp::Ordering::Equal => Storey::Here,
        std::cmp::Ordering::Greater => Storey::Upstairs,
        std::cmp::Ordering::Less if level < 0 => Storey::InTheCellar,
        std::cmp::Ordering::Less => Storey::Downstairs,
    }
}
