//! Stump, rock and log.
use super::{bark, leaf, season, snow_mat, snow_pad, tri, Lean};
use crate::kinds::{range, Choice, Kind, Group};
use solid::math::{add, cross, dot, mix, mixv, mul, noise, round, step, sub, unit, whole, TAU, V3};
use solid::mesh::tex;
use solid::tex::{Rough, Wood};
use solid::{BeamOpt, BoxOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt, Val};
use std::collections::HashMap;
use std::f64::consts::PI;

const G: Group = Group::Nature;

/// The end grain of sawn wood, its years round the place (`cx`, `cz`).
fn wood_rings(k: &mut Kit, cx: f64, cz: f64) -> usize {
    let a = k.mat("#a58a64", Stuff::Wood, None);
    let b = k.mat("#8a6e4c", Stuff::Wood, None);
    let c = k.mat("#66503a", Stuff::Wood, None);
    k.mat(
        "#a58a64",
        Stuff::Wood,
        tex(move |u, w, q| {
            let (x, y) = (u - cx, w - cz);
            let d = x.hypot(y) + (noise(x * 7.0, y * 7.0) - 0.5) * 0.05;
            let g = (y.atan2(x) * 3.0 + noise(d * 12.0, 3.0) * 2.0).abs() % 3.0;
            q.m = if d < 0.035 {
                c
            } else if (d * 34.0) % 1.0 < 0.34 {
                b
            } else {
                a
            };
            if g < 0.09 && d > 0.06 && noise(x * 30.0, y * 30.0) > 0.35 {
                q.m = c;
            }
        }),
    )
}
/// The two materials of moss.
fn mossy(k: &mut Kit) -> [usize; 2] {
    let rough = || solid::tex::rough(Rough { size: 0.05, much: 0.35, ..Rough::default() });
    [k.mat("#56652e", Stuff::Leaf, rough()), k.mat("#6a7a36", Stuff::Leaf, rough())]
}
/// The two materials of the grass that stands round a thing on the ground.
fn grass(k: &mut Kit, winter: bool) -> [usize; 2] {
    if winter { ["#7f784f", "#978f5f"] } else { ["#60773a", "#768c44"] }.map(|c| k.mat(c, Stuff::Grass, None))
}
/// A standing or lying round of wood: rings of points, the end a disk with its own uv so the years show.
fn disk(k: &mut Kit, mat: usize, pts: &[V3], mid: V3, uv: impl Fn(V3) -> [f64; 2], n: V3) {
    let p = k.part("cut");
    let [u, w] = uv(mid);
    let c = k.vert(mid, n, u, w);
    let s = k.nv();
    for &q in pts {
        let [u, w] = uv(q);
        k.vert(q, n, u, w);
    }
    for i in 0..pts.len() {
        k.tri(c, s + i, s + (i + 1) % pts.len(), mat, p);
    }
}

