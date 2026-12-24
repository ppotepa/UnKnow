//! The brush the street things are painted with: shapes in units of a 64 wide grid, tones taken from a
//! ramp (dark to light) by a brightness of 0 to 1000, with a one-pixel checker between two tones.

use crate::cell::{Cell, CLEAR};
use present::palette as p;

/// Weathered wood, dark to light.
pub(crate) const WOOD: [u8; 5] = [p::WOOD, p::TRUNK, p::WOOD + 1, p::WOOD + 2, p::FENCE];
/// Stone, dark to light.
pub(crate) const STONE: [u8; 5] = [p::SLATE, p::ROCK_DARK, p::ROCK, p::SLATE + 2, p::ROCK_LIGHT];
/// Iron, dark to light.
pub(crate) const IRON: [u8; 4] = [p::INK, p::SLATE, p::ROCK_DARK, p::SLATE + 2];
/// Straw, dark to light.
pub(crate) const STRAW: [u8; 4] = [p::THATCH, p::THATCH + 1, p::THATCH + 2, p::THATCH + 3];
/// Fired clay, dark to light.
pub(crate) const CLAY: [u8; 4] = [p::ROOF_ALT, p::DOOR, p::ROOF, p::ROOF_LIGHT];
/// Pale linen and plaster, dark to light.
pub(crate) const LINEN: [u8; 4] = [p::PLASTER, p::PLASTER + 1, p::PLASTER + 2, p::PLASTER + 3];
/// Leaves and moss, dark to light.
pub(crate) const GREEN: [u8; 4] = [p::LEAF, p::LEAF_ALT, p::GRASS_ALT, p::GRASS];

/// A brush over a cell of a thing `size` pixels wide per 64 units.
pub(crate) struct Brush<'a> {
    pub cell: &'a mut Cell,
    size: i32,
    seed: u64,
}

