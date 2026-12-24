//! Straw: one thick coat in two or three low steps, rounded over the eave.
use super::slope::{Slope, Surface};
use solid::math::{clamp, mix, noise, round, step, TAU, V3};
use solid::{Draw, Kit, SheetOpt};
use std::f64::consts::PI;

/// The shape of a coat of straw over one slope.
pub(super) struct Coat {
    u0: f64,
    u1: f64,
    t: f64,
    seed: f64,
    layers: usize,
    step_high: f64,
}
impl Coat {
    fn ends(&self, u: f64) -> f64 {
        0.72 + 0.28 * step(0.0, 0.3, (u - self.u0).min(self.u1 - u))
    }
    fn wavy(&self, u: f64, i: usize) -> f64 {
        if i < self.layers {
            let i = i as f64;
            (noise(u * 1.4 + self.seed + i * 7.0, i * 3.1) - 0.5) * 0.2 + (noise(u * 7.0 + self.seed, i * 5.3) - 0.5) * 0.05
        } else {
            0.0
        }
    }
    /// The point at a height over the underside, lumped as straw is.
    fn at(&self, p: Surface, u: f64, a: f64, lift: f64) -> V3 {
        let lump = (noise(u * 2.1 + self.seed, a * 1.6) - 0.5) * 0.055;
        p(u, a, if lift < 0.01 { lift } else { lift * self.ends(u) + lump * (lift / self.t).min(1.0) })
    }
    /// The height of the coat at a place: each step rises a little toward its lower edge.
    fn high(&self, u: f64, a: f64) -> f64 {
        let (h, mut i) = (self.step_high, 0);
        while i < self.layers - 1 && a > (i + 1) as f64 * h + self.wavy(u, i + 1) {
            i += 1;
        }
        let a0 = i as f64 * h + self.wavy(u, i);
        let a1 = (i + 1) as f64 * h + self.wavy(u, i + 1);
        self.t + clamp((a - a0) / (a1 - a0), 0.0, 1.0) * 0.13 - 0.04
    }
    /// The point of the outer surface: what lies on the straw lies here.
    pub(super) fn surface(&self, p: Surface, u: f64, a: f64, lift: f64) -> V3 {
        if lift < self.t {
            p(u, a, lift)
        } else {
            self.at(p, u, a, self.high(u, a) + lift - self.t)
        }
    }
}