fn stump(k: &mut Kit, d: &Val, r: &mut Draw) {
    let thick = d.n("thick") / 2.0;
    let h = d.n("high");
    let wood = bark(k, "oak");
    let moss = mossy(k);
    let n = 20;
    let s0 = r.within(-0.12, 0.12);
    let s1 = r.within(-0.12, 0.12);
    let seed = d.n("seed");
    let broken = d.s("top") == "broken";
    let rad = |t: f64, f: f64| thick * f * (1.0 + (noise((t * TAU).cos() * 2.4 + seed, (t * TAU).sin() * 2.4) - 0.5) * 0.5);
    let top_y = |t: f64| {
        if broken {
            h * (0.62 + 0.75 * noise(t * 11.0 + seed, 2.0) * step(0.0, 0.5, (t - 0.5).abs() * 2.0))
        } else {
            h + (t * TAU).cos() * thick * s0 + (t * TAU).sin() * thick * s1
        }
    };
    let at = |t: f64, s: f64| {
        let f = 1.0 + 0.5 * (1.0 - s).powf(4.0);
        let x = rad(t % 1.0, f);
        [(t * TAU).sin() * x, s * top_y(t % 1.0), (t * TAU).cos() * x]
    };
    let uv = |s: f64, t: f64| [s * h, t * TAU * thick];
    k.sheet("bark", wood, 6, n, |s, t| at(t, s), solid::SheetOpt { closed: true, uv: Some(&uv), out: None });
    let ring: Vec<V3> = (0..n).map(|i| at(i as f64 / n as f64, 1.0)).collect();
    let mid = [0.0, if broken { h * 0.55 } else { h + 0.002 }, 0.0];
    let rings = wood_rings(k, 0.0, 0.0);
    disk(k, rings, &ring, mid, |q| [q[0], q[2]], [0.0, 1.0, 0.0]);
    let m = round(d.n("roots")) as usize;
    for i in 0..m {
        let a = i as f64 / m as f64 * TAU + r.within(-0.3, 0.3);
        let (c, s) = (a.cos(), a.sin());
        let b = a + r.within(-0.45, 0.45);
        let l = thick * r.within(1.9, 2.6);
        let pts = [
            [c * thick * 0.6, h * 0.5, s * thick * 0.6],
            [c * thick * 1.2, thick * 0.24, s * thick * 1.2],
            [(c + b.cos()) * l * 0.42, thick * 0.12, (s + b.sin()) * l * 0.42],
            [b.cos() * l, 0.0, b.sin() * l],
        ];
        k.tube("roots", wood, &pts, &[thick * 0.3, thick * 0.25, thick * 0.17, thick * 0.07], TubeOpt { sides: 7, cap: false });
    }
    let m = round(d.n("moss") * 2.2) as usize;
    for _ in 0..m {
        let jolt = r.within(-0.22, 0.22);
        let t = (0.55 + jolt * r.within(0.0, 1.6) + seed * 0.13) % 1.0;
        let s = r.next().powf(1.6) * 0.9;
        let p = at((t + 1.0) % 1.0, s);
        let o = unit([p[0], 0.5, p[2]]);
        let mat = moss[whole(r.next() * 2.0) as usize];
        let long = r.within(0.035, 0.09);
        let across = r.within(0.03, 0.06);
        leaf(k, "moss", mat, add(p, mul(o, 0.014)), o, o, long, across, r);
    }
    if d.s("season") == "winter" {
        let sn = snow_mat(k);
        for _ in 0..9 {
            let a = r.next() * TAU;
            let f = r.next().sqrt() * 0.62 * thick;
            let size = thick * r.within(0.22, 0.4);
            snow_pad(k, sn, [a.sin() * f, top_y((a / TAU) % 1.0) + 0.006, a.cos() * f], size, r, &mut Lean::of(d));
        }
    }
    if d.s("top") == "chopping" {
        let iron = k.mat("#66686c", Stuff::Metal, None);
        let ash = k.mat("#8a6a42", Stuff::Wood, solid::tex::wood(Wood::default()));
        let turn = r.within(-40.0, 40.0);
        k.at([thick * 0.12, h, 0.0], [0.0, turn, 0.0], |k| {
            k.block("axe", iron, [0.0, -0.02, 0.0], [0.035, 0.15, 0.11], BoxOpt { taper: [0.9, 0.75], ..BoxOpt::default() });
            k.beam("axe", ash, [0.0, 0.1, 0.0], [0.5, 0.42, 0.06], 0.032, 0.045, BeamOpt::default());
        });
    }
    if r.is(0.6) && d.s("season") != "winter" {
        let cap = k.mat("#a9703f", Stuff::Cloth, None);
        let stem = k.mat("#d8ccb0", Stuff::Cloth, None);
        let a = r.next() * TAU;
        for _ in 0..5 {
            let g = a + r.within(-0.35, 0.35);
            let x = g.sin() * thick * r.within(1.4, 1.8);
            let z = g.cos() * thick * r.within(1.4, 1.8);
            let high = r.within(0.04, 0.09);
            k.tube("mushroom", stem, &[[x, 0.0, z], [x, high, z]], &[0.012], TubeOpt { sides: 5, cap: false });
            k.lathe("mushroom", cap, [x, high - 0.008, z], &[[0.0, 0.0], [high * 0.6, 0.0], [high * 0.45, high * 0.28], [0.0, high * 0.45]], LatheOpt { sides: 8, ..LatheOpt::default() });
        }
    }
}

