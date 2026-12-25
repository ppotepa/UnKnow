//! The tavern table, the vegetable bed and the rose arch.
use crate::shapes::seed_or_one;
use crate::goods::{blendc, goods, litter, on_top, plank, snow_m, snow_on};
use crate::kinds::{range, Choice, Kind};
use crate::street::cloth::{dye_of, DYE};
use crate::street::parts::{kept, log, pick, stone, wood, worn};
use crate::street::thing;
use solid::math::{len, mix, noise, round, sub, TAU, V3};
use solid::tex::{self, Cloth, Rough};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// The upright way of a post's height.
const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// What is laid on a tavern table of length `long`.
fn laid_table(k: &mut Kit, r: &mut Draw, long: f64, high: f64, laid: &str) {
    for i in 0..4 {
        let x = if i < 2 { -1.0 } else { 1.0 } * r.within(0.15, long / 2.0 - 0.15);
        let z = if i & 1 == 1 { 1.0 } else { -1.0 } * r.within(0.1, 0.24);
        let turn = r.next() * 360.0;
        let mut o = Val::map();
        o.set("sort", "any").set("glaze", "any");
        goods(k, "mug", [x, high, z], turn, Some(r), &o);
    }
    let x = r.within(-0.1, 0.1);
    let z = r.within(-0.08, 0.08);
    let turn = r.next() * 360.0;
    let mut o = Val::map();
    o.set("glaze", "any");
    goods(k, "jug", [x, high, z], turn, Some(r), &o);
    if laid == "a meal" {
        let turn = r.within(-40.0, 40.0);
        let mut o = Val::map();
        o.set("size", 0.9);
        goods(k, "loaf", [long * 0.24, high, -0.06], turn, Some(r), &o);
        for x in [-0.33, 0.02] {
            let mut o = Val::map();
            o.set("crumbs", 2.0).set("wide", 0.23);
            goods(k, "plate", [x * long, high, 0.14], 0.0, Some(r), &o);
        }
    }
}

/// A tavern table outside, a bench on either side.
fn boardtable(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long") * r.within(0.95, 1.06);
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let tone = pick(r, d.s("tone"), &["oak", "pine", "dark", "weathered"]);
    let w = wood(k, tone, age);
    let edge = worn(k, tone, age);
    let leg = wood(k, "dark", age);
    let high = 0.76;
    let trestle = r.is(0.5);
    let laid = pick(r, d.s("laid"), &["mugs", "mugs", "a meal", "nothing"]);
    let n: u32 = if r.is(0.5) { 3 } else { 4 };
    let nf = f64::from(n);
    for i in 0..n {
        let x = r.within(-0.02, 0.02);
        let p = [x, high - 0.055, (f64::from(i) - (nf - 1.0) / 2.0) * 0.72 / nf];
        let size = [long + r.within(-0.07, 0.04), 0.055, 0.72 / nf - 0.008];
        let turn = r.within(-0.5, 0.5);
        let shift = r.next() * 5.0;
        plank(k, w, edge, p, size, turn, shift);
    }
    for e in [-1.0, 1.0] {
        let x = e * (long / 2.0 - 0.2);
        k.block("cleat", leg, [x, high - 0.1, 0.0], [0.09, 0.045, 0.62], BoxOpt::default());
        if trestle {
            for s in [-1.0, 1.0] {
                k.beam(
                    "leg",
                    leg,
                    [x, 0.022, s * 0.3],
                    [x, high - 0.1, -s * 0.16],
                    0.07,
                    0.06,
                    BeamOpt {
                        up: [1.0, 0.0, 0.0],
                        ..BeamOpt::default()
                    },
                );
            }
        } else {
            k.block(
                "slab leg",
                leg,
                [x, 0.0, 0.0],
                [0.07, high - 0.1, 0.42],
                BoxOpt {
                    taper: [1.0, 0.7],
                    ..BoxOpt::default()
                },
            );
            k.block("foot", leg, [x, 0.0, 0.0], [0.13, 0.06, 0.6], BoxOpt::default());
        }
    }
    k.beam("stretcher", w, [-long / 2.0 + 0.2, 0.3, 0.0], [long / 2.0 - 0.2, 0.3, 0.0], 0.05, 0.07, BeamOpt::default());
    for s in [-1.0, 1.0] {
        let z = s * 0.66;
        let off = r.within(-0.1, 0.1);
        let bl = long * r.within(0.88, 1.0);
        let turn = r.within(-2.0, 2.0);
        let shift = r.next() * 5.0;
        plank(k, w, edge, [off, 0.41, z], [bl, 0.06, 0.27], turn, shift);
        for e in [-1.0, 1.0] {
            for q in [-1.0, 1.0] {
                let o = BeamOpt { up: UP, ..BeamOpt::default() };
                k.beam(
                    "peg",
                    leg,
                    [off + e * (bl / 2.0 - 0.12), 0.01, z + q * 0.13],
                    [off + e * (bl / 2.0 - 0.17), 0.42, z + q * 0.07],
                    0.055,
                    0.055,
                    o,
                );
            }
        }
        if season != "summer" {
            on_top(k, r, season, [off, 0.47, z], bl - 0.08, 0.24, None);
        }
    }
    let snowy = season == "winter";
    if laid != "nothing" && !snowy {
        laid_table(k, r, long, high, laid);
    } else {
        on_top(k, r, season, [0.0, high, 0.0], long - 0.1, 0.66, None);
    }
    if season == "summer" && r.is(0.6) {
        let names = DYE.map(|d| d.0);
        let col = dye_of(r.of(&names));
        let mat = kept(k, col, Stuff::Cloth, tex::cloth(Cloth { seed: 4.0, ..Cloth::default() }), "runner");
        k.block("cloth", mat, [-long * 0.36, high + 0.001, 0.0], [0.3, 0.006, 0.74], BoxOpt::default());
    }
}

