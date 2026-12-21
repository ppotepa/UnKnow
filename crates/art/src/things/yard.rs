//! Yard props: what a trade leaves beside its building. Wood piles, an anvil, barrels, a bench,
//! herb pots, hay, laundry, a bucket and tree stumps. Pictures only: where they stand is the
//! game's business.

use crate::cell::{Cell, Dice, Pen};
use present::palette as p;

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
        let mut pen = Pen::new(&mut cell, 64 * tiles_wide(prop), 64);
        match prop {
            Prop::WoodPile(n) => wood_pile(&mut pen, n.min(3), seed),
            Prop::Anvil => anvil(&mut pen, seed),
            Prop::Barrel => barrel(&mut pen, seed),
            Prop::Bench => bench(&mut pen, seed),
            Prop::HerbPots => herb_pots(&mut pen, seed),
            Prop::Haystack => haystack(&mut pen, seed),
            Prop::Laundry => laundry(&mut pen, seed),
            Prop::Bucket => bucket(&mut pen, seed),
            Prop::Stump => stump(&mut pen),
        }
    }
    cell
}

/// Logs in rows, each row a little lower-left than the one above; the end grain shows on the left.
fn wood_pile(pen: &mut Pen, n: u8, seed: u64) {
    let shift = Dice::new(seed, 60).below(3) * 2;
    for row in 0..=n as i32 {
        let bottom = 64 - row * 9;
        let x_row = if row % 2 == 0 { 4 } else { 8 };
        for k in 0..3 {
            let x0 = x_row + k * 18 + shift * (row % 2);
            let top = bottom - 8;
            pen.rect(x0, top, x0 + 17, bottom, p::WOOD + 1);
            pen.rect(x0, top, x0 + 17, top + 2, p::WOOD + 2);
            pen.ellipse(x0 + 1, top + 4, 2, 4, p::WOOD + 2);
            pen.dot(x0 + 1, top + 4, p::WOOD);
        }
    }
}

/// A anvil: a wide top with a horn, a waist and a foot, and a hot spark on some.
fn anvil(pen: &mut Pen, seed: u64) {
    let spark = Dice::new(seed, 61).below(2) == 0;
    pen.rect(12, 38, 52, 46, p::ROCK);
    pen.rect(12, 38, 52, 39, p::INK);
    pen.rect(24, 46, 40, 54, p::ROCK_DARK);
    pen.rect(16, 54, 48, 63, p::ROCK_DARK);
    pen.rect(16, 63, 48, 64, p::INK);
    if spark {
        pen.dot(20 + Dice::new(seed, 61).below(20), 36, p::FIRE);
    }
}

/// A barrel on its end: staves, two hoops and a lighter lid.
fn barrel(pen: &mut Pen, seed: u64) {
    let top_hoop = 26 + 2 * Dice::new(seed, 62).below(2);
    pen.ellipse(32, 20, 16, 5, p::WOOD + 2);
    pen.rect(16, 20, 48, 64, p::WOOD + 1);
    for x in [22, 32, 42] {
        pen.rect(x, 20, x + 2, 60, p::WOOD);
    }
    pen.rect(16, top_hoop, 48, top_hoop + 2, p::TRIM);
    pen.rect(16, 50, 48, 52, p::TRIM);
    pen.rect(16, 62, 48, 64, p::WOOD);
}

/// A bench of two planks on two legs; the seat length varies with the seed.
fn bench(pen: &mut Pen, seed: u64) {
    let end = 52 + Dice::new(seed, 63).below(6);
    pen.rect(6, 34, end, 40, p::WOOD + 2);
    pen.rect(6, 39, end, 40, p::WOOD);
    pen.rect(10, 40, 16, 64, p::WOOD);
    pen.rect(end - 10, 40, end - 4, 64, p::WOOD);
    pen.rect(29, 40, 35, 64, p::WOOD);
}

/// Two clay pots with herbs in them.
fn herb_pots(pen: &mut Pen, seed: u64) {
    let bush = 6 + Dice::new(seed, 64).below(3);
    pen.rect(4, 62, 60, 64, p::WOOD + 3);
    for x in [12, 36] {
        pen.ellipse(x + 8, 40, bush, bush - 2, p::LEAF);
        pen.ellipse(x + 6, 38, bush / 2, bush / 3 + 1, p::LEAF_ALT);
        pen.rect(x, 46, x + 16, 64, p::PLASTER + 2);
        pen.rect(x - 2, 44, x + 18, 47, p::PLASTER + 3);
    }
}

/// A round stack of hay under a thatched cap, with straw dots on it.
fn haystack(pen: &mut Pen, seed: u64) {
    pen.ellipse(32, 56, 26, 16, p::THATCH + 1);
    pen.ellipse(30, 46, 18, 8, p::THATCH + 2);
    pen.rect(6, 58, 58, 64, p::THATCH);
    let mut d = Dice::new(seed, 65);
    for _ in 0..6 {
        let (x, y) = (10 + d.below(44), 44 + d.below(14));
        pen.dot(x, y, p::THATCH + 3);
    }
}

/// Linen on a line between two posts, three cloths hanging from it.
fn laundry(pen: &mut Pen, seed: u64) {
    let mut d = Dice::new(seed, 66);
    pen.rect(6, 12, 10, 64, p::WOOD);
    pen.rect(118, 12, 122, 64, p::WOOD);
    pen.rect(54, 56, 74, 64, p::PLASTER + 3);
    pen.line(8, 16, 120, 16, 1, p::INK);
    for (x, colour) in [(16, p::PLASTER + 1), (50, p::TRIM + 3), (84, p::PLASTER + 2)] {
        let len = 24 + d.below(10);
        pen.rect(x, 17, x + 22, 17 + len, colour);
        pen.rect(x, 17 + len - 2, x + 22, 17 + len, p::INK);
    }
}

/// A wooden bucket with a handle, two hoops and a rim.
fn bucket(pen: &mut Pen, _seed: u64) {
    pen.line(16, 34, 32, 18, 1, p::INK);
    pen.line(32, 18, 48, 34, 1, p::INK);
    pen.trapezoid(32, 34, 14, 64, 11, p::WOOD + 1);
    pen.ellipse(32, 34, 14, 4, p::WOOD + 2);
    pen.rect(20, 40, 44, 42, p::TRIM);
    pen.rect(22, 54, 42, 56, p::TRIM);
}

/// A cut stump: bark round the sides, the cut top with its rings.
fn stump(pen: &mut Pen) {
    pen.rect(10, 52, 54, 64, p::WOOD + 3);
    pen.ellipse(32, 52, 22, 7, p::WOOD + 2);
    pen.ellipse(32, 52, 14, 4, p::WOOD + 1);
    pen.dot(32, 52, p::INK);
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
        for size in [16, 24, 32] {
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
