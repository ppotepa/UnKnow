//! A brush that paints a cell in units of a 64th of a tile, so that a building is the same shape at
//! every tile size and shows single pixels at 64.

use crate::cell::{Cell, CLEAR};
use crate::ground::noise;

pub(super) struct Brush<'a> {
    pub cell: &'a mut Cell,
    /// Pixels in a tile.
    pub s: i32,
    pub seed: u64,
}

impl Brush<'_> {
    pub fn px(&self, u: i32) -> i32 {
        (u * self.s).div_euclid(64)
    }

    /// The width of the cell in units.
    pub fn width(&self) -> i32 {
        self.cell.w * 64 / self.s
    }

    /// Fills a rectangle of units, at least one pixel each way.
    pub fn block(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let (a, b) = (self.px(x), self.px(y));
        self.cell.rect(a, b, (self.px(x + w) - a).max(1), (self.px(y + h) - b).max(1), c);
    }

    pub fn dot(&mut self, x: i32, y: i32, c: u8) {
        let (a, b) = (self.px(x), self.px(y));
        self.cell.set(a, b, c);
    }

    pub fn get(&self, x: i32, y: i32) -> u8 {
        self.cell.get(self.px(x), self.px(y))
    }

    /// Paints every pixel of a rectangle of units with what `f` gives for its place in units.
    pub fn shade(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl Fn(i32, i32, u8) -> u8) {
        for py in self.px(y).max(0)..self.px(y + h).min(self.cell.h) {
            for px in self.px(x).max(0)..self.px(x + w).min(self.cell.w) {
                let now = self.cell.get(px, py);
                let c = f(px * 64 / self.s, py * 64 / self.s, now);
                if c != CLEAR {
                    self.cell.set(px, py, c);
                }
            }
        }
    }

    /// A number from the seed for a thing at (x, y).
    pub fn roll(&self, salt: u64, x: i32, y: i32) -> i32 {
        (noise::hash(self.seed, salt, x, y) >> 8) as i32 & 0x7FFF
    }

    /// Smooth noise 0 to 255.
    pub fn noise(&self, salt: u64, x: i32, y: i32, cell: i32) -> i32 {
        noise::value(self.seed, salt, x, y, cell)
    }
}

/// Whether the point is on the odd squares of the checker.
pub(super) fn odd(x: i32, y: i32) -> bool {
    (x + y) & 1 == 0
}