/// What grows or lies on a rock where it looks up: moss, or snow in winter.
#[derive(Clone, Copy)]
struct Cover {
    mats: [usize; 2],
    snow: bool,
}

/// A lump of rock: a many-sided ball jolted by noise and cut off flat where it lies; every face flat, mossy where it
/// looks up.
#[allow(clippy::too_many_arguments)]
fn boulder(k: &mut Kit, r: &mut Draw, at: V3, size: V3, mats: [usize; 3], moss: Cover, much: f64, seed: f64, level: usize) {
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let mut v: Vec<V3> = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .into_iter()
    .map(unit)
    .collect();
    let mut f: Vec<[usize; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let mut mids: HashMap<(usize, usize), usize> = HashMap::new();
    for _ in 0..level {
        let mut next = Vec::with_capacity(f.len() * 4);
        for [a, b, c] in f {
            let mut mid = |a: usize, b: usize| {
                *mids.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let p = unit(add(v[a], v[b]));
                    v.push(p);
                    v.len() - 1
                })
            };
            let (x, y, z) = (mid(a, b), mid(b, c), mid(c, a));
            next.extend([[a, x, z], [b, y, x], [c, z, y], [x, y, z]]);
        }
        f = next;
    }
    let cuts: [(V3, f64); 7] = std::array::from_fn(|_| {
        let x = r.within(-1.0, 1.0);
        let y = r.within(-0.3, 1.0);
        let z = r.within(-1.0, 1.0);
        (unit([x, y, z]), r.within(0.66, 0.95))
    });
    let places: Vec<V3> = v
        .iter()
        .map(|&v| {
            let mut f = 0.82 + 0.5 * noise(v[0] * 1.7 + seed, v[1] * 1.7 + v[2] * 1.1) + 0.16 * noise(v[1] * 4.5 + seed, v[2] * 4.5 + v[0] * 3.0);
            for &(n, d) in &cuts {
                let x = dot(v, n);
                if x > 0.0 {
                    f = f.min(d * 1.1 / x);
                }
            }
            let mut p = [v[0] * size[0] * f, v[1] * size[1] * f, v[2] * size[2] * f];
            if p[1] < -size[1] * 0.35 {
                p[1] = -size[1] * 0.35;
            }
            add(at, add(p, [0.0, size[1] * 0.35, 0.0]))
        })
        .collect();
    let part = k.part("rock");
    for [a, b, c] in f {
        let mut n = unit(cross(sub(places[b], places[a]), sub(places[c], places[a])));
        let m = mul(add(add(places[a], places[b]), places[c]), 1.0 / 3.0);
        if dot(n, sub(m, add(at, [0.0, size[1] * 0.4, 0.0]))) < 0.0 {
            n = mul(n, -1.0);
        }
        let up = if moss.snow { n[1] > 0.62 } else { n[1] > 1.02 - much / 90.0 };
        let green = up && noise(m[0] * 5.0 + seed, m[2] * 5.0 + m[1] * 3.0) < if moss.snow { 0.82 } else { 0.3 + much / 140.0 };
        let mat = if green {
            moss.mats[if noise(m[0] * 9.0, m[2] * 9.0) > 0.5 { 1 } else { 0 }]
        } else {
            mats[whole((noise(m[0] * 3.0 + seed, m[1] * 5.0 + m[2] * 3.0) * 5.0) % mats.len() as f64) as usize]
        };
        let s = k.nv();
        for i in [a, b, c] {
            let q = places[i];
            let soft = unit(sub(q, add(at, [0.0, size[1] * 0.4, 0.0])));
            k.vert(q, unit(add(mul(n, 0.8), mul(soft, 0.2))), q[0] + q[2], q[1]);
        }
        k.tri(s, s + 1, s + 2, mat, part);
    }
}

