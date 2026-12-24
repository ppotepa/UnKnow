//! A finished picture given away as a view of its own: one view keeps a world with its light and draws one camera after
//! another, and each picture goes to whoever shows it. They share the world and the maps of the light.
use super::View;
use crate::layer::Layer;
use crate::shade::Shade;

impl Layer {
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        let fine = self.key.len() + self.ids.len() + self.key0.len() + self.ids0.len();
        let points = self.z.len() + self.zn.len() + self.part.len() + self.raw.len() + self.col.len();
        (fine + points) * 4 + self.base.len() + self.out.len() + self.mask.len() + self.leafy.len()
    }
}

impl View {
    /// Gives the finished picture away as a view that `draw_live` can go on with, on another thread too. This one keeps
    /// the world and its light and draws its next picture (`styled`, `look`, `draw`) into the layers of `spare`.
    pub fn give(&mut self, spare: Option<View>) -> View {
        self.restore();
        let mut out = spare.unwrap_or_else(|| View::new(0, 0));
        out.forget_movers();
        std::mem::swap(&mut self.still, &mut out.still);
        std::mem::swap(&mut self.live, &mut out.live);
        for l in [&mut self.still, &mut self.live] {
            l.forget();
            for boxes in [&mut l.touched, &mut l.bodies] {
                boxes.clear();
            }
        }
        out.sight = self.sight.clone();
        // the finer map belongs to the picture that is given away
        (self.sight.near_map, self.sight.near_used, self.near_for) = (Shade::new(0), false, None);
        (out.bw, out.bh, out.wind, out.span) = (self.bw, self.bh, self.wind, self.span);
        (out.held, out.shown, out.lit_for, out.near_for) = (None, None, None, None);
        (out.hidden, out.maps_rough) = (self.hidden.clone(), self.maps_rough);
        out
    }
    /// About how many bytes its layers take, and its maps, which other views may share.
    pub fn bytes(&self) -> [usize; 2] {
        let s = &self.sight;
        let maps = [&s.sun_map, &s.sky_map, &s.own, &s.near_map].into_iter().chain(s.lamps.iter().flat_map(|l| &l.maps));
        [self.still.bytes() + self.live.bytes(), maps.map(|m| m.key.len() * 4).sum()]
    }
}
