//! A finished picture given away as a view of its own: one view keeps a world with its light and draws one camera after
//! another, and each picture goes to whoever shows it. It takes only what `draw_live` still needs, and shares the world
//! and the maps of the light.
use super::{Show, Sight, View};
use crate::layer::Layer;
use crate::light::Moment;
use crate::shade::Shade;
use std::sync::Arc;

impl Layer {
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        let fine = self.key.len() + self.ids.len() + self.key0.len() + self.ids0.len();
        let points = self.z.len() + self.zn.len() + self.part.len() + self.raw.len() + self.col.len();
        let spilt = self.finish.as_ref().map_or(0, |f| f.bytes());
        (fine + points) * 4 + self.base.len() + self.out.len() + self.mask.len() + self.leafy.len() + self.known.len() * 8 + spilt
    }
}

/// The world of a view and its light, put aside while the view draws another world.
pub struct Aside {
    sight: Sight,
    lit_for: Option<(Moment, Show, bool)>,
    hidden: Vec<bool>,
    maps_rough: bool,
}
impl Aside {
    /// Its maps of the light, as `View::maps`.
    pub fn maps(&self) -> Vec<(usize, usize)> {
        maps_of(&self.sight, &[])
    }
}
/// What tells the maps of the light apart, and their bytes.
fn maps_of(s: &Sight, spare: &[Shade]) -> Vec<(usize, usize)> {
    let lamps = s.lamps.iter().flat_map(|l| l.maps.iter().chain(&l.live));
    let all = [&s.sun_map, &s.sky_map, &s.own, &s.near_map].into_iter().chain(lamps).chain(spare);
    all.map(|m| (Arc::as_ptr(&m.key).cast::<f32>() as usize, m.key.len() * 4)).collect()
}

impl View {
    /// Takes the world and its light out of the view and puts those of `other` in, or none.
    pub fn change_world(&mut self, other: Option<Aside>) -> Aside {
        self.restore();
        self.still.forget();
        self.live.forget();
        let next = other.unwrap_or_else(|| Aside { sight: View::new(0, 0).sight, lit_for: None, hidden: Vec::new(), maps_rough: false });
        let mut sight = std::mem::replace(&mut self.sight, next.sight);
        // the finer map of the sun belongs to the camera
        std::mem::swap(&mut self.sight.near_map, &mut sight.near_map);
        (self.near_for, sight.near_used, self.sight.stand_out) = (None, false, sight.stand_out);
        let lit_for = std::mem::replace(&mut self.lit_for, next.lit_for);
        let hidden = std::mem::replace(&mut self.hidden, next.hidden);
        let maps_rough = std::mem::replace(&mut self.maps_rough, next.maps_rough);
        Aside { sight, lit_for, hidden, maps_rough }
    }
    /// Gives the finished picture away as a view that `draw_live` can go on with, on another thread too. This one keeps
    /// its world, its light and its layers for the next picture.
    pub fn hand(&mut self) -> View {
        self.restore();
        let mut out = View::new(0, 0);
        (out.still, out.live) = (self.still.middles(), self.live.once());
        out.sight = self.sight.clone();
        // the finer map of the sun served the picture; shadows that fall on it later are held against the wide one
        (out.sight.near_map, out.sight.near_used) = (Shade::new(0), false);
        out.sight.own = Shade::new(512);
        (out.bw, out.bh, out.wind, out.span, out.few) = (self.bw, self.bh, self.wind, self.span, self.few);
        (out.hidden, out.maps_rough) = (self.hidden.clone(), self.maps_rough);
        self.near_for = None;
        out
    }
    /// About how many bytes its layers take.
    pub fn bytes(&self) -> usize {
        self.still.bytes() + self.live.bytes()
    }
    /// Its maps of the light: what tells one from another, and its bytes. Views may share them.
    pub fn maps(&self) -> Vec<(usize, usize)> {
        maps_of(&self.sight, &self.spare)
    }
}
