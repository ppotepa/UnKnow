//! Filling triangles: a world through a lens into a map of keys and of ids (`fill` of `spikes/world-2d5/draw.js`).
//!
//! A key is larger where a thing is nearer. The places of corners on the picture are kept in 32 bits before the
//! triangles are filled, as the mock-up keeps them; that decides which point a slanted edge still covers.
//!
//! Where two triangles lie at one depth the first keeps the point, so the order of triangles counts. A fill on several
//! threads gives each some rows of the picture, and every thread goes through all triangles in their order.
use crate::crew;
use crate::lens::Lens;
use crate::math::{mix, V3};
use crate::whole::ceil;
use crate::world::{Lump, World};
use place::{rows_between, Drawn};

mod place;

pub use place::Scratch;

/// Only what lies within `r` metres of `p` is drawn: for the map of a lamp.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub p: V3,
    pub r: f64,
}

/// The box of points a fill touched: nothing was touched while `x1 < x0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touched {
    pub x0: i64,
    pub x1: i64,
    pub y0: i64,
    pub y1: i64,
}
impl Touched {
    pub fn any(&self) -> bool {
        self.x1 >= 0
    }
    fn none(w: usize, h: usize) -> Touched {
        Touched { x0: w as i64, x1: -1, y0: h as i64, y1: -1 }
    }
    /// The box round both.
    fn with(self, o: Touched) -> Touched {
        Touched { x0: self.x0.min(o.x0), x1: self.x1.max(o.x1), y0: self.y0.min(o.y0), y1: self.y1.max(o.y1) }
    }
}

/// What one fill draws: these lumps of a world through a lens into a picture `w` by `h`.
pub struct Fill<'a> {
    pub world: &'a World,
    pub lumps: &'a [Lump],
    pub lens: &'a Lens,
    pub w: usize,
    pub h: usize,
    /// Added to the number of a triangle to make its id.
    pub mark: i32,
    /// (part, material) -> leave this triangle out.
    pub skip: Option<&'a dyn Fn(usize, usize) -> bool>,
    pub near: Option<Near>,
    /// Which lumps are drawn at all.
    pub only: Option<&'a dyn Fn(&Lump) -> bool>,
}

/// The rows `y0..` of a picture that one thread fills.
struct Rows<'a> {
    w: usize,
    y0: i64,
    key: &'a mut [f32],
    ids: Option<&'a mut [i32]>,
}
impl Rows<'_> {
    /// Fills a triangle where it covers one of the rows `y0..=y1`.
    fn tri(&mut self, [a, b, d]: [V3; 3], id: i32, (y0, y1): (i64, i64), touched: &mut Touched) {
        let ([ax, ay, ak], [bx, by, bk], [dx, dy, dk]) = (a, b, d);
        let area = (bx - ax) * (dy - ay) - (by - ay) * (dx - ax);
        if area < 1e-6 && area > -1e-6 {
            return;
        }
        let (y0, y1) = (y0.max(self.y0), y1.min(self.y0 + (self.key.len() / self.w) as i64 - 1));
        if y0 > y1 {
            return;
        }
        let gx = ((bk - ak) * (dy - ay) - (dk - ak) * (by - ay)) / area;
        let gy = ((dk - ak) * (bx - ax) - (bk - ak) * (dx - ax)) / area;
        let top = ak.max(bk).max(dk);
        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            let (mut l, mut r) = (1e9_f64, -1e9_f64);
            let mut cross = |x: f64| {
                if x < l {
                    l = x;
                }
                if x > r {
                    r = x;
                }
            };
            if (ay <= py) != (by <= py) {
                cross(ax + (py - ay) / (by - ay) * (bx - ax));
            }
            if (by <= py) != (dy <= py) {
                cross(bx + (py - by) / (dy - by) * (dx - bx));
            }
            if (dy <= py) != (ay <= py) {
                cross(dx + (py - dy) / (ay - dy) * (ax - dx));
            }
            let (x0, x1) = (ceil(l - 0.5).max(0), (ceil(r - 0.5) - 1).min(self.w as i64 - 1));
            if x0 > x1 {
                continue;
            }
            *touched = touched.with(Touched { x0, x1, y0: y, y1: y });
            let mut k = ak + gx * (x0 as f64 + 0.5 - ax) + gy * (py - ay);
            let row = (y - self.y0) as usize * self.w;
            let row = row + x0 as usize..row + x1 as usize + 1;
            let keys = &mut self.key[row.clone()];
            if let Some(ids) = self.ids.as_deref_mut() {
                for (key, of) in keys.iter_mut().zip(&mut ids[row]) {
                    let q = if k > top { top } else { k };
                    if q > f64::from(*key) {
                        (*key, *of) = (q as f32, id);
                    }
                    k += gx;
                }
            } else {
                for key in keys {
                    let q = if k > top { top } else { k };
                    if q > f64::from(*key) {
                        *key = q as f32;
                    }
                    k += gx;
                }
            }
        }
    }
}

