//! A level while it is being furnished: its rooms and openings stand, and fixtures are put in one by one. Nothing is
//! put where it would overlap, stand in a doorway or cut a station, a doorway or a way between levels off.

use world::built::{units, Cell, Fixture, FixtureKind, Lattice, Level, Rect, Side, Station, Task, BODY_CM, CELL};

use crate::rng::Rng;

/// How far from a fixture, in units, the middle of the cell may be that one uses it from: an arm's length of 62 cm, but
/// never so little that no cell a body can stand in lies within it. For a tile of `tile` centimetres.
pub(crate) fn near(tile: i32) -> i32 {
    units(62, tile).max(units(BODY_CM, tile) + CELL)
}

/// How many cells before and behind a doorway stay clear.
const APPROACH: i32 = 2;

/// A station asked for with a fixture.
#[derive(Clone, Copy)]
pub(crate) struct Want {
    pub task: Task,
    /// The sides of the fixture a body may use it from, by `Side as usize`.
    pub sides: [bool; 4],
    /// The stand is the cell nearest to this position.
    pub toward: (i32, i32),
    /// Where the body lies or sits, and the way it looks; none for who stays on their feet and looks at the fixture.
    pub on: Option<((i32, i32), Side)>,
    /// Without this station the fixture is of no use and is not put.
    pub must: bool,
}

/// A wall of a room as seen from inside: `a` runs along it from the north or west end, `d` away from it.
#[derive(Clone, Copy)]
pub(crate) struct Wall {
    pub side: Side,
    /// The room's floor in units.
    pub room: Rect,
}

impl Wall {
    /// Length along the wall.
    pub fn length(self) -> i32 {
        if matches!(self.side, Side::North | Side::South) { self.room.width() } else { self.room.height() }
    }
    /// Depth of the room away from the wall.
    pub fn depth(self) -> i32 {
        if matches!(self.side, Side::North | Side::South) { self.room.height() } else { self.room.width() }
    }
    /// The box from `a0` to `a1` along the wall and from `d0` to `d1` away from it.
    pub fn rect(self, a0: i32, a1: i32, d0: i32, d1: i32) -> Rect {
        let r = self.room;
        match self.side {
            Side::North => Rect::new(r.x0 + a0, r.y0 + d0, r.x0 + a1, r.y0 + d1),
            Side::South => Rect::new(r.x0 + a0, r.y1 - d1, r.x0 + a1, r.y1 - d0),
            Side::West => Rect::new(r.x0 + d0, r.y0 + a0, r.x0 + d1, r.y0 + a1),
            Side::East => Rect::new(r.x1 - d1, r.y0 + a0, r.x1 - d0, r.y0 + a1),
        }
    }
}

/// The middle of a box.
pub(crate) fn centre(r: Rect) -> (i32, i32) {
    ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2)
}

/// The middle of one side of a box.
pub(crate) fn edge(r: Rect, side: Side) -> (i32, i32) {
    let (cx, cy) = centre(r);
    match side {
        Side::North => (cx, r.y0),
        Side::South => (cx, r.y1),
        Side::West => (r.x0, cy),
        Side::East => (r.x1, cy),
    }
}

fn apart2(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dy) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    dx * dx + dy * dy
}

pub(crate) struct Draft {
    pub level: Level,
    pub tile: i32,
    /// Units a body keeps from a wall or a thing.
    pub reach: i32,
    /// The cells free of walls.
    open: Lattice,
    /// How many fixtures keep a body out of each cell.
    over: Vec<u8>,
    /// Where one comes in, and every cell that must stay joined to it.
    root: Cell,
    keep: Vec<Cell>,
    /// Cells somebody works in on their feet.
    feet: Vec<Cell>,
    /// Boxes in units that stay clear: before and behind the doorways.
    clear: Vec<Rect>,
    /// What was meant for this level and found no room.
    pub left: Vec<FixtureKind>,
}

