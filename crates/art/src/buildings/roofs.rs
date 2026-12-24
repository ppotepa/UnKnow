//! What a roof is laid with: shingles, slates or straw, and what lies on it: moss, patches, snow,
//! and the chimney that stands on it.

use super::brush::{odd, Brush};
use crate::cell::CLEAR;
use present::palette as p;

/// The colours of one covering, dark to light.
#[derive(Clone, Copy)]
struct Tiles {
    seam: u8,
    shade: u8,
    body: u8,
    light: u8,
}

const SHINGLE: Tiles = Tiles { seam: p::WOOD, shade: p::ROOF_ALT, body: p::ROOF, light: p::ROOF_LIGHT };
const SLATE: Tiles = Tiles { seam: p::SLATE, shade: p::SLATE, body: p::SLATE + 1, light: p::SLATE + 2 };

/// Rows of overlapping tiles over the whole cell; `round` cuts their lower corners.
fn courses(b: &mut Brush, tiles: Tiles, round: bool) {
    let (w, h) = (b.width(), b.cell.h * 64 / b.s);
    let row = 10;
    let phase = b.roll(110, 0, 0) % 10;
    b.block(0, 0, w, h, tiles.body);
    for k in 0..=(h / row) {
        let top = k * row;
        let mut x = -phase - (k % 2) * 6;
        let mut i = 0;
        while x < w {
            let roll = b.roll(111, i, k);
            let wide = 9 + roll % 5;
            // A tile is as a whole darker, plain or lighter.
            let tone = roll / 8 % 9;
            let (body, edge) = match tone {
                0 | 1 => (tiles.shade, tiles.body),
                2 => (tiles.light, tiles.light),
                _ => (tiles.body, tiles.light),
            };
            b.block(x, top, wide, row, body);
            if tone == 2 {
                b.shade(x, top, wide, row, |px, py, now| if odd(px, py) { tiles.body } else { now });
            }
            // The shadow of the row above, the joint, and the lit lower edge.
            b.block(x, top, wide, 2, tiles.shade);
            b.shade(x, top + 2, wide, 1, |px, py, now| if odd(px, py) { tiles.shade } else { now });
            b.block(x + wide - 1, top, 1, row, tiles.shade);
            b.block(x + 1, top + row - 2, wide - 3, 1, edge);
            b.block(x, top + row - 1, wide, 1, tiles.shade);
            b.block(x + wide - 1, top + row - 4, 1, 4, tiles.seam);
            if round {
                b.dot(x, top + row - 2, tiles.shade);
                b.dot(x + wide - 2, top + row - 2, tiles.shade);
                b.dot(x, top + row - 1, tiles.seam);
                b.dot(x + wide - 2, top + row - 1, tiles.seam);
            } else if roll % 5 == 0 {
                b.block(x + 1, top + row - 3, 2, 2, tiles.shade);
            }
            // Grain.
            b.dot(x + 2 + roll % 5, top + 4 + roll % 3, edge);
            x += wide;
            i += 1;
        }
    }
}

pub(super) fn shingles(b: &mut Brush) {
    courses(b, SHINGLE, true);
}

pub(super) fn slates(b: &mut Brush) {
    courses(b, SLATE, false);
}

/// Straw in layers of bundles, each layer ragged along its foot and throwing a shadow on the next,
/// with a bound ridge of crossed rods and a thick trimmed eave.
pub(super) fn thatch(b: &mut Brush) {
    let (w, h) = (b.width(), b.cell.h * 64 / b.s);
    b.block(0, 0, w, h, p::THATCH + 1);
    let layer = 18;
    for k in 0..=(h / layer) {
        let top = k * layer;
        let mut x = 0;
        while x < w {
            let roll = b.roll(112, x, k);
            // One straw from above down to the ragged foot of the layer.
            let foot = top + layer + b.noise(113, x, k, 9) / 48 - 2 + roll % 3;
            let bundle = b.noise(114, x, k * 40, 7);
            let tone = if bundle > 156 {
                [p::THATCH + 2, p::THATCH + 3, p::THATCH + 2, p::THATCH + 1][(roll / 4 % 4) as usize]
            } else {
                [p::THATCH + 1, p::THATCH + 1, p::THATCH + 2, p::THATCH][(roll / 4 % 4) as usize]
            };
            b.block(x, top + 1 + roll % 4, 1, foot - top - 1 - roll % 4, tone);
            b.block(x, foot - 2, 1, 2, if bundle > 110 { p::THATCH + 3 } else { p::THATCH + 2 });
            b.dot(x, foot, p::WOOD + 1);
            b.dot(x, foot + 1, p::THATCH);
            if roll % 2 == 0 {
                b.dot(x, foot + 2, p::THATCH);
            }
            x += 1;
        }
    }
    // The eave, cut square: the ends of the straw.
    let eave = h - 11;
    b.shade(0, eave, w, 11, |px, py, _| {
        let at = py - eave;
        let g = crate::ground::noise::hash(9, 115, px, py / 3) % 4;
        if at == 0 {
            p::THATCH + 3
        } else if at >= 8 {
            if g == 0 { p::THATCH } else { p::WOOD + 1 }
        } else {
            [p::THATCH, p::THATCH + 1, p::THATCH + 1, p::THATCH + 2][g as usize]
        }
    });
}