/// What the threads of one fill read.
struct Seen<'a> {
    world: &'a World,
    lens: &'a Lens,
    h: usize,
    mark: i32,
    at: &'a Scratch,
}
impl Seen<'_> {
    /// Fills some rows with all triangles; the box each lump touched there goes into `touched`.
    fn fill(&self, rows: &mut Rows, touched: &mut [Touched]) {
        for part in &self.at.parts {
            let mut from = 0;
            for &(lump, to) in &part.lumps {
                for d in &part.tris[from..to as usize] {
                    self.one(d, rows, &mut touched[lump as usize]);
                }
                from = to as usize;
            }
        }
    }
    fn one(&self, d: &Drawn, rows: &mut Rows, touched: &mut Touched) {
        let (y0, y1) = (i64::from(d.y0), i64::from(d.y1));
        if y0 >= rows.y0 + (rows.key.len() / rows.w) as i64 || y1 < rows.y0 {
            return;
        }
        let id = self.mark + d.t as i32;
        if d.cut {
            let t = d.t as usize * 3;
            self.cut([0, 1, 2].map(|n| self.world.i[t + n] as usize), rows, id, touched);
        } else {
            rows.tri(d.at.map(|c| c.map(f64::from)), id, (y0, y1), touched);
        }
    }
    /// A triangle with a corner behind the eye: only what lies before it is drawn.
    fn cut(&self, corners: [usize; 3], rows: &mut Rows, id: i32, touched: &mut Touched) {
        let (v, t) = (&self.world.v, self.lens);
        let seen = corners.map(|n| {
            let o = n * 8;
            let q = t.view([f64::from(v[o]), f64::from(v[o + 1]), f64::from(v[o + 2])]);
            [q[0], q[1], t.dist - q[2]]
        });
        // two corners before the eye leave a shape of four, one leaves three
        let (mut cut, mut many) = ([[0.0; 3]; 6], 0);
        let mut put = |p: V3| {
            let k = t.s * t.dist / p[2];
            cut[many] = [t.cx + p[0] * k, t.cy - p[1] * k, 1.0 / p[2]];
            many += 1;
        };
        for n in 0..3 {
            let (p, q) = (seen[n], seen[(n + 1) % 3]);
            if p[2] >= t.near {
                put(p);
            }
            if (p[2] >= t.near) != (q[2] >= t.near) {
                let u = (t.near - p[2]) / (q[2] - p[2]);
                put([mix(p[0], q[0], u), mix(p[1], q[1], u), t.near]);
            }
        }
        for n in 2..many {
            let shape = [cut[0], cut[n - 1], cut[n]];
            rows.tri(shape, id, rows_between(shape[0][1], shape[1][1], shape[2][1], self.h), touched);
        }
    }
}

