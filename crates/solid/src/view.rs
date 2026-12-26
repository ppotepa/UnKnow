//! The view: the world, its light, and both layers (`View` of `spikes/world-2d5/draw.js`).
//!
//! What stands still is worked out once for a camera (`parts`), what lives is drawn over it (`draw_live`).
//!
//! **Threads.** `View::threads` says how many work on one picture. They live as long as one call, and the picture is the
//! same with any number. In its order stays what hangs on order: the triangles of a fill (at one depth the first wins;
//! each thread goes through all of them for its own rows), the colour that a point without cover takes from the one
//! before it (put right after the bands), the spilt light of the finish and the sums of a palette (one thread).
//!
//! **The next picture on another thread.** A game keeps two views, one that is shown and one for the next picture, and
//! moves the second to a worker. There `set_world`, `look` and `start` begin the picture and `advance` works on it, while
//! the first goes on with `draw_live` and `compose_into`; the worker sends the finished view back and the two change
//! places. Whoever calls holds its view alone (`&mut`); the `Work` goes with the view it was started on. The two share
//! only the still world and those who walk, which nobody changes (`Arc`): layers, maps, finish and palettes are each
//! view's own. A view that is given the same world, moment and `Show` again keeps its maps, so that another camera in the
//! same room costs only the picture. The styles and the size must be set on both.
use crate::crew;
use crate::fill::{Near, Scratch};
use crate::layer::{Layer, P0};
use crate::lens::Camera;
use crate::light::{Light, LitLamp, Moment};
use crate::math::{clamp, fixed, mix, V3};
use crate::mesh::When;
use crate::palette::PaletteChoice;
use crate::shade::{Shade, SIDES};
use crate::style::{Drawing, Style};
use crate::styles::{palette_for, style_for, LayerKind, Renderer, Styling, ViewKind};
use crate::world::World;
use std::sync::Arc;

mod areas;
mod cutting;
mod marks;
mod moving;
mod pane;
mod pictures;
mod seen;
pub mod sight;
mod steps;
#[cfg(test)]
mod alike;
#[cfg(test)]
mod tests;
mod window;

pub use cutting::{Cutting, NOTHING};
pub use marks::Marks;
use pane::Pane;
pub use pictures::Aside;
pub use seen::seen_in;
pub use sight::{Close, Fore, Sight};
pub use steps::{Parts, Work};
pub use window::Held;

/// A point of a composed picture: four bytes, red green blue and 255, or one word, 0x00RRGGBB.
trait Point: Copy + Send {
    fn of(rgb: [u8; 3]) -> Self;
    fn rgb(self) -> [u8; 3];
}
impl Point for [u8; 4] {
    fn of([r, g, b]: [u8; 3]) -> Self {
        [r, g, b, 255]
    }
    fn rgb(self) -> [u8; 3] {
        [self[0], self[1], self[2]]
    }
}
impl Point for u32 {
    fn of([r, g, b]: [u8; 3]) -> Self {
        u32::from_be_bytes([0, r, g, b])
    }
    fn rgb(self) -> [u8; 3] {
        let [_, r, g, b] = self.to_be_bytes();
        [r, g, b]
    }
}

/// The styles of both layers and what goes with them: the first argument of the mock-up's `View.styled`. The plain one
/// shows all colours as the light gives them.
#[derive(Clone, Debug)]
pub struct Styles {
    pub still: Style,
    pub live: Style,
    /// How much what lives stands out, 0 to 1.
    pub stand_out: f64,
    /// What is set for the palettes of the still and the live layer.
    pub palettes: [PaletteChoice; 2],
    /// Both layers share the first palette, made from what is seen in both (in the mock-up: both settings are the same
    /// object).
    pub one_palette: bool,
}
impl Default for Styles {
    fn default() -> Styles {
        Styles { still: Style::plain(), live: Style::plain(), stand_out: 0.0, palettes: Default::default(), one_palette: false }
    }
}
impl Styles {
    /// What a styling gives the two layers of a view (`stylesFor` of the mock-up's page). A palette asked for the first
    /// time is kept in the styling, hence `&mut`.
    pub fn of(styling: &mut Styling, view: ViewKind) -> Styles {
        let ids = LayerKind::ALL.map(|layer| Renderer::of(view, layer));
        let [still, mut live] = ids.map(|id| style_for(styling, id));
        // two things only what stands still has: light that spills, and a picture made fine and then small
        live.bloom = 0.0;
        if live.draw == Drawing::Fine {
            live.draw = Drawing::Pixels;
        }
        let palettes = ids.map(|id| palette_for(styling, id).clone());
        let [a, b] = ids.map(|id| styling.scope.place(id));
        Styles { still, live, stand_out: styling.stand_out(view), palettes, one_palette: a == b }
    }
}

