//! Things that stand about: barrels, crates and rocks.

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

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
    let mut c = Cell::new(size, size);
    let t = tier(size);
    let mut pen = Pen::new(&mut c, 64, 64);
    pen.ellipse(32, 56, 24, 6, p::LEAF_ALT);
    match thing {
        Thing::Barrel => barrel(&mut pen, t, seed),
        Thing::Crate => crate_(&mut pen, t, seed),
        Thing::Rock => rock(&mut pen, t, seed),
    }
    c
}

fn barrel(pen: &mut Pen, t: u8, seed: u64) {
    // The upper hoop sits at one of four seeded heights; the lower one keeps its distance.
    let hoop = 24 + 2 * Dice::new(seed, 23).below(4);
    pen.ellipse(32, 36, 17, 21, p::TRUNK);
    pen.rect(15, 24, 49, 50, p::TRUNK);
    pen.ellipse(32, 36, 15, 19, p::FENCE);
    pen.rect(32, 20, 46, 52, p::DOOR);
    pen.ellipse(32, 18, 15, 6, p::TRUNK);
    pen.ellipse(32, 18, 13, 4, p::WALL_ALT);
    for y in [hoop, hoop + 18] {
        pen.rect(15, y, 49, y + 3, p::ROCK_DARK);
    }
    if t >= 2 {
        for x in [24, 32, 40] {
            pen.rect(x, 22, x + 1, 52, p::TRUNK);
        }
        pen.rect(18, 27, 24, 28, p::ROCK_LIGHT);
    }
}

fn crate_(pen: &mut Pen, t: u8, seed: u64) {
    // The cross plank sits at one of four seeded heights.
    let plank = 30 + 2 * Dice::new(seed, 24).below(4);
    pen.rect(10, 14, 54, 54, p::TRUNK);
    pen.rect(12, 16, 52, 52, p::FENCE);
    pen.rect(12, plank, 52, plank + 2, p::TRUNK);
    if t >= 1 {
        pen.line(13, 17, 51, 51, 3, p::DOOR);
    }
    if t >= 2 {
        pen.rect(12, 16, 52, 18, p::WALL_ALT);
        for (x, y) in [(14, 20), (48, 20), (14, 48), (48, 48)] {
            pen.dot(x, y, p::INK);
        }
    }
}

fn rock(pen: &mut Pen, t: u8, seed: u64) {
    let lean = (seed % 5) as i32 - 2;
    pen.ellipse(32, 38, 22, 15, p::ROCK_DARK);
    pen.ellipse(31 + lean / 2, 35, 20, 12, p::ROCK);
    if t >= 1 {
        pen.ellipse(26 + lean, 30, 10, 6, p::ROCK_LIGHT);
    }
    if t >= 2 {
        pen.line(34, 32, 40, 44, 1, p::ROCK_DARK);
        pen.ellipse(46, 48, 6, 4, p::ROCK);
    }
}
