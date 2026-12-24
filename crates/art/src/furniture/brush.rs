//! The pen of the furniture: coordinates in 64 units to the tile (`y` from the tile's top, negative above it),
//! colours chosen pixel by pixel so that grain and dither are one pixel fine at every size.

use crate::cell::Cell;
use present::palette as p;

pub(super) struct Brush<'a> {
    cell: &'a mut Cell,
    pub t: i32,
    above: i32,
    pub seed: u64,
    /// The units of the tile's left edge in the room, for grain that runs across tiles.
    pub gx: i32,
}

/// A number that looks random from a seed and two coordinates.
pub(super) fn hash(seed: u64, a: i32, b: i32) -> u32 {
    let mut h = seed ^ (a as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 16) as u32
}

/// Whether an ordered 2 by 2 pattern takes a pixel at `level` quarters (0 none, 4 all).
pub(super) fn dot(x: i32, y: i32, level: i32) -> bool {
    [[0, 2], [3, 1]][(y & 1) as usize][(x & 1) as usize] < level
}

impl<'a> Brush<'a> {
    pub fn new(cell: &'a mut Cell, t: i32, above: i32, seed: u64, gx: i32) -> Brush<'a> {
        Brush { cell, t, above, seed, gx }
    }

    /// The pixel where unit `u` starts.
    pub fn px(&self, u: i32) -> i32 {
        (u * self.t).div_euclid(64)
    }

    /// One pixel, in tile pixels.
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        self.cell.set(x, y + self.above, c);
    }

    /// Every pixel of the units from (x0, y0) to (x1, y1), coloured by `f(x, y)` of tile pixels. At least one
    /// pixel is painted each way.
    pub fn paint(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, f: impl Fn(i32, i32) -> u8) {
        let (a, b) = (self.px(x0), self.px(y0));
        for y in b..self.px(y1).max(b + 1) {
            for x in a..self.px(x1).max(a + 1) {
                self.put(x, y, f(x, y));
            }
        }
    }

    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        self.paint(x0, y0, x1, y1, |_, _| c);
    }

    /// `a` with `b` taking `level` quarters of the pixels.
    pub fn mix(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, a: u8, b: u8, level: i32) {
        self.paint(x0, y0, x1, y1, |x, y| if dot(x, y, level) { b } else { a });
    }

    /// A one pixel line along the units row `y0` from `x0` to `x1`.
    pub fn hline(&mut self, x0: i32, x1: i32, y: i32, c: u8) {
        let y = self.px(y);
        for x in self.px(x0)..self.px(x1) {
            self.put(x, y, c);
        }
    }

    /// A one pixel line down the units column `x0`.
    pub fn vline(&mut self, x: i32, y0: i32, y1: i32, c: u8) {
        let x = self.px(x);
        for y in self.px(y0)..self.px(y1) {
            self.put(x, y, c);
        }
    }

    /// The pixel at a unit point.
    pub fn spot(&mut self, x: i32, y: i32, c: u8) {
        let (x, y) = (self.px(x), self.px(y));
        self.put(x, y, c);
    }

    /// An ellipse of centre (cx, cy) and radii (rx, ry) in units, coloured by `f(x, y, dx, dy)` with `dx` and
    /// `dy` the place in it from -64 to 64.
    pub fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, f: impl Fn(i32, i32, i32, i32) -> u8) {
        let (rx, ry) = (rx.max(1), ry.max(1));
        for y in self.px(cy - ry)..self.px(cy + ry).max(self.px(cy - ry) + 1) {
            for x in self.px(cx - rx)..self.px(cx + rx).max(self.px(cx - rx) + 1) {
                let dx = ((2 * x + 1) * 32 - cx * self.t) * 64 / (rx * self.t);
                let dy = ((2 * y + 1) * 32 - cy * self.t) * 64 / (ry * self.t);
                if dx * dx + dy * dy <= 64 * 64 {
                    self.put(x, y, f(x, y, dx, dy));
                }
            }
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8) {
        self.oval(cx, cy, rx, ry, |_, _, _, _| c);
    }

    /// A surface of wood seen from above: planks along `x`, `plank` units wide each, with streaks of grain that
    /// run on from tile to tile, a lit top edge and a dark joint between planks.
    pub fn top(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, plank: i32) {
        let (seed, gx, t) = (self.seed >> 24, self.gx, self.t);
        let h = (plank * t / 64).max(2);
        let start = self.px(y0);
        self.paint(x0, y0, x1, y1, |x, y| {
            let row = (y - start).div_euclid(h);
            let u = gx * t / 64 + x;
            let tone = hash(seed, row, 3) % 3;
            let streak = hash(seed, (u + (hash(seed, y, 5) % 23) as i32).div_euclid(9), y);
            if (y - start) % h == h - 1 {
                p::WOOD + 1
            } else if (y - start) % h == 0 && dot(x, y, 3) {
                p::FIELD
            } else if streak % 9 == 0 {
                p::WOOD + 2
            } else if streak % 23 == 0 {
                p::WOOD + 1
            } else if tone == 0 && dot(x, y, 2) {
                p::WOOD + 2
            } else {
                p::FENCE
            }
        });
    }

    /// A front of upright boards `board` units wide: a lit left edge, a dark gap on the right, grain down.
    pub fn boards(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, board: i32, dark: bool) {
        let (seed, gx, t) = (self.seed >> 24, self.gx, self.t);
        let w = (board * t / 64).max(3);
        self.paint(x0, y0, x1, y1, |x, y| {
            let u = gx * t / 64 + x;
            let (k, at) = (u.div_euclid(w), u.rem_euclid(w));
            let base = if dark { p::TRUNK } else { p::WOOD + 1 };
            let streak = hash(seed, k * 31 + at, y.div_euclid(5 + (hash(seed, k, 1) % 5) as i32));
            if at == w - 1 {
                p::WOOD
            } else if at == 0 {
                if dark { p::WOOD + 1 } else { p::WOOD + 2 }
            } else if streak % 7 == 0 {
                p::WOOD
            } else if hash(seed, k, 2) % 2 == 0 && dot(x, y, 1) {
                p::WOOD + 2
            } else {
                base
            }
        });
    }

    /// A round or square post of wood seen from the front, lit on the left.
    pub fn post(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (a, w) = (self.px(x0), (self.px(x1) - self.px(x0)).max(2));
        self.paint(x0, y0, x1, y1, |x, y| {
            let at = x - a;
            if at == 0 {
                p::WOOD + 2
            } else if at >= w - 1 {
                p::WOOD
            } else if at * 2 < w || (at * 3 < w * 2 && dot(x, y, 2)) {
                p::WOOD + 1
            } else {
                p::TRUNK
            }
        });
    }

    /// The soft dark patch where a thing meets the floor: checker pixels only, so the floor shows through.
    pub fn ground(&mut self, x0: i32, x1: i32, y0: i32, y1: i32) {
        let (a, b) = (self.px(x0), self.px(x1));
        for y in self.px(y0)..self.px(y1) {
            for x in a..b {
                let end = x < a + 2 || x >= b - 2;
                if dot(x, y, if end { 1 } else { 2 }) && self.cell.get(x, y + self.above) == crate::CLEAR {
                    self.put(x, y, p::WOOD);
                }
            }
        }
    }
}
