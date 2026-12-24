//! A gate in a fence line. Across an east to west line it is seen from the front; in a north to south
//! line it is seen along its planks. Closed, the leaf fills the opening; open, it stands swung back.

use super::brush::{grain, Brush, IRON, WOOD};
use crate::cell::{Cell, Dice};
use present::palette as p;

/// A gate, open or shut; `north_south` turns it to a fence that runs north to south.
pub fn gate(seed: u64, size: i32, open: bool, north_south: bool) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    let mut d = Dice::new(seed, 24);
    if north_south {
        along(&mut b, open);
    } else {
        across(&mut b, open, d.below(2) == 0);
    }
    cell
}

/// One upright plank from `u0` to `u1`, its pointed head at `top`.
fn plank(b: &mut Brush, u0: i32, u1: i32, top: i32, foot: i32, salt: u32) {
    let tone = 620 + b.noise(u0, 3, salt) % 140;
    b.area(u0, top + 3, u1, foot, &WOOD, |b, x, y, a, _| tone + 120 - a / 3 - grain(b, x, y / 8, salt));
    // The head is cut to a point, lit on its left side.
    for k in 0..3 {
        b.rect(u0 + k * (u1 - u0) / 6, top + 2 - k, u1 - k * (u1 - u0) / 6, top + 3 - k, if k == 2 { p::FENCE } else { p::WOOD + 2 });
    }
    b.rect(u1 - 1, top + 3, u1, foot, p::TRUNK);
}

/// A cross bar of the leaf with its lit top and dark under edge.
fn bar(b: &mut Brush, u0: i32, v: i32, u1: i32) {
    b.rect(u0, v, u1, v + 1, p::FENCE);
    b.area(u0, v + 1, u1, v + 5, &WOOD, |b, x, y, a, d| 560 - d / 4 - a / 10 - grain(b, x / 8, y, 61));
    b.rect(u0, v + 5, u1, v + 6, p::WOOD);
}

fn across(b: &mut Brush, open: bool, latch_left: bool) {
    if open {
        // The leaf swung back along the west post: planks seen nearly edge on, rising away.
        for k in 0..4 {
            let u = 9 + k * 3;
            plank(b, u, u + 3, 26 - k * 5, 58 - k * 5, 51 + k as u32);
        }
        for (v0, v1) in [(34, 20), (50, 36)] {
            for j in 0..3 {
                b.line(9, v0 + j, 21, v1 + j, if j == 0 { p::FENCE } else { p::TRUNK });
            }
        }
    } else {
        for k in 0..6 {
            let u = 9 + k * 8;
            let top = 20 + [2, 1, 0, 0, 1, 2][k as usize];
            plank(b, u, u + 7, top, 56, 51 + k as u32);
        }
        // The brace from the low hinge up to the latch.
        for j in 0..5 {
            b.line(11, 45 + j, 53, 30 + j, if j == 0 { p::FENCE } else if j == 4 { p::WOOD } else { p::WOOD + 1 });
        }
        bar(b, 8, 27, 56);
        bar(b, 8, 45, 56);
        for u in [12, 20, 28, 36, 44, 52] {
            b.nail(u, 30);
            b.nail(u, 48);
        }
        // Iron strap hinges and the latch.
        let hinge = if latch_left { 40 } else { 7 };
        for v in [29, 47] {
            b.area(hinge, v, hinge + 17, v + 3, &IRON, |_, _, _, a, d| 700 - d / 2 - a / 5);
        }
        let lx = if latch_left { 10 } else { 49 };
        b.area(lx, 36, lx + 6, 40, &IRON, |_, _, _, a, d| 850 - (a + d) / 3);
        b.rect(lx + 2, 40, lx + 4, 43, p::INK);
    }
    for u in [1, 54] {
        b.post(u, u + 9, 11, 61, 71 + u as u32);
        b.moss(u, 46, u + 9, 61, 81, 50);
        b.tuft(u + 1, 62, 91);
        b.tuft(u + 8, 61, 93);
    }
}

fn along(b: &mut Brush, open: bool) {
    // The far post first, then the leaf, then the near post over it.
    b.post(27, 37, 0, 18, 71);
    if open {
        // Swung east against the far post, its face towards the viewer.
        for k in 0..4 {
            let u = 36 + k * 6;
            plank(b, u, u + 6, 4 + (k == 3) as i32 * 2, 32, 51 + k as u32);
        }
        bar(b, 36, 11, 60);
        bar(b, 36, 23, 60);
        b.rect(36, 32, 60, 33, p::WOOD);
        for u in [39, 45, 51, 57] {
            b.nail(u, 14);
            b.nail(u, 26);
        }
    } else {
        // The leaf edge on: its face to the east in shade, the sawn tops of its planks in a lit row
        // down the screen, each apart from the next, and the two iron straps over them.
        b.area(35, 16, 41, 50, &WOOD, |b, x, y, a, _| {
            if y % b.px(6).max(3) == 0 {
                0
            } else {
                360 - a / 5 - grain(b, x / 3, y, 57)
            }
        });
        for k in 0..6 {
            let v = 13 + k * 6;
            b.area(28, v, 35, v + 5, &WOOD, |b, x, y, a, d| 1000 - a * 30 / 100 - d / 4 - grain(b, x / 2, y, 55) / 2);
            b.rect(28, v + 5, 35, v + 6, p::WOOD);
            b.rect(27, v, 28, v + 6, p::WOOD);
        }
        for v in [23, 37] {
            b.area(27, v, 41, v + 2, &IRON, |_, _, _, a, d| 850 - a / 2 - d / 3);
            b.nail(30, v);
        }
    }
    b.post(27, 37, 44, 62, 73);
    b.moss(27, 52, 37, 62, 83, 40);
    b.tuft(27, 62, 95);
    b.tuft(37, 61, 97);
}