fn rock(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size") / 2.0;
    let speck = solid::tex::rough(Rough { size: 0.09, much: 0.22, ..Rough::default() });
    let mats = ["#8a857a", "#97907f", "#7c786f"].map(|c| k.mat(c, Stuff::Stone, speck.clone()));
    let winter = d.s("season") == "winter";
    let moss = if winter { Cover { mats: [snow_mat(k), snow_mat(k)], snow: true } } else { Cover { mats: mossy(k), snow: false } };
    let h = s * (0.95 - d.n("flat") / 100.0 * 0.55) * r.within(0.8, 1.2);
    let turn = r.next() * 360.0;
    let (much, seed) = (d.n("moss"), d.n("seed"));
    k.at([0.0; 3], turn, |k| {
        let x = s * r.within(0.95, 1.3);
        let z = s * r.within(0.7, 1.0);
        boulder(k, r, [0.0; 3], [x, h, z], mats, moss, much, seed * 3.3, 3);
    });
    for i in 0..round(d.n("company")) as usize {
        let a = r.next() * TAU;
        let q = s * r.within(0.09, 0.3);
        boulder(k, r, [a.cos() * (s * 1.2 + q), 0.0, a.sin() * (s * 1.0 + q)], [q * 1.2, q * 0.75, q], mats, moss, much * 0.6, i as f64 * 7.7 + seed, 1);
    }
    let g = grass(k, winter);
    for _ in 0..150 {
        let a = r.next() * TAU;
        let x = a.cos() * s * r.within(0.95, 1.22);
        let z = a.sin() * s * r.within(0.75, 1.0);
        let mat = g[whole(r.next() * 2.0) as usize];
        let tx = x + r.within(-0.06, 0.06);
        let ty = r.within(0.06, 0.16);
        let tz = z + r.within(-0.06, 0.06);
        tri(k, "grass", mat, [x - 0.012, 0.0, z], [x + 0.012, 0.0, z + 0.005], [tx, ty, tz], [0.0, 1.0, 0.3]);
    }
}

