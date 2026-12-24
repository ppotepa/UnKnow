//! A post and rail fence: the post in the middle of the tile, two rails towards every marked side.
//! Rails run across the edges at fixed heights, so neighbouring pieces meet without a gap.

use super::brush::{grain, Brush, WOOD};
use crate::cell::{Cell, CLEAR};
use present::palette as p;

/// The two rails: the top of each, in units.
const RAILS: [i32; 2] = [27, 43];

/// A fence piece towards `sides` (north, east, south, west). One seed in three is broken.
pub fn fence(seed: u64, size: i32, sides: [bool; 4]) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    let broken = crate::buildings::fence_is_broken(seed);
    let [n, e, s, w] = sides;
    let top = 13 + b.noise(1, 2, 7) % 5 + if broken { 7 } else { 0 };
    if n {
        run(&mut b, 0, 36, 0);
    }
    if w {
        rails(&mut b, 0, 32, broken, false);
    }
    if e {
        rails(&mut b, 32, 64, broken, true);
    }
    b.post(27, 37, top, 59, 11);
    if broken {
        // The snapped top: splinters standing up.
        for (k, u) in (28..36).step_by(2).enumerate() {
            let h = 1 + b.noise(u, k as i32, 5) % 5;
            b.area(u, top - h + 3, u + 2, top + 4, &WOOD, |_, _, _, a, _| 850 - a / 2);
        }
    }
    for y in RAILS {
        if e || w {
            b.nail(if e { 34 } else { 29 }, y + 4);
        }
    }
    b.moss(27, 49, 37, 59, 31, 35);
    if s {
        // The run towards the viewer is nailed to the front of the post.
        run(&mut b, 29, 64, 1);
        b.nail(31, 33);
    }
    b.tuft(27, 60, 41);
    b.tuft(37, 59, 43);
    cell
}

/// The two rails from the unit column `u0` to `u1`: a lit top, a front with grain, a dark under edge.
fn rails(b: &mut Brush, u0: i32, u1: i32, broken: bool, right: bool) {
    for (k, &y) in RAILS.iter().enumerate() {
        let (x0, x1) = (b.px(u0), b.px(u1));
        // The rail sags or rises a unit half way between posts, and is level at the tile's edge.
        let lean = b.noise(u0, y, 13) % 3 - 1;
        let height = b.px(y + 7) - b.px(y);
        let gap = broken && k == 0;
        for x in x0..x1 {
            let along = (x - x0) * 64 / b.px(64).max(1);
            let dy = if (8..24).contains(&along) { b.px(lean) } else { 0 };
            if gap {
                // The upper rail is snapped: a splintered end on each side of the hole.
                let from_post = if right { along } else { 32 - along };
                let ragged = b.noise(x, k as i32, 17) % 5;
                if (10 + ragged..22 - ragged / 2).contains(&from_post) {
                    continue;
                }
            }
            for j in 0..height {
                let py = b.px(y) + dy + j;
                let v = if j < height / 4 + 1 {
                    920 - grain(b, y, x / 7, 19) / 2
                } else if j == height - 1 {
                    60
                } else {
                    620 - j * 260 / height - grain(b, x / 8, j / 2 + y, 23)
                };
                b.shade(x, py, &WOOD, v);
            }
        }
    }
}

/// The rails that run away from or towards the viewer, seen from above: from unit row `v0` to `v1`.
/// The upper rail shows its lit top on the left of the post, the lower one shows beside it in shade,
/// and between them lies the grass.
fn run(b: &mut Brush, v0: i32, v1: i32, which: u32) {
    let (y0, y1) = (b.px(v0), b.px(v1));
    for (u0, u1, lit) in [(27, 33, 1000), (36, 40, 560)] {
        let (x0, x1) = (b.px(u0), b.px(u1));
        for y in y0..y1 {
            for x in x0..x1 {
                let a = x - x0;
                let v = if a == 0 {
                    780
                } else if a >= (x1 - x0) * 2 / 3 {
                    230
                } else {
                    850 - grain(b, x, y / 9, 27 + which)
                };
                b.shade(x, y, &WOOD, v * lit / 1000);
            }
            b.set(x1, y, p::WOOD);
        }
    }
}