/// The corners of the four sides of a bed, going round.
const SIDES: [[[f64; 2]; 2]; 4] = [[[-1.0, 1.0], [1.0, 1.0]], [[1.0, 1.0], [1.0, -1.0]], [[1.0, -1.0], [-1.0, -1.0]], [[-1.0, -1.0], [-1.0, 1.0]]];

/// The edging of a vegetable bed of `long` by `wide`.
fn edging(k: &mut Kit, r: &mut Draw, edge: &str, long: f64, wide: f64) {
    if edge == "boards" {
        let w = wood(k, "weathered", 0.6);
        for s in [-1.0, 1.0] {
            let x = r.within(-0.02, 0.02);
            let turn = r.within(-0.5, 0.5).into();
            k.block("edge", w, [x, 0.0, s * (wide / 2.0 - 0.02)], [long, 0.13, 0.035], BoxOpt { turn, ..BoxOpt::default() });
            k.block("edge", w, [s * (long / 2.0 - 0.02), 0.0, 0.0], [0.035, 0.12, wide - 0.08], BoxOpt::default());
            for t in [-1.0, 1.0] {
                let mat = wood(k, "dark", 0.6);
                k.block("peg", mat, [s * (long / 2.0 + 0.01), 0.0, t * (wide / 2.0 + 0.01)], [0.05, 0.18, 0.05], BoxOpt::default());
            }
        }
        return;
    }
    let stonely = edge == "stones";
    for [a, b] in SIDES {
        let p = [a[0] * long / 2.0, 0.0, a[1] * wide / 2.0];
        let q = [b[0] * long / 2.0, 0.0, b[1] * wide / 2.0];
        let l = len(sub(q, p));
        let between = |t: f64| -> V3 { [mix(p[0], q[0], t), mix(p[1], q[1], t), mix(p[2], q[2], t)] };
        if stonely {
            let c = round(l / 0.19);
            for i in 0..c as usize {
                let m = between((i as f64 + 0.5) / c);
                let mat = stone(k, (r.next() * 4.0) as usize);
                let half = [r.within(0.07, 0.11), r.within(0.05, 0.08), r.within(0.07, 0.11)];
                let bump = |v: V3| 1.0 + (noise(v[0] * 3.0 + i as f64, v[2] * 3.0 + v[1]) - 0.5) * 0.5;
                k.ball(
                    "stone",
                    mat,
                    [m[0], 0.082, m[2]],
                    half,
                    BallOpt {
                        rows: 4,
                        sides: 7,
                        bump: Some(&bump),
                        ..BallOpt::default()
                    },
                );
            }
        } else {
            let (from, to) = (between(0.015), between(0.985));
            log(k, [from[0], 0.06, from[2]], [to[0], 0.06, to[2]], 0.055, 7, "#6e5338");
        }
    }
}

