//! What a wall is built of: courses of stone, a timber frame with plaster, upright boards or clay.

use super::brush::{odd, Brush};
use present::palette as p;

/// Courses of rough stones between `y` and `y + h`, from `x` for `w` units.
pub(super) fn stones(b: &mut Brush, x: i32, y: i32, w: i32, h: i32) {
    b.block(x, y, w, h, p::SHADE);
    let course = 11;
    let mut row = 0;
    while row * course < h {
        let top = y + row * course;
        let tall = course.min(y + h - top);
        let mut at = x - b.roll(90, row, y) % 12;
        let mut k = 0;
        while at < x + w {
            let wide = 11 + b.roll(91, row, k + x) % 12;
            stone(b, at.max(x), top, (at + wide - 1).min(x + w) - at.max(x), tall - 1, b.roll(92, row, k + x));
            at += wide;
            k += 1;
        }
        row += 1;
    }
}

/// One stone: its own tone, lit along the top and left, dark below, its corners worn into the mortar.
fn stone(b: &mut Brush, x: i32, y: i32, w: i32, h: i32, roll: i32) {
    if w < 2 || h < 2 {
        b.block(x, y, w, h, p::PLASTER);
        return;
    }
    let (body, light) = match roll % 6 {
        0 => (p::PLASTER, p::PLASTER + 1),
        1 => (p::SLATE + 2, p::SLATE + 3),
        2 | 3 => (p::PLASTER + 1, p::PLASTER + 2),
        _ => (p::WALL_ALT, p::WALL),
    };
    b.block(x, y, w, h, body);
    b.block(x + 1, y, w - 2, 1, light);
    b.block(x, y + 1, 1, h - 2, light);
    b.block(x + 1, y + h - 1, w - 1, 1, p::SHADE);
    b.shade(x + 1, y + h - 3, w - 1, 2, |px, py, now| if odd(px, py) { p::PLASTER } else { now });
    b.dot(x, y, p::SHADE);
    b.dot(x + w - 1, y, p::SHADE);
    b.dot(x, y + h - 1, p::ROCK);
    b.dot(x + w - 1, y + h - 1, p::ROCK);
    // Grain, and now and then a chip.
    for i in 0..3 {
        let (dx, dy) = ((roll >> (i * 3)) % w, (roll >> (i * 2 + 1)) % h);
        b.dot(x + dx, y + dy, if i == 0 { light } else { p::PLASTER });
    }
    if roll % 7 == 0 && w > 6 {
        b.block(x + w / 2, y + 2, 3, 1, p::SHADE);
        b.block(x + w / 2, y + 3, 3, 1, light);
    }
}

/// A stone foot under a wall, `h` units high, with moss creeping up it.
pub(super) fn plinth(b: &mut Brush, y: i32, h: i32) {
    let w = b.width();
    b.block(0, y, w, h, p::ROCK_DARK);
    let mut at = 0;
    while at < w {
        let wide = 10 + b.roll(93, at, y) % 9;
        let body = if b.roll(94, at, y) % 3 == 0 { p::ROCK } else { p::SHADE };
        b.block(at, y + 1, wide - 1, h - 2, body);
        b.block(at + 1, y + 1, wide - 3, 1, p::ROCK_LIGHT);
        at += wide;
    }
    b.block(0, y, w, 1, p::ROCK_DARK);
    moss(b, y + h - 1, 95);
}

/// Tufts of green along the foot of a wall.
pub(super) fn moss(b: &mut Brush, y: i32, salt: u64) {
    let w = b.width();
    let mut x = 3;
    while x < w {
        let roll = b.roll(salt, x, y);
        if roll % 3 == 0 {
            let tall = 2 + roll / 3 % 4;
            b.block(x, y - tall + 2, 2, tall - 1, p::LEAF_ALT);
            b.block(x - 2, y, 6, 1, p::LEAF_ALT);
            b.dot(x, y - tall + 1, p::GRASS_ALT);
            b.dot(x + 3, y - 1, p::GRASS_ALT);
        }
        x += 9;
    }
}

/// A squared beam of wood: grain along it, lit on the upper left, dark on the other side.
pub(super) fn beam(b: &mut Brush, x: i32, y: i32, w: i32, h: i32) {
    let along_x = w >= h;
    let salt = 96;
    b.shade(x, y, w, h, |px, py, _| {
        let (u, v) = if along_x { (px, py - y) } else { (py, px - x) };
        let thick = if along_x { h } else { w };
        if v == 0 {
            p::WOOD + 2
        } else if v >= thick - 1 {
            p::WOOD
        } else if crate::ground::noise::value(7, salt, u, (v + x + y) * 8, 8) > 168 {
            p::WOOD
        } else {
            p::WOOD + 1
        }
    });
}

/// A wooden peg that holds a joint.
fn peg(b: &mut Brush, x: i32, y: i32) {
    b.block(x, y, 2, 2, p::WOOD + 2);
    b.block(x + 1, y + 2, 2, 1, p::WOOD);
    b.dot(x + 2, y + 1, p::WOOD);
}

