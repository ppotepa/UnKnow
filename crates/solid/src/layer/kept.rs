//! What of a finished layer has to be kept when only what moves will still be drawn over it.
use super::{Area, Layer};
use crate::lens::Lens;

/// A box of finer points, all four sides inside it, with the keys and ids that were there.
pub(crate) struct Under {
    area: Area,
    key: Vec<f32>,
    ids: Vec<i32>,
}

impl Layer {
    /// A copy of a finished still layer as far as shadows that fall on it later need it: of the finer points only the
    /// middle one of each point.
    pub(crate) fn middles(&self) -> Layer {
        let f = self.k * self.q;
        let m = f >> 1;
        let mut out = self.colours_kept();
        [out.q, out.k, out.gw, out.gh, out.w, out.h] = [1, 1, self.cols, self.rows, self.cols, self.rows];
        // the middle of a point of the copy is the middle that was asked
        let at = |c: f64| (c - m as f64 - 0.5) / f as f64 + 0.5;
        out.t = Lens { s: self.t.s / f as f64, cx: at(self.t.cx), cy: at(self.t.cy), ..self.t.clone() };
        out.key.reserve_exact(self.cols * self.rows);
        out.ids.reserve_exact(self.cols * self.rows);
        for y in 0..self.rows {
            let row = (y * f + m) * self.w;
            let of = |x: usize| row + x * f + m;
            out.key.extend((0..self.cols).map(|x| self.key[of(x)]));
            out.ids.extend((0..self.cols).map(|x| self.ids[of(x)]));
        }
        out
    }
    /// A copy of a finished live layer on which nothing moves: what will be covered is put aside in `under`, so that
    /// keys and ids are held once.
    pub(crate) fn once(&self) -> Layer {
        let mut out = self.colours_kept();
        [out.q, out.k, out.gw, out.gh, out.w, out.h] = [self.q, self.k, self.gw, self.gh, self.w, self.h];
        out.t = self.t.clone();
        (out.key, out.ids) = (self.key0.clone(), self.ids0.clone());
        (out.z, out.part) = (self.z.clone(), self.part.clone());
        out.boxes = self.boxes.clone();
        out
    }
    /// The size, the style, the colours and the picture; nothing of the finer points.
    fn colours_kept(&self) -> Layer {
        let mut out = Layer::new(self.live);
        (out.style, out.tones) = (self.style.clone(), self.tones.clone());
        [out.cols, out.rows, out.point] = [self.cols, self.rows, self.point];
        out.raw = self.colours().to_vec();
        (out.base, out.out) = (self.base.clone(), self.base.clone());
        out.mask = vec![0; self.cols * self.rows];
        (out.first, out.threads) = (self.first, self.threads);
        (out.finish, out.palette) = (self.finish.clone(), self.palette.clone());
        out
    }
    /// Puts the finer points of a box of points aside before they are covered.
    pub(crate) fn put_aside(&mut self, [x0, y0, x1, y1]: Area) {
        let (q, w) = (self.q, self.w);
        let area = [x0 * q, y0 * q, (x1 + 1) * q - 1, (y1 + 1) * q - 1];
        let mut under = Under { area, key: Vec::new(), ids: Vec::new() };
        for y in area[1]..=area[3] {
            let row = y * w + area[0]..y * w + area[2] + 1;
            under.key.extend_from_slice(&self.key[row.clone()]);
            under.ids.extend_from_slice(&self.ids[row]);
        }
        self.under.push(under);
    }
    /// Puts back what was put aside and gives the boxes of points where that was.
    pub(crate) fn put_back(&mut self) -> Vec<Area> {
        let (q, w) = (self.q, self.w);
        let back = |Under { area: [x0, y0, x1, y1], key, ids }: Under| {
            let wide = x1 + 1 - x0;
            for (n, y) in (y0..=y1).enumerate() {
                let (row, from) = (y * w + x0..y * w + x1 + 1, n * wide..(n + 1) * wide);
                self.key[row.clone()].copy_from_slice(&key[from.clone()]);
                self.ids[row].copy_from_slice(&ids[from]);
            }
            [x0 / q, y0 / q, x1 / q, y1 / q]
        };
        // boxes may lie over each other: the last was put aside from what the ones before had left
        std::mem::take(&mut self.under).into_iter().rev().map(back).collect()
    }
}
