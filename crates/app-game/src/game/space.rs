//! Where the player is in the world: a position in units (1/256 of a tile) on a floor, the street or a level of a
//! building, as everybody's. Out of doors the player walks on the tiles of the map; in a building on the cells of its
//! plan where a body has room, through doorways and over stairs. A building is entered and left by walking through its
//! outer door.
//!
//! This file has the position itself and what may be stood on; the walk is in `walk`, the outer doors in `doors`, the
//! stairs in `stairs` and what a hand reaches in `reach`.

mod doors;
mod reach;
mod stairs;
mod walk;

use super::*;
use sim::{Floor, Floors};
use world::built::{units_of_tile, Building, Cell, Fixture, FixtureKind, Side, UNIT};

/// How near the outer door, in units along either axis, the player stands at it.
const AT_DOOR: i32 = 96;
/// Half the box of the feet out of doors, in units: across and down.
const FEET: (i32, i32) = (64, 32);

/// A fixture of a building: the place, the level and its number in the plan of the level.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Fix {
    pub place: PlaceId,
    pub level: i8,
    pub nr: usize,
}

/// The building the player is in, as a walker uses it.
pub(crate) struct Within {
    place: PlaceId,
    floors: Floors,
}

/// The step of a way somebody faces.
pub(crate) const fn step_of(f: Facing) -> (i32, i32) {
    match f {
        Facing::Up => (0, -1),
        Facing::Down => (0, 1),
        Facing::Left => (-1, 0),
        Facing::Right => (1, 0),
    }
}

/// The way somebody faces who goes by a step.
pub(crate) fn facing_of((dx, dy): (i32, i32), else_: Facing) -> Facing {
    match (dx, dy) {
        (_, 1..) => Facing::Down,
        (_, ..=-1) => Facing::Up,
        (1.., _) => Facing::Right,
        (..=-1, _) => Facing::Left,
        _ => else_,
    }
}

impl Game {
    /// Where the player stands: the floor and the position on it, in units.
    pub fn spot(&self) -> setting::Spot {
        spot_on(self.floor, self.x, self.y)
    }

    /// Puts the player somewhere at once. For what is no walk: a developer's run, waking after a fall, tests.
    pub fn teleport(&mut self, floor: Floor, x: i32, y: i32) {
        self.move_to(floor, x, y);
        self.walked = 0;
        self.climbed = false;
    }

    /// Puts the player on the middle of a tile of the street.
    pub fn stand_on(&mut self, p: Pos) {
        let (x, y) = units_of_tile(p);
        self.teleport(Floor::Out, x, y);
    }

    /// Puts the player just inside the outer door of a building.
    pub fn put_in(&mut self, place: PlaceId) {
        let Some((x, y)) = self.sim.world().building(place).map(|b| b.door.middle()) else { return };
        self.teleport(Floor::In { place, level: 0 }, x, y);
    }

    /// Puts the player where a person stands.
    #[cfg(test)]
    pub fn stand_where(&mut self, who: PersonId) {
        let (floor, (x, y)) = (self.sim.bodies()[who.index()].floor, self.feet(who));
        self.teleport(floor, x, y);
    }

    /// The fixtures of a kind on every level of the building the player is in, the player's own level first.
    #[cfg(test)]
    pub(crate) fn fixtures_of(&self, kind: FixtureKind) -> Vec<Fix> {
        let Some(b) = self.building() else { return Vec::new() };
        let mut found: Vec<Fix> = b.levels.iter().flat_map(|l| l.fixtures.iter().enumerate().filter(|(_, f)| f.kind == kind).map(|(nr, _)| Fix { place: b.place, level: l.nr, nr })).collect();
        found.sort_by_key(|f| f.level != self.floor.level());
        found
    }

    /// Puts the player on a free cell by a fixture of their building, facing it when it can be.
    #[cfg(test)]
    pub(crate) fn stand_at(&mut self, at: Fix) {
        let l = self.building().and_then(|b| b.level(at.level)).expect("the level of the fixture");
        let (r, cells) = (l.fixtures[at.nr].floor, l.cells);
        let free = cells.cells().filter(|&c| self.free_cell(at.level, c));
        let mut near: Vec<(i64, (i32, i32))> = free.map(|c| c.middle()).map(|(x, y)| (r.apart2(x, y), (x, y))).collect();
        near.sort();
        for (_, (x, y)) in near.into_iter().take(12) {
            self.teleport(Floor::In { place: at.place, level: at.level }, x, y);
            for facing in [sim::Facing::Up, sim::Facing::Down, sim::Facing::Left, sim::Facing::Right] {
                self.facing = facing;
                if self.fixture_ahead() == Some(at) {
                    return;
                }
            }
        }
        panic!("no place by {at:?}");
    }

    /// A pixel of the frame where the picture shows a goal and a click finds it.
    #[cfg(test)]
    pub(crate) fn pixel_of(&self, goal: crate::pointer::Goal) -> Option<(i32, i32)> {
        crate::view::project::pixel_of(self, goal)
    }

