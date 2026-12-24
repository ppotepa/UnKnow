//! The cradle and the rug.
use super::parts::{beam, bx, cloth, cover, frust, lump, oak, out, planks, rough, soft, wd, Cover};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{noise, TAU, V3};
use solid::mesh;
use solid::tex::{seen_at, Wood};
use solid::{Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// The sides, ends and hood of a cradle, and what lies in it.
fn basket(k: &mut Kit, d: &Val, r: &mut Draw, m: usize, dk: usize, linen: usize, dyed: usize) {
    planks(k, "floor", m, [0.0; 3], [0.34, 0.03, 0.78], 2, r, 0.006);
    for s in [-1.0, 1.0] {
        k.face("side", m, &[[s * 0.17, 0.0, 0.39], [s * 0.25, 0.32, 0.4], [s * 0.25, 0.32, -0.4], [s * 0.17, 0.0, -0.39]], None);
        k.face("inner", dk, &[[s * 0.15, 0.03, 0.37], [s * 0.23, 0.32, 0.39], [s * 0.23, 0.32, -0.39], [s * 0.15, 0.03, -0.37]], None);
        beam(k, "lip", dk, [s * 0.243, 0.325, -0.41], [s * 0.243, 0.325, 0.41], 0.04, 0.03);
    }
    for [z, h] in [[0.4, 0.34], [-0.4, 0.46]] {
        bx(k, "end", m, [0.0, 0.0, z], [0.36, 0.12, 0.03]);
        frust(k, "end", m, 0.12, h, [0.39, 0.03, z], [0.5, 0.03, z], 0.0);
        k.ball("knob", dk, [0.0, h + 0.015, z], [0.045, 0.025, 0.022], lump(4, 8));
    }
    let seed = r.next() * 9.0;
    soft(k, "bedding", linen, [0.0, 0.15, 0.0], [0.19, 0.07, 0.37], seed, 5, 9, 0.16);
    soft(k, "pillow", linen, [0.0, 0.23, -0.25], [0.14, 0.05, 0.1], 2.0, 5, 9, 0.16);
    let seed = r.next() * 9.0;
    cover(k, "blanket", dyed, Cover { hw: 0.17, top: 0.245, z0: -0.14, z1: 0.33, drop: 0.07, seed, rows: 6, cols: 12, wr: 0.02 });
    if d.is("hood", "boards") {
        for s in [-1.0, 1.0] {
            k.face("hoodside", m, &[[s * 0.25, 0.32, -0.4], [s * 0.25, 0.32, -0.14], [s * 0.24, 0.56, -0.3], [s * 0.25, 0.58, -0.4]], None);
        }
        let hood = |s: f64, t: f64| {
            let x = (t - 0.5) * 0.5;
            [x, 0.57 + 0.07 * ((t - 0.5) * PI).cos() - s * 0.015, -0.41 + s * 0.13]
        };
        k.sheet("hood", m, 2, 6, hood, out([0.0, 1.0, 0.0]));
        bx(k, "back", m, [0.0, 0.45, -0.4], [0.47, 0.13, 0.025]);
    }
}

/// A cradle on rockers, tilted as far as `rock`.
fn cradle(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd(k, "#54392a", Wood::default());
    let linen = cloth(k, "#d5c8a8");
    let colour = *r.of(&["#8e5a4a", "#5a7088", "#8a8050"]);
    let dyed = cloth(k, colour);
    for z in [-0.34, 0.34] {
        let rocker: [V3; 9] = std::array::from_fn(|i| {
            let x = (i as f64 / 8.0 - 0.5) * 0.66;
            [x, 0.025 + x * x * 0.9, z]
        });
        k.tube("rocker", dk, &rocker, &[0.025], TubeOpt { sides: 7, ..TubeOpt::default() });
    }
    k.at([0.0, 0.05, 0.0], [0.0, 0.0, d.n("rock")], |k| basket(k, d, r, m, dk, linen, dyed));
}

/// A skin with its legs spread.
fn hide(k: &mut Kit, r: &mut Draw, long: f64, w: f64, seed: f64) {
    let colour = *r.of(&["#8a6a4e", "#a48a6c", "#6f5844"]);
    let h = rough(k, colour, Stuff::Leather, 0.09, 0.25, seed);
    let skin = |s: f64, t: f64| {
        let a = t * TAU;
        let legs = 1.0 + 0.22 * (a * 2.0).sin().abs().powf(6.0) + 0.12 * (noise(a * 4.0 + seed, 1.0) - 0.5);
        let rad = s * legs;
        [a.sin() * rad * long * 0.4, 0.012 + (1.0 - s) * 0.006 + (noise(a * 3.0, s * 4.0) - 0.5) * 0.004, a.cos() * rad * w * 0.42]
    };
    k.sheet("hide", h, 4, 24, skin, SheetOpt { closed: true, out: Some([0.0, 1.0, 0.0]), uv: None });
}

/// A rug: striped, bordered or a hide.
fn rug(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (long, w) = (d.n("long"), d.n("wide"));
    let a = *r.of(&["#8c463a", "#4a5f78", "#7a6436", "#5e6a48", "#74506a"]);
    let b_colour = *r.of(&["#c4b38c", "#b59a5e", "#8a6a50"]);
    let b = cloth(k, b_colour);
    let seed = r.next() * 9.0;
    if d.is("weave", "hide") {
        hide(k, r, long, w, seed);
        return;
    }
    let edge = cloth(k, "#3f342c");
    let striped = d.is("weave", "striped");
    let weave = mesh::tex(move |u, v, q| {
        let e = u.min(long - u).min(v).min(w - v);
        if striped {
            let s = (u / 0.17 + seed) % 3.0;
            if s < 1.0 {
                q.m = b;
            } else if s > 2.7 {
                q.m = edge;
            }
        } else if e < 0.09 {
            q.m = edge;
        } else if e < 0.17 || (((u - long / 2.0) / 0.3).abs() + ((v - w / 2.0) / 0.3).abs()) % 1.5 < 0.3 {
            q.m = b;
        }
        q.l += (noise(u * 14.0, v * 14.0) - 0.5) * 0.14 * seen_at(0.05, q.px) + (noise(u * 2.0 + seed, v * 2.0) - 0.5) * 0.1;
    });
    let m = k.mat(a, Stuff::Cloth, weave);
    let pt = |s: f64, t: f64, y: f64| {
        [
            (s - 0.5) * long + (noise(t * 3.0 + seed, s * 2.0) - 0.5) * 0.035,
            y + (noise(s * 6.0 + seed, t * 5.0) - 0.5) * 0.004,
            (t - 0.5) * w + (noise(s * 4.0, t * 2.0 + seed) - 0.5) * 0.035,
        ]
    };
    let flat = |s: f64, t: f64| pt(s, t, 0.012);
    let uv = |s: f64, t: f64| [s * long, t * w];
    k.sheet("rug", m, 12, 8, flat, SheetOpt { uv: Some(&uv), out: Some([0.0, 1.0, 0.0]), closed: false });
    for s in [0.0, 1.0] {
        for i in 0..22 {
            let p = pt(s, (f64::from(i) + 0.5) / 22.0, 0.007);
            let dx = if s != 0.0 { 1.0 } else { -1.0 } * r.within(0.05, 0.09);
            let end = [p[0] + dx, 0.005, p[2] + r.within(-0.015, 0.015)];
            beam(k, "fringe", b, p, end, 0.012, 0.006);
        }
    }
}

/// Adds the cradle and the rug.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece("cradle", "Cradle", vec![range("rock", "Tilt", 4.0, -9.0, 9.0, 1.0)], vec![Choice::new("hood", "Hood", &["boards", "none"])], cradle));
    all.push(piece(
        "rug",
        "Rug",
        vec![range("long", "Length", 1.8, 1.0, 2.8, 0.1), range("wide", "Width", 1.2, 0.6, 1.9, 0.1)],
        vec![Choice::new("weave", "Weave", &["striped", "bordered", "hide"])],
        rug,
    ));
}
