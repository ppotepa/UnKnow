//! What a layer needs to colour its points in the style at work (`Layer.painter` of `paint.js`): `point` gives the
//! colour of a point and how much it covers, `less` a colour without the light that those who move take away.
use super::lines::Desk;
use super::lit::{Fresh, KnownLights};
use super::marks::{banded, bayer, marked, strokes};
use super::sky::sky_into;
use super::surface::{Faces, Side, Tint};
use super::TALL;
use crate::layer::{Layer, CONTACT, MOVING_PART, P0, SKIN};
use crate::lens::Lens;
use crate::light::LitLamp;
use crate::math::{add, app, clamp, hash, mix, mul, step, unit, TAU, V3};
use crate::mesh::{Hit, Stuff};
use crate::shade::Shade;
use crate::style::{Drawing, Edges, Style};
use crate::view::{Close, Sight};
use crate::world::Lump;

/// The colour of ink.
pub(crate) const LINE: V3 = [18.0, 14.0, 20.0];

/// A layer, what it is lit by, and the numbers that are the same for all its points. It only reads, so that several
/// threads may ask one painter; what is written while a point is worked out is in the `Desk`.
pub(super) struct Painter<'a> {
    pub layer: &'a Layer,
    pub sight: &'a Sight,
    pub style: &'a Style,
    still: Side<'a>,
    movers: Option<Side<'a>>,
    /// Points are averaged; else they vote.
    pub smooth: bool,
    /// The light that shapes a thing, in the space of the view: the sun's side by day, else from above and before.
    pub key: V3,
    /// Halfway between that light and the eye.
    pub gleam: V3,
    /// How wide the soft edges of shadows are; 0: not soft.
    pub blur: f64,
    /// How much what lives stands out; 0 in the still layer.
    pub lift: f64,
    /// How dark a cast shadow is, held to what the sums can take.
    pub deep: f64,
    pub bias: f64,
    /// The finer map of the sun, with its bias.
    pub near: Option<(&'a Shade, f64)>,
    /// Points of the layer to a metre at the place looked at.
    pub metre: f64,
    /// Triangles before this one do not belong to the layer.
    pub from: i32,
    /// The width of the line outside, 0 for none.
    pub rim_line: f64,
    /// For each number of `bayer` how far the places asked for a soft shadow are turned: cosine and sine.
    turns: [[f64; 2]; 16],
    /// How thick the air is where the picture is flat and has no distance.
    air: f64,
    /// Where each of those who move touches the floor; empty unless `quick`.
    feet: Vec<Foot>,
    /// The lamps that see somebody move.
    seeing: Vec<&'a LitLamp>,
}

/// Where one who moves stands: the height of the floor, the middle, and how far round it the floor is darker.
struct Foot {
    floor: f64,
    mid: [f64; 2],
    wide: [f64; 2],
    /// The box of finer points of the layer outside which no point lies on that floor: `[x0, y0, x1, y1]`.
    area: [f64; 4],
}
impl Foot {
    fn of(l: &Lump, lens: &Lens) -> Foot {
        let (floor, mid, wide) = (l.lo[1], [0, 2].map(|a| (l.lo[a] + l.hi[a]) / 2.0), [0, 2].map(|a| (l.hi[a] - l.lo[a]) * 0.42 + 0.05));
        let mut area = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for c in 0..8 {
            let side = |bit: usize| if c & bit != 0 { 1.0 } else { -1.0 };
            let Some([x, y, _]) = lens.see([mid[0] + side(1) * wide[0] * 1.26, floor + side(2) * 0.12, mid[1] + side(4) * wide[1] * 1.26]) else {
                // a corner behind the eye: the box may cover any point
                area = [f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY];
                break;
            };
            // a point to spare for the last bits of the numbers
            area = [area[0].min(x - 1.0), area[1].min(y - 1.0), area[2].max(x + 1.0), area[3].max(y + 1.0)];
        }
        Foot { floor, mid, wide, area }
    }
}

