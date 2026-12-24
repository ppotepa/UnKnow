//! Windows and doors: frames, panes, shutters and flower boxes; boards, iron and stone steps.

use super::brush::{odd, Brush};
use super::facade::DoorKind;
use super::walls::beam;
use present::palette as p;

/// Panes of glass in the rectangle: lit from within, or a dim room that takes the sky at the top.
fn glass(b: &mut Brush, x: i32, y: i32, w: i32, h: i32, lit: bool) {
    b.shade(x, y, w, h, |px, py, _| {
        let (u, v) = (px - x, py - y);
        if lit {
            return p::WINDOW_LIT;
        }
        let streak = (u + v).rem_euclid(23);
        if v < 3 {
            p::SLATE
        } else if streak == 8 || streak == 9 {
            p::WINDOW
        } else if v < h / 3 || (v < h / 2 && odd(px, py)) {
            p::SLATE + 2
        } else {
            p::SLATE + 1
        }
    });
}

/// A window in the tile that starts at `tx`, with the wall's top at `y`.
pub(super) fn window(b: &mut Brush, tx: i32, y: i32, lit: bool, shutters: bool, crooked: bool) {
    let (x0, x1, y0, y1) = (tx + 19, tx + 45, y + 14, y + 40);
    let (w, h) = (x1 - x0, y1 - y0);
    if shutters {
        for (at, drop) in [(x0 - 12, if crooked { 5 } else { 0 }), (x1 + 3, 0)] {
            let top = y0 - 2 + drop;
            b.block(at + 1, top + 2, 9, h + 4, p::WOOD);
            b.block(at, top, 9, h + 4, p::WOOD + 1);
            for k in [3, 6] {
                b.block(at + k, top, 1, h + 4, p::WOOD);
            }
            b.block(at, top, 9, 1, p::WOOD + 2);
            b.block(at, top, 1, h + 4, p::WOOD + 2);
            for ny in [top + 4, top + h - 2] {
                b.block(at, ny, 9, 2, p::ROCK_DARK);
                b.dot(at + 1, ny, p::ROCK_LIGHT);
            }
        }
    }
    // The frame, standing out of the wall with its shadow to the lower right.
    b.block(x0 - 1, y0 - 1, w + 5, h + 5, p::WOOD);
    b.block(x0 - 3, y0 - 3, w + 5, h + 5, p::WOOD + 1);
    b.block(x0 - 3, y0 - 3, w + 5, 1, p::WOOD + 2);
    b.block(x0 - 3, y0 - 3, 1, h + 5, p::WOOD + 2);
    b.block(x0 - 1, y0 - 1, w + 2, h + 2, p::WOOD);
    glass(b, x0, y0, w, h, lit);
    // The cross and the small panes.
    b.block(x0 + w / 2 - 1, y0, 2, h, p::WOOD + 1);
    b.block(x0 + w / 2 + 1, y0, 1, h, p::WOOD);
    b.block(x0, y0 + h / 2 - 1, w, 2, p::WOOD + 1);
    b.block(x0, y0 + h / 2 + 1, w, 1, p::WOOD);
    // The sill.
    b.block(x0 - 5, y1 + 2, w + 10, 2, p::PLASTER + 3);
    b.block(x0 - 5, y1 + 4, w + 10, 2, p::PLASTER);
    b.block(x0 - 3, y1 + 6, w + 8, 1, p::SHADE);
    if b.roll(130, tx, y) % 3 == 0 {
        flower_box(b, x0 - 2, y1 + 4, w + 4);
    }
}

/// A box of herbs and blooms under a window.
fn flower_box(b: &mut Brush, x: i32, y: i32, w: i32) {
    b.block(x, y, w, 7, p::WOOD + 1);
    b.block(x, y, w, 1, p::WOOD + 2);
    b.block(x, y + 6, w, 1, p::WOOD);
    for i in (1..w - 1).step_by(3) {
        let roll = b.roll(131, x + i, y);
        let tall = 3 + roll % 3;
        b.block(x + i, y - tall + 1, 3, tall, p::LEAF_ALT);
        b.dot(x + i, y - tall + 1, p::GRASS_ALT);
        b.dot(x + i + 2, y, p::LEAF);
        if roll % 3 == 0 {
            let bloom = [p::ACCENT, p::PAPER, p::CROP, p::TRIM + 6][(roll / 3 % 4) as usize];
            b.block(x + i, y - tall, 2, 2, bloom);
        }
    }
}

