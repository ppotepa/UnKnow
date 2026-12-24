//! Buildings, piece by piece: wall, roof, door, window and fence. Each piece is one cell.
//! Whole facades (a building in one cell, with a sign and a chimney) are in `facade`.

use crate::cell::{Cell, Dice};

mod brush;
mod facade;
mod openings;
mod roofs;
mod sign;
mod walls;
pub use facade::*;
use brush::Brush;

#[cfg(test)]
mod tests;

/// The pieces of a building. A fence joins the neighbours that are marked (the rule of
/// `world::joint`); a seed decides whether a fence is broken. A gate stands in a fence line, closed
/// or open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Wall,
    Roof,
    Door,
    Window { lit: bool },
    Fence { north: bool, east: bool, south: bool, west: bool },
    /// A gate across a fence line from east to west, closed: its planks fill the opening.
    Gate,
    /// The same gate open: its leaf stands along the posts and the opening is clear.
    GateOpen,
}

/// A sample of every kind of part.
pub const ALL: [Part; 7] = [
    Part::Wall,
    Part::Roof,
    Part::Door,
    Part::Window { lit: false },
    Part::Fence { north: false, east: true, south: false, west: true },
    Part::Gate,
    Part::GateOpen,
];

/// Draws a part, `size` pixels square.
pub fn draw(part: Part, seed: u64, size: i32) -> Cell {
    match part {
        Part::Wall => wall(seed, size),
        Part::Roof => roof(seed, size),
        Part::Door => door(seed, size),
        Part::Window { lit } => window(seed, size, lit),
        Part::Fence { north, east, south, west } => crate::street::fence(seed, size, [north, east, south, west]),
        Part::Gate => crate::street::gate(seed, size, false, false),
        Part::GateOpen => crate::street::gate(seed, size, true, false),
    }
}

/// Whether a fence of this seed is broken: about one in three. A broken fence has a gap in its
/// upper rail and a snapped post cap; its joins stay whole, the gap lies away from the cell edges.
pub fn fence_is_broken(seed: u64) -> bool {
    Dice::new(seed, 23).chance(1, 3)
}

/// A tile of wall: courses of stone.
fn wall(seed: u64, s: i32) -> Cell {
    let mut c = Cell::new(s, s);
    walls::stones(&mut Brush { cell: &mut c, s, seed }, 0, 0, 64, 64);
    c
}

/// A tile of roof: rows of shingles.
fn roof(seed: u64, s: i32) -> Cell {
    let mut c = Cell::new(s, s);
    roofs::shingles(&mut Brush { cell: &mut c, s, seed });
    c
}

/// A door in a wall.
fn door(seed: u64, s: i32) -> Cell {
    let mut c = wall(seed, s);
    openings::door(&mut Brush { cell: &mut c, s, seed }, DoorKind::Plain, 0, 0, false);
    c
}

/// A window in a wall; `lit` shows a warm light behind the glass.
fn window(seed: u64, s: i32, lit: bool) -> Cell {
    let mut c = wall(seed, s);
    openings::window(&mut Brush { cell: &mut c, s, seed }, 0, 0, lit, seed % 2 == 0, false);
    c
}
