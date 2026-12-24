//! A view that draws windows of a wider picture, each as the whole would show it: its maps of the light have their points
//! at fixed places of the world, its palette is given, and only what stands still is drawn.
use super::View;
use crate::finish::{Finish, Frame};
use crate::layer::Window;
use crate::math::V3;
use crate::mesh::Lamp;
use crate::paint;
use crate::palette::Palette;
use crate::style::Style;

/// Points to a metre of the map of the sky.
pub(super) const SKY: f64 = 8.0;

/// What a view holds to so that its windows meet those of another view.
#[derive(Clone, Debug)]
pub struct Held {
    /// The place that the maps of the light are counted from.
    pub at: V3,
    /// Points to a metre of the map of the sun.
    pub metre: f64,
    /// The box of the world in which the light of a place will be asked. All that throws a shadow into it must stand in
    /// the world.
    pub lo: V3,
    pub hi: V3,
    /// Lamps whose strength times their reach is less throw no shadows, wherever they stand. (`Show::most` counts the
    /// lamps of a world, and would choose others in the next window.)
    pub least: f64,
    /// Points along each side of the maps of a lamp; `None`: more for a strong one.
    pub lamps: Option<usize>,
    /// The colours there are; `None` for all.
    pub palette: Option<Palette>,
}
impl Held {
    /// Whether the light of a lamp reaches the box.
    pub(super) fn near(&self, l: &Lamp) -> bool {
        (0..3).all(|a| l.p[a] + l.reach >= self.lo[a] && l.p[a] - l.reach <= self.hi[a])
    }
}

impl View {
    /// From now on this view draws windows of a wider picture: call it before `set_world`.
    pub fn hold(&mut self, held: Held) -> &mut View {
        let same = |h: &Held| h.at == held.at && h.metre == held.metre && h.least == held.least && h.lamps == held.lamps && h.lo == held.lo && h.hi == held.hi;
        if !self.held.as_ref().is_some_and(same) {
            self.lit_for = None;
        }
        self.held = Some(held);
        self
    }
    /// Draws what stands still in a window. `full`: the size of the whole picture in points of the layer. The live layer
    /// is left as it is.
    pub fn draw_window(&mut self, w: &Window, full: [usize; 2], style: &Style) -> &mut View {
        self.still.threads = self.threads;
        self.still.window(w, style);
        if self.still.out.is_empty() {
            return self;
        }
        self.fill_still();
        let a = &mut self.still;
        paint::prepare(a, &self.sight);
        super::parts::paint_area(a, &self.sight, [0, 0, a.gw - 1, a.gh - 1]);
        a.shrink(0, a.rows - 1);
        let frame = Frame { off: w.first.map(|v| v as i32), full: Some(full), ..Frame::default() };
        a.finish = Some(Finish::new(&a.style, a.colours(), a.cols, a.rows, frame));
        a.palette = self.held.as_ref().and_then(|h| h.palette.clone());
        a.develop();
        a.leaves = None;
        a.known.clear();
        self.told("window, painter and picture");
        self
    }
}
