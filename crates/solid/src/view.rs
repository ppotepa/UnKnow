//! The view: the world, its light, and both layers (`View` of `spikes/world-2d5/draw.js`).
//!
//! What stands still is worked out once for a camera (`parts`), what lives is drawn over it (`draw_live`). The worlds
//! are shared (`Arc`), so that a view, or a layer with its `Sight`, can be handed to a thread.
use crate::fill::{Near, Scratch};
use crate::json::Val;
use crate::layer::{Layer, PointFinish, PointPalette, P0};
use crate::lens::Camera;
use crate::light::{Light, LitLamp, Moment};
use crate::math::{clamp, fixed, mix, V3};
use crate::mesh::When;
use crate::shade::{Shade, SIDES};
use crate::style::Style;
use crate::world::World;
use std::sync::Arc;

mod areas;
mod moving;
mod parts;
mod seen;
pub mod sight;
#[cfg(test)]
mod tests;

pub use parts::{Parts, Work};
pub use seen::{seen_in, Pictures};
pub use sight::Sight;

/// The styles of both layers and what goes with them: the first argument of the mock-up's `View.styled`.
#[derive(Clone, Debug)]
pub struct Styles {
    pub still: Style,
    pub live: Style,
    /// The background is made larger and then small (`draw: 'fine'` of the mock-up).
    pub fine: bool,
    /// How much what lives stands out, 0 to 1.
    pub stand_out: f64,
    /// The settings of the palettes of the still and the live layer, as a file of styles keeps them:
    /// `{use, count, mixing, own}`; `Null` or `use: none` for all colours.
    pub palettes: [Val; 2],
    /// Both layers share the first palette (in the mock-up: both settings are the same object).
    pub one_palette: bool,
}
impl Default for Styles {
    fn default() -> Styles {
        Styles { still: Style::plain(), live: Style::plain(), fine: false, stand_out: 0.0, palettes: [Val::Null, Val::Null], one_palette: false }
    }
}

/// How the still world is shown: the last argument of the mock-up's `View.setWorld`.
#[derive(Clone, Debug)]
pub struct Show {
    /// Parts with these tags are left out of the picture; all but `roof` throw no shadow either.
    pub hide: Vec<String>,
    /// How many lamps throw shadows.
    pub most: usize,
    /// The camera stands in a room, so the light of its windows is worked out too.
    pub inside: bool,
}
impl Default for Show {
    fn default() -> Show {
        Show { hide: Vec::new(), most: 8, inside: false }
    }
}

/// Light of another layer that spills over this one: three numbers a point, `w` by `h`.
#[derive(Clone, Debug)]
pub struct Glow {
    pub map: Vec<f32>,
    pub w: usize,
    pub h: usize,
}
/// Makes the finish and the palettes the view works with: the mock-up's `finishOf` and `makePalette`. A view without
/// one shows its colours as the light gives them.
pub trait Finishing: Send + Sync {
    /// The finish of a layer: its style, its colours (`Layer::colours`), columns, rows, the light that spills over from
    /// the other layer, and how much of the finish is kept.
    fn finish(&self, style: &Style, col: &[f32], cols: usize, rows: usize, glow: Option<Glow>, weight: f64) -> Option<Box<dyn PointFinish>>;
    /// A palette from its settings; `seen` is given when it is to be made from the picture.
    fn palette(&self, setting: &Val, seen: Option<&Pictures>) -> Option<Box<dyn PointPalette>>;
}

/// What stands at a place of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    /// The number of the thing in its scene.
    pub thing: i32,
    /// The part of it that lives by itself, empty for none.
    pub part: String,
    /// It can be used.
    pub useful: bool,
    /// It belongs to what moves.
    pub moving: bool,
}

/// The world, its light, and both layers.
pub struct View {
    /// Points of the screen across and down.
    pub bw: usize,
    pub bh: usize,
    /// The worlds and their light: what the painter reads.
    pub sight: Sight,
    /// What stands still.
    pub still: Layer,
    /// What lives.
    pub live: Layer,
    /// How strong the wind is, 0 to 1.
    pub wind: f64,
    /// How many metres are seen from top to bottom at the place looked at.
    pub span: f64,
    /// Makes finish and palettes; `None`: neither.
    pub finishing: Option<Box<dyn Finishing>>,
    palettes: [Val; 2],
    one_palette: bool,
    rough: bool,
    /// The maps were made for a quick look.
    maps_rough: bool,
    /// For each part of the still world whether it is left out of the picture.
    hidden: Vec<bool>,
    /// The place and width the finer map of the sun was made for.
    near_for: Option<[f64; 4]>,
    /// Maps of those who move, kept to be used again.
    spare: Vec<Shade>,
    scratch: Scratch,
}

