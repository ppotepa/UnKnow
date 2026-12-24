//! The light that comes to a place, in colours (`lightAt` of the mock-up's painter).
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
fn side_of([x, y, z]: V3) -> usize {
    let (ax, ay, az) = (x.abs(), y.abs(), z.abs());
    if ax >= ay && ax >= az {
        usize::from(x >= 0.0)
    } else if ay >= az {
        2 + usize::from(y >= 0.0)
    } else {
        4 + usize::from(z >= 0.0)
    }
}

impl Painter<'_> {
    /// The light at `p` on a surface of slope `n`; `leaf`: it lets some light through. `spin` turns the places asked
    /// for a soft shadow: cosine and sine.
    pub(super) fn light_at(&self, p: V3, n: V3, leaf: bool, spin: [f64; 2]) -> Lit {
        let (sight, light, o) = (self.sight, &self.sight.light, 0.035);
        let off = [p[0] + n[0] * o, p[1] + n[1] * o, p[2] + n[2] * o];
        let [x, y, z] = off;
        let open_sky = sight.sky_map.wide(p[0], p[1] + 0.05, p[2], 0.12);
        let d = n[0] * light.dir[0] + n[1] * light.dir[1] + n[2] * light.dir[2];
        let still = if d > -0.1 || leaf {
            let (map, bias) = match self.near {
                Some((near, bias)) if near.holds(x, y, z) => (near, bias),
                _ => (&sight.sun_map, self.bias),
            };
            if self.blur != 0.0 {
                map.soft_turned(x, y, z, bias, self.blur * 0.055, spin)
            } else {
                map.open(x, y, z, bias, 1.0)
            }
        } else {
            0.0
        };
        let seen = if still > 0.0 && sight.movers.is_some() { still * sight.own.open(x, y, z, 0.03, 1.0) } else { still };
        let (a, g) = (mix(0.5, 1.0, open_sky) * (0.85 + 0.15 * n[1]), 0.6 + 0.4 * open_sky);
        let shaped = if leaf { mix(0.75, 1.0, step(-0.4, 0.6, d)) } else { step(-0.06, 0.3, d) * (0.72 + 0.28 * f64::max(0.0, d)) };
        let from_sun = |vis: f64| -> V3 {
            let s = vis * shaped;
            let k = mix(1.12, 1.0 - 0.12 * (1.0 - s), self.deep / 1.05) * self.style.fill;
            std::array::from_fn(|c| (light.sky[c] * a + light.back[c] * (1.0 - 0.5 * n[1]) * g) * k + light.sun[c] * s)
        };
        let now = from_sun(seen);
        let mut lit = Lit { now, without: if still > seen { from_sun(still) } else { now } };
        for lamp in &sight.lamps {
            self.lamp_at(lamp, p, off, n, leaf, spin, &mut lit);
        }
        if self.lift != 0.0 {
            // what should stand out is never lost in the dark
            let e = &mut lit.now;
            let b = e[0] * 0.35 + e[1] * 0.45 + e[2] * 0.2;
            let (more, k) = (f64::max(0.0, 0.42 * self.lift - b), 1.0 + 0.22 * self.lift);
            *e = [(e[0] + more) * k, (e[1] + more * 0.95) * k, (e[2] + more * 0.9) * k];
        }
        lit
    }

    /// Adds the light of one lamp. `off`: the place a hand's breadth before the surface, where the maps are asked.
    #[allow(clippy::too_many_arguments)]
    fn lamp_at(&self, l: &LitLamp, p: V3, [x, y, z]: V3, n: V3, leaf: bool, spin: [f64; 2], lit: &mut Lit) {
        let (at, reach) = (l.lamp.p, l.lamp.reach);
        let to = [at[0] - p[0], at[1] - p[1], at[2] - p[2]];
        let r2 = to[0] * to[0] + to[1] * to[1] + to[2] * to[2];
        if r2 > reach * reach {
            return;
        }
        let r = if r2 == 0.0 { 0.01 } else { r2.sqrt() };
        let f = n[0] * to[0] / r + n[1] * to[1] / r + n[2] * to[2] / r;
        let fall = 1.0 - r2 / (reach * reach);
        let mut k = l.k * (fall * fall) / (1.0 + r2 * 0.16) * if leaf { 0.75 } else { step(-0.25, 0.6, f) };
        if k < 0.004 {
            return;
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
        let color = l.lamp.color;
        lit.without = add(lit.without, mul(color, k));
        if k > 0.0 {
            for map in &l.live {
                k *= map.open(x, y, z, 0.05, 1.0);
            }
        }
        lit.now = add(lit.now, mul(color, k));
    }
}
