//! The steps of a layer: its size, its lens, what is read from keys and ids, and the way from colours to the picture.
use super::{Area, Layer, BODY, MOVING_PART, P0};
use crate::crew;
use crate::finish;
use crate::lens::{Camera, Lens};
use crate::math::round;
use crate::paint::Tones;
use crate::style::{Drawing, Style};
use crate::view::Sight;

/// So many points of a small step are worth a thread.
const FEW: usize = 30_000;

impl Layer {
    /// Sets the style and makes the buffers for `bw` by `bh` points of the screen. A point of the layer covers `point`
    /// by `point` of them, so that the picture has about `style.lines` lines. It is worked out from `q` by `q` finer
    /// ones, or, with a style made fine, as a picture `k` times as large that is made small afterwards. `rough`: a quick look.
    pub fn size(&mut self, bw: usize, bh: usize, style: &Style, rough: bool) {
        self.restyle(style);
        let least = if rough { 2.0 } else { 1.0 };
        let p = f64::max(least, if style.lines != 0.0 { round(bh as f64 / style.lines) } else { 1.0 });
        let (cols, rows) = ((bw as f64 / p).ceil() as usize, (bh as f64 / p).ceil() as usize);
        let fine = style.draw == Drawing::Fine && !self.live;
        let mut n = if rough { 1 } else { round(style.samples) as usize };
        while n > 1 && (cols * rows * n * n) as f64 > if fine { 2.6e6 } else { 4.2e6 } {
            n -= 1;
        }
        let (q, k, point) = (if fine { 1 } else { n }, if fine { n } else { 1 }, p as usize);
        self.first = [0; 2];
        self.shape(cols, rows, q, k, point);
    }
    pub(crate) fn restyle(&mut self, style: &Style) {
        if self.style != *style {
            self.style = style.clone();
            self.tones = Tones::default();
        }
    }
    /// Makes the buffers for `cols` by `rows` points, unless they are there.
    pub(super) fn shape(&mut self, cols: usize, rows: usize, q: usize, k: usize, point: usize) {
        if [cols, rows, q, k, point] == [self.cols, self.rows, self.q, self.k, self.point] {
            return;
        }
        [self.cols, self.rows, self.q, self.k, self.point] = [cols, rows, q, k, point];
        (self.gw, self.gh) = (cols * k, rows * k);
        (self.w, self.h) = (self.gw * q, self.gh * q);
        let (m, g, seen) = (self.w * self.h, self.gw * self.gh, cols * rows);
        self.key = vec![0.0; m];
        self.ids = vec![-1; m];
        (self.key0, self.ids0) = if self.live { (vec![0.0; m], vec![-1; m]) } else { (Vec::new(), Vec::new()) };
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
        self.known.clear();
        // both were made for the size before
        (self.finish, self.palette) = (None, None);
    }
    /// Forgets what the points show: their triangles belong to a world that is gone. The picture stays until the next.
    pub(crate) fn forget(&mut self) {
        for ids in [&mut self.ids, &mut self.ids0] {
            ids.fill(-1);
        }
        self.known.clear();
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
        let (gw, w, q, m, far, flat) = (self.gw, self.w, self.q, self.q >> 1, self.t.dist, self.t.flat);
        let (key, ids) = (&self.key, &self.ids);
        let threads = crew::worth(self.threads, (y1 + 1 - y0) * (x1 + 1 - x0), FEW);
        let some = crew::rows_of(threads, y1 + 1 - y0);
        let own = y0 * gw..(y1 + 1) * gw;
        let jobs = self.z[own.clone()].chunks_mut(some * gw).zip(self.part[own].chunks_mut(some * gw)).enumerate();
        crew::each(threads, jobs.collect(), || (), |_, (n, (z, part)): (usize, (&mut [f32], &mut [i32]))| {
            for (row, (z, part)) in z.chunks_mut(gw).zip(part.chunks_mut(gw)).enumerate() {
                let from = ((y0 + n * some + row) * q + m) * w + m;
                for (x, (z, part)) in z.iter_mut().zip(part).enumerate().take(x1 + 1).skip(x0) {
                    let j = from + x * q;
                    let id = ids[j];
                    (*z, *part) = if id < 0 {
                        (1e9, -1)
                    } else {
                        let part = match &sight.movers {
                            Some(movers) if id >= P0 => i32::from(movers.tp[(id - P0) as usize]) + MOVING_PART,
                            _ => i32::from(sight.world.tp[id as usize]),
                        };
                        (distance(flat, far, key[j]), part)
                    };
                }
            }
        });
    }
    /// The distances of the still layer once more, from keys and ids that hold the things that can be used too: they are
    /// no part of this picture, but their corners darken the floor round them. Writes `zn`.
    pub fn outline_used(&mut self, key: &[f32], ids: &[i32]) {
        let (gw, w, q, m, far, flat) = (self.gw, self.w, self.q, self.q >> 1, self.t.dist, self.t.flat);
        let threads = crew::worth(self.threads, gw * self.gh, FEW);
        let some = crew::rows_of(threads, self.gh);
        crew::each(threads, self.zn.chunks_mut((some * gw).max(1)).enumerate().collect(), || (), |_, (n, zn): (usize, &mut [f32])| {
            for (row, zn) in zn.chunks_mut(gw).enumerate() {
                let from = ((n * some + row) * q + m) * w + m;
                for (x, zn) in zn.iter_mut().enumerate() {
                    let j = from + x * q;
                    *zn = if ids[j] < 0 { 1e9 } else { distance(flat, far, key[j]) };
                }
            }
        });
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
        let (f, gw, cols, raw) = (1.0 / (k * k) as f64, self.gw, self.cols, self.raw.as_chunks::<4>().0);
        let threads = crew::worth(self.threads, (y1 + 1 - y0) * k * gw, FEW);
        let some = crew::rows_of(threads, y1 + 1 - y0);
        let rows = &mut self.col.as_chunks_mut::<4>().0[y0 * cols..(y1 + 1) * cols];
        crew::each(threads, rows.chunks_mut(some * cols).enumerate().collect(), || (), |_, (n, col): (usize, &mut [[f32; 4]])| {
            for (row, col) in col.chunks_mut(cols).enumerate() {
                let y = y0 + n * some + row;
                for (x, col) in col.iter_mut().enumerate() {
                    let mut sum = [0.0_f64; 3];
                    for v in 0..k {
                        let i = (y * k + v) * gw + x * k;
                        for p in &raw[i..i + k] {
                            for (s, c) in sum.iter_mut().zip(p) {
                                *s += f64::from(*c);
                            }
                        }
                    }
                    *col = [(sum[0] * f) as f32, (sum[1] * f) as f32, (sum[2] * f) as f32, 255.0];
                }
            }
        });
    }
    /// The whole layer from `colours()` through the finish and the palette to `base`, and `base` to `out`.
    pub fn develop(&mut self) {
        let raw = if self.k > 1 { &self.col } else { &self.raw };
        finish::develop_on(self.threads, self.finish.as_ref(), self.palette.as_ref(), raw, self.cols, &mut self.base);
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
