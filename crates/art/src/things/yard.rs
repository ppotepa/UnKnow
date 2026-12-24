//! Yard props: what a trade leaves beside its building. Wood piles, an anvil, barrels, a bench,
//! herb pots, hay, laundry, a bucket and tree stumps. Pictures only: where they stand is the
//! game's business.

use crate::cell::Cell;
use crate::street::brush::Brush;

mod rural;
pub(super) mod timber;

/// A prop that stands on the ground beside a building.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Prop {
    /// A stack of logs, `0..=3` (the pile's size).
    WoodPile(u8),
    Anvil,
    Barrel,
    Bench,
    HerbPots,
    Haystack,
    /// Linen on a line between two posts: two tiles wide.
    Laundry,
    Bucket,
    Stump,
}

/// Tiles across: laundry hangs over two, everything else stands on one.
fn tiles_wide(prop: Prop) -> i32 {
    if prop == Prop::Laundry {
        2
    } else {
        1
    }
}

/// The cell size of a prop at a native tile size: one tile high, one or two wide.
fn dims(prop: Prop, size: i32) -> (i32, i32) {
    let s = size.max(1);
    (s * tiles_wide(prop), s)
}

/// The foot of a prop: the bottom middle pixel, where it meets the ground.
pub fn prop_foot(prop: Prop, size: i32) -> (i32, i32) {
    let (w, h) = dims(prop, size);
    (w / 2, h - 1)
}

/// Draws a prop in its cell. The same prop, seed and size always draw the same picture.
pub fn prop(prop: Prop, seed: u64, size: i32) -> Cell {
    let (w, h) = dims(prop, size);
    let mut cell = Cell::new(w, h);
    {
        let mut b = Brush::new(&mut cell, size, seed);
        match prop {
            Prop::WoodPile(n) => timber::wood_pile(&mut b, i32::from(n.min(3))),
            Prop::Anvil => rural::anvil(&mut b),
            Prop::Barrel => timber::barrel(&mut b),
            Prop::Bench => timber::bench(&mut b),
            Prop::HerbPots => rural::herb_pots(&mut b),
            Prop::Haystack => rural::haystack(&mut b),
            Prop::Laundry => rural::laundry(&mut b),
            Prop::Bucket => timber::bucket(&mut b),
            Prop::Stump => timber::stump(&mut b),
        }
    }
    cell
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CLEAR;

    const ALL: [Prop; 10] = [
        Prop::WoodPile(0),
        Prop::WoodPile(3),
        Prop::Anvil,
        Prop::Barrel,
        Prop::Bench,
        Prop::HerbPots,
        Prop::Haystack,
        Prop::Laundry,
        Prop::Bucket,
        Prop::Stump,
    ];

    #[test]
    fn every_prop_stands_on_its_foot_inside_its_cell() {
        for size in [16, 24, 32, 64, 96] {
            for prop_kind in ALL {
                let c = prop(prop_kind, 7, size);
                let (fx, fy) = prop_foot(prop_kind, size);
                assert_eq!(c.px.len() as i32, c.w * c.h);
                assert!(c.w <= 2 * size && c.h <= size, "{prop_kind:?} at {size}");
                assert!(fx >= 0 && fx < c.w && fy >= 0 && fy < c.h, "{prop_kind:?} foot outside");
                assert_ne!(c.get(fx, fy), CLEAR, "{prop_kind:?} has nothing at its foot");
            }
        }
    }
}
