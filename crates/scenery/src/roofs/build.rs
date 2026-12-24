//! The whole roof of a house: its two slopes, the ridge and the timber under the edges.
use super::covers::{roof_mats, RoofMats};
use super::slope::{roof_slope, Slope};
use crate::plan::Plan;
use solid::math::{add, clamp, mix, mul, noise, round, RAD, V3};
use solid::{BeamOpt, Draw, Kit, TubeOpt, Val};
use std::f64::consts::PI;

/// The shape of a house's roof, seen along its ridge.
#[derive(Clone, Copy, Debug)]
pub struct RoofShape {
    /// How far the top storey stands out.
    pub o: f64,
    /// Half the span across.
    pub h: f64,
    /// Half the length along the ridge.
    pub a: f64,
    /// Tangent of the pitch.
    pub tan: f64,
    /// Height of the top of the walls.
    pub foot: f64,
    /// How far it hangs over.
    pub e: f64,
    /// Height of the ridge.
    pub ridge_y: f64,
    /// Degrees to turn it by, so that its ridge lies right.
    pub turn: f64,
    along_x: bool,
}
impl RoofShape {
    /// A place of the house as (u, v) of the roof.
    pub fn local(&self, px: f64, pz: f64) -> [f64; 2] {
        if self.along_x {
            [px, pz]
        } else {
            [-pz, px]
        }
    }
}
/// The shape of the roof of a plan.
pub fn roof_shape(p: &Plan) -> RoofShape {
    let n = p.storeys.len();
    let o = p.out * (n as f64 - 1.0);
    let x = p.roof.ridge == 'x';
    let h = if x { p.d } else { p.w } / 2.0 + o;
    let a = if x { p.w } else { p.d } / 2.0 + o;
    let tan = (p.roof.pitch * RAD).tan();
    let foot = p.roof.foot;
    RoofShape { o, h, a, tan, foot, e: p.roof.eaves, ridge_y: foot + tan * h, turn: if x { 0.0 } else { 90.0 }, along_x: x }
}

/// A built roof.
pub struct Roof {
    /// Its shape.
    pub shape: RoofShape,
    /// Its materials.
    pub mats: RoofMats,
    /// Thickness of the slab.
    pub t: f64,
    /// Ends along the ridge.
    pub u0: f64,
    /// The far end.
    pub u1: f64,
    /// Cosine of the pitch.
    pub cos: f64,
    sag: f64,
    lean: f64,
    l: f64,
}
impl Roof {
    /// How far the roof sags at a place: the ridge in the middle with age, the eaves a little.
    pub fn dip(&self, u: f64, a: f64) -> f64 {
        let (u0, u1) = (self.u0, self.u1);
        self.sag * (PI * clamp((u - u0) / (u1 - u0), 0.0, 1.0)).sin() * (1.0 - 0.75 * a / self.l) + self.lean * (u / self.shape.a) * (1.0 - a / self.l)
    }
    /// The height of the outer surface at (u, v) of the roof.
    pub fn surf(&self, u: f64, v: f64) -> f64 {
        let s = &self.shape;
        s.foot + s.tan * (s.h - v.abs()) - self.dip(u, v.abs() / self.cos) + self.t / self.cos
    }
    /// The height of the ridge at u.
    pub fn top_y(&self, u: f64) -> f64 {
        let s = &self.shape;
        s.foot + s.tan * s.h - self.dip(u, 0.0) + self.t / self.cos
    }
}