/// The leaves of the plants of a bed, redder in autumn.
#[derive(Clone, Copy)]
struct Greens {
    autumn: bool,
}
impl Greens {
    /// The material of a leaf of the colour `c`.
    fn mat(&self, k: &mut Kit, c: &str) -> usize {
        let col = if self.autumn { blendc(c, "#9a7a30", 0.35) } else { c.to_string() };
        kept(k, &col, Stuff::Leaf, tex::rough(Rough { size: 0.02, much: 0.4, seed: 0.0 }), &format!("crop{c}"))
    }
    /// `num` leaves round a plant at (x, z), `h` high and spread by `sp`.
    #[allow(clippy::too_many_arguments)]
    fn leaves(&self, k: &mut Kit, r: &mut Draw, x: f64, z: f64, h: f64, sp: f64, num: u32, c: &str) {
        let m = self.mat(k, c);
        let a0 = r.next() * TAU;
        for i in 0..num {
            let a = a0 + f64::from(i) / f64::from(num) * TAU;
            let (u, v) = (a.sin(), a.cos());
            let hh = h * r.within(0.6, 1.15);
            let e = sp * r.within(0.7, 1.2);
            let pts = [
                [x, 0.09, z],
                [x + u * e * 0.5 - v * sp * 0.28, 0.09 + hh * 0.8, z + v * e * 0.5 + u * sp * 0.28],
                [x + u * e, 0.09 + hh, z + v * e],
                [x + u * e * 0.5 + v * sp * 0.28, 0.09 + hh * 0.8, z + v * e * 0.5 - u * sp * 0.28],
            ];
            k.face("leaf", m, &pts, None);
        }
    }
}

/// One plant of a row of `what` at (x, z).
fn crop_plant(k: &mut Kit, r: &mut Draw, greens: Greens, what: &str, x: f64, z: f64, small: f64) {
    match what {
        "cabbages" => {
            let col = if r.is(0.8) { "#6f9048" } else { "#73486e" };
            let mat = greens.mat(k, col);
            let big = 0.085 * small * r.within(0.8, 1.15);
            k.ball(
                "head",
                mat,
                [x, 0.17 * small, z],
                [big; 3],
                BallOpt {
                    rows: 4,
                    sides: 8,
                    ..BallOpt::default()
                },
            );
            greens.leaves(k, r, x, z, 0.13 * small, 0.19 * small, 5, col);
        }
        "leeks" => {
            let mat = kept(k, "#c9cfa4", Stuff::Leaf, None, "leek");
            k.tube("stem", mat, &[[x, 0.08, z], [x, 0.19 * small, z]], &[0.022], TubeOpt { sides: 5, ..TubeOpt::default() });
            greens.leaves(k, r, x, z, 0.33 * small, 0.11, 4, "#5c7c50");
        }
        "herbs" => {
            let col = *r.of(&["#70854a", "#5f7a42", "#8a9668"]);
            greens.leaves(k, r, x, z, 0.17 * small, 0.12, 9, col);
        }
        _ => {
            let w = wood(k, "weathered", 0.6);
            k.tube("cane", w, &[[x - 0.06, 0.06, z - 0.1], [x + 0.015, 1.05, z]], &[0.012], TubeOpt { sides: 4, ..TubeOpt::default() });
            k.tube("cane", w, &[[x + 0.06, 0.06, z + 0.1], [x - 0.015, 1.1, z]], &[0.012], TubeOpt { sides: 4, ..TubeOpt::default() });
            let mut j = 0.0;
            while j < 16.0 * small {
                let h = r.within(0.12, 0.9);
                let m = greens.mat(k, "#5f8040");
                let px = x + r.within(-0.09, 0.09);
                let pz = z + r.within(-0.09, 0.09) * (1.0 - h * 0.7);
                k.face(
                    "leaf",
                    m,
                    &[[px - 0.045, h, pz], [px, h - 0.03, pz + 0.03], [px + 0.045, h + 0.01, pz], [px, h + 0.045, pz - 0.02]],
                    None,
                );
                j += 1.0;
            }
        }
    }
}

