//! Trees, bushes, hedges, flowers, stumps, rocks and logs (`nature.js` of `spikes/world-2d5`).
//!
//! A crown is many small pointed leaves set round clumps; the clumps hang on real branches, so that the sky shows
//! through and winter leaves a skeleton. Each leaf is shaded by the way its clump and its crown face, not by its own
//! tilt: that keeps a crown round. This file holds the helpers the kinds share and the list of the kinds.
mod dead;
mod shrubs;
mod trees;

use crate::kinds::{range, Choice, Kind, Range};
use solid::math::{add, cross, hash, len, mix, mixv, mul, noise, sub, unit, TAU, V3};
use solid::mesh::tex;
use solid::tex::seen_at;
use solid::{Draw, Kit, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];

/// The choice of the season, summer when nothing is said.
fn season() -> Choice {
    Choice { key: "season", label: "Season", plain: "summer", values: SEASONS.to_vec() }
}
/// A direction of no order in a unit cube.
fn rand3(r: &mut Draw) -> V3 {
    unit([r.next() - 0.5, r.next() - 0.5, r.next() - 0.5])
}
/// A direction spread evenly over the sphere.
fn sphere(r: &mut Draw) -> V3 {
    let y = r.within(-1.0, 1.0);
    let a = r.next() * TAU;
    let s = (1.0 - y * y).sqrt();
    [s * a.cos(), y, s * a.sin()]
}
/// Part by part product.
fn times(a: V3, b: V3) -> V3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
/// One triangle with its own normals.
fn tri(k: &mut Kit, part: &str, mat: usize, a: V3, b: V3, c: V3, n: V3) {
    let p = k.part(part);
    let i = k.vert(a, n, 0.0, 0.0);
    k.vert(b, n, 1.0, 0.0);
    k.vert(c, n, 0.0, 1.0);
    k.tri(i, i + 1, i + 2, mat, p);
}
/// The long and the across direction of a leaf that lies across `flat`.
fn leaf_axes(flat: V3, r: &mut Draw) -> (V3, V3) {
    let mut a = cross(flat, rand3(r));
    if len(a) < 1e-3 {
        a = [1.0, 0.0, 0.0];
    }
    let a = unit(a);
    (a, unit(cross(flat, a)))
}
/// A pointed leaf of length `l` and width `w`, lying across `flat`, lit as if it faced `n`.
#[allow(clippy::too_many_arguments)]
fn leaf(k: &mut Kit, part: &str, mat: usize, p: V3, flat: V3, n: V3, l: f64, w: f64, r: &mut Draw) {
    let (a, b) = leaf_axes(flat, r);
    let i = k.vert(add(p, mul(a, -l * 0.5)), n, 0.0, 0.0);
    let q = k.part(part);
    k.vert(add(p, mul(b, w * 0.5)), n, l * 0.5, 0.0);
    k.vert(add(p, mul(a, l * 0.55)), n, l, 0.0);
    k.vert(add(p, mul(b, -w * 0.5)), n, l * 0.5, w);
    k.tri(i, i + 1, i + 2, mat, q);
    k.tri(i, i + 2, i + 3, mat, q);
}
/// A leaf of one triangle: enough for the small leaves of a crown, and twice as many of them for the same cost.
#[allow(clippy::too_many_arguments)]
fn blade(k: &mut Kit, part: &str, mat: usize, p: V3, flat: V3, n: V3, l: f64, w: f64, r: &mut Draw) {
    let axes = leaf_axes(flat, r);
    blade_on(k, part, mat, p, axes, n, l, w);
}
/// The same leaf with its two directions already drawn.
#[allow(clippy::too_many_arguments)]
fn blade_on(k: &mut Kit, part: &str, mat: usize, p: V3, (a, b): (V3, V3), n: V3, l: f64, w: f64) {
    let q = add(p, mul(a, -l * 0.45));
    let i = k.vert(add(q, mul(b, w * 0.5)), n, 0.0, 0.0);
    k.vert(add(q, mul(b, -w * 0.5)), n, 0.0, w);
    k.vert(add(p, mul(a, l * 0.65)), n, l, 0.0);
    let part = k.part(part);
    k.tri(i, i + 1, i + 2, mat, part);
}