/// A state of a draft to go back to.
pub(crate) struct Mark {
    fixtures: usize,
    stations: usize,
    keep: usize,
    feet: usize,
    left: usize,
}

impl Draft {
    /// A level with its rooms and openings and no fixture yet, entered at `root`.
    pub fn new(level: Level, root: Cell, tile: i32) -> Draft {
        let open = level.lattice(tile);
        let mut keep = vec![root];
        let mut clear = Vec::new();
        for o in level.openings.iter().filter(|o| o.doorway()) {
            let c = o.cells;
            let lying = c.width() > c.height();
            let (dx, dy) = if lying { (0, 1) } else { (1, 0) };
            clear.push(Rect::new(c.x0 - APPROACH * dx, c.y0 - APPROACH * dy, c.x1 + APPROACH * dx, c.y1 + APPROACH * dy).in_units());
            let mid = Cell::new((c.x0 + c.x1 - 1) / 2, (c.y0 + c.y1 - 1) / 2);
            keep.extend([mid, Cell::new(mid.x - dx, mid.y - dy), Cell::new(mid.x + dx, mid.y + dy)].into_iter().filter(|&k| open.free(k)));
        }
        let over = vec![0; (level.cells.width() * level.cells.height()) as usize];
        Draft { level, tile, reach: units(BODY_CM, tile), open, over, root, keep, feet: Vec::new(), clear, left: Vec::new() }
    }

    fn at(&self, c: Cell) -> usize {
        let r = self.level.cells;
        ((c.y - r.y0) * r.width() + (c.x - r.x0)) as usize
    }

    /// Whether a body may stand in a cell now.
    pub fn free(&self, c: Cell) -> bool {
        self.open.free(c) && self.over[self.at(c)] == 0
    }

    pub fn wall(&self, room: usize, side: Side) -> Wall {
        Wall { side, room: self.level.rooms[room].cells.in_units() }
    }

    /// Whether the wall on that side of a room is an outer wall.
    pub fn outer(&self, room: usize, side: Side) -> bool {
        let (r, l) = (self.level.rooms[room].cells, self.level.cells);
        match side {
            Side::North => r.y0 == l.y0 + 1,
            Side::East => r.x1 == l.x1 - 1,
            Side::South => r.y1 == l.y1 - 1,
            Side::West => r.x0 == l.x0 + 1,
        }
    }

    /// Asks that a cell stays free and joined to the entrance, and that nobody else works there.
    pub fn hold(&mut self, c: Cell) {
        self.keep.push(c);
        self.feet.push(c);
    }

    pub fn mark(&self) -> Mark {
        Mark { fixtures: self.level.fixtures.len(), stations: self.level.stations.len(), keep: self.keep.len(), feet: self.feet.len(), left: self.left.len() }
    }

    /// Takes away everything put since the mark.
    pub fn back(&mut self, to: &Mark) {
        while self.level.fixtures.len() > to.fixtures {
            let f = self.level.fixtures[self.level.fixtures.len() - 1];
            self.weigh(&f, false);
            self.level.fixtures.pop();
        }
        self.level.stations.truncate(to.stations);
        self.keep.truncate(to.keep);
        self.feet.truncate(to.feet);
        self.left.truncate(to.left);
    }

    /// Counts a fixture into the cells it keeps a body out of, or out of them again.
    fn weigh(&mut self, f: &Fixture, on: bool) {
        if !f.kind.in_the_way() {
            return;
        }
        let (r, l, reach) = (f.floor, self.level.cells, self.reach);
        let (from, to) = (Cell::of(r.x0 - reach, r.y0 - reach), Cell::of(r.x1 + reach, r.y1 + reach));
        for y in from.y.max(l.y0)..=to.y.min(l.y1 - 1) {
            for x in from.x.max(l.x0)..=to.x.min(l.x1 - 1) {
                let c = Cell::new(x, y);
                let (mx, my) = c.middle();
                if r.apart2(mx, my) < i64::from(reach) * i64::from(reach) {
                    let i = self.at(c);
                    if on {
                        self.over[i] += 1;
                    } else {
                        self.over[i] -= 1;
                    }
                }
            }
        }
    }

