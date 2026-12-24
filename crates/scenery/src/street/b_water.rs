//! The water trough and the washing line.
use crate::goods::{blendc, litter, on_top};
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::{iron, kept, log, pick, rope, stone, water, wood};
use crate::street::thing;
use crate::street::vessels::{basket_at, Basket};
use solid::math::{add, noise, round, TAU, V3};
use solid::mesh;
use solid::tex::{self, seen_at, Rough};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// A trough of planks, of a hollowed log or of stone, with water in it.
fn trough(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long") * r.within(0.9, 1.08);
    let deep = d.n("deep") * r.within(0.92, 1.08);
    let tone = *r.of(&["oak", "dark", "weathered"]);
    let w = wood(k, tone, 0.6);
    let sort = d.s("sort");
    let season = d.s("season");
    let base = if sort == "stone" { 0.12 } else { 0.24 };
    let wd = if sort == "log" { 0.46 } else { 0.5 };
    let t = if sort == "planks" { 0.04 } else { 0.075 };
    let m = if sort == "stone" {
        stone(k, 0)
    } else if sort == "log" {
        kept(k, "#6c5138", Stuff::Bark, mesh::tex(|u, w, q| q.l += (noise(u * 4.0, w * 55.0) - 0.5) * 0.4), "tl")
    } else {
        w
    };
    let pts: Vec<[f64; 2]> = if sort == "planks" {
        vec![[-wd / 2.0 * 0.72, 0.0], [wd / 2.0 * 0.72, 0.0], [wd / 2.0, deep], [-wd / 2.0, deep]]
    } else if sort == "log" {
        vec![
            [-wd * 0.28, 0.0],
            [wd * 0.28, 0.0],
            [wd * 0.47, deep * 0.4],
            [wd / 2.0, deep],
            [-wd / 2.0, deep],
            [-wd * 0.47, deep * 0.4],
        ]
    } else {
        vec![[-wd / 2.0, 0.0], [wd / 2.0, 0.0], [wd / 2.0, deep], [-wd / 2.0, deep]]
    };
    let inn: Vec<[f64; 2]> = pts.iter().map(|p| [p[0] * (1.0 - 2.0 * t / wd), p[1].max(t)]).collect();
    let inner = if sort == "log" { wood(k, "dark", 0.3) } else { m };
    for (ring, name, mat, x) in [(&pts, "side", m, long / 2.0), (&inn, "inner", inner, long / 2.0 - t)] {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if a[1] == deep && b[1] == deep {
                continue;
            }
            k.face(name, mat, &[[-x, base + a[1], a[0]], [x, base + a[1], a[0]], [x, base + b[1], b[0]], [-x, base + b[1], b[0]]], None);
        }
    }
    for s in [-1.0, 1.0] {
        let mut q: Vec<V3> = pts.iter().map(|p| [s * long / 2.0, base + p[1], p[0]]).collect();
        let mut i: Vec<V3> = inn.iter().map(|p| [s * (long / 2.0 - t), base + p[1], p[0]]).collect();
        if s > 0.0 {
            q.reverse();
        } else {
            i.reverse();
        }
        let end = if sort == "log" {
            let rings = mesh::tex(|u, v, q| {
                if (u.hypot(v) / 0.035 % 1.0) < 0.3 {
                    q.l -= 0.2;
                }
            });
            kept(k, "#b28b5c", Stuff::Wood, rings, "te")
        } else {
            m
        };
        k.face("end", end, &q, None);
        k.face("end in", m, &i, None);
    }
    for s in [-1.0, 1.0] {
        k.block("rim", m, [0.0, base + deep - 0.012, s * (wd / 2.0 - t / 2.0)], [long + 0.012, 0.028, t + 0.012], BoxOpt::default());
        k.block(
            "rim",
            m,
            [s * (long / 2.0 - t / 2.0), base + deep - 0.01, 0.0],
            [t + 0.014, 0.028, wd - 2.0 * t - 0.016],
            BoxOpt::default(),
        );
    }
    if sort == "planks" {
        for x in [-long * 0.3, 0.0, long * 0.3] {
            for s in [-1.0, 1.0] {
                let mat = iron(k);
                let o = BeamOpt {
                    up: [0.0, 0.0, 1.0],
                    ..BeamOpt::default()
                };
                k.beam(
                    "strap",
                    mat,
                    [x, base - 0.004, s * (wd * 0.36 + 0.008)],
                    [x, base + deep - 0.012, s * (wd / 2.0 + 0.008)],
                    0.045,
                    0.012,
                    o,
                );
            }
        }
    }
    for s in [-1.0, 1.0] {
        let x = s * (long / 2.0 - 0.2);
        if sort == "stone" {
            let mat = stone(k, 1);
            let turn = r.within(-4.0, 4.0).into();
            k.block(
                "stand",
                mat,
                [x, 0.0, 0.0],
                [0.22, base, wd * 0.9],
                BoxOpt {
                    taper: [0.85, 0.95],
                    turn,
                    ..BoxOpt::default()
                },
            );
        } else {
            log(k, [x, base - 0.075, -wd * 0.66], [x, base - 0.075, wd * 0.66], 0.078, 8, "#6e5338");
        }
        if sort != "stone" {
            for z in [-1.0, 1.0] {
                let mat = wood(k, "dark", 0.5);
                let turn = r.within(-10.0, 10.0).into();
                k.block("block", mat, [x, 0.0, z * wd * 0.36], [0.13, base - 0.13, 0.13], BoxOpt { turn, ..BoxOpt::default() });
            }
        }
    }
    let full = d.n("full");
    if full > 2.0 {
        let h = t + (deep - t - 0.035) * full / 100.0 * r.within(0.82, 1.0);
        let hw = wd / 2.0 - t - 0.002;
        let x = long / 2.0 - t;
        let mat = if season == "winter" {
            kept(k, "#b9ccd4", Stuff::Water, tex::rough(Rough { size: 0.12, much: 0.45, seed: 0.0 }), "ice")
        } else {
            water(k)
        };
        k.face("water", mat, &[[-x, base + h, hw], [x, base + h, hw], [x, base + h, -hw], [-x, base + h, -hw]], None);
    }
    for s in [-1.0, 1.0] {
        on_top(k, r, season, [0.0, base + deep + 0.016, s * (wd / 2.0 - t / 2.0)], long - 0.04, t, Some(0.05));
    }
    if season == "autumn" && full > 2.0 {
        litter(k, r, season, 7.0, |r| {
            let x = r.within(-0.4, 0.4) * long;
            let z = r.within(-0.25, 0.25) * wd;
            [x, base + deep * 0.8, z]
        });
    }
    for _ in 0..9 {
        let x = r.within(-long / 2.0, long / 2.0);
        let side = if r.is(0.5) { 1.0 } else { -1.0 };
        let z = side * (wd / 2.0 + r.within(0.02, 0.2));
        let mat = kept(k, "#6f7f45", Stuff::Grass, None, "tuft");
        let tx = x + r.within(-0.05, 0.05);
        let ty = r.within(0.06, 0.15);
        let tz = z + r.within(-0.04, 0.04);
        k.tube("tuft", mat, &[[x, 0.0, z], [tx, ty, tz]], &[0.012, 0.001], TubeOpt { sides: 3, cap: false });
    }
}

