//! The goods of a stall, each a heap about 15 units wide standing on the counter.

use super::super::brush::{Brush, CLAY, IRON, LINEN, STONE, STRAW, WOOD};
use present::palette as p;

/// How many kinds there are.
pub(super) const KINDS: u32 = 7;

/// A round thing: lit at the upper left, a glint, a dark rim below.
fn ball(b: &mut Brush, u: i32, v: i32, w: i32, h: i32, ramp: &[u8]) {
    b.oval(u, v, u + w, v + h, ramp, |_, _, _, nx, ny| {
        if ny > 500 && nx * nx + ny * ny > 700_000 {
            0
        } else {
            700 - (nx + ny) * 45 / 100 - (nx * nx + ny * ny) / 6000
        }
    });
    if b.fine() {
        let (x, y) = (b.px(u + w / 3), b.px(v + h / 4));
        b.set(x, y, p::PAPER);
    }
}

/// A shallow woven basket holding the goods, its front drawn over them.
fn basket(b: &mut Brush, u: i32, v: i32) {
    b.area(u, v, u + 15, v + 5, &STRAW, |_, x, y, a, d| {
        let weave = if (x / 2 + y / 2) % 2 == 0 { 180 } else { -100 };
        600 + weave - a / 4 - d / 3
    });
    b.rect(u, v - 1, u + 15, v, p::THATCH + 3);
    b.rect(u + 1, v + 5, u + 14, v + 6, p::THATCH);
}

/// Draws kind `kind` with its left at `u` and its foot about `v`.
pub(super) fn draw(b: &mut Brush, kind: i32, u: i32, v: i32) {
    match kind {
        // Apples heaped in a basket.
        0 => {
            let red = [p::ROOF_ALT, p::ACCENT, p::ACCENT, p::ROOF_LIGHT];
            for (du, dv) in [(5, -8), (1, -5), (9, -5), (5, -3), (2, -1), (9, -1)] {
                ball(b, u + du, v + dv, 6, 6, &red);
                b.rect(u + du + 3, v + dv - 1, u + du + 4, v + dv + 1, p::LEAF);
            }
            basket(b, u, v + 1);
        }
        // Round loaves with a split crust, on a board.
        1 => {
            b.area(u, v + 3, u + 15, v + 6, &WOOD, |_, _, _, a, d| 900 - d / 2 - a / 5);
            for (du, dv) in [(0, -2), (7, -4), (4, 0)] {
                ball(b, u + du, v + dv, 9, 6, &[p::WOOD + 1, p::THATCH + 1, p::THATCH + 2, p::THATCH + 3]);
                b.line(u + du + 3, v + dv + 3, u + du + 6, v + dv + 1, p::PLASTER + 2);
            }
        }
        // Cheese: a whole round and a cut wedge with holes.
        2 => {
            let ramp = [p::THATCH + 1, p::CROP, p::THATCH + 3, p::PLASTER + 3];
            b.area(u + 5, v - 3, u + 15, v + 3, &ramp, |_, _, _, a, _| 620 - a / 3);
            b.oval(u + 5, v - 6, u + 15, v - 1, &ramp, |_, _, _, nx, ny| 800 - (nx + ny) / 6);
            b.area(u, v, u + 9, v + 6, &ramp, |_, _, _, a, d| 480 - a / 4 - d / 6);
            for k in 0..5 {
                b.rect(u + k, v - 4 + k, u + 9, v - 3 + k + 1, p::PLASTER + 3);
            }
            for (du, dv) in [(2, 2), (6, 3), (5, -1)] {
                b.rect(u + du, v + dv, u + du + 2, v + dv + 1, p::THATCH + 1);
            }
        }
        // Clay jugs with necks and handles.
        3 => {
            for (du, dv) in [(8, -3), (0, 0)] {
                ball(b, u + du, v + dv - 4, 8, 10, &CLAY);
                b.area(u + du + 2, v + dv - 8, u + du + 6, v + dv - 3, &CLAY, |_, _, _, a, _| 850 - a * 6 / 10);
                b.rect(u + du + 2, v + dv - 8, u + du + 6, v + dv - 7, p::ROOF_LIGHT);
                b.line(u + du + 6, v + dv - 7, u + du + 8, v + dv - 3, p::DOOR);
            }
        }
        // Cabbages with pale ribs.
        4 => {
            let green = [p::LEAF, p::LEAF_ALT, p::LEAF_BIRCH, p::LEAF_BIRCH + 1];
            for (du, dv) in [(3, -6), (-1, -1), (7, -1)] {
                ball(b, u + du, v + dv, 9, 8, &green);
                b.line(u + du + 4, v + dv + 7, u + du + 2, v + dv + 3, p::LEAF_BIRCH + 1);
                b.line(u + du + 4, v + dv + 7, u + du + 6, v + dv + 2, p::LEAF_BIRCH);
            }
        }
        // Fish laid side by side on a tray.
        5 => {
            b.area(u, v - 3, u + 15, v + 6, &WOOD, |_, _, _, a, d| if d > 800 { 100 } else { 460 - a / 5 });
            for k in 0..3 {
                let dv = v - 2 + k * 3;
                b.oval(u + 1 + k % 2, dv, u + 12 + k % 2, dv + 3, &STONE, |_, _, _, nx, ny| 850 - ny * 4 / 10 - nx / 8);
                b.line(u + 11 + k % 2, dv + 1, u + 14, dv, p::SLATE + 2);
                b.line(u + 11 + k % 2, dv + 1, u + 14, dv + 2, p::SLATE + 2);
                b.rect(u + 3 + k % 2, dv + 1, u + 4 + k % 2, dv + 2, p::INK);
            }
        }
        // Bolts of dyed cloth, stacked, their ends rolled.
        _ => {
            let dyes = [[p::TRIM, p::CLOTH_DARK + 5, p::CLOTH + 5], [p::TRIM + 1, p::CLOTH_DARK, p::CLOTH], [p::TRIM + 2, p::CLOTH_DARK + 3, p::CLOTH + 3]];
            for (k, (du, dv)) in [(0, 2), (2, -2), (1, -6)].into_iter().enumerate() {
                b.area(u + du, v + dv, u + du + 13, v + dv + 4, &dyes[k], |_, _, _, a, d| 950 - d * 7 / 10 - a / 6);
                b.oval(u + du, v + dv, u + du + 4, v + dv + 4, &LINEN, |_, _, _, nx, ny| if nx * nx + ny * ny > 300_000 { 800 } else { 100 });
            }
        }
    }
    let _ = IRON;
}