/// How the still world is shown: the last argument of the mock-up's `View.setWorld`.
#[derive(Clone, Debug, PartialEq)]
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
    /// So many lamps light each of those who move point by point, the others all together (`paint::crowd`); `None`: all
    /// of them point by point, as in the mock-up.
    pub few: Option<usize>,
    /// Those who move and shall not be lost from sight, by the numbers of their things: what hides them shows their
    /// shape (`marks`).
    pub marks: Marks,
    /// Leaves are left out of the still picture; they throw their shadows all the same.
    pub bare: bool,
    /// How many metres count as seen where the camera looks (`Camera::seen`).
    pub span: f64,
    palettes: [PaletteChoice; 2],
    one_palette: bool,
    rough: bool,
    threads: usize,
    /// What `set_world` was asked last, and whether for a quick look.
    lit_for: Option<(Moment, Show, bool)>,
    /// The maps were made for a quick look.
    maps_rough: bool,
    /// For each part of the still world whether it is left out of the picture.
    hidden: Vec<bool>,
    /// The place and width the finer map of the sun was made for, as the bits of its numbers: the mock-up compares them
    /// as text, where -0.0 is not 0.0.
    near_for: Option<[u64; 4]>,
    /// Maps of those who move, kept to be used again.
    spare: Vec<Shade>,
    scratch: Scratch,
    /// This view draws windows of a wider picture (`hold`).
    held: Option<Held>,
    /// This view shows cuttings of others (`pane`).
    pane: Option<Pane>,
    /// Told the name of each step of the work when it ends: for whoever measures (`examples/speed.rs`).
    pub watch: Option<fn(&'static str)>,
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
                own_used: false,
                crowd: None,
                near_map: Shade::new(0),
                near_used: false,
                inside: false,
                stand_out: 0.0,
                close: Close::default(),
            },
            still: Layer::new(false),
            live: Layer::new(true),
            wind: 0.0,
            few: None,
            marks: Marks::default(),
            bare: false,
            span: 6.0,
            palettes: Default::default(),
            one_palette: false,
            rough: false,
            threads: 1,
            lit_for: None,
            maps_rough: false,
            hidden: Vec::new(),
            near_for: None,
            spare: Vec::new(),
            scratch: Scratch::default(),
            held: None,
            pane: None,
            watch: None,
        }
    }
    fn told(&self, step: &'static str) {
        if let Some(watch) = self.watch {
            watch(step);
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
        self.still.size(self.bw, self.bh, &still, rough);
        self.live.size(self.bw, self.bh, &s.live, rough);
        self
    }
    /// The most threads that work on a picture at once, this one among them; 1 when nobody says. The picture is the same
    /// with any number.
    pub fn threads(&mut self, n: usize) -> &mut View {
        self.threads = n.max(1);
        (self.still.threads, self.live.threads) = (self.threads, self.threads);
        self
    }
    /// Sets the still world and its light, and makes the maps of what the lights see. Call it again when something in the
    /// world, the hour or what is hidden has changed; turning the camera does not need it. What has not changed since the
    /// last call (the world is the same `Arc`) is not made again.
    pub fn set_world(&mut self, world: Arc<World>, moment: &Moment, show: &Show) -> &mut View {
        self.restore();
        let asked = Some((*moment, show.clone(), self.rough));
        let same = Arc::ptr_eq(&self.sight.world, &world);
        if same && self.lit_for == asked {
            return self;
        }
        if !same {
            self.still.forget();
            self.live.forget();
        }
        let light = Light::of(moment);
        let hidden: Vec<bool> = world.part_tag.iter().map(|tag| show.hide.contains(tag)).collect();
        // the same solids stand in the light: a map that looks from where it did shows what it did
        let kept = same && self.lit_for.is_some() && hidden == self.hidden;
        if !kept || light.dir != self.sight.light.dir {
            self.near_for = None;
        }
        (self.lit_for, self.hidden, self.maps_rough) = (asked, hidden, self.rough);
        let (threads, s) = (self.threads, &mut self.sight);
        s.world = Arc::clone(&world);
        s.light = light;
        s.inside = show.inside;
        let n = if self.rough { 1024 } else { 2048 };
        if self.held.is_none() && s.sun_map.n != n {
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
        for (map, dir, step) in [(&mut s.sun_map, light.dir, "map of the sun"), (&mut s.sky_map, [0.0, 1.0, 1e-4], "map of the sky")] {
            let before = (map.t.clone(), map.n);
            match &self.held {
                None => map.fit(dir, lo, hi),
                Some(h) => map.over(dir, h.at, if step == "map of the sky" { window::SKY } else { h.metre }, h.lo, h.hi),
            };
            if !kept || (&map.t, map.n) != (&before.0, before.1) {
                map.draw(threads, &world, &world.lumps, &solid, None, &mut self.scratch);
            }
            self.watch.inspect(|w| w(step));
        }
        let window = light.day * moment.weather.sky();
        let mut old = std::mem::take(&mut s.lamps);
        for l in world.lamps.iter().filter(|l| self.held.as_ref().is_none_or(|h| h.near(l))) {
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
        let points = |l: &LitLamp| match l.lamp.when {
            _ if self.held.as_ref().is_some_and(|h| h.lamps.is_some()) => self.held.as_ref().and_then(|h| h.lamps).unwrap_or(128),
            When::Day => 128,
            _ if l.k > 0.8 => 384,
            _ => 256,
        };
        // first each lamp takes the maps it had, then the others take what is left to draw on
        let mut anew = Vec::new();
        let strong = |l: &LitLamp| self.held.as_ref().is_none_or(|h| l.lamp.strength * l.lamp.reach >= h.least);
        for l in s.lamps.iter_mut().filter(|l| strong(l)).take(most) {
            let mine = |o: &LitLamp| kept && o.lamp.p == l.lamp.p && o.lamp.reach == l.lamp.reach && o.lamp.when == l.lamp.when && o.maps.first().is_some_and(|m| m.n == points(l));
            match old.iter().position(mine) {
                Some(i) => l.maps = old.swap_remove(i).maps,
                None => anew.push(l),
            }
        }
        let mut jobs = Vec::new();
        for l in anew {
            let (n, lamp) = (points(l), l.lamp);
            let free = old.iter().position(|o| o.maps.first().is_some_and(|m| m.n == n));
            l.maps = free.map_or_else(|| (0..6).map(|_| Shade::new(n)).collect(), |i| old.swap_remove(i).maps);
            jobs.extend(l.maps.iter_mut().zip(SIDES).map(|(map, side)| (map, side, lamp)));
        }
        crew::each(threads, jobs, Scratch::default, |scratch, (map, side, lamp)| {
            let near = if lamp.when == When::Always { 0.05 } else { 0.55 };
            map.aim(lamp.p, side, 95.0, near).draw(1, &world, &world.lumps, &solid, Some(Near { p: lamp.p, r: lamp.reach }), scratch);
        });
        drop(solid);
        self.told("maps of lamps");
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
        if self.held.is_some() || self.maps_rough || s.light.sun[0] < 0.03 {
            return;
        }
        let a = t.at;
        let r = clamp(self.span * if t.flat { self.bw as f64 / self.bh as f64 * 0.62 } else { 1.0 }, 3.0, 14.0);
        s.near_used = true;
        let made_for = Some([a[0], a[1], a[2], r].map(|x| fixed(x, 1).to_bits()));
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
        s.near_map.fit(s.light.dir, lo, hi).draw(self.threads, &s.world, &s.world.lumps, &solid, None, &mut self.scratch);
    }
    /// Whether there is no picture to work on: a window without a size, or no style yet.
    fn no_picture(&self) -> bool {
        self.still.out.is_empty() || self.live.out.is_empty()
    }
    /// Which thing is at a place of the screen; `None` for the ground and the sky.
    pub fn at(&self, x: f64, y: f64) -> Option<Spot> {
        if self.no_picture() {
            return None;
        }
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
    /// Both layers in one picture, as large as the screen: four bytes a point. Black where the layers do not reach, after
    /// `resize` and before `styled`.
    pub fn compose(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.compose_into(&mut out);
        out
    }
    /// The same into a buffer that is kept from picture to picture, which saves asking for room each time.
    pub fn compose_into(&self, out: &mut Vec<u8>) {
        out.resize(self.bw * self.bh * 4, 0);
        if self.no_picture() {
            out.fill(0);
            return;
        }
        self.compose_rows(out.as_chunks_mut::<4>().0, self.bw);
    }
    /// The same as words, one a point, 0x00RRGGBB, into rows of a caller's buffer: row `y` of the screen begins at
    /// `out[y * stride]`, `stride` at least `bw`. What lies between the rows is left as it was.
    pub fn compose_words(&self, out: &mut [u32], stride: usize) {
        if self.bw == 0 || self.bh == 0 {
            return;
        }
        assert!(stride >= self.bw, "rows of the buffer are narrower than the screen");
        if self.no_picture() {
            out[..(self.bh - 1) * stride + self.bw].chunks_mut(stride).for_each(|row| row[..self.bw].fill(0));
            return;
        }
        self.compose_rows(out, stride);
    }
    /// The whole screen into rows `stride` points apart.
    fn compose_rows<P: Point>(&self, out: &mut [P], stride: usize) {
        let (w, h) = (self.bw, self.bh);
        if w == 0 || h == 0 {
            return;
        }
        let threads = crew::worth(self.threads, w * h, 100_000);
        let rows = crew::rows_of(threads, h);
        let bands = out[..(h - 1) * stride + w].chunks_mut(rows * stride);
        crew::each(threads, bands.enumerate().collect(), || (), |_, (n, band): (usize, &mut [P])| {
            let mut shown = None;
            for row in 0..band.len().div_ceil(stride) {
                let y = n * rows + row;
                let (before, now) = band.split_at_mut(row * stride);
                // a point of a layer may be some rows of the screen high
                let from = [&self.still, &self.live].map(|l| y / l.point);
                if shown == Some(from) {
                    now[..w].copy_from_slice(&before[(row - 1) * stride..][..w]);
                } else {
                    self.compose_row(from, &mut now[..w]);
                }
                shown = Some(from);
            }
        });
    }
    /// One row of the screen, from these rows of the layers.
    fn compose_row<P: Point>(&self, from: [usize; 2], out: &mut [P]) {
        out.fill(P::of([0; 3]));
        for (l, y) in [&self.still, &self.live].into_iter().zip(from).filter(|(l, y)| *y < l.rows) {
            let points = &l.out.as_chunks::<4>().0[y * l.cols..(y + 1) * l.cols];
            for (out, &[r, g, b, a]) in out.chunks_mut(l.point).zip(points) {
                match a {
                    0 => {}
                    255 => out.fill(P::of([r, g, b])),
                    _ => {
                        let a = f64::from(a) / 255.0;
                        for o in out {
                            let of = |under: u8, over: u8| crate::layer::byte(mix(f64::from(under), f64::from(over), a));
                            let [u, v, w] = o.rgb();
                            *o = P::of([of(u, r), of(v, g), of(w, b)]);
                        }
                    }
                }
            }
        }
    }
}