/// Plaster between `y` and `y + h`: soft mottling, grain and a few cracks.
fn plaster(b: &mut Brush, y: i32, h: i32) {
    let w = b.width();
    let seed = b.seed;
    b.shade(0, y, w, h, |px, py, _| {
        let v = crate::ground::noise::value(seed, 97, px, py, 17);
        let g = crate::ground::noise::hash(seed, 98, px, py) & 63;
        if g == 0 {
            p::PLASTER
        } else if g == 1 {
            p::PLASTER + 3
        } else if v < 90 || (v < 112 && odd(px, py)) {
            p::PLASTER + 1
        } else {
            p::PLASTER + 2
        }
    });
    let mut x = 9;
    while x < w {
        let roll = b.roll(99, x, y);
        if roll % 4 == 0 {
            let (mut cx, mut cy) = (x + roll % 17, y + 6 + roll % 29);
            for i in 0..(8 + roll % 11) {
                b.dot(cx, cy, p::PLASTER);
                b.dot(cx + 1, cy, p::PLASTER + 3);
                cx += b.roll(100, x, i) % 3 - 1;
                cy += 1;
            }
        }
        x += 31;
    }
}

/// A timber frame: posts at every tile edge, a top beam, a mid rail and braces, over a stone foot.
pub(super) fn timber(b: &mut Brush, wt: i32, y: i32) {
    let w = wt * 64;
    plaster(b, y, 64);
    let rail = y + 36;
    for i in 0..wt {
        let (l, r) = (i * 64 + 7, i * 64 + 57);
        let left = b.roll(101, i, 0) % 2 == 0;
        let (from, to) = if left { (l, r) } else { (r, l) };
        let top = rail + 6;
        let run = 58 - 36 - 6 + 1;
        for k in 0..run {
            let at = from + (to - from - 5) * k / run.max(1);
            b.block(at, top + k, 8, 1, p::WOOD + 1);
            b.block(at, top + k, 1, 1, p::WOOD + 2);
            b.block(at + 7, top + k, 2, 1, p::WOOD);
        }
    }
    beam(b, 0, y, w, 8);
    beam(b, 0, rail, w, 6);
    for i in 0..=wt {
        let x = (i * 64 - 4).clamp(0, w - 8);
        beam(b, x, y, 8, 64);
        b.block(x + 8, y + 8, 2, 28, p::PLASTER);
        peg(b, x + 3, y + 11);
        peg(b, x + 3, rail + 2);
    }
    plinth(b, y + 55, 9);
}

/// Upright boards with grain, knots and nails, a weathered foot.
pub(super) fn boards(b: &mut Brush, y: i32) {
    let w = b.width();
    let mut x = 0;
    while x < w {
        let roll = b.roll(102, x, 0);
        let wide = 10 + roll % 4;
        let dark = roll / 4 % 3 == 0;
        let seed = b.seed;
        let from = x;
        b.shade(x, y, wide, 64, |px, py, _| {
            let at = px - from;
            if at == 0 {
                return p::WOOD;
            }
            if at == 1 {
                return p::WOOD + 2;
            }
            let v = crate::ground::noise::value(seed, 103, px * 9, py, 14);
            if v > 180 {
                p::WOOD
            } else if v < 62 {
                p::WOOD + 2
            } else if dark && odd(px, py) {
                p::WOOD
            } else {
                p::WOOD + 1
            }
        });
        for ny in [y + 12, y + 48] {
            b.block(x + wide / 2, ny, 2, 2, p::ROCK_DARK);
            b.dot(x + wide / 2, ny, p::ROCK_LIGHT);
            b.block(x + wide / 2, ny + 2, 1, 3, p::WOOD);
        }
        if roll % 3 == 0 {
            let ky = y + 20 + roll % 23;
            b.block(x + 3, ky, 4, 5, p::WOOD);
            b.block(x + 4, ky + 1, 2, 3, p::WOOD + 3);
            b.block(x + 3, ky - 1, 4, 1, p::WOOD + 2);
        }
        // The end of the board has weathered ragged.
        b.block(x, y + 61 - roll % 3, wide, 6, p::WOOD);
        x += wide;
    }
    beam(b, 0, y + 24, w, 5);
    moss(b, y + 63, 104);
}

/// Clay render over brick, fallen off in places, on a stone foot.
pub(super) fn clay(b: &mut Brush, y: i32) {
    let w = b.width();
    let seed = b.seed;
    b.shade(0, y, w, 56, |px, py, _| {
        let v = crate::ground::noise::value(seed, 105, px, py, 21);
        let g = crate::ground::noise::hash(seed, 106, px, py) & 31;
        let bare = crate::ground::noise::value(seed, 107, px, py * 2, 26) + crate::ground::noise::value(seed, 108, px, py, 7) / 4;
        if bare > 250 {
            let row = py.div_euclid(6);
            let joint = py.rem_euclid(6) == 0 || (px + row * 7).rem_euclid(14) == 0;
            return if joint { p::PLASTER } else if py.rem_euclid(6) == 1 { p::ROOF_LIGHT } else { p::ROOF_ALT };
        }
        if bare > 243 {
            return p::TRUNK;
        }
        if g == 0 {
            p::DOOR
        } else if g == 1 {
            p::WALL_ALT
        } else if v > 148 || (v > 130 && odd(px, py)) {
            p::WALL_ALT
        } else if v < 96 && odd(px, py) {
            p::FENCE
        } else {
            p::PLASTER
        }
    });
    plinth(b, y + 54, 10);
}
