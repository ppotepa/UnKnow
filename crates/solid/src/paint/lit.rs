//! The light that comes to a place, in colours (`lightAt` of the mock-up's painter).
use super::crowd::Body;
use super::painter::Painter;
use crate::light::LitLamp;
use crate::math::{add, mix, mul, step, V3};
use crate::mesh::When;
use crate::shade::Shade;

/// The light at a place.
pub(super) struct Lit {
    pub now: V3,
    /// As if those who move threw no shadow.
    pub without: V3,
}

/// Which of the six maps of a lamp sees a place that lies `-to` from it (the order of `shade::SIDES`).
pub(super) fn side_of([x, y, z]: V3) -> usize {
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    if ax >= ay && ax >= az {
        usize::from(x >= 0.0)
    } else if ay >= az {
        2 + usize::from(y >= 0.0)
    } else {
        4 + usize::from(z >= 0.0)
    }
}

/// The light at a place before those who move take of it: how much of the sun and of the sky's light comes there, and
/// how strong each lamp is. Where nothing moves it stays the same from moment to moment, so the layer keeps it for the
/// points that a shadow has crossed (`Layer::known`).
#[derive(Clone, Debug)]
pub struct Known {
    /// The slope of the place, and whether it is a leaf.
    pub slope: V3,
    pub leaf: bool,
    sun: f64,
    sky: f64,
    lamps: Box<[f64]>,
}

/// Adds the light of a lamp that is so strong at a place; those who move take of it.
fn add_lamp(lit: &mut Lit, [x, y, z]: V3, l: &LitLamp, mut k: f64) {
    if k <= 0.0 {
        return;
    }
    lit.without = add(lit.without, mul(l.lamp.color, k));
    for map in &l.live {
        k *= map.open(x, y, z, 0.05, 1.0);
    }
    lit.now = add(lit.now, mul(l.lamp.color, k));
}

/// A hand's breadth before a surface, where the maps are asked.
fn before(p: V3, n: V3) -> V3 {
    let o = 0.035;
    [p[0] + n[0] * o, p[1] + n[1] * o, p[2] + n[2] * o]
}