/// What lies in a basket below the line.
fn goods_heap(k: &mut Kit, r: &mut Draw, p: V3, pals: &[&str]) {
    for i in 0..3 {
        let col = *r.of(pals);
        let mat = kept(k, col, Stuff::Cloth, tex::rough(Rough { size: 0.04, much: 0.3, seed: 0.0 }), &format!("linen{col}"));
        let lift = r.within(0.0, 0.05);
        let z = r.within(-0.04, 0.04);
        let at = add(p, [(f64::from(i) - 1.0) * 0.11, lift, z]);
        let bump = |v: V3| 1.0 + (noise(v[0] * 3.0 + f64::from(i), v[2] * 3.0 + v[1] * 2.0) - 0.5) * 0.6;
        k.ball(
            "linen",
            mat,
            at,
            [0.13, 0.075, 0.11],
            BallOpt {
                rows: 5,
                sides: 9,
                bump: Some(&bump),
                ..BallOpt::default()
            },
        );
    }
}

/// The piece of washing that is being hung: its place on the line and its own draws.
struct Piece {
    m: usize,
    cx: f64,
    wd: f64,
    s0: f64,
    fl: f64,
    wind: f64,
    line: Line,
}

/// The sagging line between two posts.
#[derive(Clone, Copy)]
struct Line {
    long: f64,
    high: f64,
    sag: f64,
}
impl Line {
    /// The height of the line at `x`.
    fn y(&self, x: f64) -> f64 {
        let a = 2.0 * x / self.long;
        self.high - self.sag * (1.0 - a * a)
    }
}

