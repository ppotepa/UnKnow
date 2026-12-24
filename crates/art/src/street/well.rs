//! A well: a ring of stones seen from above with water in it, a shingled roof on two posts, a winding
//! beam with a crank, a rope and a bucket.

use super::brush::{grain, Brush, CLAY, IRON, STONE, WOOD};
use crate::cell::Cell;
use present::palette as p;

/// The ring: its outer box at the rim, and how far the wall drops below it.
const RIM: (i32, i32, i32, i32) = (7, 36, 57, 54);
const DROP: i32 = 9;

pub fn well(seed: u64, size: i32) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    ring(&mut b);
    // Posts stand on the rim, the beam between them.
    b.post(8, 14, 16, 46, 3);
    b.post(50, 56, 16, 46, 5);
    b.area(14, 22, 50, 27, &WOOD, |b, x, y, _, d| 900 - d * 7 / 10 - grain(b, x / 7, y, 7));
    b.rect(14, 27, 50, 28, p::WOOD);
    // The rope wound on the beam and hanging to the bucket.
    for k in 0..4 {
        b.rect(27 + k * 2, 22, 28 + k * 2, 27, if k % 2 == 0 { p::THATCH + 2 } else { p::THATCH + 3 });
    }
    b.line(31, 27, 31, 29, p::THATCH + 2);
    // The crank on the right end.
    for (u0, v0, u1, v1) in [(56, 23, 61, 25), (59, 23, 61, 32), (59, 30, 64, 32)] {
        b.area(u0, v0, u1, v1, &IRON, |_, _, _, a, d| 900 - (a + d) / 3);
    }
    bucket(&mut b);
    roof(&mut b);
    b.tuft(9, 62, 21);
    b.tuft(55, 61, 23);
    cell
}

/// The stone ring: the wall in front, the coping on top, the dark shaft and the water.
fn ring(b: &mut Brush) {
    let (u0, v0, u1, v1) = RIM;
    let (x0, y0, x1, y1) = b.bounds(u0, v0, u1, v1);
    let (w, h, drop) = (x1 - x0, y1 - y0, b.px(DROP));
    let nx_of = |x: i32| (2 * x + 1 - x0 - x1) * 1000 / w;
    let edge = |x: i32| {
        // The lower half of the rim's ellipse, by column: the largest row inside it.
        let nx = nx_of(x) as i64;
        let mut y = y0 + h / 2;
        while y < y1 {
            let ny = ((2 * (y + 1) + 1 - y0 - y1) * 1000 / h) as i64;
            if nx * nx + ny * ny > 1_000_000 {
                break;
            }
            y += 1;
        }
        y
    };
    let course = (drop / 2).max(2);
    let block = b.px(10).max(3);
    for x in x0..x1 {
        let top = edge(x);
        let turn = nx_of(x);
        for y in top..top + drop {
            let j = y - top;
            let row = j / course;
            let at = x + row * block / 2 + b.noise(row, 0, 5) % 3;
            let stone = at.div_euclid(block);
            let mut v = 620 - turn * 350 / 1000 + b.noise(stone, row, 7) - 128;
            if j % course == 0 {
                v += 200;
            }
            if j % course == course - 1 || at.rem_euclid(block) == 0 {
                v = 100;
            } else if b.fine() {
                v += b.noise(x, y, 9) / 3 - 42;
            }
            b.shade(x, y, &STONE, v);
        }
        b.set(x, top + drop, p::SLATE);
    }
    // The coping: stones round the top, joints by their angle.
    b.oval(u0, v0, u1, v1, &STONE, |b, x, y, nx, ny| {
        let side = if nx.abs() > ny.abs() { (ny * 3 / (nx.abs() + 1), nx.signum()) } else { (nx * 3 / (ny.abs() + 1), ny.signum() * 2) };
        let tone = b.noise(side.0, side.1, 13) - 128;
        let mut v = 830 - (nx + ny) / 8 + tone / 2;
        if ny > 0 && nx * nx + ny * ny > 830_000 {
            v += 120;
        }
        if b.fine() {
            v += b.noise(x, y, 15) / 3 - 42;
        }
        v
    });
    joints(b, (x0, y0, w, h));
    // The shaft: the far wall inside it, then water.
    b.oval(u0 + 7, v0 + 3, u1 - 7, v1 - 3, &STONE, |b, x, y, _, ny| {
        let joint = y % (b.px(4).max(2)) == 0 || (x + (y / b.px(4).max(2)) * 3) % b.px(9).max(3) == 0;
        if joint {
            0
        } else {
            260 - ny / 8
        }
    });
    let water = [p::INK, p::WATER_DEEP, p::WATER, p::WATER_ALT];
    b.oval(u0 + 8, v0 + 7, u1 - 8, v1 - 3, &water, |_, _, _, nx, ny| 260 + ny / 3 + nx / 10);
    for (u, v, len) in [(34, 47, 6), (24, 48, 3)] {
        b.rect(u, v, u + len, v + 1, p::WATER_ALT);
    }
    b.rect(36, 47, 38, 48, p::GLINT);
    b.moss(u0, v1, u0 + 14, v1 + DROP, 33, 70);
    b.moss(u1 - 9, v0 + 8, u1, v1 + 6, 35, 45);
}

