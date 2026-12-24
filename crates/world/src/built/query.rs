//! Questions asked of a building: where a position is, what stands there, who is together and who sees whom, and
//! which way leads to another level. Positions are in units, as everywhere.

use super::{Building, Cell, Fixture, FixtureKind, Level, Opening, OpeningKind, Room, Station, Task};

/// The cells on the straight line between two cells, both ends included. The line is the same whichever end is named
/// first; it runs from the smaller cell to the greater one.
pub fn line(a: Cell, b: Cell) -> impl Iterator<Item = Cell> {
    let (from, to) = (a.min(b), a.max(b));
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let n = dx.abs().max(dy.abs());
    let along = move |d: i32, i: i32| if n == 0 { 0 } else { (2 * d * i + n).div_euclid(2 * n) };
    (0..=n).map(move |i| Cell::new(from.x + along(dx, i), from.y + along(dy, i)))
}

impl Opening {
    /// True for a door or an arch: what a body can walk through.
    pub const fn doorway(&self) -> bool {
        !matches!(self.kind, OpeningKind::Window)
    }
    /// Whether the opening is in a wall of the room: its cells lie along a side of the room's floor.
    pub const fn beside(&self, room: &Room) -> bool {
        let (o, r) = (self.cells, room.cells);
        let (over_x, over_y) = (o.x0 < r.x1 && r.x0 < o.x1, o.y0 < r.y1 && r.y0 < o.y1);
        (over_x && (o.y1 == r.y0 || o.y0 == r.y1)) || (over_y && (o.x1 == r.x0 || o.x0 == r.x1))
    }
}

impl Level {
    /// The doorway a position lies in, as an index into `openings`.
    pub fn doorway_at(&self, x: i32, y: i32) -> Option<usize> {
        let c = Cell::of(x, y);
        self.openings.iter().position(|o| o.doorway() && o.cells.holds(c.x, c.y))
    }

    /// Whether two positions are in one room, a doorway counting to each room it opens into; two positions in one
    /// doorway are together too, and so are two in different doorways of one room.
    pub fn together(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let joined = |room: usize, at: (i32, i32)| self.doorway_at(at.0, at.1).is_some_and(|o| self.openings[o].beside(&self.rooms[room]));
        match (self.room_at(a.0, a.1), self.room_at(b.0, b.1)) {
            (Some(r), Some(s)) => r == s,
            (Some(r), None) => joined(r, b),
            (None, Some(s)) => joined(s, a),
            (None, None) => match (self.doorway_at(a.0, a.1), self.doorway_at(b.0, b.1)) {
                (Some(o), Some(p)) => o == p || (0..self.rooms.len()).any(|room| joined(room, a) && joined(room, b)),
                _ => false,
            },
        }
    }

    /// Whether two positions see each other: every cell on the straight line between them is floor, and every
    /// doorway on it stands open. Furniture hides nobody. An arch is always open; of a door `open` is asked, except
    /// of one that somebody of the two stands in.
    pub fn sees(&self, a: (i32, i32), b: (i32, i32), open: impl Fn(&Opening) -> bool) -> bool {
        let (from, to) = (self.doorway_at(a.0, a.1), self.doorway_at(b.0, b.1));
        line(Cell::of(a.0, a.1), Cell::of(b.0, b.1)).all(|c| {
            let (x, y) = c.middle();
            self.room_at(x, y).is_some()
                || self.doorway_at(x, y).is_some_and(|i| {
                    let o = &self.openings[i];
                    o.kind == OpeningKind::Arch || Some(i) == from || Some(i) == to || open(o)
                })
        })
    }

    /// The fixtures of a kind, each with its index, in their order.
    pub fn fixtures_of(&self, kind: FixtureKind) -> impl Iterator<Item = (usize, &Fixture)> + '_ {
        self.fixtures.iter().enumerate().filter(move |(_, f)| f.kind == kind)
    }

    /// The fixture whose floor holds a position, as an index into `fixtures`; what lies underfoot, a rug, only when
    /// nothing stands there.
    pub fn fixture_at(&self, x: i32, y: i32) -> Option<usize> {
        let here = |way: bool| self.fixtures.iter().position(|f| f.kind.in_the_way() == way && f.floor.holds(x, y));
        here(true).or_else(|| here(false))
    }

    /// The first fixture of a kind that the straight line between two positions crosses. A fixture that one of the
    /// two is on, or that the line only touches, is not between them.
    pub fn fixture_between(&self, kind: FixtureKind, a: (i32, i32), b: (i32, i32)) -> Option<usize> {
        let crosses = |f: &Fixture| {
            let r = f.floor;
            if r.holds(a.0, a.1) || r.holds(b.0, b.1) {
                return false;
            }
            let over = a.0.min(b.0) < r.x1 && a.0.max(b.0) > r.x0 && a.1.min(b.1) < r.y1 && a.1.max(b.1) > r.y0;
            // the corners of the box lie on both sides of the line
            let side = |x: i32, y: i32| (b.0 - a.0) as i64 * (y - a.1) as i64 - (b.1 - a.1) as i64 * (x - a.0) as i64;
            let corners = [side(r.x0, r.y0), side(r.x1, r.y0), side(r.x0, r.y1), side(r.x1, r.y1)];
            over && corners.iter().any(|&s| s > 0) && corners.iter().any(|&s| s < 0)
        };
        self.fixtures_of(kind).find(|(_, f)| crosses(f)).map(|(i, _)| i)
    }

    /// The stations of a task, each with its index, in their order.
    pub fn stations_of(&self, task: Task) -> impl Iterator<Item = (usize, &Station)> + '_ {
        self.stations.iter().enumerate().filter(move |(_, s)| s.task == task)
    }

    /// The station of a task nearest to a position that `taken` does not refuse, with its index. Nearest in a
    /// straight line to where the body stands for it; of two as near the first.
    pub fn nearest_station(&self, task: Task, from: (i32, i32), taken: impl Fn(usize) -> bool) -> Option<(usize, &Station)> {
        let apart = |s: &Station| {
            let (x, y) = s.stand.middle();
            let (dx, dy) = ((x - from.0) as i64, (y - from.1) as i64);
            dx * dx + dy * dy
        };
        self.stations_of(task).filter(|&(i, _)| !taken(i)).min_by_key(|&(i, s)| (apart(s), i))
    }
}