/// Moss in cushions on the lower roof, and from wear 2 a patch mended with another covering.
pub(super) fn weather(b: &mut Brush, wear: u8, patch: (u8, u8, u8)) {
    let (w, h) = (b.width(), b.cell.h * 64 / b.s);
    if wear >= 2 {
        let (pw, ph) = (30, 22);
        let x = b.roll(116, 0, 0) % (w - pw).max(1);
        let y = h / 3 + b.roll(116, 1, 0) % (h - h / 3 - ph - 12).max(1);
        b.block(x, y, pw, ph, patch.1);
        // Its ends are ragged, so that it sits in the roof and not on it.
        for j in 0..ph {
            let (l, r) = (b.roll(116, j / 3, 2) % 5, b.roll(116, j / 3, 3) % 5);
            b.block(x - l, y + j, l, 1, patch.1);
            b.block(x + pw, y + j, r, 1, patch.1);
        }
        for k in 0..ph / 7 {
            b.block(x, y + k * 7, pw, 1, patch.2);
            b.block(x, y + k * 7 + 6, pw, 1, patch.0);
            for i in 0..pw / 8 {
                b.block(x + i * 8 + (k % 2) * 4, y + k * 7 + 1, 1, 5, patch.0);
            }
        }
    }
    // Moss creeps up from the eave in ragged, thinning growths.
    let reach = 10 + i32::from(wear) * 10;
    let seed = b.seed;
    b.shade(0, h - reach - 10, w, reach, |px, py, _| {
        let rise = h - 10 - py;
        let v = crate::ground::noise::value(seed, 117, px, py * 2, 23) + crate::ground::noise::value(seed, 118, px, py, 6) / 3;
        let need = 236 + rise * 60 / reach - i32::from(wear) * 14;
        if v > need + 18 {
            if (crate::ground::noise::hash(seed, 118, px, py) & 7) == 0 {
                p::GRASS_ALT
            } else {
                p::LEAF_ALT
            }
        } else if v > need && odd(px, py) {
            p::LEAF_ALT
        } else {
            CLEAR
        }
    });
}

/// Snow lying along the top edge, on the eave and in streaks on the roof. `top` gives the roof's top
/// edge at a column of units.
pub(super) fn snow(b: &mut Brush, eave: i32, top: impl Fn(i32) -> i32) {
    let w = b.width();
    for x in 0..w {
        let t = top(x);
        let depth = 5 + b.noise(119, x, 0, 13) / 24;
        for y in t..(t + depth).min(eave) {
            let c = if y - t < depth / 2 { p::SNOW + 3 } else if y - t < depth - 2 { p::SNOW + 2 } else { p::SNOW + 1 };
            if b.get(x, y) != CLEAR {
                b.dot(x, y, c);
            }
        }
        let low = 3 + b.noise(120, x, 1, 11) / 40;
        for y in eave - low..eave {
            if b.get(x, y) != CLEAR {
                b.dot(x, y, if y == eave - low { p::SNOW + 3 } else if y == eave - 1 { p::SNOW } else { p::SNOW + 1 });
            }
        }
    }
    // Thick high on the roof, broken lower down where it has slid.
    let seed = b.seed;
    b.shade(0, 0, w, eave - 8, |px, py, now| {
        if now == CLEAR {
            return CLEAR;
        }
        let v = crate::ground::noise::value(seed, 121, px, py * 3, 40) * 2 / 3 + crate::ground::noise::value(seed, 122, px, py * 2, 11) / 3;
        let need = 80 + py * 110 / eave.max(1);
        let joint = py % 10 < 2;
        if v > need + 20 && !joint {
            if py % 10 > 7 {
                p::SNOW + 1
            } else {
                p::SNOW + 2
            }
        } else if v > need && odd(px, py) {
            p::SNOW + 1
        } else {
            CLEAR
        }
    });
}

/// A chimney of stone with a cap, standing on the roof at unit column `x`; with `smoke`, puffs above.
pub(super) fn chimney(b: &mut Brush, x: i32, bottom: i32, smoke: bool) {
    let (top, wide) = (16, 18);
    b.block(x - 1, top, 1, bottom - top, p::ROCK_DARK);
    super::walls::stones(b, x, top, wide, bottom - top);
    // The side away from the light.
    b.shade(x + wide - 6, top, 6, bottom - top, |px, py, now| if odd(px, py) { p::ROCK_DARK } else { now });
    b.block(x + wide, top, 1, bottom - top, p::ROCK_DARK);
    b.block(x, bottom - 1, wide, 3, p::WOOD);
    b.block(x - 1, bottom - 2, wide + 2, 2, p::ROCK);
    // The cap and the flue.
    b.block(x - 3, top - 4, wide + 6, 7, p::ROCK);
    b.block(x - 3, top - 4, wide + 6, 2, p::ROCK_LIGHT);
    b.block(x - 3, top + 2, wide + 6, 2, p::ROCK_DARK);
    b.block(x + 3, top - 4, wide - 6, 3, p::INK);
    if smoke {
        let cx = x + wide / 2;
        for (dx, cy, r) in [(1, 9, 4), (7, 5, 6), (17, 3, 5)] {
            for yy in -r..=r {
                for xx in -r..=r {
                    let d = xx * xx + yy * yy;
                    if d <= r * r && (d < r * r / 3 || odd(cx + xx, cy + yy)) {
                        let c = if xx + yy < -r / 2 { p::FOG } else { p::FIRE + 3 };
                        b.dot(cx + dx + xx, cy + yy, c);
                    }
                }
            }
        }
    }
}