/// Whether a triangle (part, material) throws no shadow: it lets light through or gives it.
fn clear(world: &World, m: usize) -> bool {
    world.mats[m].kind.clear() || world.mats[m].through
}
/// Whether a triangle of the still world throws no shadow: it is clear, or left out and no roof.
fn unshaded<'a>(world: &'a World, hidden: &'a [bool]) -> impl Fn(usize, usize) -> bool + 'a {
    move |p, m| clear(world, m) || hidden[p] && world.part_tag[p] != "roof"
}

impl View {
    /// A view for `bw` by `bh` points of the screen. Before a picture it needs `styled`, `set_world` and `look`.
    pub fn new(bw: usize, bh: usize) -> View {
        View {
            bw,
            bh,
            sight: Sight {
                world: Arc::new(World::new()),
                movers: None,
                light: Light::default(),
                lamps: Vec::new(),
                sun_map: Shade::new(0),
                sky_map: Shade::new(512),
                own: Shade::new(512),
                near_map: Shade::new(0),
                near_used: false,
                inside: false,
                stand_out: 0.0,
            },
            still: Layer::new(false),
            live: Layer::new(true),
            wind: 0.0,
            span: 6.0,
            finishing: None,
            palettes: [Val::Null, Val::Null],
            one_palette: false,
            rough: false,
            maps_rough: false,
            hidden: Vec::new(),
            near_for: None,
            spare: Vec::new(),
            scratch: Scratch::default(),
        }
    }
    /// Another size of the screen: call `styled` and `look` after it.
    pub fn resize(&mut self, bw: usize, bh: usize) -> &mut View {
        (self.bw, self.bh) = (bw, bh);
        self
    }
    /// Sets the styles of both layers, how much what lives stands out, and their palettes. `rough`: a quick look.
    pub fn styled(&mut self, s: &Styles, rough: bool) -> &mut View {
        self.rough = rough;
        self.sight.stand_out = s.stand_out;
        self.palettes = s.palettes.clone();
        self.one_palette = s.one_palette;
        let mut still = s.still.clone();
        if rough {
            still.blur = still.blur.min(0.3);
            still.bloom = 0.0;
        }
        self.still.size(self.bw, self.bh, &still, s.fine, rough);
        self.live.size(self.bw, self.bh, &s.live, false, rough);
        self
    }
    /// Sets the still world and its light, and makes the maps of what the lights see. Call it again when something in the
    /// world, the hour or what is hidden has changed; turning the camera does not need it.
    pub fn set_world(&mut self, world: Arc<World>, moment: &Moment, show: &Show) -> &mut View {
        let light = Light::of(moment);
        self.hidden = world.part_tag.iter().map(|tag| show.hide.contains(tag)).collect();
        self.maps_rough = self.rough;
        self.near_for = None;
        self.still.tones = Default::default();
        self.live.tones = Default::default();
        let s = &mut self.sight;
        s.world = Arc::clone(&world);
        s.movers = None;
        s.light = light;
        s.inside = show.inside;
        let n = if self.rough { 1024 } else { 2048 };
        if s.sun_map.n != n {
            s.sun_map = Shade::new(n);
        }
        let (mut lo, mut hi) = if world.bare() { ([-5.0, 0.0, -5.0], [5.0, 3.0, 5.0]) } else { (world.lo, world.hi) };
        lo[1] = lo[1].min(0.0);
        // a wide world is only seen round its middle
        for a in [0, 2] {
            let c = (lo[a] + hi[a]) / 2.0;
            lo[a] = lo[a].max(c - 34.0);
            hi[a] = hi[a].min(c + 34.0);
        }
        let solid = unshaded(&world, &self.hidden);
        let scratch = &mut self.scratch;
        s.sun_map.fit(light.dir, lo, hi).draw(&world, &world.lumps, &solid, None, scratch);
        s.sky_map.fit([0.0, 1.0, 1e-4], lo, hi).draw(&world, &world.lumps, &solid, None, scratch);
        let window = light.day * moment.weather.sky();
        let mut old: Vec<Vec<Shade>> = Vec::new();
        for l in &mut s.lamps {
            self.spare.append(&mut l.live);
            old.push(std::mem::take(&mut l.maps));
        }
        s.lamps.clear();
        for l in &world.lamps {
            let k = match l.when {
                When::Always => l.strength * mix(0.45, 1.0, light.night),
                When::Day if show.inside && window > 0.03 => l.strength * window,
                When::Night if light.night > 0.02 => l.strength * light.night,
                _ => continue,
            };
            s.lamps.push(LitLamp { lamp: *l, k, ..LitLamp::default() });
        }
        s.lamps.sort_by(|a, b| (b.k * b.lamp.reach).total_cmp(&(a.k * a.lamp.reach)));
        let most = match show.most {
            _ if self.rough => 0,
            most if show.inside && most > 0 => most.max(14),
            most => most,
        };
        for l in s.lamps.iter_mut().take(most) {
            let n = match l.lamp.when {
                When::Day => 128,
                _ if l.k > 0.8 => 384,
                _ => 256,
            };
            let kept = old.iter().position(|m| m.first().is_some_and(|s| s.n == n));
            l.maps = kept.map_or_else(|| (0..6).map(|_| Shade::new(n)).collect(), |i| old.swap_remove(i));
            let near = if l.lamp.when == When::Always { 0.05 } else { 0.55 };
            for (map, side) in l.maps.iter_mut().zip(SIDES) {
                map.aim(l.lamp.p, side, 95.0, near).draw(&world, &world.lumps, &solid, Some(Near { p: l.lamp.p, r: l.lamp.reach }), scratch);
            }
        }
        drop(solid);
        self
    }
    /// Sets the camera of both layers.
    pub fn look(&mut self, camera: &Camera) -> &mut View {
        self.span = camera.seen();
        self.still.look(camera, self.bw, self.bh);
        self.live.look(camera, self.bw, self.bh);
        self
    }
    /// Makes a finer map of the sun's shadows round the place looked at, so that their edges stay clean from near.
    fn sharpen(&mut self) {
        let (s, t) = (&mut self.sight, &self.still.t);
        s.near_used = false;
        if self.maps_rough || s.light.sun[0] < 0.03 {
            return;
        }
        let a = t.at;
        let r = clamp(self.span * if t.flat { self.bw as f64 / self.bh as f64 * 0.62 } else { 1.0 }, 3.0, 14.0);
        s.near_used = true;
        let made_for = Some([a[0], a[1], a[2], r].map(|x| fixed(x, 1)));
        if self.near_for == made_for {
            return;
        }
        self.near_for = made_for;
        if s.near_map.n == 0 {
            s.near_map = Shade::new(2048);
        }
        // what stands between that place and the sun counts too: the map is only as wide as the place, but as deep as the world
        let solid = unshaded(&s.world, &self.hidden);
        let (lo, hi) = ([a[0] - r, (a[1] - r).max(-0.2), a[2] - r], [a[0] + r, a[1] + r * 0.6, a[2] + r]);
        s.near_map.fit(s.light.dir, lo, hi).draw(&s.world, &s.world.lumps, &solid, None, &mut self.scratch);
    }
    /// Which thing is at a place of the screen; `None` for the ground and the sky.
    pub fn at(&self, x: f64, y: f64) -> Option<Spot> {
        let b = &self.live;
        let q = b.q as f64 / b.point as f64;
        let on = |v: f64, most: usize| clamp((v * q).floor(), 0.0, most as f64 - 1.0) as usize;
        let id = b.ids[on(y, b.h) * b.w + on(x, b.w)];
        let moving = id >= P0;
        let world = if moving { self.sight.movers.as_ref()? } else { &self.sight.world };
        let t = usize::try_from(if moving { id - P0 } else { id }).ok()?;
        let l = world.lumps.iter().find(|l| t >= l.t0 && t < l.t1)?;
        (!l.ground).then(|| Spot { thing: l.thing, part: l.part.clone(), useful: l.useful, moving })
    }
    /// A place of the world on the screen, or `None` behind the eye.
    pub fn see(&self, p: V3) -> Option<[f64; 2]> {
        let b = &self.live;
        let s = b.t.see(p)?;
        Some([s[0] * b.point as f64 / b.q as f64, s[1] * b.point as f64 / b.q as f64])
    }
    /// Both layers in one picture, as large as the screen: four bytes a point.
    pub fn compose(&self) -> Vec<u8> {
        let mut out = vec![0_u8; self.bw * self.bh * 4];
        for y in 0..self.bh {
            for x in 0..self.bw {
                let o = (y * self.bw + x) * 4;
                for l in [&self.still, &self.live] {
                    let i = ((y / l.point) * l.cols + x / l.point) * 4;
                    let a = f64::from(l.out[i + 3]) / 255.0;
                    if a == 0.0 {
                        continue;
                    }
                    for k in 0..3 {
                        out[o + k] = crate::layer::byte(mix(f64::from(out[o + k]), f64::from(l.out[i + k]), a));
                    }
                }
                out[o + 3] = 255;
            }
        }
        out
    }
}