impl Painter<'_> {
    /// The light at `p` on a surface of slope `n`; `leaf`: it lets some light through. `spin` turns the places asked
    /// for a soft shadow: cosine and sine.
    pub(super) fn light_at(&self, p: V3, n: V3, leaf: bool, spin: [f64; 2]) -> Lit {
        let off = before(p, n);
        self.summed(off, n, leaf, self.sun_at(p, off, n, leaf, spin), |_, l| self.lamp_at(l, p, off, n, leaf, spin))
    }
    /// What of the light at a place does not hang on those who move.
    pub(super) fn known(&self, p: V3, slope: V3, leaf: bool, spin: [f64; 2]) -> Known {
        let off = before(p, slope);
        let [sun, sky] = self.sun_at(p, off, slope, leaf, spin);
        Known { slope, leaf, sun, sky, lamps: self.sight.lamps.iter().map(|l| self.lamp_at(l, p, off, slope, leaf, spin)).collect() }
    }
    /// `light_at` where it is known what comes there without those who move.
    pub(super) fn light_with(&self, p: V3, k: &Known) -> Lit {
        self.summed(before(p, k.slope), k.slope, k.leaf, [k.sun, k.sky], |i, _| k.lamps[i])
    }

    /// How much of the sun and of the light of the sky comes to a place, 0 to 1.
    fn sun_at(&self, p: V3, [x, y, z]: V3, n: V3, leaf: bool, spin: [f64; 2]) -> [f64; 2] {
        let (sight, light) = (self.sight, &self.sight.light);
        let open_sky = sight.sky_map.wide(p[0], p[1] + 0.05, p[2], 0.12);
        let d = n[0] * light.dir[0] + n[1] * light.dir[1] + n[2] * light.dir[2];
        if d <= -0.1 && !leaf {
            return [0.0, open_sky];
        }
        let (map, bias) = match self.near {
            Some((near, bias)) if near.holds(x, y, z) => (near, bias),
            _ => (&sight.sun_map, self.bias),
        };
        let still = if self.blur != 0.0 { map.soft_turned(x, y, z, bias, self.blur * 0.055, spin) } else { map.open(x, y, z, bias, 1.0) };
        [still, open_sky]
    }

    /// The light of the sun, the sky and all lamps together, `lamp` telling how strong each is; here those who move
    /// take of it. `off`: a hand's breadth before the surface.
    fn summed(&self, off: V3, n: V3, leaf: bool, sun: [f64; 2], lamp: impl Fn(usize, &LitLamp) -> f64) -> Lit {
        let mut lit = self.daylight(off, n, leaf, sun);
        for (i, l) in self.sight.lamps.iter().enumerate() {
            add_lamp(&mut lit, off, l, lamp(i, l));
        }
        self.lifted(lit)
    }
    /// The light at `p` on one of those who move, as `crowd` has it for the whole of them: the lamps that count most are
    /// asked here, the rest is one sum.
    pub(super) fn light_on(&self, body: &Body, p: V3, n: V3, leaf: bool, spin: [f64; 2]) -> Lit {
        let off = before(p, n);
        let (open_sky, others) = body.at(p[1], n);
        let still = if body.sunny { self.sun_at(p, off, n, leaf, spin)[0] } else { 0.0 };
        let mut lit = self.daylight(off, n, leaf, [still, open_sky]);
        for &i in &body.strong {
            let l = &self.sight.lamps[i];
            add_lamp(&mut lit, off, l, self.lamp_at(l, p, off, n, leaf, spin));
        }
        lit.now = add(lit.now, others);
        self.lifted(lit)
    }
    /// The light of the sun and the sky.
    fn daylight(&self, off: V3, n: V3, leaf: bool, [still, open_sky]: [f64; 2]) -> Lit {
        let (sight, light, [x, y, z]) = (self.sight, &self.sight.light, off);
        let d = n[0] * light.dir[0] + n[1] * light.dir[1] + n[2] * light.dir[2];
        let seen = if still > 0.0 && sight.own_used { still * sight.own.open(x, y, z, 0.03, 1.0) } else { still };
        let (a, g) = (mix(0.5, 1.0, open_sky) * (0.85 + 0.15 * n[1]), 0.6 + 0.4 * open_sky);
        let shaped = if leaf { mix(0.75, 1.0, step(-0.4, 0.6, d)) } else { step(-0.06, 0.3, d) * (0.72 + 0.28 * f64::max(0.0, d)) };
        let from_sun = |vis: f64| -> V3 {
            let s = vis * shaped;
            let k = mix(1.12, 1.0 - 0.12 * (1.0 - s), self.deep / 1.05) * self.style.fill;
            std::array::from_fn(|c| (light.sky[c] * a + light.back[c] * (1.0 - 0.5 * n[1]) * g) * k + light.sun[c] * s)
        };
        let now = from_sun(seen);
        Lit { now, without: if still > seen { from_sun(still) } else { now } }
    }
    fn lifted(&self, mut lit: Lit) -> Lit {
        if self.lift != 0.0 {
            // what should stand out is never lost in the dark
            let e = &mut lit.now;
            let b = e[0] * 0.35 + e[1] * 0.45 + e[2] * 0.2;
            let (more, k) = (f64::max(0.0, 0.42 * self.lift - b), 1.0 + 0.22 * self.lift);
            *e = [(e[0] + more) * k, (e[1] + more * 0.95) * k, (e[2] + more * 0.9) * k];
        }
        lit
    }

    /// How strong the light of one lamp is at a place, before those who move take of it.
    fn lamp_at(&self, l: &LitLamp, p: V3, [x, y, z]: V3, n: V3, leaf: bool, spin: [f64; 2]) -> f64 {
        let (at, reach) = (l.lamp.p, l.lamp.reach);
        let to = [at[0] - p[0], at[1] - p[1], at[2] - p[2]];
        let r2 = to[0] * to[0] + to[1] * to[1] + to[2] * to[2];
        if r2 > reach * reach {
            return 0.0;
        }
        let r = if r2 == 0.0 { 0.01 } else { r2.sqrt() };
        let f = n[0] * to[0] / r + n[1] * to[1] / r + n[2] * to[2] / r;
        let fall = 1.0 - r2 / (reach * reach);
        let mut k = l.k * (fall * fall) / (1.0 + r2 * 0.16) * if leaf { 0.75 } else { step(-0.25, 0.6, f) };
        if k < 0.004 {
            return 0.0;
        }
        let all = k;
        if !l.maps.is_empty() {
            let map: &Shade = &l.maps[side_of(to)];
            k *= if self.blur != 0.0 {
                map.soft_turned(x, y, z, 0.07, self.blur * 0.03 * f64::min(2.5, 0.5 + r * 0.6), spin)
            } else {
                map.open(x, y, z, 0.07, if l.lamp.when == When::Day { 1.0 } else { 1.5 })
            };
        }
        if self.sight.inside {
            // what walls and floor give back into the shadow
            k += (all - k) * 0.16 * self.style.fill;
        }
        k
    }
}
