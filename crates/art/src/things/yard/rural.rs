//! The anvil on its block, the herb pots, the haystack and the washing on its line.

use crate::street::brush::{grain, Brush, CLAY, GREEN, IRON, LINEN, STRAW, WOOD};
use present::palette as p;

pub(super) fn anvil(b: &mut Brush) {
    // The block: a length of trunk, its cut top under the iron.
    b.post(20, 44, 38, 64, 101);
    for v in [50, 58] {
        b.area(20, v, 44, v + 2, &IRON, |_, _, _, a, _| 800 - a * 7 / 10);
    }
    // Foot, waist, body.
    b.area(22, 39, 44, 45, &IRON, |_, _, _, a, d| 700 - a / 2 - d / 4);
    b.area(27, 33, 39, 40, &IRON, |_, _, _, a, _| 640 - (a - 300).abs() * 6 / 10);
    b.area(20, 27, 50, 34, &IRON, |b, x, y, a, d| 620 - d / 3 - a / 4 - grain(b, x / 4, y, 103) / 3);
    // The horn to the left, tapering.
    for k in 0..14 {
        let h = 1 + k * 5 / 14;
        b.area(6 + k, 27, 7 + k, 28 + h, &IRON, |_, _, _, _, d| 850 - d * 6 / 10);
    }
    // The face, seen from above, polished.
    b.area(17, 22, 50, 27, &[p::ROCK_DARK, p::ROCK, p::SLATE + 2, p::ROCK_LIGHT], |b, x, y, a, d| 800 - a / 4 - d / 4 + b.noise(x / 3, y, 105) / 2 - 40);
    b.rect(19, 22, 34, 23, p::PAPER);
    b.rect(44, 23, 47, 25, p::INK);
    // A hammer leaning against the block.
    for k in 0..3 {
        b.line(47 + k, 63, 53 + k, 43, [p::FENCE, p::WOOD + 1, p::WOOD][k as usize]);
    }
    b.area(49, 39, 60, 45, &IRON, |_, _, _, a, d| 850 - a / 3 - d / 2);
    b.rect(28, 63, 36, 64, p::WOOD);
    b.tuft(19, 63, 107);
}

pub(super) fn herb_pots(b: &mut Brush) {
    // A back pot on the left, a tall one on the right, a small one in front.
    let first = b.noise(2, 2, 111) % 3;
    for (k, (u, v, w, h)) in [(3, 45, 20, 17), (39, 42, 22, 20), (21, 50, 18, 14)].into_iter().enumerate() {
        pot(b, u, v, w, h);
        herb(b, (first + k as i32) % 3, u + w / 2, v + 1, w, 113 + k as u32);
    }
}

fn pot(b: &mut Brush, u: i32, v: i32, w: i32, h: i32) {
    let (x0, y0, x1, y1) = b.bounds(u + 1, v + 2, u + w - 1, v + h);
    for y in y0..y1 {
        let inset = (y - y0) * (x1 - x0) / 6 / (y1 - y0).max(1) + (y - (y1 - b.px(2))).max(0);
        for x in x0 + inset..x1 - inset {
            let a = (x - x0 - inset) * 1000 / (x1 - x0 - 2 * inset).max(1);
            let v = 860 - (a - 250).abs() * 8 / 10 - if y < y0 + b.px(3) { 280 } else { 0 };
            b.shade(x, y, &CLAY, v + b.noise(x, y, 117) / 5 - 25);
        }
    }
    // The rim and the soil.
    b.oval(u, v - 2, u + w, v + 4, &CLAY, |_, _, _, nx, ny| 800 - nx / 3 - ny / 6);
    b.oval(u + 2, v - 1, u + w - 2, v + 2, &[p::WOOD, p::TRUNK], |b, x, y, _, _| b.noise(x, y, 119) * 3);
}

