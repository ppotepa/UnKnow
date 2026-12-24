//! Furniture, floors and walls of a room (decision 434). Every piece is one cell drawn once from a `Spec`: it is
//! seen from about 45 degrees above, lit from the upper left, and stands on the middle of the bottom edge of its
//! tile. Drawings are laid out in 64 units to the tile (`brush`), so any size from 16 up draws the same thing; the
//! fine grain comes from the pixels themselves.

mod brush;
mod fire;
mod heavy;
mod joinery;
mod wares;
pub mod floor;
pub mod walls;

use crate::cell::Cell;
use brush::Brush;
use world::rooms::Furn;
use world::things::Kind;

/// What a hearth shows of its fire.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flame {
    /// Burning, in one of four frames.
    Burning(u8),
    /// The embers it leaves.
    Embers,
}

/// What one piece looks like.
#[derive(Clone, Copy, Debug)]
pub struct Spec<'a> {
    pub kind: Furn,
    /// The seed of the place and tile: no two neighbours alike.
    pub seed: u64,
    /// A piece of the same kind stands on the left or on the right, and the two join.
    pub left: bool,
    pub right: bool,
    /// The tile's column, so that the grain of joined pieces runs on.
    pub column: i32,
    /// The town's things lying on a table, counter or shelf; `None` draws the piece's own.
    pub wares: Option<&'a [(Kind, u16)]>,
    pub flame: Option<Flame>,
    /// The candles of a tavern table or an altar burn.
    pub lit: bool,
}

/// The highest a piece of this kind reaches above its tile, in units.
fn top_of(f: Furn) -> i32 {
    match f {
        Furn::Shelf => -48,
        Furn::Hearth => -40,
        Furn::Bed | Furn::Altar => -24,
        Furn::Table => -16,
        Furn::Barrel | Furn::Counter => -8,
        Furn::Bench | Furn::Anvil => 0,
    }
}

/// The picture of a piece at a tile of `t` pixels, and the pixel inside it that stands on the middle of the bottom
/// edge of the tile.
pub fn draw(s: &Spec, t: i32) -> (Cell, (i32, i32)) {
    let above = -(top_of(s.kind) * t).div_euclid(64);
    let mut cell = Cell::new(t, t + above);
    {
        let mut b = Brush::new(&mut cell, t, above, s.seed, s.column * 64);
        match s.kind {
            Furn::Counter => joinery::counter(&mut b, s),
            Furn::Shelf => joinery::shelf(&mut b, s),
            Furn::Table => joinery::table(&mut b, s),
            Furn::Bench => joinery::bench(&mut b, s),
            Furn::Bed => heavy::bed(&mut b),
            Furn::Hearth => fire::hearth(&mut b, s.flame),
            Furn::Barrel => heavy::barrel(&mut b),
            Furn::Altar => heavy::altar(&mut b, s.lit),
            Furn::Anvil => heavy::anvil(&mut b),
        }
    }
    (cell, (t / 2, t + above))
}

/// A light of a piece: where the middle of the flame is, `x` from the tile's left edge and `y` from its top edge
/// (negative above it), in pixels at a tile of `t`.
pub fn flame_point(t: i32) -> (i32, i32) {
    fire::BODY.pixels(t)
}

/// The middle of the embers.
pub fn ember_point(t: i32) -> (i32, i32) {
    fire::EMBER.pixels(t)
}

/// The middle of the two candle flames of a tavern table or an altar.
pub fn candle_points(kind: Furn, t: i32) -> [(i32, i32); 2] {
    let at = if kind == Furn::Altar { heavy::ALTAR_FLAMES } else { joinery::TABLE_FLAMES };
    at.map(|p| p.pixels(t))
}

/// A point of a piece in units.
#[derive(Clone, Copy)]
struct Point(i32, i32);

impl Point {
    fn pixels(self, t: i32) -> (i32, i32) {
        ((self.0 * t).div_euclid(64), (self.1 * t).div_euclid(64))
    }
}

#[cfg(test)]
mod tests;
