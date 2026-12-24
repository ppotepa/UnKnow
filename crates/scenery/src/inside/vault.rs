//! A barrel vault of stone with ribs, seen from below.
use super::parts::toward;
use crate::plan::Well;
use solid::math::{mul, round, unit, V3};
use solid::{BoxOpt, Kit};
use std::f64::consts::PI;

/// How many flat strips go round the arch.
const STRIPS: usize = 14;
/// Half the width of a rib, and how far it stands out of the vault.
const HALF: f64 = 0.12;
const OUT: f64 = 0.07;
/// The stone over the crown.
const CROWN: f64 = 0.03;

/// The curve of the vault across its span.
struct Arch {
    span: f64,
    /// Where it leaves the walls, and how much it rises from there.
    foot: f64,
    rise: f64,
}
impl Arch {
    /// The height at `z` from the middle.
    fn at(&self, z: f64) -> f64 {
        self.foot + self.rise * (1.0 - (2.0 * z / self.span).powi(2)).max(0.0).sqrt()
    }
    /// The way the vault looks at `z`: down and to the middle.
    fn slope(&self, z: f64) -> V3 {
        let half = self.span / 2.0;
        unit([0.0, -(self.at(z) - self.foot) / (self.rise * self.rise), -z / (half * half)])
    }
}

/// The vault over a room `long` (x) by `span` (z), under `high`, open where a well is.
pub(super) fn vault(k: &mut Kit, stone: usize, cut: usize, [long, span, high]: V3, wells: &[Well]) {
    let rise = (span / 2.0).min(high * 0.5);
    let arch = Arch { span, foot: high - CROWN - rise, rise };
    let inside = |v: f64, half: f64| v.max(-half).min(half);
    let mut zs: Vec<f64> = (0..=STRIPS).map(|i| -span / 2.0 * (PI * i as f64 / STRIPS as f64).cos()).collect();
    let mut xs = vec![-long / 2.0, long / 2.0];
    for w in wells {
        zs.extend([inside(w.z0, span / 2.0), inside(w.z1, span / 2.0)]);
        xs.extend([inside(w.x0, long / 2.0), inside(w.x1, long / 2.0)]);
    }
    for all in [&mut zs, &mut xs] {
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    }
    let open = |x: f64, z: f64| wells.iter().any(|w| x > w.x0 && x < w.x1 && z > w.z0 && z < w.z1);
    // how far along the curve each strip begins: the courses of the stones follow it from the wall up
    let mut round_it = vec![arch.foot];
    for i in 1..zs.len() {
        round_it.push(round_it[i - 1] + (zs[i] - zs[i - 1]).hypot(arch.at(zs[i]) - arch.at(zs[i - 1])));
    }
    let part = k.part("vault");
    for x in xs.windows(2) {
        for i in 1..zs.len() {
            let (a, b) = (zs[i - 1], zs[i]);
            if open((x[0] + x[1]) / 2.0, (a + b) / 2.0) {
                continue;
            }
            let c = [(x[0], i - 1), (x[1], i - 1), (x[1], i), (x[0], i)].map(|(x, j)| k.vert([x, arch.at(zs[j]), zs[j]], arch.slope(zs[j]), x, round_it[j]));
            k.tri(c[0], c[1], c[2], stone, part);
            k.tri(c[0], c[2], c[3], stone, part);
        }
    }
    for w in wells {
        shaft(k, cut, &arch, &zs, w, [long, span, high]);
    }
    let n = round(long / 1.7).max(1.0);
    for i in 0..n as usize {
        let x = -long / 2.0 + (i as f64 + 0.5) * long / n;
        if !wells.iter().any(|w| x + HALF > w.x0 - 0.05 && x - HALF < w.x1 + 0.05) {
            rib(k, cut, &arch, x);
        }
    }
}

/// The stone sides of a well, from the vault up to the floor above.
fn shaft(k: &mut Kit, cut: usize, arch: &Arch, zs: &[f64], w: &Well, [long, span, high]: V3) {
    let (z0, z1) = (w.z0.max(-span / 2.0), w.z1.min(span / 2.0));
    for (x, way) in [(w.x0, 1.0), (w.x1, -1.0)] {
        if x.abs() > long / 2.0 {
            continue;
        }
        for q in zs.windows(2).filter(|q| q[0] > z0 - 1e-6 && q[1] < z1 + 1e-6) {
            let pts = [[x, arch.at(q[0]), q[0]], [x, arch.at(q[1]), q[1]], [x, high, q[1]], [x, high, q[0]]];
            toward(k, "shaft", cut, pts, [way, 0.0, 0.0], pts.map(|p| [p[2], p[1]]));
        }
    }
    let (x0, x1) = (w.x0.max(-long / 2.0), w.x1.min(long / 2.0));
    for (z, way) in [(w.z0, 1.0), (w.z1, -1.0)] {
        if z.abs() > span / 2.0 {
            continue;
        }
        let y = arch.at(z);
        let pts = [[x0, y, z], [x1, y, z], [x1, high, z], [x0, high, z]];
        toward(k, "shaft", cut, pts, [0.0, 0.0, way], pts.map(|p| [p[0], p[1]]));
    }
}

/// A rib across the vault on a pilaster at each wall.
fn rib(k: &mut Kit, cut: usize, arch: &Arch, x: f64) {
    let half = arch.span / 2.0;
    let on = |i: usize| {
        let a = PI * i as f64 / STRIPS as f64;
        let z = -half * a.cos();
        let outer = [arch.at(z) + 0.004, z];
        (outer, [arch.foot + (arch.rise - OUT) * a.sin(), -(half - OUT) * a.cos()])
    };
    for i in 0..STRIPS {
        let ((o0, n0), (o1, n1)) = (on(i), on(i + 1));
        let gap = 0.004;
        // each stone of the rib is a little apart from the next
        let near = |a: [f64; 2], b: [f64; 2]| {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            let t = gap / l;
            ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [b[0] - (b[0] - a[0]) * t, b[1] - (b[1] - a[1]) * t])
        };
        let ((o0, o1), (n0, n1)) = (near(o0, o1), near(n0, n1));
        let at = |x: f64, p: [f64; 2]| [x, p[0], p[1]];
        let down = mul(unit([0.0, (o0[0] - n0[0]) + (o1[0] - n1[0]), (o0[1] - n0[1]) + (o1[1] - n1[1])]), -1.0);
        let shift = i as f64 * 0.7;
        let wide = (n1[0] - n0[0]).hypot(n1[1] - n0[1]);
        toward(k, "rib", cut, [at(x - HALF, n0), at(x + HALF, n0), at(x + HALF, n1), at(x - HALF, n1)], down, [[0.0, shift], [2.0 * HALF, shift], [2.0 * HALF, shift + wide], [0.0, shift + wide]]);
        for s in [-1.0, 1.0] {
            let e = x + s * HALF;
            toward(k, "rib", cut, [at(e, n0), at(e, n1), at(e, o1), at(e, o0)], [s, 0.0, 0.0], [[shift, 0.0], [shift + wide, 0.0], [shift + wide, OUT], [shift, OUT]]);
        }
    }
    for s in [-1.0, 1.0] {
        let z = s * (half - OUT / 2.0);
        k.block("pilaster", cut, [x, 0.0, z], [2.0 * HALF, arch.foot, OUT], BoxOpt::default());
        k.block("impost", cut, [x, arch.foot - 0.09, s * (half - OUT / 2.0 - 0.012)], [2.0 * HALF + 0.06, 0.088, OUT + 0.024], BoxOpt::default());
    }
}