impl Building {
    pub fn level(&self, nr: i8) -> Option<&Level> {
        self.levels.iter().find(|l| l.nr == nr)
    }

    /// The level and the room (an index into its `rooms`) of a position; none in a doorway or outside the walls.
    pub fn room_at(&self, nr: i8, x: i32, y: i32) -> Option<(&Level, usize)> {
        let level = self.level(nr)?;
        Some((level, level.room_at(x, y)?))
    }

    /// Whether a cell of a level is kept for a purpose: the place of a station, or the end of a link. Nobody idles
    /// there and nothing is put down there.
    pub fn kept(&self, level: &Level, c: Cell) -> bool {
        level.stations.iter().any(|s| s.stand == c || Cell::of(s.rest.0, s.rest.1) == c) || self.links_of(level.nr).any(|(here, _, _)| here == c)
    }

    /// The cells of a room where something can lie on the floor and be in nobody's way: free and not `kept`. Row by
    /// row from the north-west; for a tile of `tile_cm` centimetres.
    pub fn spare_cells(&self, nr: i8, room: usize, tile_cm: i32) -> Vec<Cell> {
        let Some(level) = self.level(nr) else { return Vec::new() };
        let Some(floor) = level.rooms.get(room).map(|r| r.cells) else { return Vec::new() };
        let lattice = level.lattice(tile_cm);
        let cells = (floor.y0..floor.y1).flat_map(|y| (floor.x0..floor.x1).map(move |x| Cell::new(x, y)));
        cells.filter(|&c| lattice.free(c) && !self.kept(level, c)).collect()
    }

    /// Whether two positions, each a level with `x` and `y`, see each other (see `Level::sees`). Nobody sees from
    /// one level to another.
    pub fn sees(&self, a: (i8, i32, i32), b: (i8, i32, i32), open: impl Fn(&Opening) -> bool) -> bool {
        a.0 == b.0 && self.level(a.0).is_some_and(|l| l.sees((a.1, a.2), (b.1, b.2), open))
    }

    /// Whether two positions see each other past everybody who is in the building: a door stands open while somebody
    /// is in its doorway, and `stands` are the positions of all of them, the player and visitors too. This is the one
    /// rule for doors; who asks brings the list.
    pub fn in_sight(&self, a: (i8, i32, i32), b: (i8, i32, i32), stands: impl Iterator<Item = (i8, i32, i32)> + Clone) -> bool {
        self.sees(a, b, |door| {
            stands.clone().any(|(level, x, y)| {
                let c = Cell::of(x, y);
                level == a.0 && door.cells.holds(c.x, c.y)
            })
        })
    }

    /// The links that start or end on a level, each as (the cell here, the level and cell there, the steps).
    pub fn links_of(&self, nr: i8) -> impl Iterator<Item = (Cell, (i8, Cell), u16)> + '_ {
        self.links.iter().flat_map(move |l| [(l.low, l.high, l.steps), (l.high, l.low, l.steps)]).filter(move |(here, _, _)| here.0 == nr).map(|(here, there, steps)| (here.1, there, steps))
    }

    /// The link to take on level `from` to get to level `to`: the cell it starts from here, the level and cell it
    /// ends on, its steps. When no link goes all the way it is the one that comes nearest without passing `to`.
    pub fn link_toward(&self, from: i8, to: i8) -> Option<(Cell, (i8, Cell), u16)> {
        let onward = |nr: i8| nr != from && (from.min(to)..=from.max(to)).contains(&nr);
        self.links_of(from).filter(|&(_, (nr, _), _)| onward(nr)).min_by_key(|&(_, (nr, _), _)| nr.abs_diff(to))
    }
}