impl Fill<'_> {
    /// The rows of the picture, `from..to`, outside which `placed` draws nothing.
    pub(crate) fn rows(&self, scratch: &Scratch) -> std::ops::Range<usize> {
        let (from, to) = scratch.parts.iter().flat_map(|p| &p.tris).fold((self.h, 0), |(a, b), d| (a.min(d.y0 as usize), b.max(d.y1 as usize + 1)));
        from.min(to)..to
    }
    /// The box that each lump can touch at the most, after `place`, with its number among `lumps`.
    pub(crate) fn boxes(&self, scratch: &Scratch) -> Vec<(usize, Touched)> {
        let mut out: Vec<(usize, Touched)> = scratch.lumps.iter().map(|&l| (l, Touched::none(self.w, self.h))).collect();
        let (right, down) = (self.w as i64 - 1, self.h as i64 - 1);
        for part in &scratch.parts {
            let mut from = 0;
            for &(lump, to) in &part.lumps {
                let all = &mut out[lump as usize].1;
                for d in &part.tris[from..to as usize] {
                    let [a, b, c] = d.at.map(|p| f64::from(p[0]));
                    let (x0, x1) = if d.cut { (0, right) } else { ((a.min(b).min(c).floor() as i64).max(0), (a.max(b).max(c).ceil() as i64).min(right)) };
                    if x0 <= x1 {
                        *all = all.with(Touched { x0, x1, y0: i64::from(d.y0), y1: i64::from(d.y1).min(down) });
                    }
                }
                from = to as usize;
            }
        }
        out
    }
    /// Draws into `key` and, when given, `ids`; tells the box it touched.
    pub fn run(&self, scratch: &mut Scratch, key: &mut [f32], ids: Option<&mut [i32]>) -> Touched {
        self.run_on(1, scratch, false, key, ids).into_iter().fold(Touched::none(self.w, self.h), |all, (_, t)| all.with(t))
    }
    /// The same on at most `threads` threads; tells for each lump that was drawn its number among `lumps` and the box it
    /// touched. `fresh`: `key` and `ids` are emptied first.
    pub(crate) fn run_on(&self, threads: usize, scratch: &mut Scratch, fresh: bool, key: &mut [f32], ids: Option<&mut [i32]>) -> Vec<(usize, Touched)> {
        self.place(threads, scratch, ids.is_some());
        self.placed(threads, scratch, fresh, key, ids)
    }
    /// `run_on` with what `place` has found.
    pub(crate) fn placed(&self, threads: usize, scratch: &Scratch, fresh: bool, key: &mut [f32], ids: Option<&mut [i32]>) -> Vec<(usize, Touched)> {
        let work = scratch.work() + if fresh { self.w * self.h / 8 } else { 0 };
        let (w, h, none) = (self.w, self.h, Touched::none(self.w, self.h));
        let seen = Seen { world: self.world, lens: self.lens, h, mark: self.mark, at: scratch };
        let mut out: Vec<(usize, Touched)> = scratch.lumps.iter().map(|&l| (l, none)).collect();
        if w * h == 0 || out.is_empty() && !fresh {
            return out;
        }
        let rows = crew::rows_of(crew::worth(threads, work, 40_000), h);
        let bands = h.div_ceil(rows);
        let mut touched = vec![none; out.len() * bands];
        let mut ids = ids.map(|ids| ids[..w * h].chunks_mut(rows * w));
        // a picture of nothing still has its rows to empty
        let mut boxes = touched.chunks_mut(out.len().max(1));
        let jobs = key[..w * h].chunks_mut(rows * w).enumerate().map(|(n, key)| {
            let part = Rows { w, y0: (n * rows) as i64, key, ids: ids.as_mut().and_then(Iterator::next) };
            (part, boxes.next().unwrap_or_default())
        });
        crew::each(threads, jobs.collect(), || (), |_, (mut rows, touched)| {
            if fresh {
                rows.key.fill(-1e9);
                if let Some(ids) = rows.ids.as_deref_mut() {
                    ids.fill(-1);
                }
            }
            seen.fill(&mut rows, touched);
        });
        for (n, t) in touched.into_iter().enumerate() {
            let all = &mut out[n % scratch.lumps.len()].1;
            *all = all.with(t);
        }
        out
    }
    /// Whether a triangle covers any point.
    #[cfg(test)]
    fn covers(&self, d: &Drawn, key: &mut [f32], ids: &mut [i32]) -> bool {
        let mut touched = Touched::none(self.w, self.h);
        let seen = Seen { world: self.world, lens: self.lens, h: self.h, mark: 0, at: &Scratch::default() };
        seen.one(d, &mut Rows { w: self.w, y0: 0, key, ids: Some(ids) }, &mut touched);
        touched.any()
    }
}