/// What grows in a pot, its stems from (u, v): a round leafy bush, lavender or tall blades.
fn herb(b: &mut Brush, kind: i32, u: i32, v: i32, w: i32, salt: u32) {
    match kind {
        0 => {
            for k in 0..14 {
                let (du, dv) = (b.noise(k, 1, salt) % (w - 4) - w / 2 + 2, b.noise(k, 2, salt) % 12);
                let lit = 850 - du * 25 - dv * 40;
                b.oval(u + du - 3, v - 14 + dv, u + du + 3, v - 9 + dv, &GREEN, |_, _, _, nx, ny| lit - (nx + ny) / 3);
            }
        }
        1 => {
            for k in 0..9 {
                let (du, len) = (k * 2 - 8 + b.noise(k, 1, salt) % 2, 10 + b.noise(k, 2, salt) % 9);
                let tip = u + du * 3 / 2;
                b.line(u + du / 3, v, tip, v - len, p::LEAF_ALT);
                if b.fine() {
                    for j in 0..3 {
                        let c = if (k + j) % 2 == 0 { p::CLOTH + 6 } else { p::CLOTH_DARK + 6 };
                        b.rect(tip - 1 + j % 2, v - len - 1 + j * 2, tip + 1 + j % 2, v - len + 1 + j * 2, c);
                    }
                }
            }
        }
        _ => {
            for k in 0..11 {
                let (du, len) = (k * 2 - 10, 9 + b.noise(k, 2, salt) % 12);
                let c = [p::LEAF, p::LEAF_ALT, p::GRASS, p::GRASS_ALT, p::LEAF_BIRCH][(b.noise(k, 3, salt) % 5) as usize];
                b.line(u + du / 4, v, u + du, v - len, c);
                b.line(u + du, v - len, u + du + du.signum() * 3, v - len + 3, c);
            }
        }
    }
}

pub(super) fn haystack(b: &mut Brush) {
    // The pole through the middle.
    b.post(30, 35, 2, 20, 121);
    // The dome: widest low down, a point at the top, straw lying down its sides.
    let (top, foot) = (b.px(9), b.px(61));
    let half = b.px(29);
    let cx = b.px(32);
    for y in top..=foot {
        let t = (y - top) * 1000 / (foot - top).max(1);
        let mut hw = half * (2000 - t) / 1000 * t / 1000 + b.px(2);
        if t > 850 {
            hw = half - (t - 850) * half / 1200;
        }
        for x in cx - hw - 1..cx + hw + 1 {
            let a = (x - cx) * 1000 / hw.max(1);
            if a.abs() > 1000 + b.noise(x, y, 123) % 90 {
                continue;
            }
            // Straws run from the point outwards: the same number along one straw.
            let ray = a * 26 / 1000 + b.noise(0, y / b.px(8).max(2), 125) % 2;
            let run = (y + b.noise(ray, 0, 127) % 11) / b.px(9).max(3);
            let mut v = 800 - (a + 350).abs() * 28 / 100 - t * 260 / 1000;
            if b.fine() {
                v += b.noise(ray, run, 129) * 2 - 256 + b.noise(x, y, 131) / 3 - 42;
                // The lower edge of a layer of hay throws a line of shade.
                let layer = (y - top + b.px(3) * (a * a / 1000) / 1000) % b.px(15).max(4);
                if layer == 0 {
                    v -= 330;
                } else if layer == 1 {
                    v += 180;
                }
            }
            if y > foot - 2 {
                v = 100;
            }
            b.shade(x, y, &STRAW, v);
        }
    }
    // A binding rope and loose straws.
    for x in 16..48 {
        let v = 24 + (16 * 16 - (x - 32) * (x - 32)) / 64;
        b.rect(x, v, x + 1, v + 2, if x % 4 < 2 { p::WOOD + 1 } else { p::THATCH });
    }
    for k in 0..12 {
        let u = 3 + b.noise(k, 1, 133) % 57;
        let v = 58 + b.noise(k, 2, 133) % 6;
        b.line(u, v, u + 3, v - 1 + k % 3, if k % 3 == 0 { p::THATCH + 3 } else { p::THATCH + 2 });
    }
    b.rect(28, 62, 36, 64, p::THATCH);
}