/// Rows of plants inside a low edge.
fn garden(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long") * r.within(0.95, 1.05);
    let wide = d.n("wide");
    let n = round(d.n("rows"));
    let season = d.s("season");
    let crop = pick(r, d.s("crop"), &["cabbages", "leeks", "herbs", "beans", "mixed", "mixed"]);
    let edge = pick(r, d.s("edge"), &["boards", "stones", "logs"]);
    let (winter, autumn) = (season == "winter", season == "autumn");
    let small = if season == "spring" { 0.6 } else { 1.0 };
    let soil = kept(k, "#5a412c", Stuff::Earth, tex::rough(Rough { size: 0.035, much: 0.7, seed: 0.0 }), "bed");
    let s0 = r.next() * 9.0;
    let ground = |a: f64, b: f64| {
        let (x, z) = ((b - 0.5) * (long - 0.1), (a - 0.5) * (wide - 0.1));
        let inside = a > 0.0 && a < 1.0 && b > 0.0 && b < 1.0;
        [
            x,
            if inside {
                0.07 + 0.035 * ((a * n - 0.5) * TAU).cos() + noise(x * 9.0 + s0, z * 9.0) * 0.02
            } else {
                0.005
            },
            z,
        ]
    };
    k.sheet(
        "bed",
        soil,
        8,
        18,
        ground,
        SheetOpt {
            out: Some([0.0, 1.0, 0.0]),
            ..SheetOpt::default()
        },
    );
    edging(k, r, edge, long, wide);
    let greens = Greens { autumn };
    let seed = d.n("seed");
    let turn = seed_or_one(seed);
    for row in 0..n as usize {
        let z = ((row as f64 + 0.5) / n - 0.5) * (wide - 0.16);
        let what = if crop == "mixed" {
            ["cabbages", "leeks", "herbs", "cabbages", "leeks"][((row as f64 + turn) % 5.0) as usize]
        } else {
            crop
        };
        let gap = match what {
            "cabbages" => 0.34,
            "leeks" => 0.13,
            "herbs" => 0.22,
            _ => 0.34,
        };
        let c = ((long - 0.2) / gap).floor().max(2.0);
        if winter {
            let mut i = 0.0;
            while i < c {
                greens.leaves(k, r, (i / (c - 1.0) - 0.5) * (long - 0.3), z, 0.09, 0.04, 3, "#8a7a50");
                i += 2.0;
            }
            continue;
        }
        for i in 0..c as usize {
            let x = (i as f64 / (c - 1.0) - 0.5) * (long - 0.3) + r.within(-0.03, 0.03);
            crop_plant(k, r, greens, what, x, z, small);
        }
    }
    if winter {
        snow_on(k, r, [0.0, 0.09, 0.0], long - 0.12, wide - 0.12, Some(0.05));
    } else if autumn {
        litter(k, r, season, 22.0, |r| {
            let x = r.within(-0.45, 0.45) * long;
            let z = r.within(-0.45, 0.45) * wide;
            [x, 0.1, z]
        });
    }
}

/// The path of the arch: up one side, over the bow and down the other.
#[derive(Clone, Copy)]
struct Bow {
    hw: f64,
    side: f64,
}
impl Bow {
    /// The length of the whole path.
    fn long(&self) -> f64 {
        self.side * 2.0 + PI * self.hw * 0.85
    }
    /// The place a part `t` of the way along, at the depth `z`.
    fn at(&self, t: f64, z: f64) -> V3 {
        let Bow { hw, side } = *self;
        let l = self.long();
        let u = t * l;
        if u < side {
            return [-hw, u, z];
        }
        if u > l - side {
            return [hw, l - u, z];
        }
        let a = (u - side) / (l - 2.0 * side) * PI;
        [-a.cos() * hw, side + a.sin() * hw * 0.75, z]
    }
}

