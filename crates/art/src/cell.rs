//! A palette-indexed cell, a pen that draws in size-independent units, and seeded dice.

use kernel::rng::draw;

/// The index that means "nothing here": the cell shows what lies under it.
pub const CLEAR: u8 = 255;

/// Which detail tier a native size falls in: 0 below 20 pixels, 1 below 28, 2 below 40, 3 below 56, else 4.
pub fn tier(size: i32) -> u8 {
    match size {
        i32::MIN..=19 => 0,
        20..=27 => 1,
        28..=39 => 2,
        40..=55 => 3,
        _ => 4,
    }
}

/// A rectangle of palette indexes; `CLEAR` pixels are see-through.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Cell {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Cell {
    /// A see-through cell.
    pub fn new(w: i32, h: i32) -> Cell {
        let (w, h) = (w.max(1), h.max(1));
        Cell { w, h, px: vec![CLEAR; (w * h) as usize] }
    }

    /// A cell filled with one colour.
    pub fn filled(w: i32, h: i32, c: u8) -> Cell {
        let mut cell = Cell::new(w, h);
        cell.px.fill(c);
        cell
    }

    /// Sets one pixel; outside the cell is ignored.
    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    /// Reads one pixel; outside the cell reads as `CLEAR`.
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize]
        } else {
            CLEAR
        }
    }

    /// Fills a rectangle of pixels, clipped to the cell.
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.px[(yy * self.w + xx) as usize] = c;
            }
        }
    }

    /// Copies the visible pixels of `other` with its top left corner at (x, y).
    pub fn blit(&mut self, other: &Cell, x: i32, y: i32) {
        for yy in 0..other.h {
            for xx in 0..other.w {
                let c = other.px[(yy * other.w + xx) as usize];
                if c != CLEAR {
                    self.set(x + xx, y + yy, c);
                }
            }
        }
    }

    /// The same cell turned left to right.
    pub fn mirrored(&self) -> Cell {
        let mut out = Cell::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.set(self.w - 1 - x, y, self.get(x, y));
            }
        }
        out
    }

    /// The same cell with rows and columns swapped.
    pub fn transposed(&self) -> Cell {
        let mut out = Cell::new(self.h, self.w);
        for y in 0..self.h {
            for x in 0..self.w {
                out.set(y, x, self.get(x, y));
            }
        }
        out
    }

    /// Puts a one-pixel line of `c` around everything visible, inside the cell.
    pub fn outline(&mut self, c: u8) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| src.get(x + dx, y + dy) != CLEAR);
                if src.get(x, y) == CLEAR && near {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// Changes pixels of colour `from` to `to` where `keep(x, y)` is true.
    pub fn recolor_if(&mut self, from: u8, to: u8, keep: impl Fn(i32, i32) -> bool) {
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y) == from && keep(x, y) {
                    self.set(x, y, to);
                }
            }
        }
    }

    /// How many pixels have colour `c`.
    pub fn count(&self, c: u8) -> usize {
        self.px.iter().filter(|&&p| p == c).count()
    }

    /// How many pixels are visible.
    pub fn visible(&self) -> usize {
        self.px.iter().filter(|&&p| p != CLEAR).count()
    }
}

/// A pen over a cell with a coordinate grid of `uw` by `uh` units, so a drawing is the
/// same shape at every size; shapes always keep at least one pixel.
pub struct Pen<'a> {
    pub cell: &'a mut Cell,
    uw: i32,
    uh: i32,
}

impl<'a> Pen<'a> {
    /// A pen over `cell` with a `uw` by `uh` unit grid.
    pub fn new(cell: &'a mut Cell, uw: i32, uh: i32) -> Pen<'a> {
        Pen { cell, uw, uh }
    }

    /// Pixel column where unit `u` starts.
    pub fn x(&self, u: i32) -> i32 {
        (u * self.cell.w).div_euclid(self.uw)
    }

    /// Pixel row where unit `u` starts.
    pub fn y(&self, u: i32) -> i32 {
        (u * self.cell.h).div_euclid(self.uh)
    }

    /// Width in pixels of `u` horizontal units.
    pub fn wpx(&self, u: i32) -> i32 {
        u * self.cell.w / self.uw
    }

    /// Fills the units from (x0, y0) up to but not including (x1, y1).
    pub fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        let (a, b) = (self.x(x0), self.y(y0));
        let (w, h) = ((self.x(x1) - a).max(1), (self.y(y1) - b).max(1));
        self.cell.rect(a, b, w, h, c);
    }

