//! Split firewood and sawn planks, stacked.
use super::{extra, rough, wood};
use crate::goods::{plank, grain};
use crate::kinds::{range, Choice, Kind};
use solid::math::{noise, TAU, V3};
use solid::tex;
use solid::{Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// How many points round the bark of a split log.
const ARC: usize = 14;

/// A split log along x: flat side down, bark on the round one, pale wood at the ends.
#[allow(clippy::too_many_arguments)]
fn split(k: &mut Kit, bark: usize, pale: usize, at: V3, long: f64, rad: f64, turn: f64, seed: f64) {
    k.at(at, turn, |k| {
        let ring: Vec<[f64; 2]> = (0..=ARC)
            .map(|i| {
                let a = i as f64 / ARC as f64 * PI;
                let q = rad * (1.0 + (noise(i as f64 * 1.7 + seed, 3.0) - 0.5) * 0.3);
                [a.cos() * q, a.sin() * q]
            })
            .collect();
        let h = long / 2.0;
        for i in 0..ARC {
            let ([z0, y0], [z1, y1]) = (ring[i], ring[i + 1]);
            k.face("log", bark, &[[-h, y0, z0], [h, y0, z0], [h, y1, z1], [-h, y1, z1]], None);
        }
        let (first, last) = (ring[0], ring[ARC]);
        k.face("log", pale, &[[-h, last[1], last[0]], [h, last[1], last[0]], [h, first[1], first[0]], [-h, first[1], first[0]]], None);
        for s in [-1.0, 1.0] {
            let mut end: Vec<V3> = ring.iter().map(|p| [s * h, p[1], p[0]]).collect();
            if s > 0.0 {
                end.reverse();
            }
            k.face("log end", pale, &end, None);
        }
    });
}

/// Firewood: split logs stacked in rows, chips round them.
fn firewood(k: &mut Kit, d: &Val, r: &mut Draw) {
    let count = d.n("count").round() as usize;
    let long = d.n("long");
    let color = match d.s("timber") {
        "birch" => "#d6d0c0",
        "pine" => "#8a5c3c",
        _ => "#6a4c34",
    };
    let bark = rough(k, color, Stuff::Bark, 0.04, 0.28, r.next() * 9.0);
    let pale = k.mat("#c49a66", Stuff::Wood, tex::wood(tex::Wood { grain: 1.8, seed: r.next() * 9.0, ..tex::Wood::default() }));
    let rad = d.n("thick") / 2.0;
    let mut left = count;
    let mut row = 0;
    let mut wide = count.div_ceil(2).max(2);
    while left > 0 {
        let n = left.min(wide);
        for i in 0..n {
            let z = (i as f64 - (n as f64 - 1.0) / 2.0) * rad * 2.05 + r.within(-0.008, 0.008);
            let x = r.within(-0.02, 0.02);
            let turn = r.within(-4.0, 4.0);
            let size = rad * r.within(0.85, 1.1);
            let l = long * r.within(0.9, 1.05);
            let seed = r.next() * 9.0;
            split(k, bark, pale, [x, row as f64 * rad * 0.88, z], l, size, turn, seed);
        }
        left -= n;
        row += 1;
        wide = (wide - 1).max(1);
    }
    let out = count.div_ceil(2) as f64 * rad + 0.06;
    for _ in 0..8 {
        let p = [r.within(-long * 0.7, long * 0.7), 0.004, r.next().round() * 2.0 * out - out];
        let a = r.next() * TAU;
        let (c, s) = (a.cos() * 0.025, a.sin() * 0.025);
        k.face("chip", pale, &[[p[0] - c, 0.004, p[2] - s], [p[0] - s * 0.4, 0.006, p[2] + c * 0.4], [p[0] + c, 0.004, p[2] + s], [p[0] + s * 0.4, 0.006, p[2] - c * 0.4]], None);
    }
}

/// Sawn planks laid on two bearers, shavings beside them.
fn planks(k: &mut Kit, d: &Val, r: &mut Draw) {
    let count = d.n("count").round() as usize;
    let long = d.n("long");
    let color = match d.s("timber") {
        "oak" => "#96714a",
        "dark" => "#5e4334",
        _ => "#b58d5c",
    };
    let face = k.mat(color, Stuff::Wood, grain(r.next() * 17.0));
    let edge = wood(k, "#c9a676", r.next() * 9.0);
    let bearer = wood(k, "#5c4231", r.next() * 9.0);
    for s in [-1.0, 1.0] {
        plank(k, bearer, bearer, [s * long * 0.34, 0.0, 0.0], [0.5, 0.06, 0.07], 90.0, r.next() * 3.0);
    }
    let across = 2;
    for i in 0..count {
        let level = (i / across) as f64;
        let z = ((i % across) as f64 - 0.5) * 0.2 + r.within(-0.012, 0.012);
        let x = r.within(-0.04, 0.04);
        let turn = r.within(-2.5, 2.5);
        let shift = r.next() * 9.0;
        plank(k, face, edge, [x, 0.06 + level * 0.041, z], [long * r.within(0.95, 1.03), 0.04, 0.18], turn, shift);
    }
    for _ in 0..5 {
        let x = r.within(-long * 0.45, long * 0.45);
        let z = r.within(0.26, 0.36) * if r.is(0.5) { 1.0 } else { -1.0 };
        let a = r.next() * TAU;
        let curl: Vec<V3> = (0..8)
            .map(|i| {
                let t = f64::from(i) / 7.0;
                let q = 0.03 * (1.0 - t * 0.5);
                [x + (a + t * 9.0).cos() * q + t * 0.03, 0.006 + (t * 9.0).sin().abs() * q, z + (a + t * 9.0).sin() * q]
            })
            .collect();
        k.tube("shaving", edge, &curl, &[0.006], TubeOpt { sides: 4, cap: false });
    }
    let chalk = k.mat("#ddd6c2", Stuff::Paper, None);
    let top = 0.06 + count.div_ceil(across) as f64 * 0.041;
    let mark = |s: f64, t: f64| [-long * 0.25 + s * 0.12, top + 0.002, -0.1 + t * 0.012 + s * 0.03];
    k.sheet("mark", chalk, 2, 1, mark, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
}

/// Adds the firewood and the planks.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra(
        "firewood",
        "Firewood",
        vec![range("count", "Logs", 9.0, 6.0, 16.0, 1.0), range("long", "Length", 0.45, 0.3, 0.65, 0.05), range("thick", "Thickness", 0.13, 0.09, 0.18, 0.01)],
        vec![Choice::new("timber", "Wood", &["oak", "birch", "pine"])],
        firewood,
    ));
    all.push(extra(
        "planks",
        "Planks",
        vec![range("count", "Planks", 6.0, 2.0, 12.0, 1.0), range("long", "Length", 1.6, 0.9, 2.4, 0.1)],
        vec![Choice::new("timber", "Wood", &["pine", "oak", "dark"])],
        planks,
    ));
}