/// A leaf of boards between the columns, from `top` to `bot`, with grain, strap hinges and nails.
fn leaf(b: &mut Brush, x0: i32, top: i32, x1: i32, bot: i32, hinge_left: bool) {
    let seed = b.seed;
    b.shade(x0, top, x1 - x0, bot - top, |px, py, _| {
        let at = (px - x0) % 7;
        let v = crate::ground::noise::value(seed, 132, px * 9, py, 12);
        if at == 0 {
            p::WOOD
        } else if at == 1 {
            p::WOOD + 2
        } else if v > 178 {
            p::WOOD
        } else if v < 56 {
            p::WOOD + 2
        } else {
            p::WOOD + 1
        }
    });
    let reach = (x1 - x0) * 3 / 4;
    let from = if hinge_left { x0 } else { x1 - reach };
    for y in [top + 8, bot - 11] {
        b.block(from, y, reach, 3, p::ROCK_DARK);
        b.block(from, y, reach, 1, p::ROCK);
        b.block(from, y + 3, reach, 1, p::WOOD);
        for k in (2..reach - 1).step_by(6) {
            b.dot(from + k, y + 1, p::ROCK_LIGHT);
        }
    }
}

/// A ring of iron that the hand takes.
fn ring(b: &mut Brush, x: i32, y: i32) {
    b.block(x, y, 3, 3, p::ROCK_DARK);
    b.dot(x, y, p::ROCK_LIGHT);
    for (dx, dy) in [(0, 3), (2, 3), (-1, 4), (3, 4), (-1, 5), (3, 5), (0, 6), (1, 6), (2, 6)] {
        b.dot(x + dx, y + dy, p::INK);
    }
}

/// A worn stone step before a door.
fn step(b: &mut Brush, x0: i32, x1: i32, bot: i32) {
    b.block(x0 - 5, bot - 7, x1 - x0 + 10, 4, p::ROCK_LIGHT);
    b.block(x0 - 5, bot - 3, x1 - x0 + 10, 3, p::ROCK);
    b.block(x0 - 5, bot - 1, x1 - x0 + 10, 1, p::ROCK_DARK);
    b.block((x0 + x1) / 2, bot - 3, 1, 3, p::ROCK_DARK);
    b.block(x0 - 2, bot - 6, 5, 1, p::PAPER);
}

/// The frame of a door.
fn frame(b: &mut Brush, x0: i32, top: i32, x1: i32, bot: i32) {
    b.block(x1 + 4, top - 2, 2, bot - top + 2, p::SHADE);
    beam(b, x0 - 4, top, 4, bot - top);
    beam(b, x1, top, 4, bot - top);
    beam(b, x0 - 6, top - 5, x1 - x0 + 12, 5);
}

/// A round head of dressed stones over a doorway whose straight sides start at `cy`.
fn arch(b: &mut Brush, x0: i32, x1: i32, cy: i32, bot: i32) {
    let (r, cx) = ((x1 - x0) / 2, (x0 + x1) / 2);
    let out = r + 6;
    for y in cy - out..bot {
        for x in cx - out..cx + out {
            let (dx, dy) = (2 * (x - cx) + 1, 2 * (y - cy).min(0) + 1);
            let d = dx * dx + dy * dy;
            if d > 4 * out * out {
                continue;
            }
            let c = if d > 4 * r * r {
                // Each stone of the arch in turn, a joint between.
                let slot = if y < cy { (dx * 4 / (dy.abs() + dx.abs() / 2 + 1)) + 20 } else { (y - cy) / 8 };
                let edge = d > 4 * (out - 1) * (out - 1) || (y >= cy && (y - cy) % 8 == 0);
                if edge {
                    p::ROCK_DARK
                } else if slot % 2 == 0 {
                    p::ROCK_LIGHT
                } else {
                    p::ROCK
                }
            } else if d > 4 * (r - 2) * (r - 2) {
                p::WOOD
            } else {
                let at = (x - x0) % 7;
                if at == 0 || y < cy - r + 6 {
                    p::WOOD
                } else if at == 1 {
                    p::WOOD + 2
                } else {
                    p::WOOD + 1
                }
            };
            b.dot(x, y, c);
        }
    }
}

