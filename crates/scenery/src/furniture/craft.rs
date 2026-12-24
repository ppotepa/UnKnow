//! The spinning wheel and the loom.
use super::parts::{beam, bx, cloth, iron, oak, open_rod, out, round_rod, soft, stick, turned, wd};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, noise, TAU, V3};
use solid::mesh;
use solid::tex::{self, seen_at, Cloth, Wood};
use solid::{Draw, Kit, Stuff, Val};

/// The points of a circle of radius `rad` round (`x`, `y`) at the depth `z`.
fn circle(x: f64, y: f64, rad: f64, z: f64) -> [V3; 21] {
    std::array::from_fn(|i| {
        let a = i as f64 / 20.0 * TAU;
        [x + a.cos() * rad, y + a.sin() * rad, z]
    })
}

/// A spinning wheel on its sloping bench.
fn spinning(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd(k, "#54392a", Wood::default());
    let rad = d.n("big") / 2.0;
    let wx = -0.22;
    let wy = 0.22 + rad + 0.06;
    let wool = cloth(
        k,
        match d.s("wool") {
            "white" => "#d6ccb4",
            "brown" => "#8a6c50",
            _ => "#8f8a82",
        },
    );
    // the sloping bench on three legs
    beam(k, "bench", m, [-0.46, 0.36, 0.0], [0.46, 0.52, 0.0], 0.17, 0.05);
    for [a, b] in [[[-0.5, 0.0, 0.16], [-0.38, 0.36, 0.04]], [[-0.5, 0.0, -0.16], [-0.38, 0.36, -0.04]], [[0.52, 0.0, 0.0], [0.38, 0.5, 0.0]]] {
        stick(k, "leg", dk, a, b, 0.018, 0.028, 7);
    }
    for z in [-0.065, 0.065] {
        beam(k, "upright", dk, [wx, 0.38, z], [wx, wy + 0.03, z], 0.04, 0.04);
    }
    k.tube("rim", m, &circle(wx, wy, rad, 0.0), &[0.017], open_rod(6));
    let band = cloth(k, "#c9bb98");
    k.tube("band", band, &circle(wx, wy, rad + 0.018, 0.005), &[0.004], open_rod(4));
    let a0 = r.next();
    for i in 0..8 {
        let a = (f64::from(i) / 8.0) * TAU + a0;
        stick(k, "spoke", m, [wx, wy, 0.0], [wx + a.cos() * (rad - 0.01), wy + a.sin() * (rad - 0.01), 0.0], 0.013, 0.009, 6);
    }
    k.tube("hub", dk, &[[wx, wy, -0.09], [wx, wy, 0.09]], &[0.038], round_rod(9));
    // flyer with its bobbin, and the distaff with the wool
    for z in [-0.08, 0.08] {
        beam(k, "maiden", dk, [0.3, 0.49, z], [0.3, 0.74, z], 0.035, 0.035);
    }
    let fe = iron(k);
    k.tube("spindle", fe, &[[0.3, 0.71, -0.11], [0.3, 0.71, 0.13]], &[0.009], round_rod(6));
    k.tube("bobbin", wool, &[[0.3, 0.71, -0.035], [0.3, 0.71, 0.035]], &[0.033], round_rod(9));
    stick(k, "distaff", m, [0.42, 0.5, -0.04], [0.47, 1.08, -0.06], 0.016, 0.012, 7);
    let seed = r.next() * 9.0;
    soft(k, "roving", wool, [0.47, 1.04, -0.06], [0.075, 0.14, 0.075], seed, 7, 10, 0.3);
    k.tube("yarn", wool, &[[0.45, 0.96, -0.05], [0.36, 0.78, 0.0], [0.3, 0.72, 0.02]], &[0.004], round_rod(4));
    for s in [1.0, -1.0] {
        let cord = cloth(k, "#c9bb98");
        k.tube("cord", cord, &[[wx + rad * 0.3, wy + s * rad * 0.98, 0.005], [0.3, 0.71 + s * 0.033, 0.005]], &[0.0035], round_rod(4));
    }
    k.block("treadle", m, [-0.1, 0.04, 0.1], [0.3, 0.025, 0.14], turned(-10.0, 0.0));
    beam(k, "pitman", dk, [0.02, 0.07, 0.1], [wx + 0.04, wy - 0.04, 0.1], 0.015, 0.015);
    stick(k, "bar", dk, [-0.42, 0.12, 0.14], [-0.1, 0.045, 0.14], 0.014, 0.014, 7);
}