// ---- snow: lies along the tops of limbs, and in ragged pads on whatever is flat enough
fn snow_mat(k: &mut Kit) -> usize {
    k.mat("#c2c7cc", Stuff::Stone, None)
}
/// Snow along the upper side of a limb, as thick as the limb allows.
fn snow_line(k: &mut Kit, mat: usize, pts: &[V3], r0: f64, r1: f64) {
    let n = pts.len();
    for i in 0..n.saturating_sub(1) {
        let (a, b) = (pts[i], pts[i + 1]);
        let d = sub(b, a);
        let l = len(d);
        let l = if l == 0.0 { 1.0 } else { l };
        let thick_a = mix(r0, r1, i as f64 / (n - 1) as f64);
        let thick_b = mix(r0, r1, (i + 1) as f64 / (n - 1) as f64);
        if d[1].abs() / l > 0.78 || thick_a < 0.013 {
            continue;
        }
        let side = unit(cross(d, [0.0, 1.0, 0.0]));
        let at = |p: V3, rad: f64, u: f64, v: f64| add(p, add(mul(side, rad * u), [0.0, rad * v, 0.0]));
        for e in [-1.0, 1.0] {
            let nn = unit(add(mul(side, e * 0.6), [0.0, 1.0, 0.0]));
            tri(k, "snow", mat, at(a, thick_a, e * 1.05, 0.55), at(b, thick_b, e * 1.05, 0.55), at(b, thick_b, 0.0, 1.75), nn);
            tri(k, "snow", mat, at(a, thick_a, e * 1.05, 0.55), at(b, thick_b, 0.0, 1.75), at(a, thick_a, 0.0, 1.75), nn);
        }
    }
}
/// A ragged pad of snow round `p`.
fn snow_pad(k: &mut Kit, mat: usize, p: V3, s: f64, r: &mut Draw, lean: &mut Lean) {
    let built = lean.keeps(lean.detail);
    let wide = if lean.full() { 1.0 } else { lean.detail.powf(-0.3) };
    let top = add(p, [0.0, s * 0.32, 0.0]);
    let a0 = r.next() * TAU;
    let mut ring = [[0.0; 3]; 5];
    for (i, at) in ring.iter_mut().enumerate() {
        let a = a0 + i as f64 / 5.0 * TAU;
        let q = s * r.within(0.6, 1.25) * wide;
        let high = r.within(-0.12, 0.08) * s;
        *at = add(p, [a.cos() * q, high, a.sin() * q]);
    }
    for i in 0..if built { 5 } else { 0 } {
        let (a, b) = (ring[i], ring[(i + 1) % 5]);
        let n = unit([(a[0] + b[0]) / 2.0 - p[0], s * 1.6, (a[2] + b[2]) / 2.0 - p[2]]);
        tri(k, "snow", mat, a, b, top, n);
    }
}

