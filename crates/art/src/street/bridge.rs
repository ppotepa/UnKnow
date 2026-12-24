//! A plank bridge that runs north and south: boards across, a beam and posts along each side, the
//! water showing beyond them. It is a floor: it joins the tile above and below.

use super::brush::{grain, Brush, WOOD};
use crate::cell::Cell;
use present::palette as p;

pub fn bridge(seed: u64, size: i32) -> Cell {
    let mut cell = Cell::new(size, size);
    let mut b = Brush::new(&mut cell, size, seed);
    // The shadow the deck throws on the water to the right.
    b.area(58, 0, 62, 64, &[p::WATER_DEEP, p::WATER], |_, _, _, a, _| a);
    // Boards across, eight to a tile, so the next tile carries on.
    for k in 0..8 {
        let v = k * 8;
        let tone = 560 + b.noise(k, 1, 3) % 220;
        let (l, r) = (6 + b.noise(k, 2, 5) % 2, 58 - b.noise(k, 3, 7) % 2);
        b.area(l, v, r, v + 8, &WOOD, |b, x, y, a, d| {
            if d > 860 {
                40
            } else if d < 140 {
                tone + 260
            } else {
                tone - a / 8 - grain(b, x / 9, y, 11 + k as u32)
            }
        });
        b.nail(13, v + 4);
        b.nail(50, v + 4);
        if b.fine() && b.noise(k, 4, 13) % 3 == 0 {
            let u = 18 + b.noise(k, 5, 15) % 24;
            b.line(u, v + 3, u + 6, v + 4, p::WOOD);
        }
    }
    // The beams along the sides, lit on top.
    for (u0, u1) in [(3, 10), (54, 61)] {
        b.area(u0, 0, u1, 64, &WOOD, |b, x, y, a, _| {
            if a > 720 {
                150
            } else {
                880 - a * 3 / 10 - grain(b, x, y / 11, 17)
            }
        });
        b.rect(u1 - 1, 0, u1, 64, p::WOOD);
    }
    for u in [2, 54] {
        b.post(u, u + 8, 14, 30, 21);
        // A rope from post to post, sagging, to the next tile.
        for v in 0..64 {
            let from = (v + 64 - 22) % 64;
            let bow = from * (64 - from) * 3 / 1024;
            let c = if v % 3 == 0 { p::THATCH } else { p::THATCH + 2 };
            let at = u + 3 + if u < 32 { -bow } else { bow };
            if !(14..30).contains(&v) {
                b.rect(at, v, at + 2, v + 1, c);
            }
        }
    }
    b.moss(3, 0, 14, 64, 31, 40);
    cell
}