/// A place among the growth of the arch.
fn spot(r: &mut Draw, bow: Bow, deep: f64) -> V3 {
    let mut t = r.next();
    if r.is(0.5) {
        t = 0.5 + (r.next() - 0.5) * 0.55;
    }
    let p = bow.at(t, r.within(-deep, deep) * 1.15);
    let x = p[0] + r.within(-0.11, 0.11);
    let y = f64::max(0.04, p[1] + r.within(-0.1, 0.11));
    let z = p[2] + r.within(-0.07, 0.07);
    [x, y, z]
}

/// The posts, bows and slats of the arch and the vines climbing them.
fn frame(k: &mut Kit, w: usize, bow: Bow, deep: f64) {
    let Bow { hw, side } = bow;
    for z in [-deep, deep] {
        for x in [-hw, hw] {
            k.beam("post", w, [x, 0.0, z], [x, side, z], 0.06, 0.06, BeamOpt { up: UP, ..BeamOpt::default() });
        }
        for i in 0..8 {
            let t = |i: f64| (side + i * PI * hw * 0.85 / 8.0) / (side * 2.0 + PI * hw * 0.85);
            let (a, b) = (bow.at(t(f64::from(i)), z), bow.at(t(f64::from(i + 1)), z));
            k.beam(
                "bow",
                w,
                a,
                b,
                0.05,
                0.045,
                BeamOpt {
                    over: 0.012,
                    up: UP,
                    ..BeamOpt::default()
                },
            );
        }
    }
    let n = 17;
    for i in 1..n {
        let t = f64::from(i) / f64::from(n);
        k.beam("slat", w, bow.at(t, -deep), bow.at(t, deep), 0.03, 0.025, BeamOpt { over: 0.02, ..BeamOpt::default() });
    }
}

