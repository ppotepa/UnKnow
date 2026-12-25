//! Bush, hedge and flower bed.
use super::{bend, blade, clump, leaf, leaf_mats, limb, Lean, rand3, season, snow_mat, snow_pad, sphere, tri, twigs};
use crate::kinds::{range, Choice, Kind, Group};
use solid::math::{add, cross, hash, mul, noise, round, sign, step, sub, unit, whole, TAU, V3};
use solid::tex::{self, Rough};
use solid::{BallOpt, Draw, Kit, SheetOpt, Stuff, Val};
use std::f64::consts::PI;

const G: Group = Group::Nature;

/// A clump of stems a bush is made of: where its leaves sit and how big it is.
struct Spot {
    p: V3,
    c: f64,
}

fn bush(k: &mut Kit, d: &Val, r: &mut Draw) {
    let winter = d.s("season") == "winter";
    let wood = k.mat("#5a4a36", Stuff::Bark, tex::rough(Rough { size: 0.1, much: 0.2, ..Rough::default() }));
    let sets = leaf_mats(k, "bush", d.s("season"));
    let h = d.n("tall");
    let w = d.n("wide") / 2.0;
    let crown = [0.0, h * 0.45, 0.0];
    let snow = winter.then(|| snow_mat(k));
    let n = round(5.0 + d.n("wide") * 3.0) as usize;
    let mut spots = Vec::with_capacity(n);
    for i in 0..n {
        let a = i as f64 * 2.4 + r.next();
        let f = if i < 2 { 0.2 } else { r.within(0.45, 0.95) };
        let c = (h * 0.4).min(w * 0.55) * r.within(0.75, 1.15);
        let y = (c * 0.62).max(h * (1.0 - 0.55 * f * f) - c * 0.8);
        spots.push(Spot { p: [a.cos() * w * f * 0.85, y, a.sin() * w * f * 0.8], c });
    }
    let leaves = d.n("leaves");
    let mut lighter = Lean::of(d);
    for &Spot { p, c } in &spots {
        let x = r.within(-0.12, 0.12) * w;
        let z = r.within(-0.12, 0.12) * w;
        let path = bend(r, [x, 0.0, z], p, 3, 0.12, 0.1);
        limb(k, wood, &path, 0.025 * (h + 0.4), 0.007, 4, None, &lighter);
        if winter {
            twigs(k, r, wood, p, unit(sub(p, path[1])), c * 1.15, 7, 0.009, None, &mut lighter);
            twigs(k, r, wood, path[2], [0.0, 1.0, 0.0], c, 3, 0.009, None, &mut lighter);
            if r.is(0.5) {
                clump(k, r, p, [c, c * 0.7, c], round(leaves * 0.3), 0.07, sets[0], crown, h * 0.5, &mut lighter);
            }
            for _ in 0..8 {
                let q = sphere(r);
                if q[1] < 0.1 {
                    continue;
                }
                let size = r.within(0.05, 0.11);
                if let Some(snow) = snow {
                    snow_pad(k, snow, add(p, mul(q, c * 0.85)), size, r, &mut lighter);
                }
            }
            continue;
        }
        let count = round((40.0 + 200.0 * leaves / 100.0) * (0.5 + c).min(1.3)).min(round(2100.0 / spots.len() as f64));
        let set = sets[whole(r.next() * sets.len() as f64) as usize];
        clump(k, r, p, [c, c * 0.85, c], count, 0.1, set, crown, h * 0.55, &mut lighter);
    }
    // low leaves close the foot
    if !winter {
        for i in 0..7 {
            let a = i as f64 / 7.0 * TAU + r.next();
            clump(k, r, [a.cos() * w * 0.55, h * 0.13, a.sin() * w * 0.55], [w * 0.34, h * 0.14, w * 0.34], round(18.0 + 34.0 * leaves / 100.0), 0.1, sets[0], crown, h * 0.55, &mut lighter);
        }
    }
    let bears = d.s("bears");
    if bears == "nothing" {
        return;
    }
    let berries = bears == "berries";
    let m = k.mat(if berries { "#96332c" } else { "#e8ddc8" }, if berries { Stuff::Cloth } else { Stuff::Leaf }, None);
    for &Spot { p, c } in &spots {
        let m2 = (36.0 / spots.len() as f64).ceil() as usize;
        for _ in 0..m2 {
            let q = sphere(r);
            let o = add(p, mul(q, c * 1.08));
            if o[1] < 0.05 {
                continue;
            }
            if berries {
                k.ball("fruit", m, o, [0.028; 3], BallOpt { rows: 2, sides: 5, ..BallOpt::default() });
            } else {
                for _ in 0..3 {
                    let n2 = unit(add(q, mul(rand3(r), 0.5)));
                    let at = add(o, mul(rand3(r), 0.04));
                    blade(k, "fruit", m, at, n2, n2, 0.055, 0.05, r);
                }
            }
        }
    }
}