/// The door in the tile that starts at `tx`, with the wall's top at `y`.
pub(super) fn door(b: &mut Brush, kind: DoorKind, tx: i32, y: i32, lit: bool) {
    let bot = y + 64;
    match kind {
        DoorKind::Plain => {
            let (x0, x1, top) = (tx + 17, tx + 47, y + 16);
            frame(b, x0, top, x1, bot);
            leaf(b, x0, top, x1, bot - 6, true);
            ring(b, x1 - 7, top + 22);
            step(b, x0, x1, bot);
        }
        DoorKind::Double => {
            let (x0, x1, top) = (tx + 10, tx + 54, y + 16);
            let cx = (x0 + x1) / 2;
            frame(b, x0, top, x1, bot);
            leaf(b, x0, top, cx, bot - 6, true);
            leaf(b, cx, top, x1, bot - 6, false);
            b.block(cx - 1, top, 2, bot - top - 6, p::INK);
            ring(b, cx - 6, top + 22);
            ring(b, cx + 3, top + 22);
            step(b, x0, x1, bot);
        }
        DoorKind::Arch => {
            let (x0, x1) = (tx + 16, tx + 48);
            let cy = y + 30;
            arch(b, x0, x1, cy, bot);
            for hy in [cy + 3, bot - 16] {
                b.block(x0 + 1, hy, 20, 3, p::ROCK_DARK);
                b.block(x0 + 1, hy, 20, 1, p::ROCK);
                for k in [3, 9, 15] {
                    b.dot(x0 + k, hy + 1, p::ROCK_LIGHT);
                }
            }
            ring(b, x1 - 9, cy + 8);
            step(b, x0, x1, bot);
        }
        DoorKind::Shop => {
            // The hatch with its counter and wares over a low door, under a striped awning.
            let (x0, x1) = (tx + 14, tx + 50);
            b.block(x0 - 3, y + 8, x1 - x0 + 6, 20, p::WOOD);
            b.block(x0, y + 11, x1 - x0, 14, if lit { p::WINDOW_LIT } else { p::WOOD });
            for (k, ware) in [p::CROP, p::FENCE, p::ROOF_ALT, p::CROP].into_iter().enumerate() {
                let at = x0 + 2 + k as i32 * 9;
                b.block(at, y + 20, 6, 5, ware);
                b.block(at + 1, y + 19, 4, 1, ware);
                b.block(at + 1, y + 20, 2, 1, p::PAPER);
            }
            b.block(x0 - 5, y + 25, x1 - x0 + 10, 3, p::WOOD + 2);
            b.block(x0 - 5, y + 28, x1 - x0 + 10, 2, p::WOOD);
            for x in x0 - 6..x1 + 6 {
                let stripe = if (x - x0 + 6) / 7 % 2 == 0 { (p::ROOF, p::ROOF_ALT) } else { (p::PLASTER + 3, p::PLASTER + 1) };
                let drop = 3 - ((x - x0 + 6) % 7 - 3).abs();
                b.block(x, y + 5, 1, 7, stripe.0);
                b.block(x, y + 12, 1, drop, stripe.1);
                b.dot(x, y + 5, stripe.1);
            }
            let (d0, d1, top) = (tx + 20, tx + 44, y + 34);
            frame(b, d0, top, d1, bot);
            leaf(b, d0, top, d1, bot - 6, true);
            ring(b, d1 - 7, top + 8);
            step(b, d0, d1, bot);
        }
    }
}
