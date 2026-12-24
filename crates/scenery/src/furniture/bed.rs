//! The bed: a straw pallet for the poor, a carved bedstead with curtains for the rich.
use super::parts::{beam, bx, cloth, cover, oak, out, planks, shifted, sides, soft, striped, turned, Cover};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, round};
use solid::tex::{self, Thatch};
use solid::{BoxOpt, Draw, Kit, SheetOpt, Stuff, Val};
use std::f64::consts::PI;

/// The length of a bed.
const LONG: f64 = 2.02;

/// Straw on boards, a sack and a coarse blanket.
fn pallet(k: &mut Kit, r: &mut Draw, m: usize, hw: f64, w: f64, seed: f64) {
    let straw = k.mat("#c4a760", Stuff::Leaf, tex::thatch(Thatch { rows: 0.3, seed: 2.0 }));
    let sack = cloth(k, "#a8946c");
    let wool_colour = *r.of(&["#6e5c48", "#73604f", "#5f5a4c"]);
    let wool = striped(k, wool_colour, 0.3);
    for x in [-1.0, 1.0] {
        let turn = r.within(-1.0, 1.0);
        k.block("rail", m, [x * (hw - 0.06), 0.0, 0.0], [0.11, 0.09, LONG - 0.1], turned(turn, 0.0));
    }
    planks(k, "slat", m, [0.0, 0.09, 0.0], [w, 0.035, LONG - 0.12], 7, r, 0.05);
    soft(k, "tick", sack, [0.0, 0.2, 0.03], [hw * 0.97, 0.1, LONG / 2.0 - 0.07], seed, 8, 14, 0.2);
    soft(k, "bolster", sack, [0.0, 0.3, -LONG / 2.0 + 0.3], [hw * 0.66, 0.09, 0.17], seed + 3.0, 5, 9, 0.16);
    let z0 = -0.3 + r.within(-0.1, 0.15);
    cover(k, "blanket", wool, Cover { hw: hw * 0.8, top: 0.315, z0, z1: LONG / 2.0 - 0.12, drop: 0.17, seed, rows: 8, cols: 18, wr: 0.04 });
    let patch = cloth(k, "#8a6d55");
    let p = [r.within(-0.2, 0.1), 0.327, r.within(0.2, 0.6)];
    let turn = r.within(-30.0, 30.0);
    k.block("patch", patch, p, [0.24, 0.016, 0.2], turned(turn, 0.0));
    for _ in 0..64 {
        let e = r.is(0.5);
        let x = if e {
            let s = if r.is(0.5) { 1.0 } else { -1.0 };
            s * (hw * 0.9 + r.within(-0.05, 0.06))
        } else {
            r.within(-hw, hw)
        };
        let z = if e {
            r.within(-0.9, 0.95)
        } else {
            let s = if r.is(0.5) { 1.0 } else { -1.0 };
            s * (LONG / 2.0 - 0.04 + r.within(-0.04, 0.05))
        };
        let y = r.within(0.12, 0.2);
        let ex = x + r.within(-0.13, 0.13);
        let ey = (y + r.within(-0.16, 0.05)).max(0.008);
        let ez = z + r.within(-0.13, 0.13);
        beam(k, "straw", straw, [x, y, z], [ex, ey, ez], 0.011, 0.009);
    }
}

/// The frame of a bedstead with its posts and boards.
fn bedstead(k: &mut Kit, r: &mut Draw, m: usize, hw: f64, w: f64, rich: bool) {
    let (hb, fb) = if rich { (1.2, 0.62) } else { (0.85, 0.56) };
    for x in [-1.0, 1.0] {
        let shift = r.next() * 5.0;
        k.block("side", m, [x * (hw - 0.025), 0.18, 0.0], [0.05, 0.24, LONG - 0.1], shifted(shift));
        for z in [-1.0, 1.0] {
            let h = if rich {
                2.02
            } else if z < 0.0 {
                hb + 0.06
            } else {
                fb + 0.06
            };
            let p = [x * (hw - 0.02), 0.0, z * (LONG / 2.0 - 0.04)];
            if rich {
                bx(k, "block", m, [p[0], 0.0, p[2]], [0.11, 0.5, 0.11]);
                let post = [[0.05, 0.0], [0.062, 0.05], [0.032, 0.12], [0.046, 0.55], [0.034, 1.05], [0.052, 1.1], [0.036, 1.18], [0.036, h - 0.5]];
                k.lathe("post", m, [p[0], 0.5, p[2]], &post, sides(10));
                k.lathe("knob", m, [p[0], h, p[2]], &[[0.02, 0.0], [0.055, 0.05], [0.03, 0.09], [0.0, 0.13]], sides(10));
            } else {
                let turn = r.within(-2.0, 2.0);
                k.block("post", m, p, [0.09, h, 0.09], turned(turn, 0.0));
            }
        }
    }
    let mut boards = |k: &mut Kit, z: f64, y0: f64, y1: f64, th: f64| {
        let n = round(w / 0.19);
        let wide = (w - 0.09) / n;
        for i in 0..n as usize {
            let x = -hw + 0.045 + wide * (i as f64 + 0.5);
            let lift = if rich { ((i as f64 + 0.5) / n * PI).sin() * 0.2 } else { r.within(-0.012, 0.012) };
            let shift = r.next() * 9.0;
            k.block("board", m, [x, y0, z], [wide - 0.006, y1 - y0 + lift, th], shifted(shift));
        }
    };
    boards(k, -LONG / 2.0 + 0.04, 0.22, hb, 0.04);
    boards(k, LONG / 2.0 - 0.04, 0.14, fb, 0.04);
    if rich {
        beam(k, "cap", m, [-hw, hb + 0.02, -LONG / 2.0 + 0.04], [hw, hb + 0.02, -LONG / 2.0 + 0.04], 0.07, 0.05);
        beam(k, "cap", m, [-hw, fb + 0.02, LONG / 2.0 - 0.04], [hw, fb + 0.02, LONG / 2.0 - 0.04], 0.07, 0.05);
    }
}