/// The shape of a hedge: how thick and how high it is at each place along it.
#[derive(Clone, Copy)]
struct Hedge {
    long: f64,
    high: f64,
    half: f64,
    wild: f64,
    seed: f64,
}
impl Hedge {
    fn swell(&self, x: f64) -> f64 {
        1.0 + (noise(x * 1.6 + self.seed * 7.0, 3.0) - 0.5) * (0.25 + 0.8 * self.wild)
    }
    fn top(&self, x: f64) -> f64 {
        self.high * (1.0 + (noise(x * 1.1 + self.seed * 3.0, 9.0) - 0.5) * (0.16 + 0.55 * self.wild)) * (0.55 + 0.45 * step(0.0, 0.45, self.long / 2.0 - x.abs()))
    }
    /// The place at `x` along it, the angle `a` round it and `f` of the way out from its middle.
    fn at(&self, x: f64, a: f64, f: f64) -> V3 {
        let (c, s) = (a.cos(), a.sin());
        let h = self.top(x);
        let half = h * 0.5;
        let w = self.half * self.swell(x) * (0.6 + 0.4 * step(0.0, 0.35, self.long / 2.0 - x.abs()));
        let q = |v: f64| sign(v) * v.abs().powf(0.65);
        [x, half + q(s) * half * if s > 0.0 { f } else { 1.0 }, q(c) * w * f]
    }
}

