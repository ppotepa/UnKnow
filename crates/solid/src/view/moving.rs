//! What moves: a world of its own (people, a lid that opens), drawn into both layers (`drawLive` of the mock-up's
//! `View`). Only what it and its shadows touch is worked out again.
use super::areas::{cover, joined, Cast};
use super::{clear, View};
use crate::crew;
use crate::fill::{Fill, Scratch, Touched};
use crate::layer::{Area, Layer, CONTACT, P0};
use crate::light::{Light, LitLamp};
use crate::math::{add, clamp, len, mix, mul, sub, RAD, V3};
use crate::mesh::When;
use crate::paint::{self, crowd::Crowd};
use crate::shade::Shade;
use crate::world::{Lump, World};
use std::sync::Arc;

/// Lamps that show who moves against the ground, and maps of those who move.
const LAMPS: usize = 3;
const MAPS: usize = 6;

fn corners(l: &Lump) -> [V3; 8] {
    std::array::from_fn(|c| std::array::from_fn(|a| if c & (1 << a) != 0 { l.hi[a] } else { l.lo[a] }))
}

/// Whether one who moves stands in the sun: any of 27 places in the box round them.
fn sunny(l: &Lump, sun: &Shade) -> bool {
    (0..27).any(|n| {
        let part = |k: i32| f64::from(k % 3) / 2.0;
        sun.open(mix(l.lo[0], l.hi[0], part(n)), mix(l.lo[1] + 0.05, l.hi[1], part(n / 3)), mix(l.lo[2], l.hi[2], part(n / 9)), 0.05, 1.0) > 0.0
    })
}

/// How far a place is from the nearest point of the box round a lump.
fn away(p: V3, l: &Lump) -> f64 {
    len(std::array::from_fn(|a| (l.lo[a] - p[a]).max(p[a] - l.hi[a]).max(0.0)))
}