impl<'a> Brush<'a> {
    pub fn new(cell: &'a mut Cell, size: i32, seed: u64) -> Brush<'a> {
        Brush { cell, size: size.max(1), seed }
    }

    /// The pixel where unit `u` starts.
    pub fn px(&self, u: i32) -> i32 {
        (u * self.size).div_euclid(64)
    }

    /// Whether the one-pixel details (grain, nails, chips) show.
    pub fn fine(&self) -> bool {
        self.size >= 56
    }

    /// A number 0 to 255 fixed by the place and `salt`.
    pub fn noise(&self, x: i32, y: i32, salt: u32) -> i32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D) ^ (self.seed as u32) ^ ((self.seed >> 32) as u32);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2545_F491);
        h ^= h >> 13;
        ((h >> 8) & 255) as i32
    }

    /// The tone of `ramp` at brightness `v` for the pixel (x, y): solid near a tone, a checker between two.
    pub fn tone(ramp: &[u8], v: i32, x: i32, y: i32) -> u8 {
        let top = ramp.len() as i32 - 1;
        let at = v.clamp(0, 1000) * top;
        let (low, frac) = (at / 1000, at % 1000);
        let up = frac > 670 || (frac > 330 && (x + y) & 1 == 0);
        ramp[(low + up as i32).min(top) as usize]
    }

    /// Sets a pixel.
    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        self.cell.set(x, y, c);
    }

    /// Sets a pixel of `ramp` at brightness `v`.
    pub fn shade(&mut self, x: i32, y: i32, ramp: &[u8], v: i32) {
        self.cell.set(x, y, Self::tone(ramp, v, x, y));
    }

    /// The pixel box of a unit box, at least one pixel wide and high.
    pub fn bounds(&self, u0: i32, v0: i32, u1: i32, v1: i32) -> (i32, i32, i32, i32) {
        let (x0, y0) = (self.px(u0), self.px(v0));
        (x0, y0, self.px(u1).max(x0 + 1), self.px(v1).max(y0 + 1))
    }

    /// A flat box of one colour.
    pub fn rect(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, c: u8) {
        let (x0, y0, x1, y1) = self.bounds(u0, v0, u1, v1);
        self.cell.rect(x0, y0, x1 - x0, y1 - y0, c);
    }

    /// A box shaded by `f(x, y, across, down)`: the pixel, and its place in the box in thousandths.
    pub fn area(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, ramp: &[u8], f: impl Fn(&Self, i32, i32, i32, i32) -> i32) {
        let (x0, y0, x1, y1) = self.bounds(u0, v0, u1, v1);
        for y in y0..y1 {
            for x in x0..x1 {
                let (a, d) = ((x - x0) * 1000 / (x1 - x0 - 1).max(1), (y - y0) * 1000 / (y1 - y0 - 1).max(1));
                let v = f(self, x, y, a, d);
                self.shade(x, y, ramp, v);
            }
        }
    }

    /// An ellipse in the unit box, shaded by `f(x, y, nx, ny)` where nx, ny run from -1000 to 1000.
    pub fn oval(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, ramp: &[u8], f: impl Fn(&Self, i32, i32, i32, i32) -> i32) {
        let (x0, y0, x1, y1) = self.bounds(u0, v0, u1, v1);
        for y in y0..y1 {
            for x in x0..x1 {
                let nx = (2 * x + 1 - x0 - x1) * 1000 / (x1 - x0);
                let ny = (2 * y + 1 - y0 - y1) * 1000 / (y1 - y0);
                if nx * nx + ny * ny <= 1_040_000 {
                    let v = f(self, x, y, nx, ny);
                    self.shade(x, y, ramp, v);
                }
            }
        }
    }

    /// A one-pixel wide line between two unit points.
    pub fn line(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, c: u8) {
        let (mut x, mut y) = (self.px(u0), self.px(v0));
        let (ex, ey) = (self.px(u1), self.px(v1));
        let (dx, dy) = ((ex - x).abs(), -(ey - y).abs());
        let (sx, sy) = (if x < ex { 1 } else { -1 }, if y < ey { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            self.cell.set(x, y, c);
            if x == ex && y == ey {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// A nail or peg head: dark with a lit pixel above it.
    pub fn nail(&mut self, u: i32, v: i32) {
        if self.fine() {
            let (x, y) = (self.px(u), self.px(v));
            self.cell.set(x, y, p::INK);
            self.cell.set(x + 1, y, p::INK);
            self.cell.set(x, y - 1, p::ROCK_LIGHT);
        }
    }

    /// A round post or log standing upright: lit on the left, grain down it, its sawn top seen from above.
    /// `top` is the top of the cap, `foot` the ground.
    pub fn post(&mut self, u0: i32, u1: i32, top: i32, foot: i32, salt: u32) {
        let cap = ((u1 - u0) / 2).max(3);
        self.area(u0, top + cap / 2, u1, foot, &WOOD, |b, x, y, a, d| {
            let mut v = 800 - (a - 250).abs() * 8 / 10;
            v -= grain(b, x, y / 9, salt);
            if d > 880 {
                v -= 150;
            }
            v
        });
        // A dark edge down the shaded side and where it stands on the ground.
        self.rect(u1 - 1, top + cap / 2, u1, foot, p::WOOD);
        self.rect(u0 + 1, foot - 1, u1 - 1, foot, p::WOOD);
        // The sawn top with a ring in it.
        self.oval(u0, top, u1, top + cap, &WOOD, |b, x, y, nx, ny| {
            let ring = nx * nx + ny * ny;
            let mut v = 940 - (nx + ny).max(0) / 6;
            if (150_000..420_000).contains(&ring) {
                v -= 260;
            }
            v - b.noise(x, y, salt + 3) / 4
        });
        if self.fine() {
            // A crack and a knot down the face.
            let kx = u0 + 2 + self.noise(u0, top, salt) % (u1 - u0 - 4).max(1);
            let ky = top + 12 + self.noise(u1, top, salt) % ((foot - top) / 2).max(1);
            self.line(kx, ky, kx, ky + 6, p::WOOD);
            let (x, y) = (self.px(kx + 1), self.px(ky + 9));
            self.cell.set(x, y, p::WOOD);
            self.cell.set(x + 1, y, p::TRUNK);
        }
    }

    /// A tuft of grass or a patch of moss: blades up from (u, v).
    pub fn tuft(&mut self, u: i32, v: i32, salt: u32) {
        if !self.fine() {
            return;
        }
        let (x, y) = (self.px(u), self.px(v));
        for k in -3..=3 {
            let h = 1 + self.noise(u + k, v, salt) % 4;
            let c = [p::LEAF_ALT, p::GRASS_ALT, p::GRASS, p::LEAF][(self.noise(u, k, salt) % 4) as usize];
            for j in 0..h {
                self.cell.set(x + k + if j == h - 1 { k.signum() } else { 0 }, y - j, c);
            }
        }
    }

    /// A cushion of moss in the unit box, only over what is already painted: solid in the middle,
    /// ragged at its edge, lit above and dark where it ends below.
    pub fn moss(&mut self, u0: i32, v0: i32, u1: i32, v1: i32, salt: u32, share: i32) {
        let (x0, y0, x1, y1) = self.bounds(u0, v0, u1, v1);
        let (cx, cy, rx, ry) = ((x0 + x1) / 2, (y0 + y1) / 2, ((x1 - x0) / 2).max(1), ((y1 - y0) / 2).max(1));
        let covered = |b: &Self, x: i32, y: i32| {
            let (nx, ny) = ((x - cx) * 100 / rx, (y - cy) * 100 / ry);
            let ragged = b.noise(x / 3, y / 3, salt) - 128 + (b.noise(x, y, salt + 1) - 128) / 3;
            nx * nx + ny * ny < share * 70 + ragged * 45
        };
        for y in y0..y1 {
            for x in x0..x1 {
                // Holes let what lies under show through.
                if self.cell.get(x, y) == CLEAR || !covered(self, x, y) || self.noise(x / 2, y / 2, salt + 3) > 205 {
                    continue;
                }
                let mut v = 540 - (y - cy) * 340 / ry - (x - cx) * 100 / rx + self.noise(x, y, salt + 2) - 128;
                if !covered(self, x, y + 1) {
                    v = 0;
                }
                self.shade(x, y, &GREEN[..3], v);
            }
        }
    }

}

/// How much darker the grain makes a pixel: streaks one column wide that run a few pixels.
pub(crate) fn grain(b: &Brush, x: i32, y: i32, salt: u32) -> i32 {
    if !b.fine() {
        return 0;
    }
    match b.noise(x, y, salt) {
        0..=34 => 260,
        35..=80 => 120,
        81..=100 => -110,
        _ => 0,
    }
}
