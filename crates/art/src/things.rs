//! Things that stand about: barrels, crates and rocks.

use crate::cell::Cell;
use crate::street::brush::Brush;

mod yard;
pub use yard::*;
mod lamp;
pub use lamp::*;

/// The kinds of thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    Barrel,
    Crate,
    Rock,
}

/// Every kind of thing.
pub const ALL: [Thing; 3] = [Thing::Barrel, Thing::Crate, Thing::Rock];

/// Draws a thing, `size` pixels square.
pub fn draw(thing: Thing, seed: u64, size: i32) -> Cell {
    match thing {
        Thing::Barrel => prop(Prop::Barrel, seed, size),
        Thing::Crate => {
            let mut c = Cell::new(size, size);
            yard::timber::crate_box(&mut Brush::new(&mut c, size, seed));
            c
        }
        Thing::Rock => crate::street::rock(seed, size),
    }
}