/// A loom with the cloth as far as it is woven.
fn loom(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd(k, "#54392a", Wood::default());
    let (w, h) = (d.n("wide"), 1.75);
    let c = match d.s("colour") {
        "red" => "#8e4238",
        "blue" => "#44607e",
        "ochre" => "#a47c3a",
        _ => "#58704c",
    };
    // the plain cloth of the colour is made though nothing wears it: the materials are numbered by their order
    cloth(k, c);
    let alt = k.mat("#cdbf9c", Stuff::Cloth, tex::cloth(Cloth::default()));
    let weaving = mesh::tex(move |u, w, q| {
        let y = q.y % 9.0;
        let band = (y / 0.11) % 3.0;
        if band > 2.45 {
            q.m = alt;
        }
        q.l += (y * 260.0).sin() * 0.05 * seen_at(0.02, q.px) + (noise(u * 30.0, w * 30.0) - 0.5) * 0.1;
    });
    let weave = k.mat(c, Stuff::Cloth, weaving);
    let yarn = cloth(k, "#cfc2a0");
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0);
        bx(k, "sill", dk, [x, 0.0, 0.0], [0.11, 0.09, 1.0]);
        beam(k, "front", m, [x, 0.08, 0.36], [x, 0.92, 0.36], 0.09, 0.09);
        beam(k, "rear", m, [x, 0.08, -0.32], [x, h, -0.32], 0.1, 0.09);
        beam(k, "rail", m, [x, 0.86, 0.4], [x, 0.86, -0.34], 0.07, 0.08);
        beam(k, "brace", dk, [x, 0.09, 0.1], [x, 0.7, -0.3], 0.05, 0.05);
    }
    let bar = |k: &mut Kit, name: &str, mm: usize, y: f64, z: f64, rad: f64, l: f64| {
        k.tube(name, mm, &[[-l / 2.0, y, z], [l / 2.0, y, z]], &[rad], round_rod(9));
    };
    bar(k, "breast", dk, 0.9, 0.36, 0.045, w + 0.12);
    bar(k, "cloth beam", dk, 0.32, 0.26, 0.06, w + 0.2);
    bar(k, "warp beam", dk, 1.62, -0.32, 0.07, w + 0.2);
    beam(k, "cap", m, [-w / 2.0 - 0.04, h - 0.02, -0.32], [w / 2.0 + 0.04, h - 0.02, -0.32], 0.1, 0.08);
    beam(k, "tie", dk, [-w / 2.0, 0.28, -0.32], [w / 2.0, 0.28, -0.32], 0.08, 0.05);
    bar(k, "rolled", weave, 0.32, 0.26, 0.088, w - 0.22);
    let wide = w - 0.24 - 0.07 * r.next();
    let f = d.n("woven") / 100.0;
    let web = |s: f64, t: f64| {
        let y = if s < 0.4 { mix(0.4, 0.93, s / 0.4) } else { 0.95 + (s - 0.4) * 0.002 };
        let z = if s < 0.4 { mix(0.33, 0.405, (s / 0.2).min(1.0)) } else { mix(0.4, 0.36 - f * 0.45, (s - 0.4) / 0.6) };
        [(t - 0.5) * wide, y, z]
    };
    k.sheet("cloth", weave, 6, 12, web, out([0.0, 1.0, 0.4]));
    let zf = 0.36 - f * 0.45;
    for i in 0..28 {
        let x = (f64::from(i) / 27.0 - 0.5) * wide;
        beam(k, "warp", yarn, [x, 0.95, zf], [x, 1.66, -0.3], 0.006, 0.006);
    }
    for j in 0..2 {
        let z = zf - 0.1 - f64::from(j) * 0.08;
        let y = 0.95 + (zf - z) / (zf + 0.3) * 0.71;
        for e in [0.2, -0.2] {
            beam(k, "heddle", m, [-wide / 2.0 - 0.04, y + e, z], [wide / 2.0 + 0.04, y + e, z], 0.022, 0.035);
        }
        for x in [-wide / 2.0, wide / 2.0] {
            beam(k, "cord", yarn, [x, y + 0.2, z], [x * 1.05, h - 0.04, -0.3], 0.008, 0.008);
        }
    }
    for s in [-1.0, 1.0] {
        beam(k, "batten arm", dk, [s * (w / 2.0 - 0.08), h - 0.06, -0.24], [s * (w / 2.0 - 0.08), 0.9, zf - 0.03], 0.035, 0.05);
    }
    beam(k, "batten", m, [-w / 2.0 + 0.06, 0.94, zf - 0.035], [w / 2.0 - 0.06, 0.94, zf - 0.035], 0.04, 0.08);
    let shuttle = [[-0.14, 0.975, zf + 0.14], [-0.05, 0.975, zf + 0.14], [0.06, 0.975, zf + 0.14], [0.15, 0.975, zf + 0.14]];
    k.tube("shuttle", m, &shuttle, &[0.004, 0.024, 0.024, 0.004], round_rod(7));
    for s in [-1.0, 1.0] {
        k.block("treadle", m, [s * 0.16, 0.05, 0.16], [0.09, 0.025, 0.6], turned(s * 3.0, 0.0));
        beam(k, "cord", yarn, [s * 0.17, 0.07, 0.0], [s * 0.17, 0.78, zf - 0.1], 0.007, 0.007);
    }
}

/// Adds the spinning wheel and the loom.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "spinning",
        "Spinning wheel",
        vec![range("big", "Wheel", 0.62, 0.45, 0.8, 0.01)],
        vec![Choice::new("wool", "Wool", &["white", "brown", "grey"])],
        spinning,
    ));
    all.push(piece(
        "loom",
        "Loom",
        vec![range("wide", "Width", 1.3, 0.9, 1.8, 0.05), range("woven", "Woven", 45.0, 10.0, 90.0, 5.0)],
        vec![Choice::new("colour", "Cloth", &["red", "blue", "ochre", "green"])],
        loom,
    ));
}
