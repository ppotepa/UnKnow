//! A boulder with faces that catch the light apart from each other, cracks, lichen and moss, a small
//! stone beside it and grass against its foot.

use super::brush::{Brush, STONE};
use crate::cell::Cell;
use present::palette as p;

/// A rock in a square cell; its top stays under three quarters of the tile.
pub fn rock(seed: u64, size: i32) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    let n = |b: &Brush, k: i32, m: i32| b.noise(k, 100, 3) % m;
    let (lean, high) = (n(&b, 0, 9) - 4, n(&b, 1, 8));
    // One in four stands taller and narrower, one in four lies broad and low.
    let main = match n(&b, 8, 4) {
        0 => (15 + lean, 20 + high / 2, 47 + lean, 60),
        1 => (5 + lean, 36 + high / 2, 58 + lean, 61),
        _ => (8 + lean, 26 + high, 54 + lean, 60),
    };
    boulder(&mut b, main, 5);
    let side = if n(&b, 2, 2) == 0 { (42, 44 + high, 60, 62) } else { (4, 46 + high / 2, 22, 62) };
    boulder(&mut b, side, 9);
    // One or two pebbles lie further off.
    for k in 0..1 + n(&b, 5, 2) {
        let (u, v) = (if side.0 > 32 { 6 + 7 * k + n(&b, 3, 5) } else { 52 - 7 * k + n(&b, 4, 5) }, 57 + n(&b, 6 + k, 4));
        b.oval(u, v, u + 5 + k, v + 4, &STONE, |_, _, _, nx, ny| 700 - (nx + ny) * 3 / 10);
        b.rect(u + 1, v + 4, u + 4 + k, v + 5, p::SLATE);
    }
    let mid = (side.0 + side.2) / 2;
    b.tuft(mid - 6, 62, 11);
    b.tuft(14 + lean, 59, 13);
    b.tuft(46 + lean, 61, 15);
    cell
}

/// One stone inside the unit box: a lumpy outline, split into faces around a few points.
fn boulder(b: &mut Brush, (u0, v0, u1, v1): (i32, i32, i32, i32), salt: u32) {
    let (x0, y0, x1, y1) = b.bounds(u0, v0, u1, v1);
    let (w, h) = (x1 - x0, y1 - y0);
    // Faces: the top one, the lit left, the front and the shaded right, their points jittered.
    let faces: [(i32, i32, i32); 5] = [(450, 200, 900), (160, 520, 660), (470, 640, 500), (830, 520, 300), (720, 260, 640)];
    let pts: Vec<(i32, i32, i32)> = faces
        .iter()
        .enumerate()
        .map(|(k, &(fx, fy, tone))| {
            let (jx, jy) = (b.noise(k as i32, 0, salt) - 128, b.noise(k as i32, 1, salt) - 128);
            (x0 + (fx + jx) * w / 1000, y0 + (fy + jy * 2 / 3) * h / 1000, tone)
        })
        .collect();
    let face = |x: i32, y: i32| {
        let mut best = (i64::MAX, 0usize);
        for (k, &(fx, fy, _)) in pts.iter().enumerate() {
            let (dx, dy) = ((x - fx) as i64, (y - fy) as i64);
            let dist = dx * dx + dy * dy * 2;
            if dist < best.0 {
                best = (dist, k);
            }
        }
        best.1
    };
    let inside = |b: &Brush, x: i32, y: i32| {
        let nx = (2 * (x - x0) + 1 - w) * 1000 / w;
        let ny = (2 * (y - y0) + 1 - h) * 1000 / h;
        // Flatter at the foot, lumpy round the top.
        let ny = if ny > 0 { ny * ny / 1000 * ny / 1000 } else { ny };
        let lump = b.noise((x - x0) * 9 / w.max(1), (y - y0) * 9 / h.max(1), salt + 2) - 128;
        nx * nx + ny * ny <= 930_000 + lump * 900
    };
    for y in y0..y1 {
        for x in x0..x1 {
            if !inside(b, x, y) {
                continue;
            }
            let k = face(x, y);
            let down = (y - y0) * 1000 / h;
            let mut v = pts[k].2 - (x - x0) * 160 / w - down * 140 / 1000;
            if b.fine() {
                // Speckle, and a crease where two faces meet: dark below, lit above.
                v += b.noise(x, y, salt + 4) / 2 - 64;
                if face(x, y - 1) != k {
                    v += if pts[face(x, y - 1)].2 > pts[k].2 { -170 } else { 120 };
                }
            }
            if !inside(b, x, y - 1) || !inside(b, x - 1, y) {
                v += 120;
            }
            if !inside(b, x, y + 1) || !inside(b, x + 1, y) {
                v = v / 3;
            }
            b.shade(x, y, &STONE, v);
            if !inside(b, x, y + 1) {
                b.set(x, y, p::SLATE);
            }
        }
    }
    if b.fine() {
        // A crack that wanders down from the top face.
        let mut x = x0 + w / 3 + b.noise(salt as i32, 7, 1) % (w / 3).max(1);
        for y in y0 + h / 4..y0 + h * 3 / 4 {
            x += b.noise(x, y, salt + 6) % 3 - 1;
            if inside(b, x, y) {
                b.set(x, y, p::SLATE);
                b.set(x + 1, y, p::ROCK_LIGHT);
            }
        }
        // Lichen: pale spots on the upper left.
        for k in 0..5 {
            let (x, y) = (x0 + w / 6 + b.noise(k, 8, salt) % (w / 2).max(1), y0 + h / 6 + b.noise(k, 9, salt) % (h / 2).max(1));
            if inside(b, x, y) && inside(b, x + 2, y + 2) {
                b.set(x, y, p::PLASTER + 1);
                b.set(x + 1, y, p::PLASTER);
                b.set(x, y + 1, p::PLASTER);
            }
        }
        match b.noise(u0, v0, salt) % 3 {
            // A cushion of moss on the lit shoulder, at the foot, or none.
            0 => b.moss(u0 + 2, v0, (u0 + u1) / 2 + 4, v0 + 13, salt + 8, 85),
            1 => b.moss((u0 + u1) / 2, v1 - 10, u1, v1 + 1, salt + 8, 80),
            _ => {}
        }
    }
}