fn hedge(k: &mut Kit, d: &Val, r: &mut Draw) {
    let l = d.n("long");
    let h = d.n("tall");
    let t = d.n("thick") / 2.0;
    let wild = 1.0 - d.n("neat") / 100.0;
    let winter = d.s("season") == "winter";
    let seed = d.n("seed");
    let sets = leaf_mats(k, "bush", d.s("season"));
    let wood = k.mat("#54452f", Stuff::Bark, None);
    let snow = winter.then(|| snow_mat(k));
    let core = k.mat(if winter { "#463c2b" } else { "#3d5030" }, Stuff::Leaf, tex::rough(Rough { size: 0.12, much: 0.3, ..Rough::default() }));
    let shape = Hedge { long: l, high: h, half: t, wild, seed };
    // a dark ragged body within, closed at its ends
    let fill = if winter { 0.3 } else { 0.7 };
    if !winter {
        k.sheet(
            "core",
            core,
            (l * 5.0).ceil() as usize,
            14,
            |s, u| {
                let x = -l / 2.0 + 0.08 + s * (l - 0.16);
                let f = if s == 0.0 || s == 1.0 { 0.05 } else { fill } * (0.8 + 0.4 * noise(x * 6.0, u * 14.0 + seed));
                let p = shape.at(x, u * TAU, f);
                [p[0], p[1].max(0.02), p[2]]
            },
            SheetOpt { closed: true, ..SheetOpt::default() },
        );
    }
    let mut x = -l / 2.0 + 0.2;
    while x < l / 2.0 - 0.1 {
        let ax = x + r.within(-0.25, 0.25);
        let aa = r.within(0.3, 2.8);
        let af = r.within(0.6, 0.9);
        let p = shape.at(ax, aa, af);
        let z = r.within(-0.45, 0.45) * t;
        let path = bend(r, [x, 0.0, z], p, 3, 0.22, 0.0);
        let thick = r.within(0.018, 0.032);
        limb(k, wood, &path, thick, 0.008, 4, None, &Lean::of(d));
        if winter {
            for i in 0..3 {
                let qx = x + r.within(-0.2, 0.2);
                let qa = r.within(-0.5, 3.6);
                let qf = r.within(0.4, 0.85);
                let mut q = shape.at(qx, qa, qf);
                q[1] = q[1].max(0.1);
                let dx = r.within(-1.0, 1.0);
                let dy = r.within(0.1, 0.9);
                twigs(k, r, wood, q, unit([dx, dy, q[2]]), 0.27 + 0.14 * wild, if i % 2 != 0 { 1 } else { 2 }, 0.008, None, &mut Lean::of(d));
            }
            for _ in 0..5 {
                let qx = x + r.within(-0.2, 0.2);
                let qa = r.within(-0.4, 3.5);
                let qf = r.within(0.7, 1.05);
                let mut q = shape.at(qx, qa, qf);
                q[1] = q[1].max(0.06);
                let mat = sets[0][whole(r.next() * 3.0) as usize];
                let flat = rand3(r);
                leaf(k, "leaves", mat, q, flat, [0.0, 0.8, 0.6], 0.07, 0.045, r);
            }
        }
        x += r.within(0.16, 0.36);
    }
    if let Some(snow) = snow {
        let m = round(l * 44.0) as usize;
        for _ in 0..m {
            let x = r.within(-l / 2.0 + 0.08, l / 2.0 - 0.08);
            let qa = r.within(0.75, 2.4);
            let qf = r.within(0.82, 1.02);
            let q = shape.at(x, qa, qf);
            let size = r.within(0.05, 0.11);
            snow_pad(k, snow, q, size, r, &mut Lean::of(d));
        }
    }
    let most = if winter { 110.0 } else { 820.0 };
    let n = round(l * f64::min(most, most * (h + 2.0 * t) / 2.2)) as usize;
    for _ in 0..n {
        let end = r.is(t * 2.0 / (l + t * 2.0));
        let x = if end {
            let side = if r.is(0.5) { 1.0 } else { -1.0 };
            side * (l / 2.0 - r.within(0.0, 0.18))
        } else {
            r.within(-l / 2.0 + 0.02, l / 2.0 - 0.02)
        };
        let a = r.within(-0.55, PI + 0.55);
        let f0 = if end { r.within(0.3, 1.05) } else { r.within(0.84, 1.1) };
        let f = f0 + if r.is(0.04) { r.within(0.0, 0.3) * wild } else { 0.0 };
        let mut p = shape.at(x, a, f);
        p[1] = (p[1] + if end { r.within(-0.1, 0.1) } else { 0.0 }).max(0.04);
        let o = unit([if end { sign(x) * 0.9 } else { 0.0 }, a.sin(), a.cos()]);
        let n2 = unit(add(o, [0.0, 0.35, 0.0]));
        let v = 0.22 + a.sin() * 0.5 + (p[1] / h - 0.5) * 0.7 + (noise(x * 3.0 + seed, a * 2.0) - 0.5) * 1.1 + r.within(-0.3, 0.3);
        let pick = whole((noise(x * 1.3, seed) * 1.3 + r.next() * 0.45) * sets.len() as f64) as usize;
        let mat = sets[pick % sets.len()][if v < -0.15 {
            0
        } else if v > 0.58 {
            2
        } else {
            1
        }];
        let flat = unit(add(o, mul(rand3(r), 0.8)));
        let long = r.within(0.09, 0.145);
        let across = r.within(0.07, 0.105);
        blade(k, "leaves", mat, p, flat, n2, long, across, r);
    }
}

