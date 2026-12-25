//! A view as a pane before a wide picture: the still picture is drawn elsewhere, part by part (`Cutting`), and here only
//! what moves is drawn over it. The pane is as large as the screen. It is moved by whole points, keeps what stays before
//! it and takes the rest from the cuttings, which also say how near what stands still is where somebody walks.
use super::{Cutting, Point, Sight, Styles, View};
use crate::crew;
use crate::finish::{Finish, Frame};
use crate::layer::{Area, Layer, Window};
use crate::math::mix;
use crate::paint::{self, plain};
use crate::palette::Palette;
use crate::style::Style;
use std::sync::Arc;

/// A part of the wide picture by its first point.
pub(super) struct Laid {
    pub at: [i64; 2],
    pub cut: Arc<Cutting>,
    /// The picture without the leaves, opaque where leaves hide something.
    pub bare: Option<Arc<Vec<[u8; 4]>>>,
}
/// What a pane knows of the wide picture.
pub(super) struct Pane {
    /// The window of the live layer.
    window: Window,
    /// The size of the whole picture, for the finish.
    full: [usize; 2],
    /// How much the darks and the border of the live layer weigh.
    weight: f64,
    pub laid: Vec<Laid>,
}

/// The points of a pane `most` long that a cutting `long` points long covers from its place on: in the pane's points.
fn span(at: i64, first: i64, long: usize, [from, to]: [usize; 2]) -> std::ops::Range<usize> {
    let off = at - first;
    let (a, b) = (off.max(from as i64), (off + long as i64).min(to as i64 + 1));
    a as usize..b.max(a) as usize
}
/// Whether the cuttings, none lying over another, leave no point of an area of the pane without one.
fn covered(laid: &[Laid], first: [i64; 2], [x0, y0, x1, y1]: Area) -> bool {
    let over = |a: &Laid, b: &Laid| (0..2).all(|n| a.at[n] < b.at[n] + [b.cut.cols, b.cut.rows][n] as i64 && b.at[n] < a.at[n] + [a.cut.cols, a.cut.rows][n] as i64);
    let mut points = 0;
    for (n, l) in laid.iter().enumerate() {
        let some = span(l.at[0], first[0], l.cut.cols, [x0, x1]).len() * span(l.at[1], first[1], l.cut.rows, [y0, y1]).len();
        if some > 0 && laid[..n].iter().any(|other| over(l, other)) {
            return false;
        }
        points += some;
    }
    points == (x1 + 1 - x0) * (y1 + 1 - y0)
}
/// The fewest points of a pane to a thread when its buffers are moved.
const MOVED: usize = 100_000;

/// Adds to `out` the places of the leaves in the columns `x0..end` of row `y`; two points round the border of a pane
/// hold none.
fn leaves_in(l: &Layer, y: usize, x0: usize, end: usize, out: &mut Vec<u32>) {
    if y >= 2 && y < l.rows.saturating_sub(2) {
        let xs = x0.max(2)..end.min(l.cols.saturating_sub(2));
        out.extend(xs.map(|x| y * l.cols + x).filter(|&i| l.leafy[i] != 0).map(|i| i as u32));
    }
}
/// Finds the leaves of one area anew in a list of those of a whole pane, which stays in order.
fn leaves_again(l: &Layer, [x0, y0, x1, y1]: Area, leaves: &mut Vec<u32>) {
    let at = |y: usize| leaves.partition_point(|&i| (i as usize) < y * l.cols);
    let (a, b) = (at(y0), at(y1 + 1));
    let mut new = Vec::with_capacity(b - a);
    let mut old = leaves[a..b].iter().copied().peekable();
    for y in y0..=y1 {
        let [left, right, end] = [x0, x1 + 1, l.cols].map(|x| (y * l.cols + x) as u32);
        new.extend(std::iter::from_fn(|| old.next_if(|&i| i < left)));
        leaves_in(l, y, x0, x1 + 1, &mut new);
        while old.next_if(|&i| i < right).is_some() {}
        new.extend(std::iter::from_fn(|| old.next_if(|&i| i < end)));
    }
    leaves.splice(a..b, new);
}
/// Moves the points of a buffer so that the one at `by` becomes the first.
fn shift<T: Copy>(all: &mut [T], by: i64, each: usize) {
    let (n, off) = (all.len(), by.unsigned_abs() as usize * each);
    if off >= n {
        return;
    }
    if by > 0 {
        all.copy_within(off.., 0);
    } else {
        all.copy_within(..n - off, off);
    }
}

