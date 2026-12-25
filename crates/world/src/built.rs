//! What is built: every building as levels of rooms on a lattice finer than the map (decision 467).
//!
//! A building stands on its place's footprint and has levels: the ground floor is 0, a storey above is 1, a cellar
//! is -1. A level has rooms, openings in its walls and fixtures (furniture and stairs). One measure holds for the
//! street and for every level: a position is in 1/256 of a tile of the map, so a body indoors has the same kind of
//! place as outdoors and its room follows from where it stands. Walking goes over cells, a quarter of a tile each.
//!
//! This module is data and small pure queries, all in whole numbers. `genesis` makes the buildings; `sim` walks them;
//! the game's view turns them into solids. What a fixture looks like is not here: only what it is, where it stands,
//! which way it faces, how much floor it takes and where a body stands to use it.
//!
//! `query` asks a building and its levels, `sample` builds one by hand for tests, `hash` puts one into the hash of
//! the world.

use crate::Pos;
use kernel::PlaceId;

mod hash;
mod query;
pub use query::line;
mod sample;

/// Cells along one tile.
pub const FINE: i32 = 4;
/// Units of a position along one tile.
pub const UNIT: i32 = 256;
/// Units of a position along one cell.
pub const CELL: i32 = UNIT / FINE;
/// The radius of a standing body, in centimetres: a cell is free when a body in its middle touches nothing.
pub const BODY_CM: i32 = 24;

/// Centimetres as units of a position, for a tile of `tile_cm` centimetres (`crate::TILE_CMS` says which widths there
/// are); rounded to the nearest unit.
pub const fn units(cm: i32, tile_cm: i32) -> i32 {
    (cm * UNIT + tile_cm / 2) / tile_cm
}

/// The middle of a tile of the map, as a position.
pub const fn units_of_tile(tile: Pos) -> (i32, i32) {
    (tile.x * UNIT + UNIT / 2, tile.y * UNIT + UNIT / 2)
}

/// The tile of the map a position lies in.
pub const fn tile_of(x: i32, y: i32) -> Pos {
    Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT))
}

/// A cell of the lattice, in the map's own measure: `x` east, `y` south, `FINE` cells a tile.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Cell {
        Cell { x, y }
    }
    /// The cell a position lies in.
    pub const fn of(x: i32, y: i32) -> Cell {
        Cell { x: x.div_euclid(CELL), y: y.div_euclid(CELL) }
    }
    /// The middle of the cell, as a position.
    pub const fn middle(self) -> (i32, i32) {
        (self.x * CELL + CELL / 2, self.y * CELL + CELL / 2)
    }
    /// The tile of the map the cell lies in.
    pub const fn tile(self) -> Pos {
        Pos::new(self.x.div_euclid(FINE), self.y.div_euclid(FINE))
    }
}

/// A box on the floor: from (`x0`, `y0`) up to but without (`x1`, `y1`). In cells where it says so, else in units.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Rect {
    pub const fn new(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
        Rect { x0, y0, x1, y1 }
    }
    pub const fn width(self) -> i32 {
        self.x1 - self.x0
    }
    pub const fn height(self) -> i32 {
        self.y1 - self.y0
    }
    pub const fn holds(self, x: i32, y: i32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
    /// Whether two boxes have floor in common; boxes that only touch have none.
    pub const fn meets(self, other: Rect) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }
    /// The cells of a box of cells: row by row from the north-west.
    pub fn cells(self) -> impl Iterator<Item = Cell> + Clone {
        (self.y0..self.y1).flat_map(move |y| (self.x0..self.x1).map(move |x| Cell::new(x, y)))
    }
    /// A box of cells as a box of units.
    pub const fn in_units(self) -> Rect {
        Rect::new(self.x0 * CELL, self.y0 * CELL, self.x1 * CELL, self.y1 * CELL)
    }
    /// The square of the distance from a position to the box; 0 inside it.
    pub fn apart2(self, x: i32, y: i32) -> i64 {
        let dx = (self.x0 - x).max(x - self.x1).max(0) as i64;
        let dy = (self.y0 - y).max(y - self.y1).max(0) as i64;
        dx * dx + dy * dy
    }
}

