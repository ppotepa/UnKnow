//! Pegs on a rail and what hangs from them: coats, tools, herbs, onions or pans.
use super::{alone, wall_thing};
use crate::furniture::parts::{beam, beam_up, bare, bx, cloth, closed, iron, lump, oak, round_rod, rough, sides, stick, wd};
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, noise, round, whole, TAU, V3};
use solid::tex::Wood;
use solid::{BallOpt, Draw, Kit, Stuff, Val};
use std::f64::consts::PI;

/// A hat, or a coat that falls in folds.
fn coat(k: &mut Kit, r: &mut Draw, x: f64, y: f64) {
    if r.is(0.22) {
        let colour = *r.of(&["#6d5638", "#5c4a3c", "#7a6a52", "#4f5a48"]);
        let felt = cloth(k, colour);
        let turn = [78.0, 0.0, r.within(-15.0, 15.0)];
        k.at([x, y - 0.06, 0.11], turn, |k| {
            k.lathe("brim", felt, [0.0; 3], &[[0.0, 0.0], [0.17, 0.0], [0.17, 0.012], [0.085, 0.016]], sides(14));
            k.lathe("crown", felt, [0.0, 0.012, 0.0], &[[0.088, 0.0], [0.07, 0.09], [0.0, 0.11]], sides(12));
        });
        return;
    }
    let colour = *r.of(&["#5a3040", "#33465e", "#5c5438", "#6b5a48", "#8a4040", "#4d6a52"]);
    let c = cloth(k, colour);
    let fall = r.within(0.7, 0.98);
    let wide = r.within(0.13, 0.19);
    let ph = r.next() * 9.0;
    let at = |s: f64, t: f64| {
        let a = t * TAU;
        let w = mix(0.035, wide, s.powf(0.55)) * (1.0 - 0.1 * (-(((s - 0.55) / 0.12).powi(2))).exp());
        let f = 1.0 + 0.3 * s * (a * 5.0 + ph).sin();
        [
            x + a.sin() * w * (1.0 + 0.08 * s * (a * 3.0 + ph).sin()),
            y + 0.02 - s * fall + if s > 0.99 { (a * 3.0 + ph).sin() * 0.02 } else { 0.0 },
            0.095 + a.cos() * (0.028 + 0.045 * s) * f,
        ]
    };
    k.sheet("coat", c, 8, 14, at, closed());
    k.ball("collar", c, [x, y - 0.04, 0.11], [0.075, 0.05, 0.055], lump(4, 8));
}

/// A saw, a hammer, tongs, an axe or a coil of rope.
fn tool(k: &mut Kit, r: &mut Draw, i: usize, x: f64, y: f64, fe: usize) {
    let t = (i + whole(r.next() * 5.0) as usize) % 5;
    let wm = wd(k, "#8a6a44", Wood::default());
    if t == 0 {
        bx(k, "grip", wm, [x, y - 0.14, 0.065], [0.075, 0.13, 0.028]);
        k.face("saw", fe, &[[x - 0.03, y - 0.14, 0.066], [x + 0.035, y - 0.14, 0.066], [x + 0.012, y - 0.6, 0.066], [x - 0.012, y - 0.6, 0.066]], None);
    } else if t == 1 {
        stick(k, "haft", wm, [x, y + 0.02, 0.065], [x, y - 0.34, 0.065], 0.017, 0.015, 7);
        bx(k, "head", fe, [x, y - 0.4, 0.065], [0.13, 0.065, 0.055]);
    } else if t == 2 {
        for e in [-1.0, 1.0] {
            let pts = [[x + e * 0.012, y + 0.01, 0.065], [x + e * 0.035, y - 0.3, 0.065], [x - e * 0.012, y - 0.42, 0.065], [x + e * 0.016, y - 0.52, 0.065]];
            k.tube("tongs", fe, &pts, &[0.009], round_rod(5));
        }
    } else if t == 3 {
        stick(k, "haft", wm, [x, y + 0.02, 0.065], [x, y - 0.48, 0.065], 0.017, 0.019, 7);
        k.face("axe", fe, &[[x, y - 0.37, 0.068], [x + 0.12, y - 0.34, 0.068], [x + 0.12, y - 0.52, 0.068], [x, y - 0.46, 0.068]], None);
        bx(k, "eye", fe, [x, y - 0.47, 0.066], [0.045, 0.1, 0.04]);
    } else {
        let rope = cloth(k, "#a89468");
        let pts: [V3; 15] = std::array::from_fn(|j| {
            let a = j as f64 / 14.0 * TAU * 2.0;
            [x + a.sin() * 0.09, y - 0.11 + a.cos() * 0.11, 0.06 + j as f64 * 0.002]
        });
        k.tube("coil", rope, &pts, &[0.011], round_rod(5));
    }
}