    /// The one way the player's position changes: the simulation is told, and what a walker needs of a building is made
    /// when one is entered.
    pub(super) fn move_to(&mut self, floor: Floor, x: i32, y: i32) {
        (self.floor, self.x, self.y) = (floor, x, y);
        self.sim.set_player(x, y, floor);
        let place = floor.place();
        if self.within.as_ref().map(|w| w.place) != place {
            let world = self.sim.world();
            self.within = place.and_then(|p| Some(Within { place: p, floors: Floors::new(world.building(p)?, i32::from(world.params.tile_cm)) }));
        }
    }

    /// The place whose building the player is in.
    pub fn room_place(&self) -> Option<PlaceId> {
        self.floor.place()
    }

    /// True when the player is in a building.
    pub fn indoors(&self) -> bool {
        self.floor != Floor::Out
    }

    /// The plan of the building the player is in.
    pub(crate) fn building(&self) -> Option<&Building> {
        self.sim.world().building(self.room_place()?)
    }

    /// The tile the player stands on; in a building the tile of the map under them.
    pub fn player_tile(&self) -> Pos {
        Pos::new(self.x.div_euclid(UNIT), self.y.div_euclid(UNIT))
    }

    /// The tile of the street the player is at: their own out of doors, the step before the door of the building they
    /// are in.
    pub fn street_tile(&self) -> Pos {
        self.building().map_or(self.player_tile(), |b| b.step)
    }

    /// True when feet may stand on a tile of the street. The one definition for the player's walk, the pointer's
    /// planner and the probe's `goto`. A door tile is entered by a push, not stood on.
    pub fn standable(&self, p: Pos) -> bool {
        let map = &self.sim.world().map;
        map.walkable(p) && map.get(p) != Tile::Door
    }

    /// True when a body has room on a cell of a level of the building the player is in.
    pub(crate) fn free_cell(&self, level: i8, c: Cell) -> bool {
        self.within.as_ref().is_some_and(|w| w.floors.free((level, c)))
    }

    /// True when the player may not stand at a position of their floor.
    pub(crate) fn blocked(&self, x: i32, y: i32) -> bool {
        match self.floor {
            Floor::In { level, .. } => !self.free_cell(level, Cell::of(x, y)),
            Floor::Out => {
                let (w, h) = FEET;
                [(x - w, y - h), (x + w - 1, y - h), (x - w, y + h - 1), (x + w - 1, y + h - 1)].iter().any(|&(px, py)| !self.standable(Pos::new(px.div_euclid(UNIT), py.div_euclid(UNIT))))
            }
        }
    }

    /// The way over the free cells and the links of the building the player is in, from where they stand to a cell of a
    /// level, the start left out. None when there is no way.
    pub(crate) fn way_inside(&mut self, to: (i8, Cell)) -> Option<Vec<(i8, Cell)>> {
        let from = (self.floor.level(), Cell::of(self.x, self.y));
        let within = self.within.as_mut()?;
        let b = self.sim.world().building(within.place)?;
        let way = within.floors.way(b, from, to)?;
        Some(way.into_iter().map(|(node, _)| node).collect())
    }

    /// The free cell nearest to a position on a level of the building the player is in.
    pub(crate) fn cell_near(&self, level: i8, (x, y): (i32, i32), within: i64) -> Option<Cell> {
        let l = self.building()?.level(level)?;
        let far = |c: Cell| {
            let (mx, my) = c.middle();
            i64::from(mx - x).pow(2) + i64::from(my - y).pow(2)
        };
        let lattice = self.within.as_ref()?.floors.lattice(level)?;
        lattice.nearest((x, y), l.cells, |c| far(c) <= within * within)
    }

    /// Where a person's feet are, in units of their floor.
    pub fn feet(&self, who: PersonId) -> (i32, i32) {
        let body = &self.sim.bodies()[who.index()];
        (body.x, body.y)
    }

    /// The tile a person is on; in a building the tile of the map under them.
    pub fn tile_of(&self, who: PersonId) -> Pos {
        let (x, y) = self.feet(who);
        Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT))
    }

    /// Where a person is, for the picture.
    pub(crate) fn spot_of(&self, who: PersonId) -> setting::Spot {
        let b = &self.sim.bodies()[who.index()];
        spot_on(b.floor, b.x, b.y)
    }

    /// True when a person is with the player: both out of doors, or on one level of one building and in each other's
    /// sight.
    pub fn with_player(&self, who: PersonId) -> bool {
        self.sim.by_the_player(who, i32::MAX)
    }
}

/// A spot of the picture from a floor of the simulation.
pub(crate) fn spot_on(floor: Floor, x: i32, y: i32) -> setting::Spot {
    let floor = match floor {
        Floor::Out => setting::Floor::Out,
        Floor::In { place, level } => setting::Floor::In { place, level },
    };
    setting::Spot { floor, x, y }
}

/// The middle of a tile of the street, for the picture.
pub(crate) fn spot_of_tile(p: Pos) -> setting::Spot {
    let (x, y) = units_of_tile(p);
    setting::Spot { floor: setting::Floor::Out, x, y }
}