// ---- leaf colours of a season: [shade, middle, light]; autumn has several so that each clump turns in its own time
/// The leaf colours of a sort of tree in a season, summer's when the sort has none for it.
fn leaf_colours(sort: &str, when: &str) -> &'static [[&'static str; 3]] {
    match (sort, when) {
        ("oak", "spring") => &[["#5f7a34", "#7b9440", "#98ad4c"]],
        ("oak", "autumn") => &[["#7a5426", "#a06c2a", "#bd8a34"], ["#6c6a2c", "#8d8633", "#aea044"], ["#6f3f24", "#90502a", "#ad6a30"]],
        ("oak", _) => &[["#465d2c", "#5d7635", "#7a8f41"]],
        ("birch", "spring") => &[["#72893a", "#91a647", "#adbd58"]],
        ("birch", "autumn") => &[["#96782a", "#c09a33", "#d6b848"], ["#86812f", "#a99c38", "#c2b64c"]],
        ("birch", _) => &[["#57702f", "#708a3a", "#8ea247"]],
        ("apple", "spring") => &[["#5d7838", "#769144", "#8fa752"]],
        ("apple", "autumn") => &[["#6f6d2e", "#908737", "#ad9c42"], ["#80592a", "#a5702e", "#bf8c3a"]],
        ("apple", _) => &[["#47612e", "#5c7838", "#769045"]],
        (_, "spring") => &[["#58743a", "#708d46", "#8ba455"]],
        (_, "autumn") => &[["#76532a", "#9a682e", "#b4853a"], ["#626a30", "#7f8438", "#9d9a47"]],
        (_, "winter") => &[["#4a4431", "#5c5339", "#6e6344"]],
        (_, _) => &[["#3f5a30", "#54703a", "#6d8746"]],
    }
}
/// The leaf materials of a sort in a season, one set of three for each turn of colour.
fn leaf_mats(k: &mut Kit, sort: &str, when: &str) -> Vec<[usize; 3]> {
    leaf_colours(sort, when).iter().map(|set| set.map(|c| k.mat(c, Stuff::Leaf, None))).collect()
}
/// How a clump is made: the part it belongs to and the width of its leaves against their length.
struct Clump<'a> {
    part: &'a str,
    wide: f64,
}
impl Default for Clump<'_> {
    fn default() -> Self {
        Clump { part: "leaves", wide: 0.72 }
    }
}
/// A clump of leaves round `c` with half sizes `size`; `crown` is the middle of the whole, `high` its half height.
/// Leaves high in the crown and on the upper side of a clump are light, those under it dark, so that the crown reads
/// as one mass.
#[allow(clippy::too_many_arguments)]
fn clump(k: &mut Kit, r: &mut Draw, c: V3, size: V3, count: f64, l: f64, set: [usize; 3], crown: V3, high: f64, lean: &mut Lean) {
    let Clump { part, wide } = Clump::default();
    let out = unit(add(sub(c, crown), [0.0, 0.01, 0.0]));
    let tint = r.within(-0.18, 0.18);
    let mut i = 0.0;
    while i < count {
        let mut d = sphere(r);
        if d[1] < -0.4 && r.is(0.55) {
            d = [d[0], -d[1], d[2]];
        }
        let deep = r.is(0.24);
        let f = if deep { r.within(0.3, 0.72) } else { r.within(0.82, 1.13) };
        let p = add(c, mul(times(d, size), f));
        let n = unit(add(add(mul(d, 0.55), mul(out, 0.8)), [0.0, 0.3, 0.0]));
        let v = d[1] * 0.42 + (p[1] - crown[1]) / high * 0.72 + tint + r.within(-0.28, 0.28) - if deep { 0.35 } else { 0.0 };
        let mat = set[if v < -0.22 {
            0
        } else if v > 0.36 {
            2
        } else {
            1
        }];
        let flat = unit(add(d, mul(rand3(r), 0.85)));
        let long = l * r.within(0.75, 1.25);
        let across = l * wide * r.within(0.8, 1.2);
        let axes = leaf_axes(flat, r);
        if let Some((mut longer, mut wider)) = lean.leaf(deep || d[1] < -0.25) {
            if p[1] - (long * longer * 0.65 + across * wider * 0.5) < lean.head {
                (longer, wider) = (1.0, 1.0);
            }
            // drawn in a little, so that the larger leaves do not widen the outline
            let p = add(c, mul(sub(p, c), 1.0 - (longer - 1.0) * PULL));
            blade_on(k, part, mat, p, axes, n, long * longer, across * wider);
        }
        i += 1.0;
    }
}

