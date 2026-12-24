//! The things of sawn wood: a pile of logs, a barrel, a bench, a bucket, a stump and a crate.

use crate::street::brush::{grain, Brush, GREEN, IRON, LINEN, STRAW, WOOD};
use present::palette as p;

/// A log lying away from the viewer: its sawn end as a disc with rings, a little of its bark back over it.
fn log_end(b: &mut Brush, u: i32, v: i32, d: i32, salt: u32) {
    // The bark that shows above and behind the end.
    b.oval(u, v - 4, u + d, v + d - 4, &WOOD, |b, x, y, nx, ny| 320 - nx / 6 - ny / 8 - grain(b, x, y / 5, salt));
    b.oval(u, v, u + d, v + d, &WOOD, |_, _, _, _, _| 60);
    let face = [p::TRUNK, p::WOOD + 2, p::FENCE, p::THATCH + 2, p::THATCH + 3];
    let tone = 620 + b.noise(u, v, salt) % 160;
    b.oval(u + 1, v + 1, u + d - 1, v + d - 1, &face, |b, x, y, nx, ny| {
        let r = (nx * nx + ny * ny) / 1000;
        let ring = if (180..330).contains(&r) || (600..720).contains(&r) { -240 } else { 0 };
        tone + ring - (nx + ny) / 7 - b.noise(x, y, salt + 1) / 4
    });
    if b.fine() {
        // A split from the heart outwards.
        let (cu, cv) = (u + d / 2, v + d / 2);
        let turn = b.noise(u, v, salt + 2) % 4;
        let (du, dv) = [(1, 1), (-1, 1), (1, -1), (0, 1)][turn as usize];
        b.line(cu, cv, cu + du * d / 3, cv + dv * d / 3, p::TRUNK);
    }
}

/// A pile between two stakes: rows of log ends, more of them the bigger the pile.
pub(super) fn wood_pile(b: &mut Brush, n: i32) {
    let rows: &[i32] = [&[3, 2][..], &[4, 3], &[4, 3, 2], &[4, 3, 4, 2]][n as usize];
    // The dark under and between the logs.
    b.area(10, 56, 54, 63, &[p::INK, p::WOOD], |_, _, _, _, d| d / 2);
    let d = 12;
    for (row, &count) in rows.iter().enumerate() {
        let v = 63 - d - row as i32 * 9;
        let start = 32 - count * d / 2;
        for k in 0..count {
            let jitter = b.noise(k, row as i32, 5) % 2;
            log_end(b, start + k * d, v + jitter, d + b.noise(row as i32, k, 7) % 2, 11 + (row * 8) as u32 + k as u32);
        }
    }
    for u in [5, 54] {
        b.post(u, u + 5, 63 - 14 - 7 * rows.len() as i32, 64, 41 + u as u32);
    }
    b.rect(9, 63, 55, 64, p::WOOD);
    // Chips on the ground.
    for k in 0..4 {
        let u = 8 + b.noise(k, 9, 9) % 46;
        b.rect(u, 61 + k % 2, u + 2, 62 + k % 2, p::THATCH + 2);
    }
    b.tuft(5, 63, 43);
}

/// A barrel on its end: curved staves, iron hoops and a lid of boards.
pub(super) fn barrel(b: &mut Brush) {
    let (top, foot) = (16, 63);
    let (x0, y0, _, y1) = b.bounds(14, top + 6, 50, foot);
    let half = b.px(32) - x0;
    let stave = b.px(6).max(2);
    for y in y0..=y1 {
        let t = (2 * (y - y0) - (y1 - y0)) * 1000 / (y1 - y0).max(1);
        // Fat in the middle, drawn in at both ends.
        let hw = half - b.px(4) * t * t / 1_000_000;
        // The foot rounds off.
        let low = (y - (y1 - b.px(5))).max(0);
        let hw = hw - low * low / b.px(3).max(1);
        let cx = b.px(32);
        for x in cx - hw..cx + hw {
            let a = (x - cx) * 1000 / hw.max(1);
            let at = (a + 1000) * (a.abs() / 4 + 750) / 1000 * b.px(18) / 1000;
            let mut v = 820 - (a + 450).abs() * 45 / 100 - grain(b, x, y / 7, 51);
            v += b.noise(at / stave, 0, 53) / 2 - 64;
            if at % stave == 0 {
                v -= 320;
            }
            if x == cx - hw || x == cx + hw - 1 {
                v = 80;
            }
            b.shade(x, y, &WOOD, v);
        }
        // The hoops bend with the barrel.
        for hoop in [b.px(top + 12), b.px(foot - 16), b.px(foot - 7)] {
            for x in cx - hw..cx + hw {
                let a = (x - cx) * 1000 / hw.max(1);
                let bend = b.px(3) * (1000 - a * a / 1000) / 1000;
                if y >= hoop + bend && y < hoop + bend + b.px(3).max(1) {
                    let v = 850 - (a + 500).abs() * 5 / 10 - if y == hoop + bend { 0 } else { 250 };
                    b.shade(x, y, &IRON, v);
                }
            }
        }
    }
    // The lid: the rim of the staves and the boards inside it.
    b.oval(17, top, 47, top + 13, &WOOD, |_, _, _, nx, ny| 900 - (nx + ny) / 5);
    b.oval(19, top + 2, 45, top + 11, &WOOD, |b, x, y, nx, ny| {
        let board = b.px(7).max(2);
        let v = 640 - nx / 6 + ny / 5 - grain(b, x / 6, y, 55);
        if x % board == 0 {
            150
        } else {
            v
        }
    });
    b.rect(30, top + 4, 34, top + 6, p::WOOD);
    b.moss(14, 52, 30, 63, 57, 40);
}