pub(super) fn laundry(b: &mut Brush) {
    for u in [4, 118] {
        b.post(u, u + 7, 8, 63, 141 + u as u32);
        b.tuft(u + 3, 63, 143);
    }
    // The line sags between the posts.
    let sag = |u: i32| 14 + (54 * 54 - (u - 64) * (u - 64)) * 5 / (54 * 54);
    for u in 9..119 {
        b.rect(u, sag(u), u + 1, sag(u) + 1, p::THATCH + 1);
    }
    let dyes: [[u8; 4]; 3] = [[p::TRIM, p::CLOTH_DARK + 5, p::CLOTH + 5, p::CLOTH + 5], [p::TRIM + 1, p::CLOTH_DARK, p::CLOTH, p::CLOTH], [p::TRIM + 2, p::CLOTH_DARK + 3, p::CLOTH + 3, p::CLOTH + 3]];
    let dye = dyes[(b.noise(1, 1, 145) % 3) as usize];
    // A sheet, a shirt and a towel.
    let order = b.noise(2, 2, 147) % 2;
    let (sheet, shirt, towel) = if order == 0 { (14, 56, 92) } else { (78, 42, 14) };
    cloth(b, &LINEN, sheet, sheet + 34, &|_| sag(sheet + 17) + 30, sag, 151);
    cloth(b, &dye, shirt, shirt + 30, &|a| sag(shirt + 15) + if (220..780).contains(&a) { 26 } else { 11 }, sag, 153);
    cloth(b, &LINEN, towel, towel + 18, &|a| sag(towel + 9) + if a < 500 { 21 } else { 18 }, sag, 155);
    b.rect(towel + 2, sag(towel) + 13, towel + 16, sag(towel) + 15, dye[2]);
    // The basket they came in.
    b.area(53, 52, 75, 63, &STRAW, |_, x, y, a, d| 560 - a / 3 - d / 5 + if (x / 2 + y / 2) % 2 == 0 { 220 } else { -120 });
    b.oval(52, 48, 76, 56, &STRAW, |_, _, _, nx, ny| if nx * nx + ny * ny > 500_000 { 850 - nx / 4 } else { 80 });
    b.oval(55, 47, 70, 54, &LINEN, |_, _, _, nx, ny| 800 - (nx + ny) / 4);
    b.rect(54, 63, 74, 64, p::THATCH);
}

/// A cloth over the line from `u0` to `u1`: `low(across)` is its hem at a place across it in thousandths.
fn cloth(b: &mut Brush, ramp: &[u8; 4], u0: i32, u1: i32, low: &dyn Fn(i32) -> i32, sag: impl Fn(i32) -> i32, salt: u32) {
    let (x0, x1) = (b.px(u0), b.px(u1));
    let fold = b.px(8).max(3);
    for x in x0..x1 {
        let a = (x - x0) * 1000 / (x1 - x0 - 1).max(1);
        let u = u0 + (u1 - u0) * a / 1000;
        let at = (x - x0 + b.noise(0, 0, salt) % fold) % fold;
        let wave = (at * 2 - fold).abs() * 1000 / fold;
        let y0 = b.px(sag(u));
        let y1 = b.px(low(a)) + b.px(2) * wave / 1000;
        for y in y0..y1 {
            let deep = (y - y0) * 1000 / (y1 - y0).max(1);
            let mut v = 900 - wave * deep / 1000 * 55 / 100 - a / 7;
            if y == y0 + 1 {
                v -= 250;
            }
            if y == y1 - 1 {
                v = 120;
            }
            if x == x0 || x == x1 - 1 {
                v -= 300;
            }
            b.shade(x, y, ramp, v);
        }
    }
    for u in [u0 + 2, u1 - 4] {
        b.rect(u, sag(u) - 3, u + 2, sag(u) + 2, p::WOOD + 2);
    }
    let _ = (grain, GREEN, IRON, WOOD);
}