// ---- the lighter make
/// The share of the leaves a lighter make keeps, against `detail`: of those a clump shows, and of those under or in it.
const SHOWN: f64 = 0.57;
const HIDDEN: f64 = 0.62;
/// How far grown leaves are drawn toward the middle of their clump, for each part they grew in length.
const PULL: f64 = 0.12;
/// The share of the twigs of a bare crown a lighter make keeps, against `detail`.
const TWIGS: f64 = 0.55;
/// How much thicker the twigs that are kept become: by `detail` to the power of minus this.
const THICK: f64 = 0.9;
/// How a kept leaf grows as `detail` falls: its length and its width by `detail` to the power of minus these.
const LONGER: f64 = 0.55;
const WIDER: f64 = 1.0;
/// The make of a thing that grows, by the setting `detail`: 1, or nothing said, is the mock-up's. Below 1 fewer and
/// larger pieces are built, for a look from above. Every number is still drawn as for the full make, and only then is a
/// piece left out: the shape does not change.
#[derive(Clone, Copy)]
struct Lean {
    /// The setting, 0.05 to 1.
    detail: f64,
    /// Pieces that have asked to be built.
    asked: u32,
    /// The height a body walks under: a leaf that would reach below it does not grow. 0 where none walks under.
    head: f64,
}
impl Lean {
    fn of(d: &Val) -> Lean {
        Lean { detail: d.at("detail").num_or(1.0).clamp(0.05, 1.0), asked: 0, head: 0.0 }
    }
    fn full(&self) -> bool {
        self.detail >= 1.0
    }
    /// Whether the next piece of its sort is built, `part` of them being so, spread evenly.
    fn keeps(&mut self, part: f64) -> bool {
        if self.full() {
            return true;
        }
        self.asked += 1;
        (f64::from(self.asked) * 0.618_033_988_749_895).fract() < part
    }
    /// Whether the next leaf is built, and how much longer and wider then. `hidden`: it is under a clump or deep in
    /// it; those keep their share, or the crown would turn light.
    fn leaf(&mut self, hidden: bool) -> Option<(f64, f64)> {
        if self.full() {
            return Some((1.0, 1.0));
        }
        let part = self.detail * if hidden { HIDDEN } else { SHOWN };
        self.keeps(part).then(|| (self.detail.powf(-LONGER), self.detail.powf(-WIDER)))
    }
    /// A wooden path and its sides as this make builds them: a lighter one has its two ends, three sides.
    fn wood(&self, pts: &[V3], radii: &[f64], sides: usize) -> (Vec<V3>, Vec<f64>, usize) {
        if self.full() {
            return (pts.to_vec(), radii.to_vec(), sides);
        }
        // a straight piece would cut under a bent bough where a body walks: such a one keeps its bends
        if pts.iter().any(|p| p[1] > 0.6 && p[1] < self.head + 0.2) {
            return (pts.to_vec(), radii.to_vec(), 3);
        }
        let at = [0, pts.len() - 1];
        (at.map(|i| pts[i]).to_vec(), at.map(|i| radii[i.min(radii.len() - 1)]).to_vec(), 3)
    }
}
// ---- bark
/// The bark of a sort of wood.
fn bark(k: &mut Kit, sort: &str) -> usize {
    if sort == "birch" {
        let w = k.mat("#cfc9b8", Stuff::Bark, None);
        let dk = k.mat("#3f3a33", Stuff::Bark, None);
        let gr = k.mat("#a9a495", Stuff::Bark, None);
        return k.mat(
            "#cfc9b8",
            Stuff::Bark,
            tex(move |u, v, q| {
                let row = (u / 0.07 + noise(v * 9.0, u * 3.0) * 0.8).floor();
                let col = (v / 0.16 + hash(row * 3.1)).floor();
                let h = hash(row * 17.3 + col * 5.7);
                if h < 0.2 {
                    q.m = dk;
                } else if noise(u * 1.3 + v * 4.0, v * 7.0) > 0.64 {
                    q.m = gr;
                } else {
                    q.m = w;
                }
                if q.y < 0.55 + 0.4 * noise(v * 14.0, 2.0) {
                    q.m = if noise(v * 40.0, u * 9.0) > 0.55 { gr } else { dk };
                }
            }),
        );
    }
    let [a, b, c] = match sort {
        "apple" => ["#75634f", "#51412f", "#8d7b63"],
        "pine" => ["#855940", "#52362a", "#a07050"],
        _ => ["#6e5c48", "#4a3c2e", "#857158"],
    };
    let (ma, mb, mc) = (k.mat(a, Stuff::Bark, None), k.mat(b, Stuff::Bark, None), k.mat(c, Stuff::Bark, None));
    let stretch = if sort == "pine" { [14.0, 7.0] } else { [24.0, 3.5] };
    k.mat(
        a,
        Stuff::Bark,
        tex(move |u, v, q| {
            let n = noise(v * stretch[0] + noise(u * 5.0, v * 3.0) * 1.5, u * stretch[1]);
            let e = noise(v * 7.0, u * 9.0);
            q.m = if n < 0.36 {
                mb
            } else if n > 0.66 || e > 0.72 {
                mc
            } else {
                ma
            };
            q.l += (noise(v * 60.0, u * 14.0) - 0.5) * 0.3 * seen_at(0.03, q.px);
        }),
    )
}
/// A bent path from `a` to `b`: points, pushed aside by noise and lifted (`lift` below 0) or let hang.
fn bend(r: &mut Draw, a: V3, b: V3, n: usize, wob: f64, lift: f64) -> Vec<V3> {
    let l = len(sub(b, a));
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let s = (t * PI).sin();
            let p = mixv(a, b, t);
            let x = r.within(-wob, wob) * l * s;
            let y = lift * l * s + r.within(-wob, wob) * l * s * 0.5;
            let z = r.within(-wob, wob) * l * s;
            add(p, [x, y, z])
        })
        .collect()
}
/// A limb of wood along `pts`, thinning from `r0` to `r1`, with snow on it where there is a material for it.
#[allow(clippy::too_many_arguments)]
fn limb(k: &mut Kit, mat: usize, pts: &[V3], r0: f64, r1: f64, sides: usize, snow: Option<usize>, lean: &Lean) {
    let n = pts.len();
    let radii: Vec<f64> = (0..n).map(|i| mix(r0, r1, i as f64 / (n - 1) as f64)).collect();
    let (path, radii, sides) = lean.wood(pts, &radii, sides);
    k.tube("wood", mat, &path, &radii, TubeOpt { sides, cap: false });
    if let Some(snow) = snow {
        snow_line(k, snow, pts, r0, r1);
    }
}
/// Bare ends of a winter branch: thin rods with forks.
#[allow(clippy::too_many_arguments)]
fn twigs(k: &mut Kit, r: &mut Draw, mat: usize, p: V3, dir: V3, reach: f64, n: usize, thick: f64, snow: Option<usize>, lean: &mut Lean) {
    for _ in 0..n {
        let d = unit(add(add(sphere(r), mul(dir, 0.9)), [0.0, 0.35, 0.0]));
        let e = add(p, mul(d, reach * r.within(0.55, 1.15)));
        let m = add(mixv(p, e, 0.55), mul(rand3(r), reach * 0.14));
        let built = lean.keeps(lean.detail * TWIGS);
        // fewer twigs are thicker ones
        let thick = if lean.full() { thick } else { thick * lean.detail.powf(-THICK) };
        if built {
            let (path, radii, sides) = lean.wood(&[p, m, e], &[thick, thick * 0.65, thick * 0.25], 3);
            k.tube("wood", mat, &path, &radii, TubeOpt { sides, cap: false });
        }
        if let Some(snow) = snow {
            if r.is(0.55) {
                let size = r.within(0.025, 0.055);
                snow_pad(k, snow, add(m, [0.0, thick * 0.5, 0.0]), size, r, lean);
            }
        }
        for j in 0..3 {
            let a = if j != 0 { mixv(m, e, j as f64 * 0.3) } else { mixv(p, m, 0.7) };
            let way = unit(add(add(d, rand3(r)), [0.0, 0.3, 0.0]));
            let f = add(a, mul(way, reach * r.within(0.22, 0.45)));
            let s = unit(cross(sub(f, a), [0.0, 0.0, 1.0]));
            if built && (lean.full() || j == 1) {
                tri(k, "wood", mat, add(a, mul(s, thick * 0.45)), add(a, mul(s, -thick * 0.45)), f, [0.0, 0.6, 0.8]);
            }
        }
    }
}
/// The roots that spread from the foot of a trunk of the radius `thick`.
fn roots(k: &mut Kit, r: &mut Draw, mat: usize, thick: f64, n: usize, lean: &Lean) {
    let a0 = r.next() * TAU;
    for i in 0..n {
        let a = a0 + i as f64 / n as f64 * TAU + r.within(-0.4, 0.4);
        let (c, s) = (a.cos(), a.sin());
        let l = thick * r.within(2.0, 3.3);
        let p2 = [c * l * 0.75 + r.within(-0.1, 0.1) * thick, thick * 0.14, s * l * 0.75];
        let x = c * l + r.within(-0.3, 0.3) * thick;
        let p3 = [x, 0.0, s * l + r.within(-0.3, 0.3) * thick];
        let pts = [[c * thick * 0.45, thick * 1.5, s * thick * 0.45], [c * thick * 1.25, thick * 0.42, s * thick * 1.25], p2, p3];
        let (pts, radii, sides) = lean.wood(&pts, &[thick * 0.5, thick * 0.4, thick * 0.2, thick * 0.04], 6);
        k.tube("wood", mat, &pts, &radii, TubeOpt { sides, cap: false });
    }
}

/// The ranges every kind of tree has, with its own usual, least and greatest height.
fn tree_range(tall: f64, min: f64, max: f64) -> Vec<Range> {
    vec![
        range("tall", "Height", tall, min, max, 0.5),
        range("spread", "Spread", 55.0, 0.0, 100.0, 5.0),
        range("age", "Age", 45.0, 0.0, 100.0, 5.0),
        range("leaves", "Leaves", 70.0, 0.0, 100.0, 5.0),
        range("lean", "Lean", 15.0, 0.0, 100.0, 5.0),
    ]
}

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    trees::register(all);
    shrubs::register(all);
    dead::register(all);
}
