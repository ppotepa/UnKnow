//! Stairs and hatches: where they stand on the lower and the upper level and the cells one steps off them.

use world::built::{Cell, FixtureKind, Link, Rect, Side, CELL};

use super::draft::{edge, Draft};
use super::plan::inside;
use super::sizes::{self, cells, Make};
use crate::rng::Rng;

/// A ladder costs as much to climb as so many centimetres to walk.
const LADDER_CM: i32 = 240;

/// A way between two levels as it was put on the ground floor.
#[derive(Clone, Copy)]
pub(crate) struct Way {
    pub kind: FixtureKind,
    pub floor: Rect,
    pub facing: Side,
    pub seed: u16,
    /// The outer wall it stands along.
    pub wall: Side,
    pub low: Cell,
    pub high: Cell,
    pub steps: u16,
    /// The fixture put on the ground floor, as an index into its `fixtures`.
    pub ground: u16,
}

impl Way {
    /// The link from level `low` up to the next, one of the two being the ground floor; `far` is the fixture of the
    /// way on the other level, when it has one.
    pub fn link(&self, low: i8, far: Option<u16>) -> Link {
        let near = Some(self.ground);
        let (low_fixture, high_fixture) = if low == 0 { (near, far) } else { (far, near) };
        Link { low: (low, self.low), high: (low + 1, self.high), steps: self.steps, low_fixture, high_fixture }
    }
}

/// The first cell out from the middle of a side of a box that a body can stand in without touching the box.
fn off(d: &Draft, r: Rect, side: Side) -> Cell {
    let (x, y) = edge(r, side);
    let (dx, dy) = side.step();
    // a hair inside, so that the cell is the one before the edge
    let mut c = Cell::of(x - dx.max(0), y - dy.max(0));
    while r.apart2(c.middle().0, c.middle().1) < i64::from(d.reach) * i64::from(d.reach) {
        c = Cell::new(c.x + dx, c.y + dy);
    }
    c
}

/// Puts a flight of stairs along an outer wall of the ground floor, in the rooms in the order given: up to a storey,
/// or down to a cellar when `down`. Its front is its foot.
pub(crate) fn stairs(d: &mut Draft, rng: &mut Rng, rooms: &[usize], make: Make, down: bool) -> Option<Way> {
    let (wide, long) = sizes::floor(FixtureKind::Stairs, make, d.tile);
    let seed = rng.below(1 << 16) as u16;
    // a flight costs twice its length
    let steps = (2 * long / CELL) as u16;
    // the cells of another level a body may stand in when nothing but its outer walls are there
    let beyond = inside(inside(d.level.cells));
    for &room in rooms {
        let spots = d.along_walls(rng, room, (long, wide), seed & 1 == 0, |_| true);
        let turned = seed & 2 == 0;
        for (floor, into) in spots {
            let wall = into.back();
            if !d.outer(room, wall) {
                continue;
            }
            let ends = if matches!(wall, Side::North | Side::South) { [Side::East, Side::West] } else { [Side::South, Side::North] };
            for foot in if turned { [ends[1], ends[0]] } else { ends } {
                let (low, high) = (off(d, floor, foot), off(d, floor, foot.back()));
                let (here, there) = if down { (high, low) } else { (low, high) };
                if beyond.holds(there.x, there.y) && put(d, room, (FixtureKind::Stairs, floor, foot, seed), here) {
                    let ground = d.level.fixtures.len() as u16 - 1;
                    return Some(Way { kind: FixtureKind::Stairs, floor, facing: foot, seed, wall, low, high, steps, ground });
                }
            }
        }
    }
    None
}

/// Puts a hatch with a ladder to the cellar beside a wall of the ground floor, in the rooms in the order given.
pub(crate) fn hatch(d: &mut Draft, rng: &mut Rng, rooms: &[usize], make: Make) -> Option<Way> {
    let size = sizes::floor(FixtureKind::Hatch, make, d.tile);
    let seed = rng.below(1 << 16) as u16;
    let beyond = inside(inside(d.level.cells));
    for &room in rooms {
        for (floor, facing) in d.along_walls(rng, room, size, true, |_| true) {
            for side in [facing, Side::ALL[(facing as usize + 1) % 4], Side::ALL[(facing as usize + 3) % 4]] {
                let c = off(d, floor, side);
                if beyond.holds(c.x, c.y) && put(d, room, (FixtureKind::Hatch, floor, side, seed), c) {
                    let ground = d.level.fixtures.len() as u16 - 1;
                    return Some(Way { kind: FixtureKind::Hatch, floor, facing: side, seed, wall: facing.back(), low: c, high: c, steps: cells(LADDER_CM, d.tile) as u16, ground });
                }
            }
        }
    }
    None
}

/// Puts the fixture of a way and keeps the cell one steps off it on this level.
fn put(d: &mut Draft, room: usize, (kind, floor, facing, seed): (FixtureKind, Rect, Side, u16), here: Cell) -> bool {
    let before = d.mark();
    if d.put(room, kind, floor, facing, seed, &[]) && d.joined(here) {
        d.hold(here);
        return true;
    }
    d.back(&before);
    false
}