    /// The cells that can be walked to from the entrance. A slanted step needs both straight cells beside it, so
    /// straight steps alone reach the same cells.
    fn walked(&self) -> Vec<bool> {
        let mut seen = vec![false; self.over.len()];
        let mut todo = Vec::new();
        if self.free(self.root) {
            seen[self.at(self.root)] = true;
            todo.push(self.root);
        }
        while let Some(c) = todo.pop() {
            for (dx, dy) in Side::ALL.map(Side::step) {
                let n = Cell::new(c.x + dx, c.y + dy);
                if self.free(n) && !seen[self.at(n)] {
                    let i = self.at(n);
                    seen[i] = true;
                    todo.push(n);
                }
            }
        }
        seen
    }

    /// Whether a cell can be walked to from the entrance.
    pub fn joined(&self, c: Cell) -> bool {
        self.level.cells.holds(c.x, c.y) && self.walked()[self.at(c)]
    }

    /// Whether a box of floor is inside a room, over no other fixture and before no doorway.
    pub fn fits(&self, room: usize, r: Rect) -> bool {
        let floor = self.level.rooms[room].cells.in_units();
        r.x0 >= floor.x0 && r.y0 >= floor.y0 && r.x1 <= floor.x1 && r.y1 <= floor.y1 && !self.level.fixtures.iter().any(|f| f.floor.meets(r)) && !self.clear.iter().any(|c| c.meets(r))
    }

    /// The cell to use a fixture from, as asked: in its room, reached, beside one of the sides asked for.
    fn stand(&self, room: usize, floor: Rect, want: &Want, seen: &[bool], taken: &[Cell]) -> Option<(Cell, Side)> {
        let r = self.level.rooms[room].cells;
        let near = i64::from(near(self.tile));
        let mut best: Option<((bool, i64, Cell), Side)> = None;
        for y in r.y0..r.y1 {
            for x in r.x0..r.x1 {
                let c = Cell::new(x, y);
                let (mx, my) = c.middle();
                if !seen[self.at(c)] || floor.apart2(mx, my) > near * near {
                    continue;
                }
                let worked = self.feet.contains(&c);
                let used = worked || taken.contains(&c) || self.level.stations.iter().any(|s| s.stand == c);
                if used && (want.on.is_none() || worked) {
                    continue;
                }
                // the side it is on: the one it is furthest out from
                let out = [floor.y0 - my, mx - floor.x1, my - floor.y1, floor.x0 - mx];
                let side = Side::ALL.into_iter().max_by_key(|&s| (out[s as usize], 3 - s as usize)).filter(|&s| out[s as usize] >= 0 && want.sides[s as usize]);
                let Some(side) = side else { continue };
                let key = (used, apart2((mx, my), want.toward), c);
                if best.is_none_or(|(b, _)| key < b) {
                    best = Some((key, side));
                }
            }
        }
        best.map(|((_, _, c), side)| (c, side))
    }

    /// Puts a fixture with its stations into a room, if it fits and cuts nothing off.
    pub fn put(&mut self, room: usize, kind: FixtureKind, floor: Rect, facing: Side, seed: u16, wants: &[Want]) -> bool {
        if !self.fits(room, floor) {
            return false;
        }
        let f = Fixture { kind, floor, facing, seed };
        let to = self.mark();
        self.weigh(&f, true);
        self.level.fixtures.push(f);
        let nr = to.fixtures as u16;
        let seen = self.walked();
        let mut good = self.keep.iter().all(|&k| seen[self.at(k)]);
        let mut taken: Vec<Cell> = Vec::new();
        for want in wants {
            if !good {
                break;
            }
            match self.stand(room, floor, want, &seen, &taken) {
                Some((c, side)) => {
                    let (rest, looks) = want.on.unwrap_or((c.middle(), side.back()));
                    self.level.stations.push(Station { fixture: nr, task: want.task, stand: c, facing: if want.task == Task::Sleep { side.back() } else { looks }, rest });
                    taken.push(c);
                    self.keep.push(c);
                    if want.on.is_none() {
                        self.feet.push(c);
                    }
                }
                None => good = !want.must,
            }
        }
        if !good {
            self.back(&to);
        }
        good
    }

