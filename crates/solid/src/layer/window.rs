//! A layer that shows a window of a wider picture: neighbouring windows meet without a seam.
use super::Layer;
use crate::lens::{Lens, SNAP};
use crate::style::{Drawing, Style};

/// A window of a wider flat picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// The place of its first point in the whole, in points of the layer. The nets of the painter and of the palette
    /// repeat every four points: windows that shall meet differ by whole fours.
    pub first: [i64; 2],
    /// Points of the layer across and down.
    pub cols: usize,
    pub rows: usize,
    /// Points of the screen to one of them, each way.
    pub point: usize,
    /// Finer points it is worked out from, each way.
    pub fine: usize,
    /// How the whole is seen: the place `at` lies on its point 0, 0, and `s` counts points of the layer to a metre.
    pub lens: Lens,
}

impl Layer {
    /// Sets the style and the size of a window, and its lens.
    pub fn window(&mut self, w: &Window, style: &Style) {
        self.restyle(style);
        let fine = style.draw == Drawing::Fine && !self.live;
        let (q, k) = if fine { (1, w.fine) } else { (w.fine, 1) };
        self.shape(w.cols, w.rows, q, k, w.point);
        self.aim(w);
    }
    /// The place and the lens of a window; its size and its finer points are those of this layer.
    pub(crate) fn aim(&mut self, w: &Window) {
        self.first = w.first;
        let f = w.fine as f64;
        self.t = Lens::new(w.lens.r, w.lens.at, w.lens.s * f, -(w.first[0] as f64) * f, -(w.first[1] as f64) * f, 400.0, true);
        self.t.snap = SNAP;
    }
}
