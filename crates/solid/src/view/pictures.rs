//! Several pictures of one world: a view keeps the light and its maps, and changes the layers of one camera for those
//! of another. The mock-up has one picture at a time and draws it anew.
use super::View;
use crate::layer::Layer;
use crate::shade::Shade;

/// The layers of one camera while the view shows another one.
pub struct Picture {
    still: Layer,
    live: Layer,
    span: f64,
    /// The finer map of the sun round the place this camera looks at, and what it was made for.
    near_map: Shade,
    near_used: bool,
    near_for: Option<[u64; 4]>,
}
impl Default for Picture {
    fn default() -> Picture {
        Picture { still: Layer::new(false), live: Layer::new(true), span: 6.0, near_map: Shade::new(0), near_used: false, near_for: None }
    }
}
impl Picture {
    /// Lets the finer map of the sun go: it is the largest part, and is made again when the picture is shown.
    pub fn rest(&mut self) {
        self.near_map = Shade::new(0);
        self.near_for = None;
    }
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        let layer = |l: &Layer| {
            let fine = l.key.len() + l.ids.len() + l.key0.len() + l.ids0.len();
            let points = l.z.len() + l.zn.len() + l.part.len() + l.raw.len() + l.col.len();
            (fine + points) * 4 + l.base.len() + l.out.len() + l.mask.len() + l.leafy.len()
        };
        layer(&self.still) + layer(&self.live) + self.near_map.key.len() * 4
    }
}

impl View {
    /// Shows another picture of the same world and light, and puts the one shown so far in its place, without what
    /// moved in it. A new `Picture` needs `styled` and `look`, and its work to be done.
    pub fn change(&mut self, other: &mut Picture) -> &mut View {
        self.restore();
        std::mem::swap(&mut self.still, &mut other.still);
        std::mem::swap(&mut self.live, &mut other.live);
        std::mem::swap(&mut self.span, &mut other.span);
        std::mem::swap(&mut self.near_for, &mut other.near_for);
        std::mem::swap(&mut self.sight.near_map, &mut other.near_map);
        std::mem::swap(&mut self.sight.near_used, &mut other.near_used);
        if self.sight.near_used && self.near_for.is_none() {
            self.sharpen();
        }
        self
    }
}
