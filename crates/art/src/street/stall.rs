//! A market stall: a striped awning with folds and a scalloped hem on two posts, a plank counter seen
//! from above and in front, and three kinds of goods on it that can be told apart.

use super::brush::{grain, Brush, CLAY, IRON, LINEN, STRAW, WOOD};
use crate::cell::{Cell, Dice};
use present::palette as p;

mod goods;

/// The cloths of an awning: the coloured stripe, dark to light; the other stripe is linen.
const CLOTHS: [[u8; 3]; 4] = [
    [p::ROOF_ALT, p::ROOF, p::ROOF_LIGHT],
    [p::TRIM, p::CLOTH_DARK + 5, p::CLOTH + 5],
    [p::TRIM + 2, p::CLOTH_DARK + 3, p::CLOTH + 3],
    [p::THATCH, p::THATCH + 1, p::THATCH + 2],
];

pub fn stall(seed: u64, size: i32) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    let mut d = Dice::new(seed, 31);
    let cloth = CLOTHS[d.below(4) as usize];
    b.post(2, 8, 12, 62, 3);
    b.post(56, 62, 12, 62, 5);
    // The shade under the awning.
    b.area(8, 24, 56, 38, &[p::INK, p::WOOD, p::TRUNK], |_, _, _, _, d| d * 8 / 10);
    counter(&mut b, cloth);
    let first = d.below(goods::KINDS);
    let step = 1 + d.below(2);
    for k in 0..3 {
        let kind = (first + k * step) % goods::KINDS as i32;
        goods::draw(&mut b, kind, 8 + k * 16, 38);
    }
    awning(&mut b, cloth);
    b.tuft(5, 63, 11);
    b.tuft(59, 63, 13);
    cell
}

/// The counter: a top of planks seen from above, a front of boards, a cloth hung over its middle.
fn counter(b: &mut Brush, cloth: [u8; 3]) {
    b.area(5, 34, 59, 43, &WOOD, |b, x, y, a, d| {
        let joint = d > 420 && d < 560;
        if joint {
            250
        } else {
            920 - a / 8 - d / 8 - grain(b, x / 9, y, 17)
        }
    });
    b.rect(5, 43, 59, 44, p::FENCE);
    let board = b.px(9).max(3);
    b.area(7, 44, 57, 60, &WOOD, |b, x, y, a, d| {
        if x % board == 0 {
            80
        } else if x % board == 1 {
            640
        } else {
            520 - a / 6 - grain(b, x, y / 9, 19) - if d < 180 { 260 } else { 0 }
        }
    });
    b.rect(7, 59, 57, 60, p::WOOD);
    for u in [9, 18, 45, 54] {
        b.nail(u, 47);
        b.nail(u, 56);
    }
    // The hanging cloth with three folds.
    let (x0, y0, x1, y1) = b.bounds(19, 43, 45, 55);
    let fold = ((x1 - x0) / 3).max(2);
    for x in x0..x1 {
        let at = (x - x0) % fold;
        let hem = y1 + b.px(3) - (at - fold / 2).abs() * b.px(6) / fold;
        let v = 900 - at * 700 / fold;
        for y in y0..hem {
            let drop = if y - y0 < 2 { -320 } else { 0 };
            b.shade(x, y, &cloth, v + drop);
        }
        b.set(x, hem - 1, p::PLASTER + 2);
        b.set(x, hem, cloth[0]);
    }
}

/// The awning: eight stripes that sag between the ribs, lit at the top, ending in rounded flaps.
fn awning(b: &mut Brush, cloth: [u8; 3]) {
    let (x0, y0, x1, y1) = b.bounds(0, 4, 64, 22);
    let stripe = ((x1 - x0) / 8).max(2);
    let inset_top = b.px(4);
    for x in x0..x1 {
        let k = (x - x0) / stripe;
        let at = (x - x0) % stripe;
        let ramp: &[u8] = if k % 2 == 0 { &cloth } else { &LINEN };
        // Each stripe bellies: lit left of its middle, dark in the seam.
        let belly = 760 - (at * 1000 / stripe - 350).abs() * 6 / 10 - (x - x0) * 120 / (x1 - x0);
        let round = {
            let n = (2 * at + 1 - stripe) * 1000 / stripe;
            b.px(5) * (1000 - n * n / 1000) / 1000
        };
        let sag = b.px(2) * (1000 - ((2 * at + 1 - stripe) * 1000 / stripe).abs()) / 1000;
        let edge = (x - x0).min(x1 - 1 - x);
        let top = y0 + (inset_top - edge).max(0) + b.px(1) - sag / 2;
        let valance = y1 - b.px(2);
        for y in top..y1 + round {
            let mut v = belly;
            if y == top {
                v += 300;
            } else if y < top + (valance - top) / 3 {
                v += 140;
            } else if y >= valance - 1 && y <= valance {
                v = 60;
            } else if y > valance {
                v -= 170;
            }
            if at == 0 {
                v -= 260;
            }
            b.shade(x, y, ramp, v);
        }
        b.set(x, y1 + round, if k % 2 == 0 { cloth[0] } else { p::PLASTER });
    }
    // The ridge pole over the cloth.
    b.area(3, 3, 61, 6, &WOOD, |b, x, y, a, d| 900 - d / 2 - a / 5 - grain(b, x / 5, y, 23));
    for u in [2, 60] {
        b.area(u, 2, u + 3, 6, &IRON, |_, _, _, a, d| 900 - (a + d) / 3);
    }
    let _ = (CLAY, STRAW);
}