/// Two ladder sides and a bow, grown over with roses.
fn arch(k: &mut Kit, d: &Val, r: &mut Draw) {
    let hw = d.n("wide") / 2.0;
    let high = d.n("tall");
    let bow = Bow { hw, side: high - hw * 0.75 };
    let deep = r.within(0.2, 0.3);
    let tone = *r.of(&["weathered", "dark", "oak", "pine"]);
    let w = wood(k, tone, 0.4);
    let grown = d.n("grown") / 100.0;
    let s = d.s("season");
    frame(k, w, bow, deep);
    let bloom = pick(r, d.s("bloom"), &["red", "pink", "white", "yellow"]);
    let col = match bloom {
        "red" => "#a8393a",
        "pink" => "#cf7f8e",
        "white" => "#e2dbc8",
        "yellow" => "#d3a83e",
        _ => "",
    };
    let hues = if s == "autumn" { ["#8a7a34", "#96602c", "#6d7038"] } else { ["#4f6b3a", "#5f7c40", "#6f8a48"] };
    let mut greens = [0; 3];
    for (i, c) in hues.into_iter().enumerate() {
        greens[i] = kept(k, c, Stuff::Leaf, None, &format!("rl{i}{s}"));
    }
    let stem = kept(k, "#6a5636", Stuff::Bark, None, "stem");
    for x in [-1.0, 1.0] {
        for z in [-deep, deep] {
            let vine: Vec<V3> = (0..9)
                .map(|i| {
                    let i = f64::from(i);
                    let t = if x < 0.0 { i / 16.0 } else { 1.0 - i / 16.0 };
                    let p = bow.at(t, z);
                    [p[0] + (i * 2.1).sin() * 0.045, p[1].max(0.0), p[2] + (i * 2.1).cos() * 0.045]
                })
                .collect();
            k.tube("vine", stem, &vine, &[0.014], TubeOpt { sides: 4, ..TubeOpt::default() });
        }
    }
    let base: f64 = match s {
        "winter" => 40.0,
        "spring" => 380.0,
        _ => 520.0,
    };
    for _ in 0..round(base * (0.25 + grown)) as usize {
        let p = spot(r, bow, deep);
        let a = r.next() * TAU;
        let e = r.within(0.04, 0.075);
        let (c, q) = (a.cos() * e, a.sin() * e);
        let up = r.within(-0.03, 0.05);
        let green = greens[(r.next() * 3.0) as usize];
        let pts = [
            [p[0] - c, p[1], p[2] - q],
            [p[0] + q * 0.5, p[1] + up, p[2] - c * 0.5],
            [p[0] + c, p[1] + up * 0.4, p[2] + q],
            [p[0] - q * 0.5, p[1] - up * 0.3, p[2] + c * 0.5],
        ];
        k.face("leaf", green, &pts, None);
    }
    let base: f64 = match s {
        "winter" => 0.0,
        "autumn" => 14.0,
        "spring" => 40.0,
        _ => 60.0,
    };
    let m = kept(k, col, Stuff::Cloth, None, &format!("rose{col}"));
    let heart = kept(k, &blendc(col, "#4a2a20", 0.3), Stuff::Cloth, None, &format!("rh{col}"));
    for i in 0..round(base * (0.3 + grown)) as usize {
        let p = spot(r, bow, deep);
        let big = r.within(0.035, 0.055);
        let mat = if i % 4 != 0 { m } else { heart };
        k.ball(
            "rose",
            mat,
            p,
            [big, big * 0.75, big],
            BallOpt {
                rows: 3,
                sides: 6,
                ..BallOpt::default()
            },
        );
    }
    if s == "winter" {
        let f = |v: f64| (1.0 - v * v * v * v).max(0.0).powf(0.45);
        let snow = snow_m(k);
        let at = |a: f64, b: f64| {
            let (u, v) = (-(a * PI).cos(), -(b * PI).cos());
            let p = bow.at(0.5 + u * 0.2, v * (deep + 0.04));
            [p[0], p[1] + 0.02 + 0.075 * f(u) * f(v) * (0.6 + 0.8 * noise(a * 9.0, b * 4.0)), p[2]]
        };
        k.sheet(
            "snow",
            snow,
            14,
            5,
            at,
            SheetOpt {
                out: Some([0.0, 1.0, 0.0]),
                ..SheetOpt::default()
            },
        );
    } else if s != "summer" {
        litter(k, r, s, 14.0, |r| {
            let x = r.within(-hw, hw);
            let z = r.within(-0.5, 0.5);
            [x, 0.0, z]
        });
    }
}

/// The tavern table.
pub(super) fn boardtable_kind() -> Kind {
    let c = Choice::new;
    thing(
        "boardtable",
        "Tavern table",
        vec![range("long", "Length", 1.7, 1.1, 2.6, 0.05), range("age", "Age", 40.0, 0.0, 100.0, 1.0)],
        vec![
            c("laid", "On it", &["any", "mugs", "a meal", "nothing"]),
            c("tone", "Wood", &["any", "oak", "pine", "dark", "weathered"]),
        ],
        boardtable,
        true,
    )
}

/// The vegetable bed.
pub(super) fn garden_kind() -> Kind {
    let c = Choice::new;
    thing(
        "garden",
        "Vegetable bed",
        vec![
            range("long", "Length", 2.4, 1.4, 4.0, 0.1),
            range("wide", "Width", 1.3, 0.8, 2.0, 0.05),
            range("rows", "Rows", 3.0, 2.0, 5.0, 1.0),
        ],
        vec![
            c("crop", "Grows", &["any", "cabbages", "leeks", "herbs", "beans", "mixed"]),
            c("edge", "Edging", &["any", "boards", "stones", "logs"]),
        ],
        garden,
        true,
    )
}

/// The rose arch.
pub(super) fn arch_kind() -> Kind {
    let c = Choice::new;
    thing(
        "arch",
        "Rose arch",
        vec![
            range("wide", "Width", 1.3, 0.9, 1.9, 0.05),
            range("tall", "Height", 2.3, 1.9, 2.8, 0.05),
            range("grown", "Overgrowth", 65.0, 10.0, 100.0, 1.0),
        ],
        vec![c("bloom", "Roses", &["any", "red", "pink", "white", "yellow"])],
        arch,
        true,
    )
}