    /// Every way to stand a thing with its back to a wall of a room, for the sides `pick` allows: the walls in an
    /// order of the draw, along each the corners first when `corners`, else from a drawn place on.
    pub fn along_walls(&self, rng: &mut Rng, room: usize, (along, deep): (i32, i32), corners: bool, pick: impl Fn(Side) -> bool) -> Vec<(Rect, Side)> {
        let mut out = Vec::new();
        let first = rng.below(4) as usize;
        for k in 0..4 {
            let side = Side::ALL[(first + k) % 4];
            let turn = rng.below(1024) as usize;
            if !pick(side) {
                continue;
            }
            let wall = self.wall(room, side);
            let room_for = wall.length() - along;
            if room_for < 0 || wall.depth() < deep {
                continue;
            }
            // from the wall's end to the far side of the first cell a body stands in
            let lane = CELL + CELL / 2 + self.reach;
            let mut spots: Vec<i32> = (0..=room_for / (CELL / 2)).map(|i| i * CELL / 2).chain([lane, room_for - lane, room_for]).filter(|a| (0..=room_for).contains(a)).collect();
            spots.sort_unstable();
            spots.dedup();
            let n = spots.len();
            spots.rotate_left(turn % n);
            if corners {
                spots.sort_by_key(|&a| a != 0 && a != room_for);
            }
            out.extend(spots.into_iter().map(|a| (wall.rect(a, a + along, 0, deep), side.back())));
        }
        if corners {
            let floor = self.wall(room, Side::North).room;
            let sides = |r: Rect| [r.x0 == floor.x0, r.x1 == floor.x1, r.y0 == floor.y0, r.y1 == floor.y1].into_iter().filter(|&b| b).count();
            out.sort_by_key(|&(r, _)| sides(r) < 2);
        }
        out
    }

    /// Places all over a room for a thing of `w` by `h` units, in an order of the draw; with `near`, those nearest to
    /// it first.
    pub fn all_over(&self, rng: &mut Rng, room: usize, (w, h): (i32, i32), near: Option<(i32, i32)>) -> Vec<Rect> {
        let floor = self.level.rooms[room].cells.in_units();
        let step = CELL / 2;
        let (nx, ny) = ((floor.width() - w).div_euclid(step) + 1, (floor.height() - h).div_euclid(step) + 1);
        if nx <= 0 || ny <= 0 {
            return Vec::new();
        }
        let n = nx * ny;
        let first = rng.below(n as u32) as i32;
        // 7919 is prime and greater than any room has places, so the walk comes by each of them once
        let mut out: Vec<Rect> = (0..n)
            .map(|i| {
                let k = ((first as i64 + i as i64 * 7919) % n as i64) as i32;
                let (x, y) = (floor.x0 + (k % nx) * step, floor.y0 + (k / nx) * step);
                Rect::new(x, y, x + w, y + h)
            })
            .collect();
        if let Some(at) = near {
            out.sort_by_key(|&r| apart2(centre(r), at));
        }
        out
    }

    /// The level as it stands, its stations in their order.
    pub fn done(mut self) -> (Level, Vec<FixtureKind>) {
        self.level.stations.sort_by_key(|s| (s.fixture, s.task as u8));
        (self.level, self.left)
    }
}