    /// Sets the pixel that holds the unit point (x, y).
    pub fn dot(&mut self, x: i32, y: i32, c: u8) {
        let (px, py) = (self.x(x), self.y(y));
        self.cell.set(px, py, c);
    }

    /// Fills an ellipse centred at (cx, cy) with radii (rx, ry), all in units.
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8) {
        self.ellipse_between(cx, cy, rx, ry, c, i32::MIN, i32::MAX);
    }

    /// Like `ellipse`, but paints only pixels whose centre lies between rows `ylo` and `yhi` (in units).
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse_between(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8, ylo: i32, yhi: i32) {
        let (w, h) = (self.cell.w as i64, self.cell.h as i64);
        let (uw, uh) = (self.uw as i64, self.uh as i64);
        let (rx, ry) = (rx.max(1) as i64, ry.max(1) as i64);
        let limit = (2 * w) * (2 * w) * (2 * h) * (2 * h) * rx * rx * ry * ry;
        for y in 0..self.cell.h {
            for x in 0..self.cell.w {
                let dx = (2 * x as i64 + 1) * uw - 2 * cx as i64 * w;
                let dy = (2 * y as i64 + 1) * uh - 2 * cy as i64 * h;
                if dy < 2 * (ylo as i64 - cy as i64) * h || dy > 2 * (yhi as i64 - cy as i64) * h {
                    continue;
                }
                let lhs = dx * dx * (2 * h) * (2 * h) * ry * ry + dy * dy * (2 * w) * (2 * w) * rx * rx;
                if lhs <= limit {
                    self.cell.set(x, y, c);
                }
            }
        }
        let (px, py) = (self.x(cx), self.y(cy));
        if self.cell.get(px, py) == CLEAR {
            self.cell.set(px, py, c);
        }
    }

    /// Draws a line from (x0, y0) to (x1, y1) with a pen `thick` units wide.
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, thick: i32, c: u8) {
        let t = self.wpx(thick).max(1);
        let (mut x, mut y) = (self.x(x0), self.y(y0));
        let (ex, ey) = (self.x(x1), self.y(y1));
        let (dx, dy) = ((ex - x).abs(), -(ey - y).abs());
        let (sx, sy) = (if x < ex { 1 } else { -1 }, if y < ey { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            self.cell.rect(x - t / 2, y - t / 2, t, t, c);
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

    /// Fills rows from `y0` to `y1` whose half width grows from `hw0` to `hw1` around column `cx`.
    pub fn trapezoid(&mut self, cx: i32, y0: i32, hw0: i32, y1: i32, hw1: i32, c: u8) {
        let (py0, py1) = (self.y(y0), self.y(y1).max(self.y(y0) + 1));
        for py in py0..py1 {
            let t = (py - py0) * 1000 / (py1 - py0).max(1);
            let hw = hw0 * 1000 + (hw1 - hw0) * t;
            let (l, r) = ((cx * 1000 - hw) * self.cell.w / (self.uw * 1000), ((cx * 1000 + hw) * self.cell.w).div_euclid(self.uw * 1000));
            self.cell.rect(l, py, (r - l).max(1), 1, c);
        }
    }
}

/// Seeded dice: every roll is a pure function of the seed, a salt and the roll number.
pub struct Dice {
    seed: u64,
    salt: u64,
    n: u64,
}

impl Dice {
    /// Dice for one drawing; `salt` keeps drawings of different kinds apart.
    pub fn new(seed: u64, salt: u64) -> Dice {
        Dice { seed, salt, n: 0 }
    }

    /// A number from 0 to `n - 1`.
    pub fn below(&mut self, n: u32) -> i32 {
        self.n += 1;
        let r = draw(self.seed, 90, self.salt, self.n, 0) >> 32;
        ((r * n.max(1) as u64) >> 32) as i32
    }

    /// True `num` times in `den`.
    pub fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num as i32
    }

    /// One of the given choices.
    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u32) as usize]
    }
}