/// The colours of the blooms of a flower bed.
fn blooms(colour: &str) -> &'static [&'static str] {
    match colour {
        "red" => &["#a93b30", "#bf5340", "#8f2f33"],
        "yellow" => &["#d8ab34", "#e0c250", "#c98a2c"],
        "white" => &["#e6e0ce", "#d9d2c2", "#efe6cf"],
        "blue" => &["#5f6ea6", "#7a6aa8", "#8c96bd"],
        _ => &["#b8473a", "#d6a63a", "#e6ddc6", "#7a6aa8", "#c9788a"],
    }
}

/// A bed of earth edged with stones, leaves and blooms.
fn flowers(k: &mut Kit, d: &Val, r: &mut Draw) {
    let winter = d.s("season") == "winter";
    let (a, b) = (d.n("long") / 2.0, d.n("deep") / 2.0);
    let seed = d.n("seed");
    let soil = k.mat("#5b4534", Stuff::Earth, tex::rough(Rough { size: 0.06, much: 0.3, ..Rough::default() }));
    let stone = [k.mat("#8d877a", Stuff::Stone, None), k.mat("#776f63", Stuff::Stone, None), k.mat("#9a907e", Stuff::Stone, None)];
    let colours = match d.s("season") {
        "autumn" => ["#6d6c34", "#8a7c3a", "#596030"],
        "winter" => ["#6b6344", "#57503a", "#7a7152"],
        _ => ["#4f6c34", "#668240", "#40592e"],
    };
    let greens = colours.map(|c| k.mat(c, Stuff::Leaf, None));
    let oval = |t: f64, f: f64| {
        let g = t * TAU;
        let (c, s) = (g.cos(), g.sin());
        let q = |v: f64| sign(v) * v.abs().powf(0.6);
        [q(c) * a * f, q(s) * b * f]
    };
    k.sheet(
        "soil",
        soil,
        3,
        22,
        |s, t| {
            let [x, z] = oval(t, (1.0 - s) * (1.0 + (noise(t * 19.0, seed) - 0.5) * 0.14));
            [x, s * 0.09 + if s > 0.0 { noise(x * 9.0, z * 9.0) * 0.045 } else { 0.0 }, z]
        },
        SheetOpt { closed: true, out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() },
    );
    let n = round((a + b) * 2.0 * 6.0).min(20.0) as usize;
    for i in 0..n {
        if hash(i as f64 * 3.1 + seed) * 100.0 > d.n("edged") {
            continue;
        }
        let [x, z] = oval((i as f64 + r.within(-0.2, 0.2)) / n as f64, 1.02);
        let s = r.within(0.05, 0.085);
        let turn = r.next() * 360.0;
        let mat = stone[whole(r.next() * 3.0) as usize];
        let bump = |v: V3| 0.85 + 0.35 * noise(v[0] * 3.0 + i as f64, v[1] * 3.0 + v[2] * 4.0);
        k.at([x, s * 0.45, z], turn, |k| {
            k.ball("edge", mat, [0.0; 3], [s * 1.3, s * 0.75, s * 0.9], BallOpt { rows: 3, sides: 6, bump: Some(&bump), ..BallOpt::default() });
        });
    }
    let bl: Vec<usize> = blooms(d.s("colour")).iter().map(|&c| k.mat(c, Stuff::Cloth, None)).collect();
    let eye = k.mat("#b58a2e", Stuff::Cloth, None);
    let m = round(a * b * 4.0 * (20.0 + 0.8 * d.n("full"))).min(95.0) as usize;
    if winter {
        let sn = snow_mat(k);
        for _ in 0..30 {
            let t = r.next();
            let [x, z] = oval(t, r.next().sqrt() * 0.85);
            let size = r.within(0.05, 0.12);
            snow_pad(k, sn, [x, 0.09, z], size, r, &mut Lean::of(d));
        }
    }
    for _ in 0..m {
        let t = r.next();
        let [x, z] = oval(t, r.next().sqrt() * 0.9);
        let h = d.n("tall") * (0.55 + 0.65 * noise(x * 3.0 + seed, z * 3.0)) * r.within(0.75, 1.1);
        let g = noise(x * 4.0 + 7.0, z * 4.0 + seed);
        for _ in 0..5 {
            let ang = r.next() * TAU;
            let rad = r.within(0.02, 0.1);
            let n2 = unit([ang.cos() * 0.5, 1.0, ang.sin() * 0.5]);
            let mat = greens[whole(r.next() * 3.0) as usize];
            let y = 0.09 + r.next() * h * 0.6;
            let long = r.within(0.1, 0.17);
            let across = r.within(0.045, 0.075);
            blade(k, "plant", mat, [x + ang.cos() * rad, y, z + ang.sin() * rad], n2, n2, long, across, r);
        }
        if winter || r.next() > if d.s("season") == "autumn" { 0.4 } else { 0.8 } {
            continue;
        }
        let col = bl[whole(g * bl.len() as f64 * 2.2) as usize % bl.len()];
        let tx = x + r.within(-0.05, 0.05);
        let tz = z + r.within(-0.05, 0.05);
        let top = [tx, 0.1 + h, tz];
        let s = r.within(0.028, 0.048);
        tri(k, "plant", greens[0], [x - 0.006, 0.08, z], [x + 0.006, 0.08, z], top, [0.0, 0.7, 0.7]);
        let lx = r.within(-0.3, 0.3);
        let lz = r.within(0.0, 0.7);
        let tilt = unit([lx, 1.0, lz]);
        let e1 = unit(cross(tilt, [1.0, 0.0, 0.0]));
        let e2 = cross(tilt, e1);
        let turn = r.next() * TAU;
        for j in 0..5 {
            let g1 = turn + j as f64 / 5.0 * TAU;
            let p = |g2: f64| add(top, add(mul(e1, g2.cos() * s), mul(e2, g2.sin() * s)));
            tri(k, "bloom", col, top, p(g1 - 0.52), p(g1 + 0.52), tilt);
        }
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[i1, j1]: [f64; 2]| add(add(top, mul(tilt, 0.006)), add(mul(e1, i1 * s * 0.25), mul(e2, j1 * s * 0.25))));
        k.face("bloom", eye, &corners, None);
    }
}

