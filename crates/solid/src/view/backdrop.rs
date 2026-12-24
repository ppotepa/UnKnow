//! A view whose still picture is put together from cuttings of others: a wide picture is drawn window by window
//! elsewhere, and here only what moves is drawn over it. A cutting keeps what that needs: the depth of its finer points,
//! the slope of each point for the shadows that fall on it, and its colours.
use super::{Sight, Styles, View};
use crate::finish::{Finish, Frame};
use crate::layer::{Area, Window};
use crate::math::mix;
use crate::paint::{self, plain};
use crate::palette::Palette;

/// A finished part of a still picture.
#[derive(Clone, Debug, Default)]
pub struct Cutting {
    /// Points across and down, and finer points in one of them each way.
    pub cols: usize,
    pub rows: usize,
    pub fine: usize,
    /// The number of the lump each point shows in the world it was drawn from, -1 for none.
    pub lumps: Vec<i32>,
    /// The keys of the finer points.
    key: Vec<f32>,
    /// The slope of each point, as a number.
    slope: Vec<u16>,
    /// The colours before the finish, and the picture.
    col: Vec<f32>,
    base: Vec<u8>,
}
impl Cutting {
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        (self.lumps.len() + self.key.len() + self.col.len()) * 4 + self.slope.len() * 2 + self.base.len()
    }
    /// The picture, red, green, blue and opacity.
    pub fn picture(&self) -> &[u8] {
        &self.base
    }
    /// The key of the middle of a point.
    fn middle(&self, x: usize, y: usize) -> f32 {
        let (f, m) = (self.fine, self.fine >> 1);
        self.key[(y * f + m) * self.cols * f + x * f + m]
    }
}