/// A bench of two boards on splayed legs.
pub(super) fn bench(b: &mut Brush) {
    let end = 54 + b.noise(1, 1, 63) % 6;
    // Back legs, then the seat, then the front legs.
    for u in [11, end - 10] {
        b.area(u, 40, u + 4, 55, &WOOD, |_, _, _, a, _| 250 - a / 6);
    }
    b.area(4, 34, end, 46, &WOOD, |b, x, y, a, d| {
        if (420..520).contains(&d) {
            150
        } else {
            960 - a / 7 - d / 10 - grain(b, x / 9, y, 65)
        }
    });
    b.area(4, 46, end, 51, &WOOD, |b, x, y, a, d| 520 - d / 4 - a / 8 - grain(b, x / 9, y, 67));
    b.rect(4, 51, end, 52, p::WOOD);
    for u in [8, end - 9] {
        b.area(u, 52, u + 5, 64, &WOOD, |b, x, y, a, d| 700 - a / 2 - grain(b, x, y / 6, 69) - if d < 200 { 250 } else { 0 });
        b.rect(u + 5, 52, u + 6, 63, p::WOOD);
        b.nail(u + 1, 39);
        b.nail(u + 1, 48);
    }
    b.area(13, 56, end - 9, 59, &WOOD, |_, _, _, a, d| 520 - d / 3 - a / 5);
    b.rect(30, 62, 34, 64, p::TRUNK);
    b.rect(30, 58, 34, 63, p::WOOD + 1);
}

/// A bucket of staves with two hoops, water in it and a rope handle lying back.
pub(super) fn bucket(b: &mut Brush) {
    let top = 34;
    b.line(19, 40, 24, 27, p::SLATE);
    b.line(24, 27, 40, 27, p::SLATE + 2);
    b.line(40, 27, 45, 40, p::SLATE);
    let (x0, y0, x1, y1) = b.bounds(18, top + 5, 46, 63);
    let stave = b.px(5).max(2);
    for y in y0..=y1 {
        let inset = (y - y0) * b.px(3) / (y1 - y0).max(1) + (y - (y1 - b.px(3))).max(0);
        for x in x0 + inset..x1 - inset {
            let a = (x - x0 - inset) * 1000 / (x1 - x0 - 2 * inset).max(1);
            let mut v = 840 - (a - 260).abs() * 7 / 10 - grain(b, x, y / 6, 71);
            if (x - x0) % stave == 0 {
                v -= 300;
            }
            b.shade(x, y, &WOOD, v);
        }
    }
    for v in [top + 9, 54] {
        b.area(20, v, 44, v + 3, &IRON, |_, _, _, a, d| 900 - a * 7 / 10 - d / 4);
    }
    b.oval(18, top, 46, top + 11, &WOOD, |_, _, _, nx, ny| 880 - (nx + ny) / 5);
    b.oval(21, top + 2, 43, top + 9, &[p::INK, p::WATER_DEEP, p::WATER, p::WATER_ALT], |_, _, _, nx, ny| 380 + ny / 3 - nx / 12);
    b.rect(26, top + 5, 31, top + 6, p::WATER_ALT);
    b.rect(34, top + 4, 36, top + 5, p::GLINT);
    b.rect(28, 63, 36, 64, p::WOOD);
}