/// A side of a box on the map, and the way a thing faces.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];
    /// One step that way, in cells or tiles.
    pub const fn step(self) -> (i32, i32) {
        match self {
            Side::North => (0, -1),
            Side::East => (1, 0),
            Side::South => (0, 1),
            Side::West => (-1, 0),
        }
    }
    pub const fn back(self) -> Side {
        Side::ALL[(self as usize + 2) % 4]
    }
}

/// What a room is for. It decides the furniture and who may be there.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum RoomUse {
    /// Where a household lives: fire, table, often beds.
    Living,
    Bedroom,
    /// Where goods are sold over a counter.
    Shop,
    /// Where a trade is worked: forge, oven, loom.
    Workshop,
    /// The public room of a tavern.
    Taproom,
    /// Where stock is kept.
    Store,
    /// Where a shrine's altar stands.
    Shrine,
    /// A way through: a hall or a landing.
    Hall,
}

/// One room of a level: the cells of its floor, between the faces of its walls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    pub cells: Rect,
    pub purpose: RoomUse,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum OpeningKind {
    /// A doorway with a leaf that opens.
    Door,
    /// A doorway without a leaf.
    Arch,
    /// Light comes through and nobody walks through.
    Window,
}

/// A hole in a wall of a level: the cells of wall it takes. A door or an arch can be walked through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Opening {
    pub kind: OpeningKind,
    pub cells: Rect,
    /// The side of the building it looks out of, for a hole in an outer wall.
    pub out: Option<Side>,
}

/// What a fixture is. The names follow the kinds of solid the view builds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum FixtureKind {
    Bed,
    Cradle,
    Table,
    Bench,
    Chair,
    Stool,
    Chest,
    Shelf,
    Cupboard,
    Counter,
    Hearth,
    Oven,
    Forge,
    Anvil,
    Loom,
    SpinningWheel,
    Altar,
    Barrel,
    Crate,
    Sack,
    /// Shelves for stock, in a store room or a cellar.
    Rack,
    Rug,
    /// A flight of stairs to the level above; it takes floor on both levels.
    Stairs,
    /// A hatch in the floor with a ladder to the level below.
    Hatch,
}

impl FixtureKind {
    /// False for what a body walks over.
    pub const fn in_the_way(self) -> bool {
        !matches!(self, FixtureKind::Rug)
    }
}

/// One fixture of a level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fixture {
    pub kind: FixtureKind,
    /// The floor it takes, in units, as it stands (already turned).
    pub floor: Rect,
    /// The way its front looks.
    pub facing: Side,
    /// For the look alone: which of its kind it is.
    pub seed: u16,
}

/// What a body does at a station.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Task {
    Sleep,
    Sit,
    /// Behind a counter or a bar.
    Serve,
    /// Before a counter or a bar.
    Buy,
    Cook,
    Work,
    Pray,
    /// Getting at what is kept: a chest, a shelf, a rack, a barrel.
    Fetch,
}

/// Where a body stands to use a fixture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Station {
    /// Which fixture of the level.
    pub fixture: u16,
    pub task: Task,
    /// The free cell the body walks to.
    pub stand: Cell,
    /// The way the body looks there.
    pub facing: Side,
    /// Where the body is while it does the task, as a position: on the bed, on the seat. The middle of `stand`
    /// when it stays on its feet.
    pub rest: (i32, i32),
}

/// One level of a building.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// 0 is the ground floor, -1 a cellar.
    pub nr: i8,
    /// The cells the level takes, outer walls included. A storey may stand out over the one below; a cellar may
    /// be smaller than the house.
    pub cells: Rect,
    pub rooms: Vec<Room>,
    pub openings: Vec<Opening>,
    pub fixtures: Vec<Fixture>,
    /// Sorted by fixture, then by task.
    pub stations: Vec<Station>,
}

/// A way from one level to another: stairs or a ladder. Walked in both directions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    pub low: (i8, Cell),
    pub high: (i8, Cell),
    /// What walking it costs, in steps of a cell.
    pub steps: u16,
    /// The stairs or the hatch of the way on the lower level, as an index into its `fixtures`; none where nothing of
    /// it stands there. It follows from the plan of the two levels, so it is in no hash.
    pub low_fixture: Option<u16>,
    /// The same on the upper level.
    pub high_fixture: Option<u16>,
}

