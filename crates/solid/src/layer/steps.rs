//! The steps of a layer: its size, its lens, what is read from keys and ids, and the way from colours to the picture.
use super::{byte, Area, Layer, BODY, MOVING_PART, P0, SKIN};
use crate::lens::{Camera, Lens};
use crate::math::{round, V3};
use crate::paint::Tones;
use crate::style::Style;
use crate::view::Sight;

impl Layer {
    /// Sets the style and makes the buffers for `bw` by `bh` points of the screen. A point of the layer covers `point`
    /// by `point` of them, so that the picture has about `style.lines` lines. It is worked out from `q` by `q` finer
    /// ones, or, made `fine`, as a picture `k` times as large that is made small afterwards. `rough`: a quick look.
    pub fn size(&mut self, bw: usize, bh: usize, style: &Style, fine: bool, rough: bool) {
        if self.style != *style {
            self.style = style.clone();
            self.tones = Tones::default();
        }
        let least = if rough { 2.0 } else { 1.0 };
        let p = f64::max(least, if style.lines != 0.0 { round(bh as f64 / style.lines) } else { 1.0 });
        let (cols, rows) = ((bw as f64 / p).ceil() as usize, (bh as f64 / p).ceil() as usize);
        let fine = fine && !self.live;
        let mut n = if rough { 1 } else { round(style.samples) as usize };
        while n > 1 && (cols * rows * n * n) as f64 > if fine { 2.6e6 } else { 4.2e6 } {
            n -= 1;
        }
        let (q, k, point) = (if fine { 1 } else { n }, if fine { n } else { 1 }, p as usize);
        if [cols, rows, q, k, point] == [self.cols, self.rows, self.q, self.k, self.point] {
            return;
        }
        [self.cols, self.rows, self.q, self.k, self.point] = [cols, rows, q, k, point];
        (self.gw, self.gh) = (cols * k, rows * k);
        (self.w, self.h) = (self.gw * q, self.gh * q);
        let (m, g, seen) = (self.w * self.h, self.gw * self.gh, cols * rows);
        self.key = vec![0.0; m];
        self.ids = vec![0; m];
        (self.key0, self.ids0) = if self.live { (vec![0.0; m], vec![0; m]) } else { (Vec::new(), Vec::new()) };
        self.z = vec![0.0; g];
        self.zn = if self.live { Vec::new() } else { vec![0.0; g] };
        self.part = vec![0; g];
        self.raw = vec![0.0; g * 4];
        self.col = if k > 1 { vec![0.0; seen * 4] } else { Vec::new() };
        self.base = vec![0; seen * 4];
        self.out = vec![0; seen * 4];
        self.mask = vec![0; seen];
        self.boxes.clear();
        self.touched.clear();
        self.bodies.clear();
        self.leaves = None;
    }
    /// The lens of a camera for the finer points of this layer.
    pub fn look(&mut self, camera: &Camera, bw: usize, bh: usize) {
        self.t = Lens::of(camera, bw as f64, bh as f64, (self.k * self.q) as f64 / self.point as f64);
        if self.live && self.style.wobble != 0.0 {
            self.t.jump = self.style.wobble;
            self.t.grid = self.q as f64;
        }
    }
    /// Distance and part of each point of `area`, at its middle: what corners and lines are found from. Writes `z` and
    /// `part`.
    pub fn outline(&mut self, sight: &Sight, [x0, y0, x1, y1]: Area) {
        let (q, m, far) = (self.q, self.q >> 1, self.t.dist);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (i, j) = (y * self.gw + x, (y * q + m) * self.w + x * q + m);
                let id = self.ids[j];
                (self.z[i], self.part[i]) = if id < 0 {
                    (1e9, -1)
                } else {
                    let part = match &sight.movers {
                        Some(movers) if id >= P0 => i32::from(movers.tp[(id - P0) as usize]) + MOVING_PART,
                        _ => i32::from(sight.world.tp[id as usize]),
                    };
                    (distance(self.t.flat, far, self.key[j]), part)
                };
            }
        }
    }
    /// The distances of the still layer once more, from keys and ids that hold the things that can be used too: they are
    /// no part of this picture, but their corners darken the floor round them. Writes `zn`.
    pub fn outline_used(&mut self, key: &[f32], ids: &[i32]) {
        let (q, m) = (self.q, self.q >> 1);
        for y in 0..self.gh {
            for x in 0..self.gw {
                let j = (y * q + m) * self.w + x * q + m;
                self.zn[y * self.gw + x] = if ids[j] < 0 { 1e9 } else { distance(self.t.flat, self.t.dist, key[j]) };
            }
        }
    }
    /// Marks the points of bodies and three round them: the bit `BODY` of `mask`.
    pub fn mark_bodies(&mut self, [x0, y0, x1, y1]: Area) {
        let (w, part, mask) = (self.cols, &self.part, &mut self.mask);
        let is = |i: usize| part[i] >= MOVING_PART;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = y * w + x;
                if !is(i) {
                    continue;
                }
                if x > x0 && x < x1 && y > y0 && y < y1 && is(i - 1) && is(i + 1) && is(i - w) && is(i + w) {
                    mask[i] |= BODY;
                    continue;
                }
                for b in y0.max(y.saturating_sub(3))..=y1.min(y + 3) {
                    for a in x0.max(x.saturating_sub(3))..=x1.min(x + 3) {
                        mask[b * w + a] |= BODY;
                    }
                }
            }
        }
    }
    /// From the picture made `k` times larger to the one that is seen, rows `y0..=y1` of it. Nothing to do while `k` is 1.
    pub fn shrink(&mut self, y0: usize, y1: usize) {
        let k = self.k;
        if k == 1 {
            return;
        }
        let f = 1.0 / (k * k) as f64;
        for y in y0..=y1 {
            for x in 0..self.cols {
                let mut sum = [0.0_f64; 3];
                for v in 0..k {
                    let i = ((y * k + v) * self.gw + x * k) * 4;
                    for p in self.raw[i..i + k * 4].as_chunks::<4>().0 {
                        for (s, c) in sum.iter_mut().zip(p) {
                            *s += f64::from(*c);
                        }
                    }
                }
                let o = (y * self.cols + x) * 4;
                self.col[o..o + 4].copy_from_slice(&[(sum[0] * f) as f32, (sum[1] * f) as f32, (sum[2] * f) as f32, 255.0]);
            }
        }
    }
    /// The whole layer from `colours()` through the finish and the palette to `base`, and `base` to `out`.
    pub fn develop(&mut self) {
        for y in 0..self.rows {
            for x in 0..self.cols {
                let o = (y * self.cols + x) * 4;
                let col = &self.colours()[o..o + 4];
                let a = col[3];
                if a == 0.0 {
                    self.base[o + 3] = 0;
                    continue;
                }
                let mut c: V3 = [col[0], col[1], col[2]].map(f64::from);
                self.show(&mut c, x, y, a == SKIN);
                self.base[o..o + 3].copy_from_slice(&c.map(byte));
                self.base[o + 3] = if a == SKIN { 255 } else { byte(f64::from(a)) };
            }
        }
        self.out.copy_from_slice(&self.base);
    }
    /// A box of finer points, `[x0, y0, x1, y1]`, as a box of points of the layer, wider by `pad`.
    pub fn area(&self, [x0, y0, x1, y1]: [i64; 4], pad: i64) -> Area {
        let q = self.q as i64;
        let (right, down) = (self.cols as i64 - 1, self.rows as i64 - 1);
        let up = |a: i64| a.div_euclid(q) + i64::from(a.rem_euclid(q) > 0);
        [(x0.div_euclid(q) - pad).max(0).min(right), (y0.div_euclid(q) - pad).max(0).min(down), (up(x1) + pad).max(0).min(right), (up(y1) + pad).max(0).min(down)].map(|a| a as usize)
    }
}

/// How far from the eye a kept key lies, as it is kept.
fn distance(flat: bool, dist: f64, key: f32) -> f32 {
    (if flat { dist - f64::from(key) } else { 1.0 / f64::from(key) }) as f32
}