impl View {
    /// Cuts an area out of the still picture that `draw_window` drew.
    pub fn cut_out(&self, area: Area) -> Cutting {
        let ([x0, y0, x1, y1], l) = (area, &self.still);
        let (cols, rows, fine) = (x1 + 1 - x0, y1 + 1 - y0, l.k * l.q);
        let mut out = Cutting { cols, rows, fine, slope: plain::slopes(l, &self.sight, area), ..Cutting::default() };
        for y in y0 * fine..(y1 + 1) * fine {
            out.key.extend_from_slice(&l.key[y * l.w + x0 * fine..][..cols * fine]);
        }
        let world = &self.sight.world.lumps;
        let mut last = 0;
        for y in y0..=y1 {
            out.col.extend_from_slice(&l.colours()[(y * l.cols + x0) * 4..][..cols * 4]);
            out.base.extend_from_slice(&l.base[(y * l.cols + x0) * 4..][..cols * 4]);
            for x in x0..=x1 {
                let id = l.ids[(y * fine + (fine >> 1)) * l.w + x * fine + (fine >> 1)];
                out.lumps.push(usize::try_from(id).map_or(-1, |t| {
                    if !world.get(last).is_some_and(|l| t >= l.t0 && t < l.t1) {
                        last = world.partition_point(|l| l.t1 <= t);
                    }
                    last as i32
                }));
            }
        }
        out
    }
    /// Makes this view an empty ground for cuttings: `still` with one finer point to a point, `live` with as many as the
    /// cuttings have. `sight`: the light of the place, for what moves; `full` as in `draw_window`.
    pub fn backdrop(&mut self, [still, live]: [&Window; 2], full: [usize; 2], styles: &Styles, palette: Option<Palette>, sight: Sight) -> &mut View {
        self.sight = Sight { world: plain::stand_ins(), movers: None, stand_out: styles.stand_out, ..sight };
        self.spare.clear();
        (self.bw, self.bh) = (live.cols * live.point, live.rows * live.point);
        self.still.window(still, &styles.still);
        self.live.window(live, &styles.live);
        (self.still.threads, self.live.threads) = (self.threads, self.threads);
        for l in [&mut self.still, &mut self.live] {
            l.key.fill(-1e9);
            l.key0.fill(-1e9);
            l.ids.fill(-1);
            l.ids0.fill(-1);
            l.z.fill(1e9);
            l.part.fill(-1);
            l.raw.fill(0.0);
            l.base.fill(0);
            l.out.fill(0);
            l.known.clear();
            (l.leaves, l.palette) = (None, palette.clone());
            for boxes in [&mut l.boxes, &mut l.touched, &mut l.bodies] {
                boxes.clear();
            }
            let weight = if l.live { 1.0 - styles.stand_out } else { 1.0 };
            let frame = Frame { weight, off: still.first.map(|v| v as i32), full: Some(full), ..Frame::default() };
            l.finish = Some(Finish::new(&l.style, l.colours(), l.cols, l.rows, frame));
            paint::prepare(l, &self.sight);
        }
        self.still.leafy = vec![0; self.still.out.len() / 4];
        self.shown = Some([0, 0, self.still.cols.saturating_sub(1), self.still.rows.saturating_sub(1)]);
        self
    }
    /// Lays a cutting with its first point at `at`; what reaches over the edges is left out. What moves is drawn anew
    /// after it.
    pub fn paste(&mut self, at: [i64; 2], c: &Cutting) {
        let (a, b) = (&mut self.still, &mut self.live);
        let span = |at: i64, long: usize, most: usize| (-at).max(0) as usize..long.min((most as i64 - at).max(0) as usize);
        let (xs, ys) = (span(at[0], c.cols, a.cols), span(at[1], c.rows, a.rows));
        if xs.is_empty() || ys.is_empty() || c.fine != b.q {
            return;
        }
        let (x0, f) = ((at[0] + xs.start as i64) as usize, c.fine);
        let wide = xs.len();
        let finer = |row: usize| row * c.cols * f + xs.start * f..row * c.cols * f + xs.end * f;
        for y in ys {
            let to = (at[1] + y as i64) as usize;
            for v in 0..f {
                let from = &c.key[finer(y * f + v)];
                let o = (to * f + v) * b.w + x0 * f;
                for key in [&mut b.key, &mut b.key0] {
                    key[o..o + wide * f].copy_from_slice(from);
                }
                for ids in [&mut b.ids, &mut b.ids0] {
                    ids[o..o + wide * f].fill(0);
                }
            }
            let o = to * a.cols + x0;
            for l in [&mut a.known, &mut b.known] {
                if let Some(points) = l.get_mut(o..o + wide) {
                    points.fill(None);
                }
            }
            let from = y * c.cols + xs.start..y * c.cols + xs.end;
            let four = from.start * 4..from.end * 4;
            a.raw[o * 4..(o + wide) * 4].copy_from_slice(&c.col[four.clone()]);
            a.base[o * 4..(o + wide) * 4].copy_from_slice(&c.base[four.clone()]);
            a.out[o * 4..(o + wide) * 4].copy_from_slice(&c.base[four]);
            for (i, x) in (o..).zip(xs.clone()) {
                let (key, slope) = (c.middle(x, y), c.slope[y * c.cols + x]);
                (a.key[i], a.ids[i]) = (key, if slope == plain::NOTHING { -1 } else { i32::from(slope) });
                a.leafy[i] = u8::from(plain::is_leaf(slope));
                (b.z[i], b.part[i]) = ((b.t.dist - f64::from(key)) as f32, 0);
            }
        }
    }
    /// What is seen of a view made of cuttings, in points of its layers: only there the wind blows.
    pub fn show(&mut self, area: Area) {
        self.shown = Some(area);
    }
    /// Finds the leaves of the part that is seen.
    pub(super) fn leaves_shown(&mut self) {
        let (Some([x0, y0, x1, y1]), l) = (self.shown, &mut self.still) else { return };
        let mut leaves = l.leaves.take().unwrap_or_default();
        leaves.clear();
        for y in y0.max(2)..(y1 + 1).min(l.rows.saturating_sub(2)) {
            let row = y * l.cols + x0.max(2)..y * l.cols + (x1 + 1).min(l.cols.saturating_sub(2));
            leaves.extend(row.filter(|&i| l.leafy[i] != 0).map(|i| i as u32));
        }
        l.leaves = Some(leaves);
    }
    /// A part of the picture, `w` by `h` points of the screen from the point `from` on: four bytes a point into `out`.
    /// The live layer lies over the still one; both have points of one size.
    pub fn compose_part(&self, from: [usize; 2], [w, h]: [usize; 2], out: &mut [u8]) {
        let (a, b, p) = (&self.still, &self.live, self.live.point.max(1));
        let (under, over) = (a.out.as_chunks::<4>().0, b.out.as_chunks::<4>().0);
        let out = &mut out.as_chunks_mut::<4>().0[..w * h];
        for y in 0..h {
            let row = (from[1] + y) / p;
            if y > 0 && row == (from[1] + y - 1) / p {
                out.copy_within((y - 1) * w..y * w, y * w);
                continue;
            }
            let to = &mut out[y * w..(y + 1) * w];
            if row >= a.rows {
                to.fill([0, 0, 0, 255]);
                continue;
            }
            let mut x = 0;
            while x < w {
                let col = (from[0] + x) / p;
                let end = ((col + 1) * p - from[0]).min(w);
                let colour = if col < a.cols { one(under[row * a.cols + col], over[row * a.cols + col]) } else { [0, 0, 0, 255] };
                to[x..end].fill(colour);
                x = end;
            }
        }
    }
}
/// One point of the still layer with that of the live one over it.
fn one([r, g, b, a]: [u8; 4], over: [u8; 4]) -> [u8; 4] {
    let under = if a == 0 { [0; 3] } else { [r, g, b] };
    let [r, g, b] = match over[3] {
        0 => under,
        255 => [over[0], over[1], over[2]],
        much => std::array::from_fn(|k| crate::layer::byte(mix(f64::from(under[k]), f64::from(over[k]), f64::from(much) / 255.0))),
    };
    [r, g, b, 255]
}