fn log(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long");
    let thick = d.n("thick") / 2.0;
    let wood = bark(k, d.s("sort"));
    let moss = mossy(k);
    let (n, rows) = (14, 10);
    let b1 = r.within(-1.0, 1.0) * d.n("bent") / 100.0 * long * 0.14;
    let taper = r.within(0.74, 0.88);
    let seed = d.n("seed");
    let rad = |s: f64, t: f64| thick * mix(1.0, taper, s) * (1.0 + (noise(s * long * 3.0 + seed, (t * TAU).cos() * 1.8 + (t * TAU).sin() * 2.7) - 0.5) * 0.2);
    let line = |s: f64| (s * PI).sin() * b1;
    let at = |s: f64, t: f64| {
        let x = rad(s, t % 1.0);
        let y = thick * mix(1.0, taper, s) * 0.9 + (t * TAU).cos() * x;
        [-long / 2.0 + s * long, y.max(0.0), line(s) + (t * TAU).sin() * x]
    };
    let uv = |s: f64, t: f64| [s * long, t * TAU * thick];
    k.sheet("bark", wood, rows, n, at, solid::SheetOpt { closed: true, uv: Some(&uv), out: None });
    for s in [0.0, 1.0] {
        let ring: Vec<V3> = (0..n).map(|i| at(s, i as f64 / n as f64)).collect();
        let cy = thick * mix(1.0, taper, s) * 0.9;
        let rings = wood_rings(k, 0.0, 0.0);
        disk(k, rings, &ring, [-long / 2.0 + s * long, cy, line(s)], |q| [q[2] - line(s), q[1] - cy], [if s != 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0]);
    }
    for _ in 0..round(d.n("stubs")) as usize {
        let s = r.within(0.15, 0.85);
        let t = r.within(-0.3, 0.3);
        let p = at(s, (t + 1.0) % 1.0);
        let o = unit([r.within(-0.5, 0.5), (t * TAU).cos(), (t * TAU).sin()]);
        let from = add(p, mul(o, -thick * 0.3));
        let to = add(p, mul(o, thick * r.within(0.35, 1.1)));
        k.tube("stub", wood, &[from, mixv(from, to, 0.6), to], &[thick * 0.24, thick * 0.18, thick * 0.12], TubeOpt { sides: 7, cap: false });
        let end = k.mat("#a88760", Stuff::Wood, None);
        k.lathe("stub", end, to, &[[0.0, -0.004], [thick * 0.12, -0.004], [0.0, thick * 0.16]], LatheOpt { sides: 6, ..LatheOpt::default() });
    }
    for _ in 0..round(d.n("moss") * long * 3.5) as usize {
        let s = r.next();
        if noise(s * long * 2.2 + seed, 5.0) < 0.45 {
            continue;
        }
        let t = r.within(-0.2, 0.2);
        let p = at(s, (t + 1.0) % 1.0);
        let o = unit([0.0, (t * TAU).cos(), (t * TAU).sin()]);
        let mat = moss[whole(r.next() * 2.0) as usize];
        let l = r.within(0.05, 0.12);
        let w = r.within(0.04, 0.08);
        leaf(k, "moss", mat, add(p, mul(o, 0.012)), o, o, l, w, r);
    }
    let winter = d.s("season") == "winter";
    if winter {
        let sn = snow_mat(k);
        for _ in 0..round(long * 22.0) as usize {
            let s = r.next();
            let p = at(s, (r.within(-0.1, 0.1) + 1.0) % 1.0);
            let size = thick * r.within(0.25, 0.55);
            snow_pad(k, sn, [p[0], p[1] + 0.008, p[2]], size, r, &mut Lean::of(d));
        }
    }
    let g = grass(k, winter);
    for _ in 0..round(long * 70.0) as usize {
        let x = r.within(-long / 2.0, long / 2.0);
        let base = line((x + long / 2.0) / long);
        let side = if r.is(0.5) { 1.0 } else { -1.0 };
        let z = base + side * thick * r.within(0.75, 1.05);
        let mat = g[whole(r.next() * 2.0) as usize];
        let tx = x + r.within(-0.07, 0.07);
        let ty = r.within(0.07, 0.2);
        let tz = z + r.within(-0.06, 0.06);
        tri(k, "grass", mat, [x - 0.012, 0.0, z], [x + 0.012, 0.0, z + 0.006], [tx, ty, tz], [0.0, 1.0, 0.3]);
    }
}

/// Adds stump, rock and log, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "stump",
        label: "Stump",
        group: G,
        range: vec![
            range("thick", "Thickness", 0.6, 0.25, 1.2, 0.05),
            range("high", "Height", 0.45, 0.15, 1.0, 0.05),
            range("moss", "Moss", 40.0, 0.0, 100.0, 5.0),
            range("roots", "Roots", 5.0, 0.0, 8.0, 1.0),
        ],
        choose: vec![Choice::new("top", "Top", &["sawn", "broken", "chopping"]), season()],
        make: stump,
        parts: None,
    });
    all.push(Kind {
        name: "rock",
        label: "Rock",
        group: G,
        range: vec![
            range("size", "Size", 1.0, 0.25, 2.5, 0.05),
            range("flat", "Flatness", 35.0, 0.0, 100.0, 5.0),
            range("moss", "Moss", 35.0, 0.0, 100.0, 5.0),
            range("company", "Smaller stones", 3.0, 0.0, 8.0, 1.0),
        ],
        choose: vec![season()],
        make: rock,
        parts: None,
    });
    all.push(Kind {
        name: "log",
        label: "Log",
        group: G,
        range: vec![
            range("long", "Length", 2.6, 1.0, 6.0, 0.1),
            range("thick", "Thickness", 0.45, 0.2, 0.9, 0.05),
            range("moss", "Moss", 35.0, 0.0, 100.0, 5.0),
            range("stubs", "Broken branches", 3.0, 0.0, 7.0, 1.0),
            range("bent", "Crooked", 30.0, 0.0, 100.0, 5.0),
        ],
        choose: vec![Choice::new("sort", "Wood", &["oak", "birch", "pine"]), season()],
        make: log,
        parts: None,
    });
}
