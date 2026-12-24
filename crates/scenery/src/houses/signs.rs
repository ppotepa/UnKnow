//! What tells the trade: a sign with an iron arm and a shape (no words), a lantern, the smith's coal and iron.
use super::parts::{slab, Face};
use crate::plan::{Plan, PlanHole};
use solid::math::{noise, TAU};
use solid::mesh::Lamp;
use solid::tex::{self as t, Cloth, Rough, Wood};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, LatheOpt, More, Stuff, TubeOpt, Turn};
use std::f64::consts::PI;

/// A beam whose height goes toward +z.
fn flat_up() -> BeamOpt {
    BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() }
}

pub(super) fn sign(k: &mut Kit, c: &Face, rnd: &mut Draw, x: f64, y: f64) {
    let (proud, trade, m) = (c.proud, c.trade, c.m);
    let big = if trade == "tavern" { 1.3 } else { 1.0 };
    let z = proud + 0.6;
    let w = 0.34 * big;
    let h = 0.3 * big;
    let cy = y - 0.14 - h;
    let plain = BeamOpt::default();
    k.beam("sign arm", m.iron, [x, y + 0.02, proud - 0.05], [x, y + 0.02, z + 0.05], 0.04, 0.045, plain);
    k.beam("sign arm", m.iron, [x, y - 0.42, proud], [x, y, z - 0.2], 0.03, 0.03, plain);
    k.beam("sign bar", m.iron, [x - w - 0.06, y, z], [x + w + 0.06, y, z], 0.035, 0.035, plain);
    let curl: Vec<[f64; 3]> = (0..=12)
        .map(|i| {
            let i = f64::from(i);
            let g = i / 12.0 * TAU * 1.2;
            let r = 0.11 * (1.0 - i / 16.0);
            [x, y - 0.14 + g.cos() * r, proud + 0.16 + g.sin() * r]
        })
        .collect();
    k.tube("curl", m.iron, &curl, &[0.012], TubeOpt { sides: 4, ..TubeOpt::default() });
    for s in [-1.0, 1.0] {
        k.tube("chain", m.iron, &[[x + s * w * 0.7, y, z], [x + s * w * 0.7, cy + h - 0.01, z]], &[0.01], TubeOpt { sides: 4, ..TubeOpt::default() });
    }
    let col = *rnd.of(&["#cdbb92", "#6c4a34", "#54665a", "#86483c"]);
    let board = k.mat(col, Stuff::Wood, t::wood(Wood { grain: 0.5, ..Wood::default() }));
    let light = k.mat(c.sign_light, Stuff::Wood, None);
    let turn = (rnd.next() - 0.5) * 14.0;
    k.at([x, cy, z], Turn::Y(turn), |k| {
        // the board: an eight-sided plank with a rim
        let pts = [[-w * 0.7, h], [w * 0.7, h], [w, h * 0.55], [w, -h * 0.55], [w * 0.7, -h], [-w * 0.7, -h], [-w, -h * 0.55], [-w, h * 0.55]];
        for q in [0.028, -0.028] {
            let mut face: Vec<[f64; 3]> = pts.iter().map(|&[a, b]| [a, b, q]).collect();
            if q < 0.0 {
                face.reverse();
            }
            k.face("sign", board, &face, None);
        }
        for i in 0..8 {
            let (a, b) = (pts[i], pts[(i + 1) % 8]);
            k.face("sign rim", m.beam, &[[a[0], a[1], 0.028], [b[0], b[1], 0.028], [b[0], b[1], -0.028], [a[0], a[1], -0.028]], None);
            k.beam("sign rim", m.beam, [a[0], a[1], 0.0], [b[0], b[1], 0.0], 0.04, 0.085, flat_up());
        }
        for f in [1.0, -1.0] {
            k.at([0.0, 0.0, 0.0], Turn::Y(if f > 0.0 { 0.0 } else { 180.0 }), |k| emblem(k, c, trade, light));
        }
    });
}