impl Layer {
    /// The size and the buffers of a pane: the still layer keeps one finer point a point and its colours, the live one
    /// nothing of what stands still.
    fn glaze(&mut self, w: &Window, style: &Style) {
        self.restyle(style);
        let q = if self.live { w.fine } else { 1 };
        let sizes = [w.cols, w.rows, q, 1, w.point];
        if sizes != [self.cols, self.rows, self.q, self.k, self.point] {
            let kept = (self.style.clone(), std::mem::take(&mut self.tones), self.threads);
            *self = Layer::new(self.live);
            (self.style, self.tones, self.threads) = kept;
            [self.cols, self.rows, self.q, self.k, self.point] = sizes;
            [self.gw, self.gh, self.w, self.h] = [w.cols, w.rows, w.cols * q, w.rows * q];
            let (points, finer) = (w.cols * w.rows, self.w * self.h);
            (self.key, self.ids) = (vec![-1e9; finer], vec![-1; finer]);
            (self.out, self.mask) = (vec![0; points * 4], vec![0; points]);
            if self.live {
                (self.z, self.part) = (vec![1e9; points], vec![-1; points]);
            } else {
                (self.raw, self.base, self.leafy) = (vec![0.0; points * 4], vec![0; points * 4], vec![0; points]);
            }
        }
        self.aim(&Window { fine: q, ..w.clone() });
    }
}

