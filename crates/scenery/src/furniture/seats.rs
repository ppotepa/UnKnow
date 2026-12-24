//! The bench, the stool and the chair.
use super::parts::{beam, beam_up, cloth, frust, oak, out, planks, sides, stick};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, noise, RAD};
use solid::{Draw, Kit, SheetOpt, Val};
use std::f64::consts::PI;

/// A bench on legs or slabs.
fn bench(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let long = d.n("long");
    let h = r.within(0.43, 0.47);
    let slab = r.is(0.5);
    let deep = r.within(0.27, 0.36);
    let n = *r.of(&[1, 2, 2]);
    planks(k, "seat", m, [0.0, h - 0.06, 0.0], [long, 0.06, deep], n, r, 0.02);
    for s in [-1.0, 1.0] {
        let x = s * (long / 2.0 - 0.16);
        if slab {
            frust(k, "slab", m, 0.0, h - 0.06, [0.055, 0.3, 0.0], [0.055, 0.22, 0.0], x);
        } else {
            for z in [-1.0, 1.0] {
                stick(k, "leg", m, [x + s * 0.05, 0.0, z * 0.13], [x, h - 0.05, z * 0.085], 0.028, 0.035, 7);
            }
        }
    }
    beam(k, "rail", m, [-long / 2.0 + 0.17, 0.17, 0.0], [long / 2.0 - 0.17, 0.17, 0.0], 0.035, 0.07);
    if d.is("back", "rail") {
        for s in [-1.0, 1.0] {
            beam(k, "post", m, [s * (long / 2.0 - 0.06), h - 0.06, -0.13], [s * (long / 2.0 - 0.06), 0.92, -0.19], 0.05, 0.05);
        }
        let up = r.within(-0.01, 0.01);
        beam(k, "top", m, [-long / 2.0, 0.86, -0.2], [long / 2.0, 0.86 + up, -0.2], 0.03, 0.11);
        beam(k, "mid", m, [-long / 2.0 + 0.05, 0.66, -0.175], [long / 2.0 - 0.05, 0.66, -0.175], 0.025, 0.05);
    }
}

/// A stool on three or four legs.
fn stool(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let h = d.n("tall");
    let n = if d.is("seat", "round") { 3 } else { 4 };
    let a0 = r.next() * 90.0;
    let rad = r.within(0.14, 0.19);
    let th = r.within(0.04, 0.07);
    let sp = r.within(0.85, 1.25);
    if n == 3 {
        let profile = [[0.0, 0.0], [rad - 0.02, 0.0], [rad, 0.012], [rad, th - 0.012], [rad - 0.02, th], [0.0, th - 0.006]];
        k.lathe("seat", m, [0.0, h - th, 0.0], &profile, sides(12));
    } else {
        planks(k, "seat", m, [0.0, h - 0.05, 0.0], [rad * 2.1, 0.05, rad * 1.8], 2, r, 0.02);
    }
    let deep = if n == 4 { 0.13 } else { 0.16 };
    let mut feet = Vec::with_capacity(n);
    for i in 0..n {
        let a = (a0 + i as f64 * 360.0 / n as f64) * RAD;
        let c = if n == 4 { [if i % 3 != 0 { 1.0 } else { -1.0 }, if i < 2 { 1.0 } else { -1.0 }] } else { [a.sin(), a.cos()] };
        stick(k, "leg", m, [c[0] * 0.16 * sp, 0.0, c[1] * deep * sp], [c[0] * 0.09, h - 0.045, c[1] * 0.09], 0.022, 0.03, 7);
        feet.push([c[0] * mix(0.16 * sp, 0.09, 0.3), h * 0.3, c[1] * mix(deep * sp, 0.09, 0.3)]);
    }
    if h > 0.4 {
        for i in 0..n {
            stick(k, "rung", m, feet[i], feet[(i + 1) % n], 0.012, 0.012, 5);
        }
    }
}

