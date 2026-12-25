//! A house built by hand, for tests in this and other crates.

use super::*;

/// The middle of a cell, as a position.
const fn at(x: i32, y: i32) -> (i32, i32) {
    Cell::new(x, y).middle()
}

const fn fixture(kind: FixtureKind, cells: Rect, facing: Side, seed: u16) -> Fixture {
    Fixture { kind, floor: cells.in_units(), facing, seed }
}

/// A station where the body stays on its feet.
const fn standing(fixture: u16, task: Task, stand: Cell, facing: Side) -> Station {
    Station { fixture, task, stand, facing, rest: stand.middle() }
}

fn ground() -> Level {
    use FixtureKind::*;
    Level {
        nr: 0,
        cells: Rect::new(0, 0, 24, 16),
        rooms: vec![Room { cells: Rect::new(1, 1, 14, 15), purpose: RoomUse::Shop }, Room { cells: Rect::new(15, 1, 23, 15), purpose: RoomUse::Living }],
        openings: vec![
            Opening { kind: OpeningKind::Door, cells: Rect::new(6, 15, 9, 16), out: Some(Side::South) },
            Opening { kind: OpeningKind::Door, cells: Rect::new(14, 6, 15, 9), out: None },
            Opening { kind: OpeningKind::Window, cells: Rect::new(18, 0, 20, 1), out: Some(Side::North) },
        ],
        fixtures: vec![
            fixture(Counter, Rect::new(3, 5, 11, 7), Side::South, 1),
            fixture(Shelf, Rect::new(4, 1, 10, 2), Side::South, 2),
            fixture(Hatch, Rect::new(2, 11, 4, 13), Side::East, 3),
            fixture(Stairs, Rect::new(20, 5, 23, 10), Side::South, 4),
            fixture(Hearth, Rect::new(17, 13, 20, 15), Side::North, 5),
            fixture(Bench, Rect::new(15, 10, 16, 13), Side::East, 6),
            fixture(Table, Rect::new(15, 1, 17, 3), Side::East, 7),
        ],
        stations: vec![
            standing(0, Task::Serve, Cell::new(7, 3), Side::South),
            standing(0, Task::Buy, Cell::new(5, 8), Side::North),
            standing(0, Task::Buy, Cell::new(9, 8), Side::North),
            standing(1, Task::Fetch, Cell::new(5, 3), Side::North),
            standing(4, Task::Cook, Cell::new(18, 11), Side::South),
            Station { fixture: 5, task: Task::Sit, stand: Cell::new(17, 11), facing: Side::East, rest: at(15, 11) },
        ],
    }
}

fn cellar() -> Level {
    use FixtureKind::*;
    Level {
        nr: -1,
        cells: Rect::new(0, 6, 14, 16),
        rooms: vec![Room { cells: Rect::new(1, 7, 13, 15), purpose: RoomUse::Store }],
        openings: Vec::new(),
        fixtures: vec![fixture(Rack, Rect::new(6, 7, 12, 8), Side::South, 1), fixture(Barrel, Rect::new(10, 13, 12, 15), Side::North, 2)],
        stations: vec![standing(0, Task::Fetch, Cell::new(8, 9), Side::North), standing(1, Task::Fetch, Cell::new(10, 11), Side::South)],
    }
}

fn storey() -> Level {
    use FixtureKind::*;
    Level {
        nr: 1,
        cells: Rect::new(0, 0, 24, 16),
        rooms: vec![Room { cells: Rect::new(1, 1, 14, 15), purpose: RoomUse::Bedroom }, Room { cells: Rect::new(15, 1, 23, 15), purpose: RoomUse::Hall }],
        openings: vec![Opening { kind: OpeningKind::Arch, cells: Rect::new(14, 6, 15, 9), out: None }, Opening { kind: OpeningKind::Window, cells: Rect::new(6, 15, 9, 16), out: Some(Side::South) }],
        fixtures: vec![
            fixture(Bed, Rect::new(1, 1, 4, 7), Side::South, 1),
            fixture(Chest, Rect::new(8, 1, 11, 2), Side::South, 2),
            fixture(Rug, Rect::new(7, 8, 11, 12), Side::South, 3),
            fixture(Stairs, Rect::new(20, 5, 23, 10), Side::South, 4),
        ],
        stations: vec![Station { fixture: 0, task: Task::Sleep, stand: Cell::new(5, 4), facing: Side::West, rest: at(2, 4) }, standing(1, Task::Fetch, Cell::new(9, 3), Side::North)],
    }
}

impl Building {
    /// A small house of six tiles by four with its north-west tile at `corner`: a shop with a counter and a living
    /// room behind a door, a cellar under the shop reached by a hatch, and a storey reached by stairs. Its outer
    /// door is in the south wall, and the tile before it is (1, 4) from the corner. For tests.
    pub fn sample(place: PlaceId, corner: Pos) -> Building {
        let mut b = Building {
            place,
            levels: vec![cellar(), ground(), storey()],
            links: vec![Link { low: (-1, Cell::new(5, 12)), high: (0, Cell::new(5, 12)), steps: 8, low_fixture: None, high_fixture: None }, Link { low: (0, Cell::new(21, 11)), high: (1, Cell::new(21, 3)), steps: 12, low_fixture: None, high_fixture: None }],
            door: Cell::new(7, 15),
            step: Pos::new(corner.x + 1, corner.y + 4),
        };
        // the plan above is drawn with its corner at the origin
        let (cx, cy) = (corner.x * FINE, corner.y * FINE);
        let cell = |c: &mut Cell| *c = Cell::new(c.x + cx, c.y + cy);
        let shift = |r: &mut Rect, x: i32, y: i32| *r = Rect::new(r.x0 + x, r.y0 + y, r.x1 + x, r.y1 + y);
        for l in &mut b.levels {
            shift(&mut l.cells, cx, cy);
            l.rooms.iter_mut().for_each(|r| shift(&mut r.cells, cx, cy));
            l.openings.iter_mut().for_each(|o| shift(&mut o.cells, cx, cy));
            l.fixtures.iter_mut().for_each(|f| shift(&mut f.floor, cx * CELL, cy * CELL));
            for s in &mut l.stations {
                cell(&mut s.stand);
                s.rest = (s.rest.0 + cx * CELL, s.rest.1 + cy * CELL);
            }
        }
        for l in &mut b.links {
            cell(&mut l.low.1);
            cell(&mut l.high.1);
        }
        cell(&mut b.door);
        b
    }
}
