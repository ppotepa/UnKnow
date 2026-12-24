//! Where the player is in the world: a position in units (1/256 of a tile) on a floor, the street or a level of a
//! building, as everybody's. Out of doors the player walks on the tiles of the map; in a building on the cells of its
//! plan where a body has room, through doorways and over stairs. A building is entered and left by walking through its
//! outer door.

use super::*;
use sim::{Floor, Floors};
use world::built::{units_of_tile, Building, Cell, Fixture, FixtureKind, Side, UNIT};

/// How near the outer door, in units along either axis, the player stands at it.
const AT_DOOR: i32 = 96;
/// How far a hand reaches to a fixture, in units from the body's middle to its edge.
const HAND: i64 = 224;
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
        let free = (cells.y0..cells.y1).flat_map(|y| (cells.x0..cells.x1).map(move |x| Cell::new(x, y))).filter(|&c| self.free_cell(at.level, c));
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
        use crate::view::project;
        project::runs(self, goal).into_iter().map(|(y, x0, x1)| ((x0 + x1) / 2, y)).find(|&(x, y)| project::pick(self, x, y) == Some(goal))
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
        let cells = (l.cells.y0..l.cells.y1).flat_map(|cy| (l.cells.x0..l.cells.x1).map(move |cx| Cell::new(cx, cy)));
        cells.filter(|&c| far(c) <= within * within && self.free_cell(level, c)).min_by_key(|&c| (far(c), c))
    }

    /// The building whose outer door the player pushes against from the step before it, going by `(dx, dy)`.
    fn door_ahead(&self, dx: i32, dy: i32) -> Option<PlaceId> {
        let here = self.player_tile();
        let beyond = Pos::new(here.x + dx, here.y + dy);
        let world = self.sim.world();
        world.built.iter().find(|b| b.step == here && b.door.tile() == beyond).map(|b| b.place)
    }

    /// True when the player stands in the outer doorway of their building and goes out of it by `(dx, dy)`.
    fn way_out(&self, dx: i32, dy: i32) -> bool {
        let Floor::In { level: 0, .. } = self.floor else { return false };
        let Some(level) = self.building().and_then(|b| b.level(0)) else { return false };
        let side = level.doorway_at(self.x, self.y).and_then(|o| level.openings[o].out);
        side.map(Side::step) == Some((dx, dy))
    }

    /// True when the player is at the outer door, inside.
    pub(crate) fn at_way_out(&self) -> bool {
        self.floor.level() == 0 && self.building().is_some_and(|b| {
            let (x, y) = b.door.middle();
            (x - self.x).abs().max((y - self.y).abs()) <= AT_DOOR
        })
    }

    /// The stairs or the hatch of the link that starts where the player stands, and where it leads.
    fn link_here(&self) -> Option<(Fix, (i8, Cell))> {
        let Floor::In { place, level } = self.floor else { return None };
        let b = self.building()?;
        let here = Cell::of(self.x, self.y);
        let (_, there, _) = b.links_of(level).find(|l| l.0 == here)?;
        // the flight or the hatch stands on the plan of one of the two levels, or of both
        let near = |nr: i8| {
            let l = b.level(nr)?;
            let ways = l.fixtures.iter().enumerate().filter(|(_, f)| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch));
            ways.map(|(k, f)| (f.floor.apart2(self.x, self.y), k)).min().map(|(far, k)| (far, Fix { place, level: nr, nr: k }))
        };
        let fix = [near(level), near(there.0)].into_iter().flatten().min_by_key(|f| f.0)?.1;
        Some((fix, there))
    }

    /// Goes on over the stairs when the player stands at an end of them and walks toward them by `(dx, dy)`. A hatch
    /// must stand open. True when the player is on another level now.
    fn climb(&mut self, dx: i32, dy: i32) -> bool {
        let Some((fix, _)) = self.link_here() else { return false };
        let Some(f) = self.fixture(fix) else { return false };
        let (cx, cy) = ((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2);
        if (cx - self.x) * dx + (cy - self.y) * dy <= 0 {
            return false;
        }
        self.go_over()
    }

    /// Takes the player over the stairs or through the hatch they stand at the end of. False when there is none, or the
    /// hatch is shut.
    pub(crate) fn go_over(&mut self) -> bool {
        let Some((fix, (level, cell))) = self.link_here() else { return false };
        if self.fixture(fix).is_some_and(|f| f.kind == FixtureKind::Hatch) && !self.used.hatches.contains(&fix.place) {
            if self.toast.is_none() {
                self.say_toast("The hatch is shut.".to_string());
            }
            return false;
        }
        let (x, y) = cell.middle();
        self.move_to(Floor::In { place: fix.place, level }, x, y);
        self.climbed = true;
        self.bubbles.clear();
        true
    }

    /// The fixture itself.
    pub(crate) fn fixture(&self, at: Fix) -> Option<&Fixture> {
        self.sim.world().building(at.place)?.level(at.level)?.fixtures.get(at.nr)
    }

    /// The fixture of the player's level at a position in units.
    pub(crate) fn fixture_at(&self, x: i32, y: i32) -> Option<Fix> {
        let Floor::In { place, level } = self.floor else { return None };
        let nr = self.building()?.level(level)?.fixture_at(x, y)?;
        Some(Fix { place, level, nr })
    }

    /// True when the player can lay a hand on a fixture: they stand by it, in the same room.
    pub(crate) fn by_fixture(&self, at: Fix) -> bool {
        if (self.room_place(), self.floor.level()) != (Some(at.place), at.level) {
            return false;
        }
        let Some((level, f)) = self.building().and_then(|b| b.level(at.level)).and_then(|l| Some((l, l.fixtures.get(at.nr)?))) else { return false };
        let near = (self.x.clamp(f.floor.x0, f.floor.x1 - 1), self.y.clamp(f.floor.y0, f.floor.y1 - 1));
        f.floor.apart2(self.x, self.y) <= HAND * HAND && level.together(near, (self.x, self.y))
    }

    /// The fixtures at hand that stand in the way, the one the player faces first, then by how near they are.
    pub(crate) fn fixtures_by_hand(&self) -> Vec<Fix> {
        let Floor::In { place, level } = self.floor else { return Vec::new() };
        let Some(l) = self.building().and_then(|b| b.level(level)) else { return Vec::new() };
        let (dx, dy) = step_of(self.facing);
        let mut near: Vec<(bool, i64, Fix)> = l
            .fixtures
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind.in_the_way())
            .map(|(nr, f)| (f.floor, Fix { place, level, nr }))
            .filter(|&(_, fix)| self.by_fixture(fix))
            .map(|(r, fix)| {
                let faced = (1..=HAND as i32 / 32).any(|k| r.holds(self.x + dx * k * 32, self.y + dy * k * 32));
                (!faced, r.apart2(self.x, self.y), fix)
            })
            .collect();
        near.sort();
        near.into_iter().map(|n| n.2).collect()
    }

    /// The fixture the player faces, near enough to lay a hand on.
    pub(crate) fn fixture_ahead(&self) -> Option<Fix> {
        let (dx, dy) = step_of(self.facing);
        (1..=HAND as i32 / 32).find_map(|k| self.fixture_at(self.x + dx * k * 32, self.y + dy * k * 32)).filter(|&f| self.by_fixture(f))
    }

    /// Units the player walks in one frame. Running doubles it, and the player's rate (speeds.rs)
    /// multiplies it. Fast time (F4, `pace`) does not: it speeds the world, not the walk.
    pub fn walk_speed(&self) -> i32 {
        UNIT / 16 * if self.running { 2 } else { 1 } * self.speeds.of(crate::speeds::Rate::Player) as i32
    }

    /// The player starts or stops running, as the run key goes down or up.
    pub fn set_running(&mut self, on: bool) {
        if self.running != on {
            self.running = on;
            self.jot_run_key(on);
        }
    }

    /// One frame of the walk the held keys ask for: over the floor, along what is in the way, through the outer door
    /// and over the stairs.
    pub(super) fn walk(&mut self) {
        let dx = self.held[3] as i32 - self.held[2] as i32;
        let dy = self.held[1] as i32 - self.held[0] as i32;
        if dx == 0 && dy == 0 {
            (self.walked, self.climbed) = (0, false);
            return;
        }
        self.facing = facing_of((dx, dy), self.facing);
        // A unit at a time, the axes apart, so the player slides along obstacles.
        let (mut x, mut y, start) = (self.x, self.y, Cell::of(self.x, self.y));
        let mut stopped = Vec::new();
        for _ in 0..self.walk_speed() {
            for (sx, sy) in [(dx, 0), (0, dy)] {
                if (sx, sy) == (0, 0) || stopped.contains(&(sx, sy)) {
                    continue;
                }
                if self.blocked(x + sx, y + sy) {
                    stopped.push((sx, sy));
                } else {
                    (x, y) = (x + sx, y + sy);
                }
            }
        }
        if (x, y) != (self.x, self.y) {
            self.move_to(self.floor, x, y);
            self.walked += 1;
            if Cell::of(x, y) != start {
                self.climbed = false;
            }
        } else {
            self.walked = 0;
        }
        for (sx, sy) in stopped {
            if self.way_out(sx, sy) {
                return self.go_out();
            }
            if let Some(place) = self.door_ahead(sx, sy).filter(|_| !self.indoors()) {
                return self.push_door(place);
            }
        }
        // Who came up the stairs with the key held does not go down again with the same press.
        if !self.climbed && self.indoors() {
            for (sx, sy) in [(dx, 0), (0, dy)] {
                if (sx, sy) != (0, 0) && self.climb(sx, sy) {
                    return;
                }
            }
        }
    }

    /// Walking into a door: an open public place is entered; a home or a shut
    /// place stops the player in front of it.
    fn push_door(&mut self, place: PlaceId) {
        if self.public_open(place) && self.shut_words(place).is_none() {
            let cause = self.pushed;
            self.journal.open(cause);
            self.enter(place);
            self.journal.close(cause);
            return;
        }
        if self.toast.is_none() {
            let home = self.sim.world().place(place).kind == PlaceKind::Home;
            let words = match self.shut_words(place) {
                Some(shut) => Some(shut),
                None if home && self.invited(place) => Some("This is a home. E goes in.".to_string()),
                None if home => Some("This is a home. E knocks, or goes in uninvited.".to_string()),
                None => None,
            };
            if let Some(words) = words {
                self.say_toast(words);
            }
        }
    }

    /// The player walks out through the outer door.
    fn go_out(&mut self) {
        let cause = self.pushed;
        self.journal.open(cause);
        self.leave();
        self.journal.close(cause);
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