/// Canopy, valance in scallops all round, curtains gathered at the posts.
fn canopy(k: &mut Kit, r: &mut Draw, m: usize, hw: f64, w: f64, band: usize) {
    let colour = *r.of(&["#7d2f2e", "#2f4a66", "#46592f"]);
    let cur = striped(k, colour, 0.16);
    for x in [-1.0, 1.0] {
        beam(k, "rail", m, [x * (hw - 0.02), 1.98, -LONG / 2.0 + 0.04], [x * (hw - 0.02), 1.98, LONG / 2.0 - 0.04], 0.05, 0.08);
    }
    for z in [-1.0, 1.0] {
        beam(k, "rail", m, [-hw + 0.02, 1.975, z * (LONG / 2.0 - 0.04)], [hw - 0.02, 1.975, z * (LONG / 2.0 - 0.04)], 0.05, 0.08);
    }
    let cloth_top = |s: f64, t: f64| [(t - 0.5) * (w + 0.02), 2.03 - 0.07 * (PI * t).sin() * (PI * s).sin(), (s - 0.5) * LONG];
    k.sheet("canopy", cur, 6, 8, cloth_top, out([0.0, 1.0, 0.0]));
    for [ax, az, bx, bz] in [[-1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, -1.0], [1.0, -1.0, -1.0, -1.0], [-1.0, -1.0, -1.0, 1.0]] {
        let valance = |s: f64, t: f64| {
            let x = mix(ax, bx, t) * (hw + 0.02);
            let z = mix(az, bz, t) * (LONG / 2.0 + 0.01);
            [x + (t * 40.0).sin() * 0.008 * s, 2.03 - s * (0.17 + 0.04 * (t * 16.0).sin().abs()), z]
        };
        k.sheet("valance", cur, 1, 12, valance, SheetOpt::default());
    }
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let n = if z < 0.0 { 1.0 } else { 0.6 };
            let curtain = |s: f64, t: f64| {
                let tie = 1.0 - 0.62 * (-(((s - 0.62) / 0.2).powi(2))).exp();
                let wide = (0.36 * n) * tie * (1.0 + s * 0.15);
                let a = t * wide;
                let f = (t * 19.0 + x + z).sin() * 0.035 * (1.2 - tie * 0.5);
                [x * (hw + 0.045 + f), 1.9 - s * 1.72, z * (LONG / 2.0 - 0.02) - z * a]
            };
            k.sheet("curtain", cur, 7, 10, curtain, out([x, 0.0, 0.0]));
            k.block("tie", band, [x * (hw + 0.05), 0.82, z * (LONG / 2.0 - 0.12)], [0.05, 0.05, 0.2 * n + 0.04], BoxOpt::default());
        }
    }
}

/// A bed, plain or fine by the wealth of the house.
fn bed(k: &mut Kit, d: &Val, r: &mut Draw) {
    let double = d.is("wide", "double");
    let w = if double { 1.45 } else { 0.95 };
    let hw = w / 2.0;
    let linen = cloth(k, "#d5c8a8");
    let m = oak(k, r);
    let seed = r.next() * 9.0;
    let wealth = d.n("wealth");
    if wealth < 34.0 {
        pallet(k, r, m, hw, w, seed);
        return;
    }
    let rich = wealth > 70.0;
    let colour = *r.of(&["#8e3d36", "#3d5876", "#4f6448", "#7c5a7a", "#9a6b32", "#a8905e", "#5d6f6e"]);
    let dyed = if r.is(0.4) { striped(k, colour, 0.11) } else { cloth(k, colour) };
    let band_colour = *r.of(&["#d0b06a", "#cdbf9c", "#a9503f"]);
    let band = cloth(k, band_colour);
    bedstead(k, r, m, hw, w, rich);
    soft(k, "mattress", linen, [0.0, 0.43, 0.0], [hw - 0.03, 0.11, LONG / 2.0 - 0.07], seed, 7, 14, 0.05);
    let pillows: &[f64] = if double { &[-0.34, 0.34] } else { &[0.0] };
    for &x in pillows {
        let px = x + r.within(-0.03, 0.03);
        soft(k, "pillow", linen, [px, 0.58, -LONG / 2.0 + 0.3], [0.29, 0.085, 0.18], seed + x, 6, 10, 0.14);
    }
    cover(k, "blanket", dyed, Cover { hw: hw + 0.015, top: 0.555, z0: -0.42, z1: LONG / 2.0 - 0.11, drop: 0.3, seed, rows: 8, cols: 18, wr: 0.022 });
    cover(k, "fold", linen, Cover { hw: hw + 0.03, top: 0.578, z0: -0.52, z1: -0.36, drop: 0.24, seed, rows: 2, cols: 14, wr: 0.008 });
    cover(k, "stripe", band, Cover { hw: hw + 0.03, top: 0.578, z0: 0.45, z1: 0.58, drop: 0.27, seed, rows: 2, cols: 14, wr: 0.01 });
    if rich {
        canopy(k, r, m, hw, w, band);
    }
}

/// Adds the bed.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "bed",
        "Bed",
        vec![range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0)],
        vec![Choice::new("wide", "Size", &["single", "double"])],
        bed,
    ));
}