/// Adds bush, hedge and flower bed, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "bush",
        label: "Bush",
        group: G,
        range: vec![range("tall", "Height", 1.1, 0.4, 2.2, 0.1), range("wide", "Width", 1.4, 0.5, 3.0, 0.1), range("leaves", "Leaves", 75.0, 0.0, 100.0, 5.0)],
        choose: vec![season(), Choice::new("bears", "Bears", &["nothing", "berries", "flowers"])],
        make: bush,
        parts: None,
    });
    all.push(Kind {
        name: "hedge",
        label: "Hedge",
        group: G,
        range: vec![
            range("long", "Length", 4.0, 1.0, 10.0, 0.5),
            range("tall", "Height", 1.2, 0.5, 2.2, 0.1),
            range("thick", "Thickness", 0.8, 0.4, 1.5, 0.1),
            range("neat", "Trimmed", 40.0, 0.0, 100.0, 5.0),
        ],
        choose: vec![season()],
        make: hedge,
        parts: None,
    });
    all.push(Kind {
        name: "flowers",
        label: "Flower bed",
        group: G,
        range: vec![
            range("long", "Length", 1.6, 0.6, 4.0, 0.1),
            range("deep", "Depth", 0.8, 0.4, 1.6, 0.1),
            range("tall", "Height", 0.4, 0.15, 1.0, 0.05),
            range("full", "Fullness", 65.0, 10.0, 100.0, 5.0),
            range("edged", "Stone edging", 60.0, 0.0, 100.0, 5.0),
        ],
        choose: vec![Choice::new("colour", "Colour", &["mixed", "red", "yellow", "white", "blue"]), season()],
        make: flowers,
        parts: None,
    });
}