/// Where the shadow `bit` of a lump can fall on a layer: the outline round the box of the body and its shadow on the
/// ground, `to` telling where a corner's shadow falls. `None` when it lies outside the picture.
fn throw_on(layer: &Layer, l: &Lump, bit: u8, to: &dyn Fn(V3) -> V3) -> Option<Cast> {
    let (mut x0, mut x1, mut y0, mut y1, mut wide) = (1e9_f64, -1e9_f64, 1e9_f64, -1e9_f64, false);
    let mut places = Vec::with_capacity(16);
    for p in corners(l) {
        let both = [p, to(p)];
        for &g in if bit == CONTACT { &both[1..] } else { &both[..] } {
            let Some(s) = layer.t.see(g) else {
                wide = true;
                continue;
            };
            let (x, y) = (s[0] / layer.q as f64 / layer.k as f64, s[1] / layer.q as f64 / layer.k as f64);
            places.push([x, y]);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    let (w, h) = (layer.cols as f64, layer.rows as f64);
    if wide {
        (x0, y0, x1, y1) = (0.0, 0.0, w, h);
    }
    if x1 < 0.0 || y1 < 0.0 || x0 > w || y0 > h {
        return None;
    }
    let on = |v: f64, most: f64| clamp(v, 0.0, most - 1.0) as usize;
    Some(Cast { area: [on(x0.floor() - 5.0, w), on(y0.floor() - 5.0, h), on(x1.ceil() + 5.0, w), on(y1.ceil() + 5.0, h)], places, wide, bit })
}

/// All places of a layer where a shadow of those who move can fall. `sun`: for each lump whether it stands in the sun.
fn casts(layer: &Layer, movers: &World, sun: &[bool], light: &Light, lamps: &[LitLamp]) -> Vec<Cast> {
    let mut out = Vec::new();
    for (n, l) in movers.lumps.iter().enumerate().filter(|(_, l)| !l.quiet) {
        if sun[n] {
            out.extend(throw_on(layer, l, 1, &|p| sub(p, mul(light.dir, clamp(p[1] / light.dir[1], 0.0, 9.0)))));
        }
        let beside = |p: V3, a: usize| p[a] + if p[a] > (l.lo[a] + l.hi[a]) / 2.0 { 0.1 } else { -0.1 };
        out.extend(throw_on(layer, l, CONTACT, &|p| [beside(p, 0), l.lo[1], beside(p, 2)]));
        for lit in lamps.iter().filter(|lit| lit.who.contains(&n)) {
            out.extend(throw_on(layer, l, lit.bit, &|p| {
                let d = sub(p, lit.lamp.p);
                add(p, mul(d, if d[1] < -0.02 { clamp(-p[1] / d[1], 0.0, 2.5) } else { 2.5 }))
            }));
        }
    }
    out
}

impl View {
    /// Draws what moves over both layers. `clock` in seconds, for the wind. `None`: only takes away what was drawn.
    pub fn draw_live(&mut self, movers: Option<Arc<World>>, clock: f64) -> &mut View {
        if self.no_picture() {
            return self;
        }
        self.restore();
        self.leaves_shown();
        if self.wind > 0.0 {
            paint::sway(&mut self.still, &self.sight, clock, self.wind);
        }
        let Some(movers) = movers.filter(|m| m.nt() > 0) else {
            return self;
        };
        self.told("  taken away, wind");
        self.sight.movers = Some(Arc::clone(&movers));
        // who stands in the sun throws a shadow in it
        let light = self.sight.light;
        let sun: Vec<bool> = movers.lumps.iter().map(|l| !l.quiet && light.sun[0] >= 0.03 && sunny(l, &self.sight.sun_map)).collect();
        self.see_from_sun(&movers, &sun, light.dir);
        self.see_from_lamps(&movers);
        self.sight.crowd = self.few.map(|few| Crowd::of(&self.sight, &movers, &sun, few, self.live.style.fill));
        self.told("  maps of who moves");

        let lens = self.live.t.clone();
        let fill = Fill { world: &movers, lumps: &movers.lumps, lens: &lens, w: self.live.w, h: self.live.h, mark: P0, skip: None, near: None, only: None };
        fill.place(self.threads, &mut self.scratch, true);
        let boxes = fill.boxes(&self.scratch);
        let loaded = self.make_room(&boxes);
        let b = &mut self.live;
        let touched = fill.placed(self.threads, &self.scratch, false, &mut b.key, Some(&mut b.ids));
        let wider = 2 + b.style.outline.ceil() as i64;
        b.bodies = joined(touched.iter().filter(|(_, t)| t.any()).map(|(_, t)| b.area([t.x0, t.y0, t.x1, t.y1], wider)).collect());
        self.watch.inspect(|w| w("  fill"));
        for layer in [&mut self.still, &mut self.live] {
            // a live layer without colours of its own shows nothing that a shadow could fall on
            let casts = if layer.raw.is_empty() { Vec::new() } else { casts(layer, &movers, &sun, &light, &self.sight.lamps) };
            // the live layer's `bodies` is empty in the still one
            layer.touched = joined(casts.iter().map(|c| c.area).chain(layer.bodies.iter().copied()).collect());
            for &[x0, y0, x1, y1] in &layer.touched {
                for y in y0..=y1 {
                    layer.mask[y * layer.cols + x0..=y * layer.cols + x1].fill(0);
                }
            }
            for cast in &casts {
                cover(&mut layer.mask, layer.cols, cast);
            }
        }
        for area in if loaded.is_empty() { self.live.bodies.clone() } else { loaded } {
            self.live.outline(&self.sight, area);
        }
        for n in 0..self.live.bodies.len() {
            self.live.mark_bodies(self.live.bodies[n]);
        }
        self.told("  masks, outline");
        for layer in [&mut self.still, &mut self.live] {
            paint::prepare(layer, &self.sight);
            let (touched, bodies) = (layer.touched.clone(), layer.bodies.clone());
            paint::moved(layer, &self.sight, &touched, &bodies);
        }
        self.told("  painter");
        self.show_marked(&movers, &boxes);
        self
    }
    /// What the sun sees of those who move, for the shadows they throw: flames and the leaves of doors have no part in
    /// it, and the map is fitted to the others. It is drawn only when the painter will ask it; else it keeps what it has.
    fn see_from_sun(&mut self, movers: &World, sun: &[bool], dir: V3) {
        let cast: Vec<Lump> = movers.lumps.iter().filter(|l| !l.quiet).cloned().collect();
        self.sight.own_used = !cast.is_empty() && (self.few.is_none() || sun.contains(&true));
        if !self.sight.own_used {
            return;
        }
        let (mut lo, mut hi) = (cast[0].lo, cast[0].hi);
        for l in &cast {
            for a in 0..3 {
                (lo[a], hi[a]) = (lo[a].min(l.lo[a]), hi[a].max(l.hi[a]));
            }
        }
        let skip = |_p: usize, m: usize| clear(movers, m);
        self.sight.own.fit(dir, lo, hi).draw(self.threads, movers, &cast, &skip, None, &mut self.scratch);
    }

    /// Those who move may cover the finer points of these boxes: a pane takes there what stands still from its cuttings,
    /// and gives the boxes; a layer that keeps no second copy puts aside what will be covered.
    fn make_room(&mut self, boxes: &[(usize, Touched)]) -> Vec<Area> {
        if self.pane.is_none() && !self.live.key0.is_empty() {
            return Vec::new();
        }
        let l = &self.live;
        // corners darken what stands sixteen hundredths of a metre away
        let round = if self.pane.is_some() { 5 + l.style.outline.ceil() as i64 + (0.16 * l.t.s / l.q as f64).ceil() as i64 } else { 0 };
        let areas = joined(boxes.iter().filter(|(_, t)| t.any()).map(|(_, t)| l.area([t.x0, t.y0, t.x1, t.y1], round)).collect());
        for &area in &areas {
            if self.pane.is_some() {
                self.load(area);
            } else {
                self.live.put_aside(area);
            }
        }
        if self.pane.is_some() {
            areas
        } else {
            Vec::new()
        }
    }

    /// Nothing moves any more: the maps the lamps had of it go back to be used again.
    pub(super) fn forget_movers(&mut self) {
        (self.sight.movers, self.sight.crowd, self.sight.own_used) = (None, None, false);
        for l in &mut self.sight.lamps {
            self.spare.append(&mut l.live);
            l.who.clear();
        }
    }
    /// Takes away what the last moment drew.
    pub(super) fn restore(&mut self) {
        self.forget_movers();
        for l in [&mut self.still, &mut self.live] {
            for [x0, y0, x1, y1] in std::mem::take(&mut l.touched) {
                for y in y0..=y1 {
                    let row = (y * l.cols + x0) * 4..(y * l.cols + x1 + 1) * 4;
                    match l.base.get(row.clone()) {
                        Some(base) => l.out[row].copy_from_slice(base),
                        None => l.out[row].fill(0),
                    }
                }
            }
        }
        for area in self.live.put_back() {
            self.live.outline(&self.sight, area);
        }
        let b = &mut self.live;
        for area in std::mem::take(&mut b.bodies) {
            let [x0, y0, x1, y1] = area;
            if b.key0.is_empty() {
                // a pane has nothing there but who moves
                for y in y0 * b.q..if self.pane.is_some() { (y1 + 1) * b.q } else { 0 } {
                    b.ids[y * b.w + x0 * b.q..y * b.w + (x1 + 1) * b.q].fill(-1);
                    b.part[y / b.q * b.cols + x0..=y / b.q * b.cols + x1].fill(-1);
                }
                continue;
            }
            for y in y0 * b.q..(y1 + 1) * b.q {
                let row = y * b.w + x0 * b.q..y * b.w + (x1 + 1) * b.q;
                b.key[row.clone()].copy_from_slice(&b.key0[row.clone()]);
                b.ids[row.clone()].copy_from_slice(&b.ids0[row]);
            }
            b.outline(&self.sight, area);
        }
    }

    /// The lamps near those who move see each of them against the ground: three lamps at most, the strongest first. Each
    /// is asked about each body by itself; the maps are drawn side by side.
    fn see_from_lamps(&mut self, movers: &World) {
        let s = &mut self.sight;
        let least = if s.light.day > 0.5 && !s.inside { 1e9 } else { 0.09 };
        let (mut mine, mut n) = (0, 0);
        // the maps to draw: of which lamp, of which lump
        let mut jobs = Vec::new();
        for (at, lit) in s.lamps.iter_mut().enumerate() {
            let (p, reach) = (lit.lamp.p, lit.lamp.reach);
            if lit.maps.is_empty() || lit.lamp.when == When::Day || mine >= LAMPS {
                continue;
            }
            let before = n;
            for (who, l) in movers.lumps.iter().enumerate().filter(|(_, l)| !l.quiet) {
                if n >= MAPS || away(p, l) > reach {
                    continue;
                }
                let e = sub(mul(add(l.lo, l.hi), 0.5), p);
                let (f, wide) = (len(e), len(sub(l.hi, l.lo)) / 2.0);
                let d = f64::max(0.4, f - wide * 0.6);
                let near = d / reach;
                let much = 1.0 - near * near;
                if f < wide * 1.02 || d > reach || lit.k * (much * much) / (1.0 + d * d * 0.16) < least {
                    continue;
                }
                n += 1;
                let mut map = self.spare.pop().unwrap_or_else(|| Shade::new(160));
                map.aim(p, e, f64::min(150.0, 2.2 * (wide / f).asin() / RAD), 0.05);
                jobs.push((at, who, map));
            }
            if n > before {
                lit.bit = 2 << mine;
                mine += 1;
            }
        }
        crew::each(self.threads, jobs.iter_mut().collect(), Scratch::default, |scratch, (_, who, map): &mut (usize, usize, Shade)| {
            let skip = |_p: usize, m: usize| clear(movers, m);
            map.draw(1, movers, &movers.lumps[*who..=*who], &skip, None, scratch);
        });
        for (at, who, map) in jobs {
            s.lamps[at].live.push(map);
            s.lamps[at].who.push(who);
        }
    }
}