/// Builds the two slopes, the ridge and the timber under the edges.
pub fn roof_build(k: &mut Kit, d: &Val, p: &Plan, rnd: &mut Draw) -> Roof {
    let shape = roof_shape(p);
    let kind = d.s("roof");
    let mats = roof_mats(k, kind, d, rnd);
    let c = mats.cover;
    let (h, a, tan, foot, e) = (shape.h, shape.a, shape.tan, shape.foot, shape.e);
    let cos = 1.0 / 1.0f64.hypot(tan);
    let sin = tan * cos;
    let thatched = kind == "thatch";
    let ve = if thatched { e * 0.55 } else { e * 0.7 };
    let ee = if thatched { e * 0.85 } else { e };
    let (u0, u1) = (-a - ve, a + ve);
    let lw = h / cos;
    let l = (h + ee) / cos;
    let sag = p.wear * (0.07 + 0.1 * (1.0 - p.rich)) * if thatched { 1.3 } else { 1.0 };
    let lean = (rnd.next() - 0.5) * 0.05 * p.wear;
    let mut r = Roof { shape, mats, t: c.t, u0, u1, cos, sag, lean, l };
    let at_of = |r: &Roof, s: f64, u: f64, a: f64| -> V3 { [u, foot + tan * h - a * sin - r.dip(u, a), s * a * cos] };
    let moss = d.n("age") / 100.0 * (1.0 - 0.4 * p.rich);
    for s in [1.0, -1.0] {
        let n = [0.0, cos, s * sin];
        {
            let at = |u: f64, a: f64| at_of(&r, s, u, a);
            let slope = Slope {
                at: &at,
                n,
                u0,
                u1,
                l,
                mats: &r.mats,
                moss: if s < 0.0 { moss * 1.15 } else { moss * 0.5 },
                worn: p.wear * (1.2 - p.rich * 0.5),
                t: None,
                avoid: (s > 0.0 && p.roof.ridge == 'x').then_some(p.door.x),
            };
            roof_slope(k, &slope, rnd);
        }
        // rafter ends under the eave, purlin ends under the verges
        let under = |u: f64, a: f64, lift: f64| add(at_of(&r, s, u, a), mul(n, lift));
        let gap = (2.0 * a - 0.24) / round(2.0 * a / 0.7).max(2.0);
        let mut u = -a + 0.12;
        while u <= a - 0.1 {
            let x = u + (rnd.next() - 0.5) * 0.05;
            let end = l - 0.06 - if thatched { 0.08 } else { 0.0 } + (rnd.next() - 0.5) * 0.04;
            k.beam("rafter", r.mats.board, under(x, lw - 0.25, -0.05), under(x, end, -0.05), 0.09, 0.11, BeamOpt { up: n, ..BeamOpt::default() });
            u += gap;
        }
        for side in [-1.0, 1.0] {
            for back in [lw - 0.16, lw * 0.5] {
                k.beam("purlin", r.mats.board, under(side * (a - 0.1), back, -0.07), under(side * (a + ve - 0.06), back, -0.07), 0.13, 0.13, BeamOpt { up: n, ..BeamOpt::default() });
            }
        }
        if !thatched {
            for u in [u0 - 0.015, u1 + 0.015] {
                let b = (rnd.next() - 0.5) * 0.03;
                let o = BeamOpt { up: n, ..BeamOpt::default() };
                k.beam("verge board", r.mats.board, under(u, 0.0, c.t * 0.35), under(u, l * 0.5, c.t * 0.35 + b), 0.05, 0.19, o);
                k.beam("verge board", r.mats.board, under(u, l * 0.5, c.t * 0.35 + b), under(u, l + 0.05, c.t * 0.35), 0.05, 0.19, o);
            }
        }
    }
    let t = c.t;
    r.t = t;
    for side in [-1.0, 1.0] {
        let y = foot + tan * h - 0.12 - r.dip(side * a, 0.0);
        k.beam("ridge beam", r.mats.board, [side * (a - 0.1), y, 0.0], [side * (a + ve - 0.04), y, 0.0], 0.14, 0.16, BeamOpt::default());
    }
    if thatched {
        let mut pts = Vec::new();
        let mut radii = Vec::new();
        for i in 0..=16 {
            let u = mix(u0 + 0.02, u1 - 0.02, f64::from(i) / 16.0);
            let y = r.top_y(u) - 0.1 + (rnd.next() - 0.5) * 0.04;
            pts.push([u, y, 0.0]);
            radii.push(if i != 0 && i < 16 { 0.19 + rnd.next() * 0.018 } else { 0.13 });
        }
        k.tube("ridge roll", r.mats.ridge, &pts, &radii, TubeOpt { sides: 9, ..TubeOpt::default() });
        // hazel spars crossed over the ridge
        let mut u = u0 + 0.25;
        while u < u1 - 0.3 {
            for s in [1.0, -1.0] {
                let q = |x: f64, a: f64| add(at_of(&r, s, x, a), mul([0.0, cos, s * sin], t + 0.1));
                k.beam("spar", r.mats.board, q(u, 0.12), q(u + 0.4, 0.55), 0.022, 0.022, BeamOpt::default());
                k.beam("spar", r.mats.board, q(u + 0.4, 0.12), q(u, 0.55), 0.022, 0.022, BeamOpt::default());
            }
            u += 0.62;
        }
        for s in [1.0, -1.0] {
            let n = [0.0, cos, s * sin];
            for a in [0.1, 0.58] {
                let q: Vec<V3> = (0..=10).map(|i| add(at_of(&r, s, mix(u0 + 0.2, u1 - 0.2, f64::from(i) / 10.0), a), mul(n, t + 0.1))).collect();
                k.tube("spar", r.mats.board, &q, &[0.018], TubeOpt { sides: 4, ..TubeOpt::default() });
            }
        }
    } else {
        let mut u = u0;
        while u < u1 - 0.05 {
            let len = (u1 - u).min(if kind == "tiles" { 0.38 } else { 0.9 });
            let y = |x: f64| r.top_y(x) + 0.015;
            let (a, b) = (u - 0.015, u + len);
            let j = (rnd.next() - 0.5) * 0.02;
            let radii = if kind == "slate" { [0.075, 0.07] } else { [0.11, 0.085] };
            k.tube("ridge", r.mats.ridge, &[[a, y(a) + 0.02 + j, j * 0.6], [b, y(b) + j, -j * 0.6]], &radii, TubeOpt { sides: 8, ..TubeOpt::default() });
            u += len;
        }
    }
    if d.is("season", "winter") {
        let mut pts = Vec::new();
        let mut radii = Vec::new();
        for i in 0..=14 {
            let u = mix(u0 + 0.05, u1 - 0.05, f64::from(i) / 14.0);
            pts.push([u, r.top_y(u) + if thatched { 0.13 } else { 0.085 } + (noise(u * 1.3, 3.0) - 0.5) * 0.04, 0.0]);
            radii.push(if i != 0 && i < 14 { 0.095 } else { 0.05 });
        }
        k.tube("snow ridge", r.mats.snow, &pts, &radii, TubeOpt { sides: 8, ..TubeOpt::default() });
    }
    r
}