/// A point's nearest place: what light, corners and lines are asked for.
pub(super) struct Place {
    pub at: V3,
    pub slope: V3,
    /// It belongs to what moves.
    pub moving: bool,
    /// The triangle.
    pub id: i32,
    pub part: i32,
    pub u: f64,
    pub w: f64,
    /// Its distance from the eye.
    pub depth: f64,
}

/// How much of a colour is lost to the air so many metres away.
fn thick(far: f64, fog: f64, flat: bool) -> f64 {
    1.0 - (-f64::max(0.0, far) * fog * 0.02 - if flat { fog * 0.09 } else { 0.0 }).exp()
}
fn turned(spin: f64) -> [f64; 2] {
    [spin.cos(), spin.sin()]
}
fn soft_top(v: f64) -> f64 {
    if v < 1.0 {
        v
    } else {
        1.0 + 0.42 * (1.0 - (1.0 - v).exp())
    }
}
fn bright(c: V3) -> f64 {
    c[0] * 0.35 + c[1] * 0.45 + c[2] * 0.2
}

impl<'a> Painter<'a> {
    /// `quick`: shadows without soft edges, where only it counts how much light is left.
    pub fn new(layer: &'a Layer, sight: &'a Sight, quick: bool) -> Painter<'a> {
        let (style, light, live) = (&layer.style, &sight.light, layer.live);
        let toward = unit(add(mul(light.dir, if light.up { 0.75 } else { 0.3 }), [-0.15, 0.55, 0.35]));
        let key = app(&layer.t.r, toward);
        Painter {
            layer,
            sight,
            style,
            still: Side::new(&sight.world, &layer.tones.still),
            movers: sight.movers.as_ref().map(|m| Side::new(m, &layer.tones.movers)),
            smooth: style.draw != Drawing::Pixels,
            key,
            gleam: unit(add(key, [0.0, 0.0, 1.0])),
            blur: if style.blur > 0.3 && !quick { style.blur } else { 0.0 },
            lift: if live { sight.stand_out } else { 0.0 },
            deep: clamp(style.cast, 0.0, 1.5),
            bias: 0.02 + 0.6 / sight.sun_map.t.s,
            near: sight.near().map(|n| (n, 0.012 + 0.7 / n.t.s)),
            metre: layer.t.s / layer.q as f64,
            from: if live { sight.world.use_from.min(P0 as usize) as i32 } else { 0 },
            rim_line: if live && style.edges != Edges::None { style.outline } else { 0.0 },
            air: thick(0.0, light.fog, true),
            feet: sight.movers.iter().filter(|_| quick).flat_map(|m| m.lumps.iter().filter(|l| !l.quiet).map(|l| Foot::of(l, &layer.t))).collect(),
            seeing: sight.lamps.iter().filter(|l| !l.live.is_empty()).collect(),
            turns: std::array::from_fn(|n| turned(n as f64 / 16.0 * TAU)),
        }
    }

    /// The world a triangle belongs to and its number there.
    fn side(&self, id: i32) -> (&Side<'a>, usize) {
        match &self.movers {
            Some(m) if id >= P0 => (m, (id - P0) as usize),
            _ => (&self.still, id as usize),
        }
    }
    fn part_of(&self, id: i32) -> i32 {
        let (side, t) = self.side(id);
        i32::from(side.world.tp[t]) + if id >= P0 { MOVING_PART } else { 0 }
    }
    /// Whether the `k` by `k` finer points from `x`, `y` on all show one part in one material, or all nothing.
    pub(super) fn alike(&self, x: usize, y: usize, k: usize) -> bool {
        let l = self.layer;
        let what = |id: i32| {
            (id >= self.from).then(|| {
                let (side, t) = self.side(id);
                (side.world.tp[t], side.world.tm[t], id >= P0)
            })
        };
        let first = l.ids[y * l.w + x];
        let one = what(first);
        (0..k).all(|b| l.ids[(y + b) * l.w + x..][..k].iter().all(|&id| id == first || what(id) == one))
    }
    /// The material of a triangle, before a texture names another.
    pub(super) fn tint_of(&self, id: i32) -> Tint<'a> {
        let (side, t) = self.side(id);
        side.tint(usize::from(side.world.tm[t]))
    }
    /// How far the places asked for a soft shadow are turned at a point, so that no steps show: cosine and sine. The point
    /// is counted in the whole picture, so that windows of it meet.
    fn spin_at(&self, x: usize, y: usize) -> [f64; 2] {
        if self.blur != 0.0 && self.layer.k > 1 {
            let [x, y] = [(x, 0), (y, 1)].map(|(v, n)| (v as i64 + self.layer.first[n] * self.layer.k as i64) as f64);
            turned(hash(x * 1.37 + y * 311.7) * TAU)
        } else {
            self.turns[bayer(x, y) as usize]
        }
    }

    /// The slope and the material of what stands still at a finer point, the `o`-th of the layer.
    pub fn slope_at(&self, faces: &mut Faces, px: usize, py: usize, o: usize) -> Option<(V3, Stuff)> {
        let l = self.layer;
        let t = usize::try_from(l.ids[o]).ok()?;
        let face = faces.of(&self.still, t, l.ids[o], self.style.facets != 0.0);
        let spot = self.read(&self.still, face, t, l.t.place(px as f64 + 0.5, py as f64 + 0.5, f64::from(l.key[o])));
        Some((spot.slope, self.still.tint(spot.m).m.kind))
    }

    /// The colour of a point into `c`, 0 to 255; gives how much it covers: 0 to 255, `SKIN` for skin. At 0 the colour
    /// is left as it was.
    pub fn point(&self, desk: &mut Desk<'a>, x: usize, y: usize, c: &mut V3) -> f64 {
        let (l, q) = (self.layer, self.layer.q);
        let n2 = q * q;
        let (mut n, mut best, mut nearest) = (0, 0, -1e9_f32);
        desk.ids.clear();
        for b in 0..q {
            for a in 0..q {
                let s = (y * q + b) * l.w + x * q + a;
                let id = if l.ids[s] < self.from { -1 } else { l.ids[s] };
                desk.ids.push(id);
                if id < 0 {
                    continue;
                }
                n += 1;
                if l.key[s] > nearest {
                    (nearest, best) = (l.key[s], b * q + a);
                }
            }
        }
        let few = if l.live && !self.smooth { n * 2 < n2 + usize::from(q == 1) && !(q == 1 && n > 0) } else { n == 0 };
        if few {
            if l.live {
                return self.edge(x, y, c);
            }
            *c = self.sky(x, y);
            return 255.0;
        }
        let same = n == n2 && {
            let (first, part) = (desk.ids[0], self.part_of(desk.ids[0]));
            desk.ids[1..].iter().all(|&id| id == first || self.part_of(id) == part)
        };
        let place = self.look(desk, x, y, same, best);
        // the material most of the finer points have
        let (mut most, mut tint, picks) = (0.0, desk.picks[0].0, &desk.picks);
        for (one, _) in picks {
            let much: f64 = picks.iter().filter(|(p, _)| p.is(one)).map(|(p, _)| if p.m.weight == 0.0 { 1.0 } else { p.m.weight }).sum();
            if much > most {
                (most, tint) = (much, *one);
            }
        }
        let (mut sum, mut count) = (0.0, 0.0);
        for (_, v) in picks.iter().filter(|(p, _)| p.is(&tint)) {
            sum += f64::from(*v);
            count += 1.0;
        }
        self.colour(desk, x, y, &place, tint, sum / count, same, c);
        if l.live && self.smooth && n < n2 {
            let f = n as f64 / n2 as f64;
            let a = f * 255.0;
            if self.rim_line != 0.0 {
                let inside = *c;
                let b = self.edge(x, y, c);
                if b != 0.0 {
                    *c = std::array::from_fn(|k| mix(c[k], inside[k], f));
                    return a.max(b);
                }
            }
            return a;
        }
        if tint.m.kind == Stuff::Skin {
            f64::from(SKIN)
        } else {
            255.0
        }
    }

    /// The sky behind a point.
    fn sky(&self, x: usize, y: usize) -> V3 {
        let (t, q) = (&self.layer.t, self.layer.q);
        if t.flat {
            return sky_into([0.0, 0.1, 0.0], &self.sight.light, x, y);
        }
        let far = t.place((x * q) as f64 + 0.5, (y * q) as f64 + 0.5, 0.01);
        let d = [far[0] - t.eye[0], far[1] - t.eye[1], far[2] - t.eye[2]];
        let r = 1.0 / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        sky_into([d[0] * r, d[1] * r, d[2] * r], &self.sight.light, x, y)
    }

    /// Asks the finer points of a point (`desk.ids`) for their materials and how light shapes them, into `desk.picks`,
    /// and gives the place that stands for all of them. `same`: all show one part, so that few have to be asked.
    fn look(&self, desk: &mut Desk<'a>, x: usize, y: usize, same: bool, best: usize) -> Place {
        let (l, t, q) = (self.layer, &self.layer.t, self.layer.q);
        let n2 = q * q;
        let ask = match same {
            false => n2,
            true if q > 1 && self.tint_of(desk.ids[0]).m.tex.is_some() => {
                // of people in a crowd as little is asked as of what stands still
                if l.live && (self.sight.crowd.is_none() || self.sight.close.whole) {
                    n2
                } else {
                    2
                }
            }
            true => 1,
        };
        desk.picks.clear();
        let mut place = None;
        for s in 0..ask {
            let k = match ask {
                _ if !same || ask == n2 => s,
                1 => (n2 - 1) / 2,
                _ => s * (n2 - 1),
            };
            let id = desk.ids[k];
            if id < 0 {
                continue;
            }
            let (px, py) = (x * q + k % q, y * q + k / q);
            let key = f64::from(l.key[py * l.w + px]);
            let pos = t.place(px as f64 + 0.5, py as f64 + 0.5, key);
            let (side, tri) = self.side(id);
            let face = desk.faces.of(side, tri, id, self.style.facets != 0.0);
            let spot = self.read(side, face, tri, pos);
            let base = side.tint(spot.m);
            let mut hit = Hit { m: spot.m - base.m.base, l: 0.0, px: self.breadth(t.depth(key)), x: pos[0], y: pos[1], z: pos[2] };
            let mut tint = base;
            if let Some(tex) = &base.m.tex {
                tex(spot.u, spot.w, &mut hit);
                tint = side.named(base, hit.m);
            }
            let moving = id >= P0;
            let mut v = self.shape(tint.m.kind, spot.slope, pos) + hit.l * self.style.texture;
            if moving && spot.turned < -0.3 {
                v *= 0.55;
            }
            desk.picks.push((tint, v as f32));
            if place.is_none() || !same && k == best {
                // the mock-up keeps this slope in 32 bits
                let slope = spot.slope.map(|v| f64::from(v as f32));
                place = Some(Place { at: pos, slope, moving, id, part: self.part_of(id), u: spot.u, w: spot.w, depth: t.depth(key) });
            }
        }
        place.unwrap_or(Place { at: [0.0; 3], slope: [0.0, 1.0, 0.0], moving: false, id: -1, part: 0, u: 0.0, w: 0.0, depth: t.dist })
    }
    /// How many metres a point of the layer covers at a distance from the eye.
    fn breadth(&self, depth: f64) -> f64 {
        if self.layer.t.flat {
            1.0 / self.metre
        } else {
            depth / (self.layer.t.dist * self.metre)
        }
    }

    /// From material and shape to the colour: light, corners, lines, tones, marks, air. `shape`: how light shapes it.
    #[allow(clippy::too_many_arguments)]
    fn colour(&self, desk: &mut Desk<'a>, x: usize, y: usize, p: &Place, tint: Tint<'a>, shape: f64, same: bool, c: &mut V3) {
        let (s, light, m) = (self.style, &self.sight.light, tint.m);
        let mpp = self.breadth(p.depth);
        let body = self.sight.crowd.as_ref().filter(|_| p.moving).and_then(|c| c.who((p.id - P0) as usize));
        // a person seen from near: what moves and is no thing of the world
        let person = p.moving && self.sight.movers.as_ref().is_some_and(|w| ((p.id - P0) as usize) < w.use_from);
        let close = if person { self.sight.close } else { Close::default() };
        let mut lit = match body {
            Some(body) => self.light_on(body, p.at, p.slope, tint.leafy(), self.spin_at(x, y), close.wrap),
            None => self.light_at(p.at, p.slope, tint.leafy(), self.spin_at(x, y), close.wrap),
        };
        if let Some(fore) = close.fore.filter(|_| !self.layer.t.flat) {
            let more = fore.strength * fore.falls(self.layer.t.eye, p.at, p.slope);
            lit.now = lit.now.map(|v| v * fore.keep + more);
        }
        let corner = self.corner(desk, x, y, p, mpp);
        let line = self.line(x, y, p, mpp);
        // light of the place: how strong it is goes over the colour, its hue with it; or it chooses the tone and only
        // its hue goes over
        let glows = m.glow != 0.0 && !(self.sight.inside && m.kind == Stuff::Glass);
        let glow = if glows { m.glow * if m.always { 1.0 } else { light.night } } else { 0.0 };
        let dim = 1.0 - 0.6 * s.corners * corner;
        let mut gain: V3 = lit.now.map(|e| soft_top(e * dim));
        let much = bright(gain);
        let mut by = 1.0;
        if s.in_tones != 0.0 {
            by = mix(1.0, mix(0.25, 1.12, much.min(1.0)), s.in_tones);
            let k = mix(1.0, (much * 1.5).min(1.0), 0.35);
            gain = gain.map(|g| mix(g, mix(1.0, g / much.max(0.05), 0.75) * k, s.in_tones));
        }
        let shaped = shape * (1.0 - 0.15 * s.corners * corner);
        let in_tone = |v: f64| (0.62 + (v - 0.62) * s.contrast) * by;
        let at = p.at;
        *c = if (self.smooth && !same || close.blend) && desk.picks.len() > 1 {
            let mut sum = [0.0; 3];
            for (tint, v) in &desk.picks {
                let one = tint.tones.at(banded(s, tint.m.kind, in_tone(f64::from(*v)), x, y) * (1.0 - line));
                sum = add(sum, one);
            }
            sum.map(|v| v / desk.picks.len() as f64)
        } else {
            let with_marks = marked(s, in_tone(shaped), at[0] / mpp + at[2] * 0.3 / mpp, (at[1] - at[2]) / mpp, mpp / TALL);
            tint.tones.at(banded(s, m.kind, with_marks, x, y) * (1.0 - line))
        };
        let shade = clamp(1.25 - much, 0.0, 1.0);
        if s.paper != 0.0 {
            let t = s.paper * step(0.12, 0.75, 1.0 - shade * 0.9) * (1.0 - line);
            *c = [mix(c[0], 242.0, t), mix(c[1], 234.0, t), mix(c[2], 216.0, t)];
        }
        if line != 0.0 && s.ink != 0.0 {
            let t = (s.ink * line * 1.25).min(1.0);
            *c = std::array::from_fn(|k| mix(c[k], LINE[k], t));
        }
        if s.hatch != 0.0 {
            let dark = clamp((shade + (0.62 - shaped) * 0.9) * 1.15 * s.hatch.max(1.0), 0.0, 1.0);
            let ink = s.hatch.min(1.0) * strokes(s, [p.u, p.w], p.moving, m.kind, dark, mpp);
            if ink > 0.0 {
                let own = tint.tones.at(0.12);
                *c = std::array::from_fn(|k| mix(c[k], mix(LINE[k] + 4.0, own[k], s.hatch_hue), ink * 0.88));
            }
        }
        *c = std::array::from_fn(|k| c[k] * gain[k]);
        if glow != 0.0 {
            *c = std::array::from_fn(|k| mix(c[k], (m.c[k] * 1.12 + 18.0).min(255.0), glow));
        }
        if light.fog > 0.0 {
            let t = if self.layer.t.flat { self.air } else { thick(p.depth - 3.0, light.fog, false) } * (1.0 - 0.6 * self.lift);
            *c = std::array::from_fn(|k| mix(c[k], light.mist[k], t));
        }
    }

    /// The feet that reach a row of the layer, for `less` on the points of that row.
    pub fn near_row(&self, y: usize, out: &mut Vec<u32>) {
        let f = self.layer.k * self.layer.q;
        let py = (y * f + (f >> 1)) as f64 + 0.5;
        out.clear();
        out.extend((0..).zip(&self.feet).filter(|(_, foot)| py >= foot.area[1] && py <= foot.area[3]).map(|(n, _)| n));
    }

    /// A colour of the still picture without the light that those who move take away at a point of the layer. `bits`:
    /// what its mask says may lie there; `kept`: what is known of the light of points, `fresh` takes what is found out
    /// anew. `desk.feet` is that of the row (`near_row`). False when nothing is taken.
    #[allow(clippy::too_many_arguments)]
    pub fn less(&self, x: usize, y: usize, bits: u8, desk: &mut Desk<'a>, kept: &KnownLights, fresh: &mut Fresh, c: &mut V3) -> bool {
        let (l, sight) = (self.layer, self.sight);
        let f = l.k * l.q;
        let (px, py) = (x * f + (f >> 1), y * f + (f >> 1));
        let j = py * l.w + px;
        let id = l.ids[j];
        if self.movers.is_none() || !(self.from..P0).contains(&id) {
            return false;
        }
        let at = l.t.place(px as f64 + 0.5, py as f64 + 0.5, f64::from(l.key[j]));
        let mut k = 1.0;
        if bits & CONTACT != 0 {
            for f in desk.feet.iter().map(|&n| &self.feet[n as usize]) {
                let across = px as f64 + 0.5;
                if across < f.area[0] || across > f.area[2] {
                    continue;
                }
                let (dy, dx, dz) = (at[1] - f.floor, at[0] - f.mid[0], at[2] - f.mid[1]);
                // from one and a quarter times its width on it darkens nothing
                if !(-0.12..=0.12).contains(&dy) || dx.abs() > f.wide[0] * 1.26 || dz.abs() > f.wide[1] * 1.26 {
                    continue;
                }
                let (a, b) = (dx / f.wide[0], dz / f.wide[1]);
                k *= 1.0 - 0.42 * self.style.corners.min(1.0) * (1.0 - step(0.35, 1.25, (a * a + b * b).sqrt()));
            }
        }
        let dark = bits & 1 != 0 && sight.own.meets(at[0], at[1] + 0.02, at[2], 0.03)
            || self.seeing.iter().any(|lamp| bits & lamp.bit != 0 && lamp.live.iter().any(|m| m.meets(at[0], at[1] + 0.02, at[2], 0.05)));
        if !dark {
            if k > 0.995 {
                return false;
            }
            *c = c.map(|v| v * k);
            return true;
        }
        let point = y * l.cols + x;
        let lit = match kept.get(point) {
            Some((known, lamps)) => self.light_with(at, known, lamps),
            None => {
                let face = desk.faces.of(&self.still, id as usize, id, self.style.facets != 0.0);
                let spot = self.read(&self.still, face, id as usize, at);
                let from = fresh.lamps.len();
                let known = self.known(at, spot.slope, self.still.tint(spot.m).leafy(), self.spin_at(x, y), &mut fresh.lamps);
                let lit = self.light_with(at, &known, &fresh.lamps[from..]);
                fresh.heads.push((point, known));
                lit
            }
        };
        *c = std::array::from_fn(|n| {
            let before = soft_top(lit.without[n]);
            c[n] * (k * (soft_top(lit.now[n]) / if before == 0.0 { 1.0 } else { before }))
        });
        true
    }
}