/// A chair with a back of slats, a board or crossed braces.
fn chair(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let wealth = d.n("wealth");
    let rich = wealth > 65.0;
    let h = 0.46;
    let w = r.within(0.41, 0.47) + if rich { 0.05 } else { 0.0 };
    let top = if rich { r.within(1.1, 1.22) } else { r.within(0.86, 1.04) };
    let arch = r.within(-0.01, 0.07);
    let slats: &[f64] = r.of(&[&[-0.09, 0.0, 0.09][..], &[-0.06, 0.06][..], &[-0.11, -0.037, 0.037, 0.11][..]]);
    planks(k, "seat", m, [0.0, h - 0.04, 0.0], [w, 0.04, 0.42], 3, r, 0.008);
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.035);
        beam(k, "leg", m, [x, 0.0, 0.17], [x, h - 0.04, 0.17], 0.045, 0.045);
        beam(k, "leg", m, [x, 0.0, -0.2], [x, h, -0.18], 0.048, 0.048);
        beam(k, "back", m, [x, h, -0.18], [x * 1.02, top, -0.245], 0.045, 0.045);
        beam(k, "side", m, [x, 0.18, 0.17], [x, 0.18, -0.19], 0.025, 0.04);
        if rich {
            k.lathe("knob", m, [x * 1.02, top - 0.01, -0.246], &[[0.02, 0.0], [0.035, 0.035], [0.02, 0.065], [0.0, 0.075]], sides(8));
        }
    }
    beam(k, "front", m, [-w / 2.0 + 0.05, 0.24, 0.17], [w / 2.0 - 0.05, 0.24, 0.17], 0.025, 0.035);
    let z_at = |y: f64| -0.18 - 0.065 * (y - h) / (top - h);
    let crest = |s: f64, t: f64| {
        let x = (t - 0.5) * (w - 0.04);
        let y = top - 0.11 + s * (0.09 + arch * (t * PI).sin());
        [x, y, z_at(y) + 0.012]
    };
    k.sheet("crest", m, 2, 8, crest, SheetOpt::default());
    let fwd = [0.0, 0.0, 1.0];
    if d.is("back", "slats") {
        let wide = if slats.len() > 3 { 0.035 } else { 0.05 };
        for &x in slats {
            beam_up(k, "slat", m, [x, h, z_at(h)], [x, top - 0.09, z_at(top - 0.09)], wide, 0.018, fwd);
        }
    } else if d.is("back", "board") {
        beam_up(k, "splat", m, [0.0, h, z_at(h)], [0.0, top - 0.09, z_at(top - 0.09)], 0.17, 0.02, fwd);
    } else {
        for s in [-1.0, 1.0] {
            let a = [s * (w / 2.0 - 0.05), h + 0.08, z_at(h + 0.08) + s * 0.011];
            let b = [-s * (w / 2.0 - 0.05), top - 0.13, z_at(top - 0.13) + s * 0.011];
            beam_up(k, "brace", m, a, b, 0.035, 0.016, fwd);
        }
    }
    if wealth > 55.0 {
        let colour = *r.of(&["#8e3f38", "#3f5a74", "#6d5a2e"]);
        let c = cloth(k, colour);
        let cushion = |s: f64, t: f64| {
            let x = (t - 0.5) * (w - 0.07);
            let z = (s - 0.5) * 0.34 + 0.015;
            let puff = ((s * PI).sin() * (t * PI).sin()).powf(0.35);
            [x, h + 0.004 + puff * (0.042 + 0.008 * noise(t * 7.0, s * 7.0)), z]
        };
        k.sheet("cushion", c, 5, 8, cushion, out([0.0, 1.0, 0.0]));
    }
}

/// Adds the bench, the stool and the chair.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece("benchIn", "Bench", vec![range("long", "Length", 1.4, 0.7, 2.6, 0.1)], vec![Choice::new("back", "Back", &["none", "rail"])], bench));
    all.push(piece("stool", "Stool", vec![range("tall", "Height", 0.45, 0.3, 0.7, 0.05)], vec![Choice::new("seat", "Seat", &["round", "square"])], stool));
    all.push(piece(
        "chair",
        "Chair",
        vec![range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0)],
        vec![Choice::new("back", "Back", &["slats", "board", "cross"])],
        chair,
    ));
}