impl View {
    /// Makes this view a pane that shows the window `w` of a wide picture; `full` as in `draw_window`. It is empty until
    /// `lay`; `shine` gives the light of who moves.
    pub fn pane(&mut self, w: &Window, full: [usize; 2], styles: &Styles) -> &mut View {
        self.restore();
        (self.bw, self.bh) = (w.cols * w.point, w.rows * w.point);
        self.sight = Sight { world: plain::stand_ins(), stand_out: styles.stand_out, ..View::new(0, 0).sight };
        self.still.glaze(w, &styles.still);
        self.live.glaze(w, &styles.live);
        self.pane = Some(Pane { window: w.clone(), full, weight: 1.0 - styles.stand_out, laid: Vec::new() });
        self.framed();
        self.renew([0, 0, w.cols - 1, w.rows - 1]);
        self
    }
    /// The light that falls on what moves, and the colours there are.
    pub fn shine(&mut self, sight: Sight, palette: Option<Palette>) -> &mut View {
        self.restore();
        self.sight = Sight { world: plain::stand_ins(), movers: None, stand_out: self.sight.stand_out, ..sight };
        self.spare.clear();
        for l in [&mut self.still, &mut self.live] {
            l.known.clear();
            l.palette = palette.clone();
            paint::prepare(l, &self.sight);
        }
        self
    }
    /// Moves the pane so that this point of the wide picture is its first. The painter's nets repeat every four points,
    /// and what is drawn keeps to them when both numbers are whole fours.
    pub fn aim(&mut self, first: [i64; 2]) -> &mut View {
        let Some(pane) = &mut self.pane else { return self };
        let [dx, dy] = [0, 1].map(|n| first[n] - pane.window.first[n]);
        if (dx, dy) == (0, 0) {
            return self;
        }
        pane.window.first = first;
        let w = pane.window.clone();
        self.restore();
        self.still.aim(&Window { fine: 1, ..w.clone() });
        self.live.aim(&w);
        self.framed();
        let (cols, rows) = (w.cols as i64, w.rows as i64);
        if dx.abs() >= cols || dy.abs() >= rows {
            self.renew([0, 0, w.cols - 1, w.rows - 1]);
            return self;
        }
        let (l, by) = (&mut self.still, dy * cols + dx);
        // each buffer by itself; a large pane has them moved side by side
        let threads = crew::worth(self.threads, l.cols * l.rows, MOVED);
        let mut key = || shift(&mut l.key, by, 1);
        let mut ids = || shift(&mut l.ids, by, 1);
        let mut raw = || shift(&mut l.raw, by, 4);
        let mut base = || {
            shift(&mut l.base, by, 4);
            l.out.copy_from_slice(&l.base);
        };
        let mut leafy = || shift(&mut l.leafy, by, 1);
        let mut known = || l.known.scroll(by);
        let jobs: Vec<&mut (dyn FnMut() + Send)> = vec![&mut raw, &mut base, &mut key, &mut ids, &mut known, &mut leafy];
        crew::each(threads, jobs, || (), |_, job| job());
        // every place has changed
        l.leaves = None;
        // what has come into view
        if dx != 0 {
            let (a, b) = if dx > 0 { (cols - dx, cols - 1) } else { (0, -dx - 1) };
            self.renew([a as usize, 0, b as usize, w.rows - 1]);
        }
        if dy != 0 {
            let (a, b) = if dy > 0 { (rows - dy, rows - 1) } else { (0, -dy - 1) };
            self.renew([0, a as usize, w.cols - 1, b as usize]);
        }
        self
    }
    /// The finish hangs on the place in the whole.
    fn framed(&mut self) {
        let Some(pane) = &self.pane else { return };
        for l in [&mut self.still, &mut self.live] {
            let weight = if l.live { pane.weight } else { 1.0 };
            let frame = Frame { weight, off: pane.window.first.map(|v| v as i32), full: Some(pane.full), ..Frame::default() };
            l.finish = Some(Finish::new(&l.style, &l.raw, l.cols, l.rows, frame));
        }
    }
    /// Lays a cutting with its first point at `at` of the wide picture, in the place of the one that lay there.
    pub fn lay(&mut self, at: [i64; 2], cut: &Arc<Cutting>) -> &mut View {
        let Some(pane) = &mut self.pane else { return self };
        if cut.fine != pane.window.fine {
            return self;
        }
        pane.laid.retain(|l| l.at != at);
        pane.laid.push(Laid { at, cut: cut.clone(), bare: None });
        let (w, first) = (&pane.window, pane.window.first);
        let (xs, ys) = (span(at[0], first[0], cut.cols, [0, w.cols - 1]), span(at[1], first[1], cut.rows, [0, w.rows - 1]));
        if !xs.is_empty() && !ys.is_empty() {
            self.restore();
            self.renew([xs.start, ys.start, xs.end - 1, ys.end - 1]);
        }
        self
    }
    /// What the leaves hide of the cutting at `at`: its picture without them, opaque where they hide something.
    pub fn lay_bare(&mut self, at: [i64; 2], bare: Option<Arc<Vec<[u8; 4]>>>) {
        if let Some(l) = self.pane.iter_mut().flat_map(|p| &mut p.laid).find(|l| l.at == at) {
            l.bare = bare;
        }
    }
    /// Lets the cuttings go for whose places `keep` says no.
    pub fn lift(&mut self, keep: impl Fn([i64; 2]) -> bool) {
        if let Some(pane) = &mut self.pane {
            pane.laid.retain(|l| keep(l.at));
        }
    }
    /// Takes an area of the still layer from the cuttings.
    fn renew(&mut self, [x0, y0, x1, y1]: Area) {
        let (Some(pane), l) = (&self.pane, &mut self.still) else { return };
        let (cols, first, live) = (l.cols, pane.window.first, &self.live.t);
        for y in y0..=y1 {
            let row = y * cols + x0..y * cols + x1 + 1;
            l.key[row.clone()].fill(-1e9);
            l.ids[row.clone()].fill(-1);
            l.leafy[row.clone()].fill(0);
            l.known.forget(row.clone());
            l.base[row.start * 4..row.end * 4].fill(0);
            l.raw[row.start * 4..row.end * 4].fill(0.0);
        }
        for Laid { at, cut, .. } in &pane.laid {
            let (xs, ys) = (span(at[0], first[0], cut.cols, [x0, x1]), span(at[1], first[1], cut.rows, [y0, y1]));
            for y in ys {
                let v = (y as i64 + first[1] - at[1]) as usize;
                let middle = (y * cut.fine + (cut.fine >> 1)) as f64 + 0.5;
                for x in xs.clone() {
                    let u = (x as i64 + first[0] - at[0]) as usize;
                    let (from, to) = (v * cut.cols + u, y * cols + x);
                    let slope = cut.slope[from];
                    l.key[to] = cut.middle(live, middle, u, v);
                    l.ids[to] = if slope == plain::NOTHING { -1 } else { i32::from(slope) };
                    l.leafy[to] = u8::from(plain::is_leaf(slope));
                    let [r, g, b] = cut.picture()[from];
                    l.raw[to * 4..to * 4 + 4].copy_from_slice(&cut.raw(from));
                    l.base[to * 4..to * 4 + 4].copy_from_slice(&[r, g, b, 255]);
                }
            }
        }
        for y in y0..=y1 {
            let row = (y * cols + x0) * 4..(y * cols + x1 + 1) * 4;
            l.out[row.clone()].copy_from_slice(&l.base[row]);
        }
        if let Some(mut leaves) = l.leaves.take() {
            leaves_again(l, [x0, y0, x1, y1], &mut leaves);
            l.leaves = Some(leaves);
        }
    }
    /// Takes the finer points of an area of the live layer from the cuttings: how near what stands still is there.
    pub(super) fn load(&mut self, [x0, y0, x1, y1]: Area) {
        let (Some(pane), l) = (&self.pane, &mut self.live) else { return };
        let (first, q) = (pane.window.first, l.q);
        // every point is written once: what no cutting covers is emptied first, and only if there is such a place
        if !covered(&pane.laid, first, [x0, y0, x1, y1]) {
            for y in y0 * q..(y1 + 1) * q {
                let row = y * l.w + x0 * q..y * l.w + (x1 + 1) * q;
                l.key[row.clone()].fill(-1e9);
                l.ids[row].fill(-1);
            }
        }
        for Laid { at, cut, .. } in &pane.laid {
            let (xs, ys) = (span(at[0], first[0], cut.cols, [x0, x1]), span(at[1], first[1], cut.rows, [y0, y1]));
            if xs.is_empty() || ys.is_empty() {
                continue;
            }
            let [u, v] = [xs.start as i64 + first[0] - at[0], ys.start as i64 + first[1] - at[1]].map(|v| v as usize * q);
            for (n, y) in (ys.start * q..ys.end * q).enumerate() {
                let row = y * l.w + xs.start * q..y * l.w + xs.end * q;
                for ((key, id), of) in l.key[row.clone()].iter_mut().zip(&mut l.ids[row]).zip(cut.keys(&l.t, y as f64 + 0.5, v + n, u..u + xs.len() * q)) {
                    (*key, *id) = (of, if of < -1e8 { -1 } else { 0 });
                }
            }
        }
    }
    /// The key of the nearest thing that stands still at a finer point of the live layer of a pane.
    pub fn nearest(&self, x: usize, y: usize) -> Option<f32> {
        let (pane, q) = (self.pane.as_ref()?, self.live.q);
        let at = [(x / q) as i64 + pane.window.first[0], (y / q) as i64 + pane.window.first[1]];
        let l = pane.laid.iter().find(|l| (0..2).all(|n| at[n] >= l.at[n] && at[n] < l.at[n] + [l.cut.cols, l.cut.rows][n] as i64))?;
        let [u, v] = [(at[0] - l.at[0]) as usize * q + x % q, (at[1] - l.at[1]) as usize * q + y % q];
        l.cut.keys(&self.live.t, y as f64 + 0.5, v, u..u + 1).next().filter(|k| *k > -1e8)
    }
    /// Finds the leaves of the whole pane when they are not known: after it has moved.
    pub(super) fn leaves_shown(&mut self) {
        let l = &mut self.still;
        if self.pane.is_none() || l.leaves.is_some() {
            return;
        }
        let mut leaves = Vec::new();
        for y in 0..l.rows {
            leaves_in(l, y, 0, l.cols, &mut leaves);
        }
        l.leaves = Some(leaves);
    }
    /// A part of the picture, `w` by `h` points of the screen from the point `from` on: four bytes a point into `out`.
    /// The live layer lies over the still one; both have points of one size.
    pub fn compose_part(&self, from: [usize; 2], [w, h]: [usize; 2], out: &mut [u8]) {
        self.compose_points(from, [w, h], &mut out.as_chunks_mut::<4>().0[..w * h], w);
    }
    /// The same as words, one a point, 0x00RRGGBB, into rows of a caller's buffer: row `y` of the part begins at
    /// `out[y * stride]`, `stride` at least `w`. What lies between the rows is left as it was.
    pub fn compose_part_words(&self, from: [usize; 2], size: [usize; 2], out: &mut [u32], stride: usize) {
        self.compose_points(from, size, out, stride);
    }
    /// `compose_part` for either kind of point.
    fn compose_points<P: Point>(&self, from: [usize; 2], [w, h]: [usize; 2], out: &mut [P], stride: usize) {
        let (a, b, p) = (&self.still, &self.live, self.live.point.max(1));
        let (under, over) = (a.out.as_chunks::<4>().0, b.out.as_chunks::<4>().0);
        if w == 0 || h == 0 {
            return;
        }
        assert!(stride >= w, "rows of the buffer are narrower than the part");
        let out = &mut out[..(h - 1) * stride + w];
        // bands of rows of the screen, each by itself
        let threads = crew::worth(self.threads, w * h, 60_000);
        let some = crew::rows_of(threads, h);
        crew::each(threads, out.chunks_mut(some * stride).enumerate().collect(), || (), |_, (n, band): (usize, &mut [P])| {
            let top = from[1] + n * some;
            for y in 0..band.len().div_ceil(stride) {
                let row = (top + y) / p;
                if y > 0 && row == (top + y - 1) / p {
                    band.copy_within((y - 1) * stride..(y - 1) * stride + w, y * stride);
                    continue;
                }
                let to = &mut band[y * stride..y * stride + w];
                if row >= a.rows {
                    to.fill(P::of([0; 3]));
                    continue;
                }
                let mut x = 0;
                while x < w {
                    let col = (from[0] + x) / p;
                    let end = ((col + 1) * p - from[0]).min(w);
                    let colour = if col < a.cols { one(under[row * a.cols + col], over[row * a.cols + col]) } else { [0; 3] };
                    to[x..end].fill(P::of(colour));
                    x = end;
                }
            }
        });
    }
}
/// One point of the still layer with that of the live one over it.
fn one([r, g, b, a]: [u8; 4], over: [u8; 4]) -> [u8; 3] {
    let under = if a == 0 { [0; 3] } else { [r, g, b] };
    match over[3] {
        0 => under,
        255 => [over[0], over[1], over[2]],
        much => std::array::from_fn(|k| crate::layer::byte(mix(f64::from(under[k]), f64::from(over[k]), f64::from(much) / 255.0))),
    }
}