/// A bunch of herbs drying.
fn herbs(k: &mut Kit, r: &mut Draw, x: f64, y: f64) {
    let colour = *r.of(&["#6f7a48", "#7d6c86", "#8c7c48", "#5f6b46", "#9a8656", "#8a5a48"]);
    let seed = r.next() * 9.0;
    let c = rough(k, colour, Stuff::Leaf, 0.035, 0.4, seed);
    let len = r.within(0.26, 0.42);
    let ph = r.next() * 9.0;
    let string = cloth(k, "#b3a179");
    stick(k, "string", string, [x, y, 0.07], [x, y - 0.09, 0.075], 0.005, 0.005, 4);
    let bunch = |s: f64, t: f64| {
        let a = t * TAU;
        let w = (0.014 + 0.08 * (PI * (s * 0.85).min(0.93)).sin()) * (1.0 + 0.55 * (noise(t * 11.0 + ph, s * 5.0) - 0.5));
        [x + a.sin() * w, y - 0.08 - s * len - if s > 0.99 { 0.02 } else { 0.0 }, 0.082 + a.cos() * w * 0.6]
    };
    k.sheet("bunch", c, 6, 10, bunch, closed());
    for _ in 0..6 {
        let a = r.within(-1.0, 1.0);
        let top = [x + a * 0.04, y - 0.08 - len * r.within(0.55, 0.8), 0.09];
        let end = [x + a * 0.1, y - 0.08 - len - r.within(0.0, 0.08), 0.1];
        beam(k, "sprig", c, top, end, 0.018, 0.006);
    }
}

/// A braid of onions or garlic.
fn onions(k: &mut Kit, r: &mut Draw, x: f64, y: f64) {
    let garlic = r.is(0.4);
    let colour = if garlic { "#d3c6a8" } else { *r.of(&["#a86a36", "#b58a4a", "#8e4a3e"]) };
    let c = rough(k, colour, Stuff::Leather, 0.02, 0.14, 0.0);
    let straw = cloth(k, "#b39a5c");
    let len = r.within(0.34, 0.55);
    let rad = if garlic { 0.033 } else { 0.045 };
    let braid = [[x, y, 0.07], [x + r.within(-0.02, 0.02), y - len * 0.5, 0.072], [x, y - len, 0.07]];
    k.tube("braid", straw, &braid, &[0.011], round_rod(5));
    let bump = |v: V3| 1.0 + v[1].max(0.0) * v[1] * v[1] * 0.35;
    let mut q = 0.1;
    let mut j = 0.0;
    while q < len {
        let a: f64 = j * 2.4;
        let p = [x + a.sin() * rad * 0.9, y - q, 0.085 + a.cos() * rad * 0.35];
        k.ball("bulb", c, p, [rad, rad * 0.95, rad], BallOpt { rows: 3, sides: 6, bump: Some(&bump), ..BallOpt::default() });
        j += 1.0;
        q += rad * 1.15;
    }
}

/// A pan hung by its handle.
fn pan(k: &mut Kit, r: &mut Draw, x: f64, y: f64, fe: usize) {
    let colour = *r.of(&["#9a6a48", "#54565c", "#8a5a40"]);
    let copper = bare(k, colour, Stuff::Metal);
    let rad = r.within(0.09, 0.14);
    let deep = r.within(0.03, 0.07);
    let len = r.within(0.15, 0.24);
    beam_up(k, "handle", fe, [x, y + 0.004, 0.072], [x, y - len, 0.068], 0.026, 0.012, [0.0, 0.0, 1.0]);
    k.at([x, y - len - rad * 0.94, 0.04], [90.0, 0.0, 0.0], |k| {
        k.lathe("pan", copper, [0.0; 3], &[[0.0, 0.0], [rad * 0.85, 0.0], [rad, deep], [rad * 0.93, deep], [rad * 0.8, 0.012], [0.0, 0.012]], sides(16));
    });
}

/// A rail of pegs, each with its thing.
fn pegs(k: &mut Kit, d: &Val, r: &mut Draw) {
    alone(k, d, r);
    let m = oak(k, r);
    let fe = iron(k);
    let long = d.n("long");
    let h = d.s("hung");
    let y = match h {
        "herbs" | "onions" => 2.02,
        "coats" => 1.72,
        _ => 1.68,
    };
    let each = match h {
        "coats" => 0.42,
        "pans" => 0.3,
        "onions" => 0.34,
        _ => 0.24,
    };
    let n = round(long / each).max(2.0);
    bx(k, "rail", m, [0.0, y - 0.035, 0.02], [long, 0.07, 0.035]);
    for i in 0..n as usize {
        let x = -long / 2.0 + long * (i as f64 + 0.5) / n + r.within(-0.02, 0.02);
        let zp = if h == "coats" { 0.1 } else { 0.075 };
        stick(k, "peg", m, [x, y, 0.03], [x, y + 0.012, zp], 0.013, 0.011, 6);
        match h {
            "coats" => coat(k, r, x, y),
            "tools" => tool(k, r, i, x, y, fe),
            "herbs" => herbs(k, r, x, y),
            "onions" => onions(k, r, x, y),
            _ => pan(k, r, x, y, fe),
        }
    }
}

/// Adds the pegs.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(wall_thing(
        "pegs",
        "Pegs",
        vec![range("long", "Length", 1.0, 0.5, 1.6, 0.05)],
        vec![Choice::new("hung", "Hung there", &["coats", "tools", "herbs", "onions", "pans"])],
        pegs,
    ));
}