/// A felled tree's stump: ridged bark, roots into the ground, the rings of the cut.
pub(super) fn stump(b: &mut Brush) {
    // How wide and how high it was cut, and whether an axe was left in it.
    let (wide, high) = (b.noise(1, 7, 72) % 5, b.noise(2, 7, 72) % 7 - 3);
    let axe = b.noise(3, 7, 72) % 4 == 0;
    let (x0, y0, x1, y1) = b.bounds(15 + wide, 45 + high, 49 - wide / 2, 62);
    let ridge = b.px(4).max(2);
    for y in y0..y1 {
        let flare = (y - (y1 - b.px(8))).max(0) * 2 / 3;
        for x in x0 - flare..x1 + flare {
            let a = (x - x0 + flare) * 1000 / (x1 - x0 + 2 * flare).max(1);
            let wob = b.noise(x, y / 5, 73) % 2;
            let mut v = 620 - (a - 200).abs() * 55 / 100;
            v += match (x + wob).rem_euclid(ridge) {
                0 => -300,
                1 => 140,
                _ => 0,
            };
            b.shade(x, y, &WOOD, v);
        }
    }
    // Roots.
    for (u0, v0, u1, v1) in [(6, 62, 16, 55), (58, 61, 47, 54), (28, 64, 30, 56), (42, 63, 40, 58)] {
        for k in 0..3 {
            b.line(u0, v0 - k, u1, v1 - k, [p::WOOD, p::TRUNK, p::WOOD + 1][k as usize]);
        }
    }
    b.oval(15 + wide, 37 + high, 49 - wide / 2, 53 + high, &WOOD, |b, x, y, _, _| 150 - b.noise(x, y, 75) / 3);
    let face = [p::WOOD + 1, p::WOOD + 2, p::FENCE, p::THATCH + 2, p::THATCH + 3];
    let jag = b.noise(3, 3, 77) % 3;
    b.oval(17 + wide, 39 + high, 47 - wide / 2, 51 + high, &face, |b, x, y, nx, ny| {
        let r = nx * nx + (ny + jag * 30) * (ny + jag * 30);
        let ring = match r / 1000 {
            60..=110 | 250..=330 | 560..=660 => -260,
            _ => 0,
        };
        740 + ring - (nx + ny) / 8 - b.noise(x, y, 79) / 4
    });
    if axe {
        for k in 0..3 {
            b.line(30 + k, 43 + high, 46 + k, 22 + high, [p::FENCE, p::WOOD + 2, p::WOOD][k as usize]);
        }
        b.area(25, 38 + high, 34, 45 + high, &IRON, |_, _, _, a, d| 800 - a / 4 - d / 2);
        b.rect(25, 38 + high, 27, 45 + high, p::ROCK_LIGHT);
    } else {
        b.line(32, 45 + high, 40 + jag * 2, 41 + jag * 2 + high, p::WOOD);
    }
    b.moss(8, 50, 28, 63, 81, 110);
    if b.noise(5, 5, 83) % 2 == 0 && b.fine() {
        // Pale mushrooms at the foot.
        for (u, v, s) in [(47, 57, 5), (52, 60, 4)] {
            b.rect(u + 1, v, u + s - 1, v + 4, p::PLASTER + 2);
            b.oval(u - 1, v - 3, u + s + 1, v + 1, &LINEN, |_, _, _, nx, ny| 900 - (nx + ny) / 4);
        }
    }
    b.tuft(8, 63, 85);
    b.tuft(55, 63, 87);
    b.rect(28, 62, 36, 64, p::WOOD);
    let _ = (GREEN, STRAW);
}

/// A crate of boards with a frame, a brace and pegged corners, its lid seen from above.
pub(crate) fn crate_box(b: &mut Brush) {
    b.area(10, 16, 54, 28, &WOOD, |b, x, y, a, d| {
        if y % b.px(4).max(2) == 0 {
            220
        } else {
            940 - a / 8 - d / 10 - grain(b, x / 7, y, 91)
        }
    });
    b.area(10, 28, 54, 62, &WOOD, |b, x, y, a, _| {
        if (x - b.px(10)) % b.px(9).max(3) == 0 {
            100
        } else {
            520 - a / 6 - grain(b, x, y / 8, 93)
        }
    });
    for j in 0..5 {
        b.line(14, 56 + j - 3, 50, 30 + j, [p::FENCE, p::WOOD + 2, p::WOOD + 2, p::WOOD + 1, p::WOOD][j as usize]);
    }
    for (u0, v0, u1, v1, top) in [(10, 28, 54, 34, true), (10, 56, 54, 62, false), (10, 34, 16, 56, false), (48, 34, 54, 56, false)] {
        b.area(u0, v0, u1, v1, &WOOD, |b, x, y, a, d| 700 - a / 5 - d / 5 - grain(b, x / 5, y, 95) + if top && d < 200 { 250 } else { 0 });
        b.rect(u0, v1 - 1, u1, v1, p::WOOD);
    }
    for (u, v) in [(12, 31), (50, 31), (12, 59), (50, 59)] {
        b.nail(u, v);
    }
    b.rect(10, 62, 54, 63, p::WOOD);
    b.rect(30, 63, 34, 64, p::WOOD);
}