impl Piece {
    /// A piece of cloth: `top` at the top and `foot` at the bottom, from `from` down by `len`, below the rope.
    #[allow(clippy::too_many_arguments)]
    fn hang(&self, k: &mut Kit, top: [f64; 2], foot: [f64; 2], from: f64, len: f64, rows: usize, cols: usize) {
        let Piece { m, cx, wd, s0, fl, wind, line } = *self;
        let at = |t: f64, u: f64| {
            let x = cx + solid::math::mix(solid::math::mix(top[0], foot[0], t), solid::math::mix(top[1], foot[1], t), u) * wd;
            let deep = from + t * len;
            let hem = if t > 0.99 { (u * 7.0 + s0).sin() * 0.014 } else { 0.0 };
            let scallop = if t < 0.01 && from == 0.0 {
                0.006 - (u * PI * 3.0).sin().abs() * 0.02 * if u > 0.02 && u < 0.98 { 1.0 } else { 0.0 }
            } else {
                0.0
            };
            let y = line.y(x) - deep - hem + scallop;
            [
                x + wind * deep * deep * 0.12,
                y + wind * deep * deep * 0.16 * (0.6 + 0.4 * (u * 3.0 + s0).sin()),
                ((u * TAU * 2.1 * fl + s0 + t * 1.6).sin() * 0.035 + (u * TAU * 4.7 + s0 * 2.0).sin() * 0.012) * (0.15 + t) + wind * deep * deep * 0.42,
            ]
        };
        let uv = |t: f64, u: f64| [u * wd, from + t * len];
        k.sheet("wash", m, rows, cols, at, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
    }
}

/// A line between two posts with the washing on it.
fn washing(k: &mut Kit, d: &Val, r: &mut Draw) {
    let colour = pick(r, d.s("colour"), &["mixed", "pale", "bright"]);
    let mut pieces = d.n("pieces");
    if pieces != 0.0 {
        pieces = (pieces + round(r.within(-1.4, 1.4))).max(2.0);
    }
    let (long, high, wind) = (d.n("long"), d.n("tall"), d.n("wind") / 100.0);
    let season = d.s("season");
    let w = wood(k, "weathered", 0.5);
    let line = Line { long, high, sag: 0.09 + long * 0.015 };
    let up = BeamOpt {
        up: [0.0, 0.0, 1.0],
        ..BeamOpt::default()
    };
    for s in [-1.0, 1.0] {
        let z = r.within(-0.02, 0.02);
        k.beam("post", w, [s * (long / 2.0), 0.0, 0.0], [s * (long / 2.0 + 0.04), high + 0.1, z], 0.08, 0.08, up);
        let x = s * (long / 2.0 + 0.035);
        k.beam("cross", w, [x, high + 0.04, -0.14], [x, high + 0.04, 0.14], 0.05, 0.05, BeamOpt::default());
        on_top(k, r, season, [x, high + 0.065, 0.0], 0.08, 0.28, Some(0.045));
        k.beam("stay", w, [s * (long / 2.0 + 0.34), 0.0, 0.0], [s * (long / 2.0 + 0.02), high * 0.6, 0.0], 0.045, 0.045, up);
    }
    let mat = rope(k);
    let pts: Vec<V3> = (0..13)
        .map(|i| {
            let x = (f64::from(i) / 12.0 - 0.5) * long;
            [x, line.y(x), 0.0]
        })
        .collect();
    k.tube("line", mat, &pts, &[0.009], TubeOpt { sides: 5, cap: false });
    let mat = rope(k);
    let end = [[-long / 2.0, high, 0.0], [-long / 2.0 - 0.05, high - 0.12, 0.04], [-long / 2.0 - 0.04, high - 0.4, 0.05]];
    k.tube("end", mat, &end, &[0.008], TubeOpt { sides: 4, ..TubeOpt::default() });
    let pals: &[&str] = match colour {
        "mixed" => &["#d8ceb4", "#8a4a42", "#4c6586", "#b08a48", "#667a52", "#d8ceb4", "#76588a"],
        "pale" => &["#ddd3bb", "#cfc4a8", "#c6ceca", "#d9c3ae"],
        _ => &["#a54a3c", "#3f6a8e", "#c49238", "#5d8556", "#8a4f7c"],
    };
    let n = round(pieces);
    if n == 0.0 {
        return;
    }
    let slot = (long - 0.2) / n;
    let wooden = wood(k, "pine", 0.0);
    for i in 0..n as usize {
        let cx = -long / 2.0 + 0.1 + (i as f64 + 0.5) * slot + r.within(-0.04, 0.04);
        let col = *r.of(pals);
        let what = *r.of(&["shirt", "trousers", "sheet", "towel", "shirt", "dress"]);
        let s0 = r.next() * 9.0;
        let fl = r.within(0.6, 1.4);
        let made = k.mesh.mats.len();
        let m = kept(k, col, Stuff::Cloth, None, &format!("wash{col}{what}"));
        let new = m == made;
        let stripe = kept(k, &blendc(col, "#6a3d30", 0.5), Stuff::Cloth, None, "washstripe");
        // the texture looks up the stripe, which is made after the cloth itself
        if new {
            let towel = what == "towel";
            k.mesh.mats[m].tex = Some(mesh::tex(move |u, v, q| {
                q.l += (noise(u * 6.0 + s0, v * 3.0) - 0.5) * 0.12 + (noise(u * 60.0, v * 60.0) - 0.5) * 0.1 * seen_at(0.02, q.px) - if v < 0.025 { 0.14 } else { 0.0 };
                if towel && v > 0.34 && v < 0.42 {
                    q.m = stripe;
                }
            }));
        }
        let (most_wide, most_long) = match what {
            "shirt" => (0.56, 0.72),
            "trousers" => (0.4, 0.92),
            "sheet" => (0.9, 1.15),
            "towel" => (0.36, 0.62),
            _ => (0.55, 1.05),
        };
        let wd = f64::min(slot * 0.96, most_wide);
        let ln = f64::min(high - 0.3, most_long);
        let piece = Piece { m, cx, wd, s0, fl, wind, line };
        if what == "shirt" || what == "dress" {
            let flare = if what == "dress" { 0.5 } else { 0.34 };
            piece.hang(k, [-0.28, 0.28], [-flare, flare], 0.0, ln, 9, 9);
            piece.hang(k, [-0.5, -0.28], [-0.56, -0.4], 0.008, ln * 0.45, 5, 2);
            piece.hang(k, [0.28, 0.5], [0.4, 0.56], 0.008, ln * 0.45, 5, 2);
        } else if what == "trousers" {
            piece.hang(k, [-0.42, 0.42], [-0.42, 0.42], 0.0, ln * 0.3, 3, 6);
            piece.hang(k, [-0.42, 0.0], [-0.46, -0.1], ln * 0.3, ln * 0.7, 7, 4);
            piece.hang(k, [0.0, 0.42], [0.1, 0.46], ln * 0.3, ln * 0.7, 7, 4);
        } else {
            piece.hang(k, [-0.48, 0.48], [-0.5, 0.5], 0.0, ln, 8, 10);
        }
        for u in [-0.24, 0.24] {
            let x = cx + u * wd * if what == "trousers" { 1.5 } else { 1.0 };
            k.block("peg", wooden, [x, line.y(x) - 0.045, 0.0], [0.018, 0.075, 0.04], BoxOpt::default());
        }
    }
    if r.is(0.7) {
        let x = r.within(-long / 4.0, long / 4.0);
        k.at([x, 0.0, 0.42], 0.0, |k| {
            basket_at(
                k,
                0.21,
                0.2,
                Basket {
                    oval: 1.25,
                    handle: "ears",
                    col: "#96713f",
                },
            );
            goods_heap(k, r, [0.0, 0.14, 0.0], pals);
        });
    }
}

/// The water trough.
pub(super) fn trough_kind() -> Kind {
    let c = Choice::new;
    thing(
        "trough",
        "Water trough",
        vec![
            range("long", "Length", 1.6, 0.9, 2.6, 0.05),
            range("deep", "Depth", 0.26, 0.18, 0.42, 0.01),
            range("full", "Water", 75.0, 0.0, 100.0, 1.0),
        ],
        vec![c("sort", "Made of", &["planks", "log", "stone"])],
        trough,
        true,
    )
}

/// The washing line.
pub(super) fn washing_kind() -> Kind {
    let c = Choice::new;
    thing(
        "washing",
        "Washing line",
        vec![
            range("long", "Length", 2.8, 1.6, 4.5, 0.1),
            range("tall", "Height", 1.75, 1.4, 2.2, 0.05),
            range("pieces", "Pieces", 4.0, 0.0, 8.0, 1.0),
            range("wind", "Wind", 30.0, 0.0, 100.0, 1.0),
        ],
        vec![c("colour", "Clothes", &["any", "mixed", "pale", "bright"])],
        washing,
        true,
    )
}