/// The dark joints of the coping: short strokes from the shaft's edge to the outside.
fn joints(b: &mut Brush, (x0, y0, w, h): (i32, i32, i32, i32)) {
    // Eight points round the outer and inner ellipse, as thousandths of the half sizes.
    const ROUND: [(i32, i32); 9] = [(-920, -380), (-380, -920), (380, -920), (920, -380), (920, 380), (380, 920), (-380, 920), (-920, 380), (0, -1000)];
    let (cx, cy) = (x0 + w / 2, y0 + h / 2);
    for &(ax, ay) in &ROUND[..8] {
        for t in 62..=100 {
            let (x, y) = (cx + ax * (w / 2) / 1000 * t / 100, cy + ay * (h / 2) / 1000 * t / 100);
            b.set(x, y, p::ROCK_DARK);
        }
    }
}

fn bucket(b: &mut Brush) {
    // The iron bail from the rope to the rim.
    b.line(25, 34, 31, 29, p::SLATE + 2);
    b.line(31, 29, 37, 34, p::SLATE + 2);
    b.area(25, 35, 38, 43, &WOOD, |b, x, y, a, _| {
        let stave = if (x - b.px(25)) % b.px(4).max(2) == 0 { 300 } else { 0 };
        1000 - (a - 250).abs() * 8 / 10 - stave - grain(b, x, y / 20, 41)
    });
    b.rect(26, 43, 37, 44, p::WOOD);
    for v in [37, 41] {
        b.area(25, v, 38, v + 1, &IRON, |_, _, _, a, _| 900 - a * 6 / 10);
    }
    b.oval(25, 32, 38, 37, &WOOD, |_, _, _, nx, ny| if nx * nx + ny * ny > 400_000 { 950 } else { 80 });
    b.rect(28, 34, 34, 35, p::WATER_ALT);
}

/// The roof: a ridge along the top, the back slope foreshortened, the front slope of shingles with a
/// thick eave, its ends seen as barge boards.
fn roof(b: &mut Brush) {
    // Back slope above the ridge.
    b.area(7, 1, 57, 5, &CLAY, |_, x, _, a, d| 420 - a / 5 + d / 5 + if x % 5 == 0 { -200 } else { 0 });
    let (x0, y0, x1, y1) = b.bounds(2, 6, 62, 19);
    let rows = 3;
    let rh = ((y1 - y0) / rows).max(2);
    let sw = b.px(7).max(3);
    for y in y0..y1 {
        let row = (y - y0) / rh;
        let j = (y - y0) % rh;
        let inset = (y1 - y) * b.px(5) / (y1 - y0);
        for x in x0 + inset..x1 - inset {
            let at = x + row * sw / 2;
            let tile = at / sw;
            let mut v = 640 - (x - x0) * 220 / (x1 - x0) - row * 40 + b.noise(tile, row, 43) - 128;
            let corner = j == rh - 1 && (at % sw == 0 || at % sw == sw - 1);
            if j == rh - 1 || at % sw == 0 {
                v = 90;
            } else if j == 0 {
                v -= 180;
            } else if j == rh - 2 {
                v += 220;
            }
            if corner {
                v = 0;
            }
            b.shade(x, y, &CLAY, v);
        }
        b.set(x0 + inset, y, p::WOOD + 2);
        b.set(x0 + inset + 1, y, p::WOOD + 1);
        b.set(x1 - inset - 1, y, p::WOOD);
        b.set(x1 - inset - 2, y, p::TRUNK);
    }
    // Ridge beam and the eave's edge.
    b.area(6, 4, 58, 7, &WOOD, |b, x, y, a, d| 920 - d / 2 - a / 5 - grain(b, x / 6, y, 45));
    b.area(2, 19, 62, 21, &WOOD, |_, _, _, a, d| 560 - d / 2 - a / 5);
    b.rect(3, 21, 61, 22, p::WOOD);
    b.moss(6, 7, 17, 13, 47, 55);
}