/// The shape on a sign, facing +z.
fn emblem(k: &mut Kit, c: &Face, trade: &str, light: usize) {
    let m = c.m;
    let zf = 0.05;
    let mark = |k: &mut Kit, col: &str| k.mat(col, Stuff::Metal, None);
    if trade == "smith" {
        let iron = mark(k, "#454240");
        slab(k, "emblem", iron, -0.2, 0.14, 0.0, 0.09, 0.025, zf + 0.02);
        k.face("emblem", iron, &[[0.14, 0.09, zf + 0.02], [0.14, 0.02, zf + 0.02], [0.27, 0.075, zf + 0.02]], None);
        slab(k, "emblem", iron, -0.08, 0.04, -0.1, 0.0, 0.025, zf + 0.012);
        slab(k, "emblem", iron, -0.15, 0.11, -0.17, -0.1, 0.025, zf + 0.016);
    } else if trade == "baker" {
        let loaf = k.mat("#c08f52", Stuff::Leather, t::rough(Rough { size: 0.05, ..Rough::default() }));
        k.ball("emblem", loaf, [0.0, -0.02, 0.04], [0.23, 0.15, 0.055], BallOpt { rows: 6, sides: 12, ..BallOpt::default() });
        for a in [-0.1, 0.0, 0.1] {
            k.beam("emblem", light, [a - 0.04, -0.1, 0.092], [a + 0.04, 0.07, 0.092], 0.022, 0.012, flat_up());
        }
    } else if trade == "tailor" {
        let iron = mark(k, "#4a4846");
        for d in [-1.0, 1.0] {
            k.beam("emblem", iron, [-0.11 * d, -0.01, zf - 0.005 + d * 0.006], [0.15 * d, 0.2, zf - 0.005 + d * 0.006], 0.035, 0.02, flat_up());
            let ring: Vec<[f64; 3]> = (0..=8)
                .map(|i| {
                    let g = f64::from(i) / 8.0 * TAU;
                    [-0.11 * d + g.sin() * 0.06 - 0.035 * d, -0.09 + g.cos() * 0.06, zf]
                })
                .collect();
            k.tube("emblem", iron, &ring, &[0.017], TubeOpt { sides: 4, cap: false });
        }
        k.block("emblem", light, [0.0, 0.065, zf + 0.01], [0.03, 0.03, 0.02], BoxOpt::default());
    } else if trade == "tavern" {
        let brass = k.mat("#d0a152", Stuff::Metal, None);
        slab(k, "emblem", brass, -0.16, 0.1, -0.2, 0.13, 0.025, zf + 0.03);
        for y2 in [-0.14, 0.05] {
            slab(k, "emblem", m.iron, -0.17, 0.11, y2, y2 + 0.035, 0.025, zf + 0.037);
        }
        let ear: Vec<[f64; 3]> = (0..=8)
            .map(|i| {
                let g = f64::from(i) / 8.0 * PI;
                [0.1 + g.sin() * 0.1, -0.04 + g.cos() * 0.1, zf]
            })
            .collect();
        k.tube("emblem", brass, &ear, &[0.025], TubeOpt { sides: 6, ..TubeOpt::default() });
        for i in 0..4 {
            let y = 0.15 + f64::from(i & 1) * 0.035;
            k.ball("emblem", light, [-0.145 + f64::from(i) * 0.078, y, zf], [0.05, 0.045, 0.035], BallOpt { rows: 3, sides: 5, ..BallOpt::default() });
        }
    } else {
        let sack = k.mat("#b59a6c", Stuff::Cloth, t::cloth(Cloth::default()));
        let bump = |v: [f64; 3]| 1.0 + if v[1] < -0.6 { -0.18 } else { 0.0 };
        k.ball("emblem", sack, [0.0, -0.07, 0.045], [0.17, 0.15, 0.06], BallOpt { rows: 7, sides: 12, bump: Some(&bump), ..BallOpt::default() });
        k.lathe("emblem", sack, [0.0, 0.05, 0.045], &[[0.06, 0.0], [0.04, 0.05], [0.09, 0.13], [0.0, 0.12]], LatheOpt { sides: 8, ..LatheOpt::default() });
        slab(k, "emblem", m.iron, -0.065, 0.065, 0.07, 0.1, 0.03, 0.11);
    }
}