/// Lays the straw of a slope.
pub(super) fn thatch(k: &mut Kit, sl: &Slope, p: Surface, t: f64, rnd: &mut Draw) -> Coat {
    let (u0, u1, l, m) = (sl.u0, sl.u1, sl.l, sl.mats);
    let cols = ((u1 - u0) / 0.34).ceil().max(6.0) as usize;
    let seed = rnd.next() * 40.0;
    let layers: usize = if l > 3.4 { 3 } else { 2 };
    let h = l / layers as f64;
    let coat = m.shade[0];
    let c = Coat { u0, u1, t, seed, layers, step_high: h };
    let band = |k: &mut Kit, name: &str, mat: usize, from: &dyn Fn(f64) -> f64, to: &dyn Fn(f64) -> f64, lift: &dyn Fn(f64, f64, f64) -> f64, rows: usize| {
        let f = |s: f64, i: f64| {
            let u = mix(u0, u1, i);
            let a = mix(from(u), to(u), s);
            c.at(p, u, a, lift(u, a, s))
        };
        let uv = |s: f64, i: f64| {
            let u = mix(u0, u1, i);
            [u, l - mix(from(u), to(u), s)]
        };
        k.sheet(name, mat, rows, cols, f, SheetOpt { uv: Some(&uv), closed: false, out: Some(sl.n) });
    };
    let tips = |k: &mut Kit, edge: &dyn Fn(f64) -> f64, lift: f64, drop: f64, deep: f64, mat: usize, gap: f64, rnd: &mut Draw| {
        let mut u = u0 + 0.03;
        while u < u1 - 0.08 {
            let a = edge(u) - 0.04;
            let w = 0.035 + rnd.next() * 0.045;
            let d = drop + rnd.next() * deep;
            let near = c.at(p, u, a, lift);
            let next = c.at(p, u + w, a, lift);
            let along = u + w * (0.2 + rnd.next() * 0.6);
            let tip = p(along, a + d, lift * c.ends(u) - 0.04 - rnd.next() * 0.03);
            k.face("straw tip", mat, &[near, next, tip], None);
            u += gap * (0.8 + rnd.next() * 0.6);
        }
    };
    for i in 0..layers {
        let last = i == layers - 1;
        let a0 = |u: f64| i as f64 * h + c.wavy(u, i);
        let a1 = |u: f64| (i + 1) as f64 * h + c.wavy(u, i + 1);
        let rise = |u: f64, a: f64, _: f64| t - 0.04 + 0.13 * clamp((a - a0(u)) / (a1(u) - a0(u)), 0.0, 1.0);
        let b1 = |u: f64| a0(u) + 0.11;
        let b2 = |u: f64| a0(u) + 0.25;
        let under = |u: f64| a0(u) - 0.03;
        let from: &dyn Fn(f64) -> f64 = if i != 0 {
            band(k, "straw", m.deep, &under, &b1, &rise, 1);
            band(k, "straw", m.soft, &b1, &b2, &rise, 1);
            &b2
        } else {
            &a0
        };
        band(k, "straw", coat, from, &a1, &rise, 4);
        if !last {
            band(k, "straw", coat, &a1, &a1, &|_, _, s| mix(t + 0.09, t - 0.05, s), 1);
            tips(k, &a1, t + 0.085, 0.05, 0.09, m.soft, 0.075, rnd);
        }
    }
    // the eave: the coat rolls round to its underside
    let roll = |s: f64, i: f64| {
        let u = mix(u0, u1, i);
        let g = s * PI;
        let a = l + c.wavy(u, layers);
        c.at(p, u, a + g.sin() * t * 0.5, t / 2.0 + 0.028 + g.cos() * (t / 2.0 + 0.028))
    };
    let uv = |s: f64, i: f64| [mix(u0, u1, i), -s * 0.4];
    k.sheet("straw", coat, 6, cols, roll, SheetOpt { uv: Some(&uv), closed: false, out: Some(sl.n) });
    for i in [0.0, 1.0] {
        let u = mix(u0, u1, i);
        for q in 0..12 {
            let (a, b) = (l * f64::from(q) / 12.0, l * f64::from(q + 1) / 12.0);
            k.face("straw end", m.soft, &[p(u, a, 0.0), c.at(p, u, a, c.high(u, a)), c.at(p, u, b, c.high(u, b)), p(u, b, 0.0)], None);
        }
        for q in 0..6 {
            k.face("straw end", m.soft, &[p(u, l, t / 2.0), roll(f64::from(q) / 6.0, i), roll(f64::from(q + 1) / 6.0, i)], None);
        }
    }
    let lower = |_: f64| l + t * 0.3;
    tips(k, &lower, 0.13, 0.06, 0.16, coat, 0.07, rnd);
    tips(k, &lower, 0.04, 0.03, 0.11, m.soft, 0.08, rnd);
    // mended places of new straw, and moss on the damp side
    let patch = |k: &mut Kit, mat: usize, u: f64, a: f64, ru: f64, ra: f64, lift: f64| {
        let f = |s: f64, i: f64| {
            let g = i * TAU;
            let (co, si) = (g.cos(), g.sin());
            let sq = 1.0 / (co.abs().powf(3.0) + si.abs().powf(3.0)).powf(1.0 / 3.0);
            let r = s * sq * (0.82 + 0.36 * noise(co * 4.0 + u, si * 4.0 + a));
            let x = u + co * r * ru;
            let y = clamp(a + si * r * ra, 0.05, l - 0.05);
            c.at(p, x, y, c.high(x, y) + lift)
        };
        let uv = |s: f64, i: f64| [u + (i * TAU).cos() * s * ru, l - a - (i * TAU).sin() * s * ra];
        k.sheet("straw patch", mat, 2, 11, f, SheetOpt { uv: Some(&uv), closed: true, out: Some(sl.n) });
    };
    if sl.worn > 0.15 {
        // a new bundle let in: squarish, ragged along its foot
        let u = rnd.within(u0 + 0.7, u1 - 0.7);
        let a = rnd.within(0.3, 0.7) * l;
        let w = rnd.within(0.55, 1.0);
        let high = rnd.within(0.35, 0.6);
        let place = |s: f64, i: f64| {
            let ragged = if s > 0.9 { 0.22 } else { 0.07 };
            [u + (i - 0.5) * w + (noise(s * 5.0 + u, i * 3.0) - 0.5) * 0.08, clamp(a + (s - 0.5) * high + (noise(i * 11.0 + u, s * 2.0) - 0.5) * ragged, 0.05, l - 0.05)]
        };
        let f = |s: f64, i: f64| {
            let [x, y] = place(s, i);
            c.at(p, x, y, c.high(x, y) + 0.022)
        };
        let uv = |s: f64, i: f64| {
            let [x, y] = place(s, i);
            [x, l - y]
        };
        k.sheet("straw patch", m.new, 3, 9, f, SheetOpt { uv: Some(&uv), closed: false, out: Some(sl.n) });
    }
    let count = round((u1 - u0) * sl.moss * 0.8) as i64;
    for i in 0..count {
        let u = rnd.within(u0 + 0.5, u1 - 0.5);
        let a = rnd.within(0.5, 0.9) * l;
        let ru = rnd.within(0.12, 0.34);
        let ra = rnd.within(0.08, 0.2);
        patch(k, m.moss, u, a, ru, ra, 0.018 + i as f64 * 0.001);
    }
    c
}