/// One building.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub place: PlaceId,
    /// Sorted by `nr`.
    pub levels: Vec<Level>,
    pub links: Vec<Link>,
    /// The cell in the outer doorway a body passes, on level 0. It lies over the place's `entry`.
    pub door: Cell,
    /// The tile of the map before the door, out of doors: the one beyond the place's `entry`.
    pub step: Pos,
}

/// The cells of one level a body may stand in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lattice {
    pub cells: Rect,
    free: Vec<bool>,
}

impl Lattice {
    pub fn free(&self, c: Cell) -> bool {
        self.cells.holds(c.x, c.y) && self.free[((c.y - self.cells.y0) * self.cells.width() + (c.x - self.cells.x0)) as usize]
    }
    /// The free cell of a box of cells whose middle is nearest to a position in a straight line, of those `keep`
    /// allows; of two as near the smaller cell.
    pub fn nearest(&self, from: (i32, i32), among: Rect, keep: impl Fn(Cell) -> bool) -> Option<Cell> {
        let apart = |c: Cell| {
            let (x, y) = c.middle();
            let (dx, dy) = (i64::from(x - from.0), i64::from(y - from.1));
            dx * dx + dy * dy
        };
        among.cells().filter(|&c| self.free(c) && keep(c)).min_by_key(|&c| (apart(c), c))
    }
    /// The free cells beside a cell: the four straight ones, and a slanted one when both straight cells beside it
    /// are free too, so that nobody cuts a corner.
    pub fn around(&self, c: Cell) -> impl Iterator<Item = Cell> + '_ {
        const WAYS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
        WAYS.into_iter().filter_map(move |(dx, dy)| {
            let to = Cell::new(c.x + dx, c.y + dy);
            let open = self.free(to) && (dx == 0 || dy == 0 || (self.free(Cell::new(c.x + dx, c.y)) && self.free(Cell::new(c.x, c.y + dy))));
            open.then_some(to)
        })
    }
}

impl Level {
    /// The room a position lies in; a position in a doorway belongs to no room.
    pub fn room_at(&self, x: i32, y: i32) -> Option<usize> {
        let c = Cell::of(x, y);
        self.rooms.iter().position(|r| r.cells.holds(c.x, c.y))
    }
    /// Whether a cell is floor: in a room, or in a doorway.
    pub fn floor(&self, c: Cell) -> bool {
        self.rooms.iter().any(|r| r.cells.holds(c.x, c.y)) || self.openings.iter().any(|o| o.kind != OpeningKind::Window && o.cells.holds(c.x, c.y))
    }
    /// The cells a body may stand in, for a tile of `tile_cm` centimetres: floor, and no wall and no fixture
    /// nearer to the middle of the cell than a body is wide.
    pub fn lattice(&self, tile_cm: i32) -> Lattice {
        let reach = units(BODY_CM, tile_cm) as i64;
        let w = self.cells.width();
        let mut free = vec![false; (w * self.cells.height()).max(0) as usize];
        for y in self.cells.y0..self.cells.y1 {
            for x in self.cells.x0..self.cells.x1 {
                let c = Cell::new(x, y);
                if !self.floor(c) {
                    continue;
                }
                let (mx, my) = c.middle();
                // walls are the cells of the level around that are not floor; beyond the level lies the open
                let wall = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| Cell::new(x + dx, y + dy))).any(|n| self.cells.holds(n.x, n.y) && !self.floor(n) && Rect::new(n.x, n.y, n.x + 1, n.y + 1).in_units().apart2(mx, my) < reach * reach);
                let thing = self.fixtures.iter().any(|f| f.kind.in_the_way() && f.floor.apart2(mx, my) < reach * reach);
                free[((y - self.cells.y0) * w + (x - self.cells.x0)) as usize] = !wall && !thing;
            }
        }
        Lattice { cells: self.cells, free }
    }
}

#[cfg(test)]
mod tests;
