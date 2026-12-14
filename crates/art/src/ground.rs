//! Ground: grass, water, bare soil, a ploughed field and a road. Each fills its whole cell.

use crate::cell::{tier, Cell, Dice};
use present::palette as p;

/// The kinds of ground.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Grass,
    Water,
    Soil,
    Field,
    Road,
}

/// Every kind of ground.
pub const ALL: [Ground; 5] = [Ground::Grass, Ground::Water, Ground::Soil, Ground::Field, Ground::Road];

/// Draws one cell of ground, `size` pixels square.
pub fn draw(kind: Ground, seed: u64, size: i32) -> Cell {
    match kind {
        Ground::Grass => grass(seed, size),
        Ground::Water => water(seed, size),
        Ground::Soil => soil(seed, size),
        Ground::Field => field(seed, size),
        Ground::Road => road(seed, size),
    }
}

/// A short upright stroke of `len` pixels whose foot is at (x, y); it wraps around the cell edges
/// so that neighbouring cells join without a seam.
fn stroke(c: &mut Cell, x: i32, y: i32, len: i32, color: u8) {
    for i in 0..len {
        c.set(x, (y - i).rem_euclid(c.h), color);
    }
}

/// Grass: soft patches, blades that grow longer with size, dark tufts and dry tips.
fn grass(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::GRASS), Dice::new(seed, 1), tier(s));
    for _ in 0..s * s / 70 {
        let (x, y, w) = (d.below(s as u32), d.below(s as u32), 2 + d.below(1 + s as u32 / 8));
        c.rect(x, y, w, 1 + w / 3, p::GRASS_ALT);
    }
    let blade = 1 + t as i32;
    for _ in 0..s * s / 26 {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        stroke(&mut c, x, y, blade, p::GRASS_ALT);
    }
    if t >= 1 {
        for _ in 0..s * s / 60 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            stroke(&mut c, x, y, 1 + blade / 2, p::LEAF_ALT);
        }
    }
    if t >= 2 {
        for _ in 0..s * s / 320 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            stroke(&mut c, x, y, 2, p::CROP);
        }
    }
    c
}

/// Water: ripples, and glints that appear at larger sizes.
fn water(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::WATER), Dice::new(seed, 2), tier(s));
    for _ in 0..s / 3 {
        let (x, y, w) = (d.below(s as u32), d.below(s as u32), 2 + d.below(2 + s as u32 / 6));
        for i in 0..w {
            c.set((x + i) % s, y, p::WATER_ALT);
        }
    }
    if t >= 1 {
        for _ in 0..s / 6 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            c.set(x, y, p::PAPER);
        }
    }
    if t >= 2 {
        for k in 0..s / 8 {
            let y = (k * 8 + d.below(4)) % s;
            c.rect(0, y, s, 1, p::WATER);
            for x in (0..s).step_by(6) {
                c.set((x + d.below(3)) % s, (y + 1) % s, p::WATER_ALT);
            }
        }
    }
    if t >= 3 {
        for _ in 0..s / 8 {
            let (x, y) = (1 + d.below(s as u32 - 2), 1 + d.below(s as u32 - 2));
            c.set(x - 1, y, p::PAPER);
            c.set(x + 1, y, p::PAPER);
            c.set(x, y - 1, p::PAPER);
        }
    }
    c
}

/// Bare earth with stones and scuffs.
fn soil(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::DIRT), Dice::new(seed, 3), tier(s));
    for _ in 0..s * s / 30 {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        c.set(x, y, p::TRUNK);
    }
    for _ in 0..s * s / 60 {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        c.set(x, y, p::PATH);
    }
    if t >= 1 {
        for _ in 0..s / 8 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            c.rect(x, y, 2, 1 + t as i32 / 2, p::ROCK);
        }
    }
    c
}

/// A ploughed field: furrows, and in them crop shoots that grow leaves at larger sizes.
fn field(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::FIELD), Dice::new(seed, 4), tier(s));
    let gap = (s / 4).max(4);
    let mut y = gap / 2;
    while y < s {
        c.rect(0, y, s, 1 + t as i32 / 2, p::DIRT);
        if t >= 2 {
            c.rect(0, y - 1, s, 1, p::PATH);
        }
        let step = (s / 5).max(3);
        let mut x = d.below(2) + 1;
        while x < s {
            shoot(&mut c, x, y - 1, t);
            x += step;
        }
        y += gap;
    }
    c
}

/// One crop shoot, standing at (x, y): one pixel at the smallest size, a leafy plant above that.
fn shoot(c: &mut Cell, x: i32, y: i32, t: u8) {
    c.set(x, y, p::LEAF_ALT);
    if t >= 1 {
        c.set(x, y - 1, p::GRASS);
        c.set(x, y - 2, p::LEAF_ALT);
    }
    if t >= 2 {
        c.set(x - 1, y - 2, p::GRASS);
        c.set(x + 1, y - 2, p::GRASS);
        c.set(x, y - 3, p::LEAF_ALT);
    }
    if t >= 3 {
        c.set(x - 2, y - 3, p::GRASS_ALT);
        c.set(x + 2, y - 3, p::GRASS_ALT);
        c.set(x, y - 4, p::CROP);
    }
}

/// A road of trodden earth: pebbles, stones and, from medium sizes, wheel ruts.
fn road(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::PATH), Dice::new(seed, 5), tier(s));
    if t >= 2 {
        for row in [s / 4, s * 3 / 4] {
            c.rect(0, row, s, 1, p::DIRT);
            c.rect(0, row + 1, s, 1, p::PATH);
            for _ in 0..s / 6 {
                c.set(d.below(s as u32), row, p::PATH);
            }
        }
    }
    for _ in 0..s * s / 40 {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        c.set(x, y, p::DIRT);
    }
    if t >= 1 {
        for _ in 0..s / 4 {
            let (x, y) = (d.below(s as u32 - 2), d.below(s as u32 - 1));
            c.rect(x, y, 2, 1 + t as i32 / 3, p::ROCK_LIGHT);
            c.set(x + 1, y + 1, p::ROCK);
        }
    }
    c
}