pub(super) fn lantern(k: &mut Kit, c: &Face, x: f64, y: f64) {
    let (proud, m) = (c.proud, c.m);
    let z = proud + 0.24;
    let glow = k.mat_more("#e0b060", Stuff::Glow, None, More { glow: 1.0, ..More::default() });
    let plain = BeamOpt::default();
    k.beam("lamp arm", m.iron, [x, y + 0.3, proud - 0.04], [x, y + 0.3, z], 0.03, 0.035, plain);
    k.beam("lamp arm", m.iron, [x, y + 0.1, proud], [x, y + 0.28, z - 0.08], 0.022, 0.022, plain);
    k.tube("lamp chain", m.iron, &[[x, y + 0.3, z], [x, y + 0.22, z]], &[0.01], TubeOpt { sides: 4, ..TubeOpt::default() });
    k.block("lamp glass", glow, [x, y - 0.06, z], [0.13, 0.2, 0.13], BoxOpt { taper: [1.2, 1.2], ..BoxOpt::default() });
    for a in [-1.0, 1.0] {
        for b in [-1.0, 1.0] {
            k.beam("lamp frame", m.iron, [x + a * 0.066, y - 0.07, z + b * 0.066], [x + a * 0.082, y + 0.15, z + b * 0.082], 0.018, 0.018, plain);
        }
    }
    k.block("lamp cap", m.iron, [x, y + 0.14, z], [0.2, 0.1, 0.2], BoxOpt { taper: [0.25, 0.25], ..BoxOpt::default() });
    k.block("lamp foot", m.iron, [x, y - 0.09, z], [0.16, 0.035, 0.16], BoxOpt::default());
    k.lamp(Lamp { p: [x, y + 0.04, z + 0.16], reach: 5.0, strength: 0.9, ..Lamp::default() });
}

/// Coal and bar iron by the smith's door.
pub(super) fn forge_yard(k: &mut Kit, c: &Face, rnd: &mut Draw, door: &PlanHole, p: &Plan) {
    let (proud, m) = (c.proud, c.m);
    let coal = k.mat("#3d3936", Stuff::Stone, None);
    let x = door.x0 - 0.55;
    if x - 0.4 < -p.w / 2.0 {
        return;
    }
    for i in 0..14 {
        let r = 0.07 + rnd.next() * 0.07;
        let a = rnd.next() * TAU;
        let q = rnd.next() * 0.3;
        let bump = |v: [f64; 3]| 0.75 + 0.5 * noise(v[0] * 3.0 + f64::from(i), v[2] * 3.0);
        k.ball("coal", coal, [x + a.sin() * q, r * 0.6 + (0.3 - q) * 0.4, proud + 0.45 + a.cos() * q * 0.7], [r, r, r], BallOpt { rows: 3, sides: 5, bump: Some(&bump), ..BallOpt::default() });
    }
    for i in 0..5 {
        let bx = door.x1 + 0.2 + f64::from(i) * 0.07;
        if bx > p.w / 2.0 - 0.1 {
            break;
        }
        let x1 = bx + rnd.next() * 0.05;
        let z1 = proud + 0.3 + rnd.next() * 0.12;
        let y2 = 1.3 + rnd.next() * 0.5;
        k.beam("bar iron", m.iron, [x1, 0.0, z1], [bx, y2, proud + 0.04], 0.028, 0.028, BeamOpt::default());
    }
}
