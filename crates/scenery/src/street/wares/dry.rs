//! Bread, cloth and pots.
use super::{flat, pile, Stall};
use crate::goods::{bun, plank, POTTERY};
use crate::street::cloth::DYE;
use crate::street::parts::{kept, rope};
use crate::street::vessels::{basket_at, Basket};
use solid::math::{noise, whole, TAU, V3};
use solid::mesh;
use solid::tex::{self, Cloth};
use solid::{BeamOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Turn};

/// Buns on boards and in a basket, long loaves at the back, ring breads on strings.
pub(super) fn bread(k: &mut Kit, r: &mut Draw, s: &Stall) {
    let c = s.cols;
    let wd = s.span / c as f64;
    for i in 0..c {
        let x = -s.span / 2.0 + (i as f64 + 0.5) * wd;
        if i == 1 {
            let turn = r.within(-10.0, 10.0);
            k.at([x, s.y, 0.0], turn, |k| {
                basket_at(k, 0.2, 0.2, Basket { oval: 1.15, handle: "ears", col: "#b8935a" });
                for j in 0..s.n(6.0) {
                    let out = if j < 5 { 1.0 } else { 0.3 };
                    let g = j as f64 * 2.4;
                    let p = [g.sin() * 0.13 * out, 0.14 + if j > 4 { 0.08 } else { 0.0 }, g.cos() * 0.1 * out];
                    let size = r.within(0.58, 0.68);
                    let turn = r.next() * 180.0;
                    bun(k, r, p, size, turn, Some(false));
                }
            });
        } else {
            let shift = r.next();
            plank(k, s.w, s.edge, [x, s.y, 0.04], [wd - 0.05, 0.03, 0.66], 0.0, shift);
            pile(s.n(7.0), wd - 0.06, 0.6, 0.19, k, r, |k, r, [px, py, pz], _| {
                let size = r.within(0.72, 0.86);
                let turn = if i & 1 == 1 { 0.0 } else { 90.0 } + r.within(-20.0, 20.0);
                bun(k, r, [x + px, s.y + 0.03 + py, 0.05 + pz], size, turn, Some(true));
            });
        }
    }
    // long loaves standing in a trough at the back, and ring breads on strings
    k.block("rack", s.dk, [0.0, 1.02, s.zb + 0.09], [s.span, 0.04, 0.14], BoxOpt::default());
    for side in [-1.0, 0.0, 1.0] {
        k.block("rack leg", s.dk, [side * (s.span / 2.0 - 0.04), s.y, s.zb + 0.09], [0.04, 0.17, 0.1], BoxOpt::default());
    }
    let n = s.n(7.0);
    for i in 0..n {
        let x = (i as f64 / (n - 1).max(1) as f64 - 0.5) * (s.span - 0.16);
        let tilt = r.within(48.0, 62.0);
        let turn = r.within(-20.0, 20.0);
        k.at([x, 1.115, s.zb + 0.08], [tilt, turn, 0.0], |k| {
            let size = r.within(0.95, 1.1);
            bun(k, r, [0.0; 3], size, 0.0, Some(false));
        });
    }
    let n = s.n(4.0);
    for i in 0..n {
        let x = (i as f64 - (n - 1) as f64 / 2.0) * 0.34;
        let yy = s.hf - 0.36 - r.within(0.0, 0.08);
        let col = *r.of(&["#b9803f", "#a66c35"]);
        let mat = flat(k, col, "ring");
        let string = rope(k);
        k.tube("string", string, &[[x, s.hf - 0.05, s.zf], [x, yy + 0.085, s.zf + 0.03]], &[0.006], TubeOpt { sides: 3, cap: false });
        let ring: Vec<V3> = (0..10)
            .map(|j| {
                let a = f64::from(j) / 9.0 * TAU;
                [x + a.sin() * 0.07, yy + a.cos() * 0.08, s.zf + 0.03]
            })
            .collect();
        k.tube("ringbread", mat, &ring, &[0.03], TubeOpt { sides: 5, cap: false });
    }
}

/// The material of a bolt: the `i`-th colour counted from `a`.
fn bolt(k: &mut Kit, a: usize, i: usize) -> usize {
    let (name, col) = DYE[(a + i) % 6];
    kept(k, col, Stuff::Cloth, tex::cloth(Cloth { seed: i as f64, ..Cloth::default() }), &format!("bolt{name}"))
}

/// Bolts of cloth standing in a row, folded stuff in stacks and lengths hung up.
pub(super) fn cloth(k: &mut Kit, r: &mut Draw, s: &Stall) {
    let a = whole(r.next() * 6.0) as usize;
    let core = kept(k, "#8a6a44", Stuff::Wood, None, "core");
    let pale = kept(k, "#d6c6a0", Stuff::Cloth, None, "hem");
    k.block("riser", s.dk, [0.0, s.y, s.zb + 0.14], [s.span, 0.1, 0.26], BoxOpt::default());
    // bolts standing in a row, unlike in height, a few leaning
    let n = s.n(11.0);
    for i in 0..n {
        let x = (i as f64 / (n - 1).max(1) as f64 - 0.5) * (s.span - 0.15);
        let h = r.within(0.5, 0.72);
        let big = r.within(0.055, 0.078);
        let mat = bolt(k, a, i * 5);
        let z = s.zb + 0.14 + r.within(-0.05, 0.05);
        let tip = r.within(-9.0, 2.0);
        let roll = r.within(-6.0, 6.0);
        k.at([x, s.y + 0.1, z], [tip, 0.0, roll], |k| {
            let nine = LatheOpt { sides: 9, ..LatheOpt::default() };
            k.lathe("bolt", mat, [0.0; 3], &[[0.0, 0.0], [big, 0.0], [big, h], [0.0, h]], nine);
            k.lathe("core", core, [0.0, h, 0.0], &[[0.018, 0.0], [0.014, 0.03], [0.0, 0.032]], LatheOpt { sides: 6, ..LatheOpt::default() });
            if i % 3 == 0 {
                k.lathe("band", pale, [0.0, h * 0.6, 0.0], &[[big + 0.004, 0.0], [big + 0.004, 0.05]], nine);
            }
        });
    }
    // folded stuff in stacks, and a length let down over the edge
    let c = s.cols + 1;
    let wd = s.span / c as f64;
    for i in 0..c {
        let x = -s.span / 2.0 + (i as f64 + 0.5) * wd;
        let mut y = s.y;
        for j in 0..s.n(4.0) {
            let h = r.within(0.035, 0.055);
            let mat = bolt(k, a, i * 2 + j + 1);
            let px = x + r.within(-0.02, 0.02);
            let pz = -0.02 + r.within(-0.02, 0.02);
            let turn = r.within(-6.0, 6.0);
            let size = [wd - 0.07 - j as f64 * 0.015, h, 0.3 - j as f64 * 0.012];
            k.block("fold", mat, [px, y, pz], size, BoxOpt { turn: Turn::Y(turn), taper: [0.97, 0.97], ..BoxOpt::default() });
            y += h;
        }
        let mat = bolt(k, a, i * 3 + 2);
        k.lathe("roll", mat, [x, s.y, 0.3], &[[0.0, 0.0], [0.0, 0.0]], LatheOpt { sides: 3, ..LatheOpt::default() });
        k.at([x + (wd - 0.1) / 2.0, s.y + 0.065, 0.27], [0.0, 0.0, 90.0], |k| {
            let profile = [[0.0, 0.0], [0.065, 0.0], [0.065, wd - 0.1], [0.0, wd - 0.1]];
            k.lathe("roll", mat, [0.0; 3], &profile, LatheOpt { sides: 10, ..LatheOpt::default() });
        });
        if i % 2 == 0 {
            let hang = |t: f64, u: f64| {
                let front = t < 0.25;
                let high = if front { s.y + 0.13 - t * 0.28 } else { s.y + 0.06 - (t - 0.25) * 0.62 };
                let deep = if front { 0.3 + t * 0.72 } else { 0.48 + (u * 9.0 + i as f64).sin() * 0.022 * t };
                [x + (u - 0.5) * (wd - 0.14), high, deep]
            };
            k.sheet("hang", mat, 5, 6, hang, SheetOpt::default());
        }
    }
    for side in [-1.0_f64, 1.0] {
        let x = side * (s.px - 0.2);
        let mat = bolt(k, a, if side < 0.0 { 3 } else { 5 });
        let h = r.within(0.6, 0.85);
        let hang = |t: f64, u: f64| [x + (u - 0.5) * 0.3 * (1.0 + t * 0.12), s.hf - 0.07 - t * h, s.zf - 0.04 + (u * 14.0 + side).sin() * 0.025 * (0.3 + t)];
        k.sheet("hanging", mat, 5, 7, hang, SheetOpt::default());
        k.beam("bar", s.dk, [x - 0.18, s.hf - 0.06, s.zf - 0.04], [x + 0.18, s.hf - 0.06, s.zf - 0.04], 0.025, 0.025, BeamOpt::default());
    }
}

/// The glazed clay of a colour.
fn glazed(k: &mut Kit, col: &str) -> usize {
    let speck = mesh::tex(|u, w, q| q.l += (noise(u * 18.0, w * 18.0) - 0.5) * 0.16);
    kept(k, col, Stuff::Leather, speck, &format!("g{col}"))
}
/// A jug `h` tall with a handle, its foot at (x, y, z).
fn jug(k: &mut Kit, r: &mut Draw, [x, y, z]: V3, h: f64, col: &str) {
    let big = h * r.within(0.25, 0.36);
    let neck = h * 0.15;
    let mat = glazed(k, col);
    let turn = r.within(-70.0, 70.0);
    k.at([x, y, z], turn, |k| {
        let profile = [[0.0, 0.0], [big * 0.7, 0.0], [big, h * 0.34], [big * 0.68, h * 0.66], [neck, h * 0.77], [neck * 1.25, h], [neck * 0.8, h * 0.86], [0.0, h * 0.85]];
        k.lathe("jug", mat, [0.0; 3], &profile, LatheOpt { sides: 7, ..LatheOpt::default() });
        k.tube("handle", mat, &[[neck, h * 0.9, 0.0], [big + h * 0.08, h * 0.78, 0.0], [big * 0.95, h * 0.45, 0.0]], &[h * 0.03], TubeOpt { sides: 4, cap: false });
    });
}
/// `n` bowls of the radius `big` stacked at (x, y, z).
fn bowls(k: &mut Kit, [x, y, z]: V3, n: usize, big: f64, col: &str) {
    for j in 0..n {
        let mat = glazed(k, col);
        let profile = [[0.0, 0.0], [big * 0.55, 0.0], [big, big * 0.55], [big * 0.8, big * 0.5], [0.0, big * 0.2]];
        k.lathe("bowl", mat, [x, y + j as f64 * big * 0.34, z], &profile, LatheOpt { sides: 8, ..LatheOpt::default() });
    }
}

/// Jugs on two racks, bowls and jugs on the counter and under it.
pub(super) fn pots(k: &mut Kit, r: &mut Draw, s: &Stall) {
    let glaze: [&str; 5] = std::array::from_fn(|i| POTTERY[i].1);
    for (y, z, h, m) in [(1.04, s.zb + 0.1, 0.3, 7.0), (1.43, s.zb + 0.04, 0.21, 7.0)] {
        k.block("rack", s.dk, [0.0, y - 0.035, z], [s.span, 0.035, 0.19], BoxOpt::default());
        let n = s.n(m);
        for i in 0..n {
            let x = (i as f64 / (n - 1).max(1) as f64 - 0.5) * (s.span - 0.2);
            let tall = h * r.within(0.75, 1.1);
            let col = *r.of(&glaze);
            jug(k, r, [x, y, z], tall, col);
        }
    }
    for side in [-1.0, 0.0, 1.0] {
        k.block("rack leg", s.dk, [side * (s.span / 2.0 - 0.02), s.y, s.zb + 0.03], [0.035, 0.57, 0.035], BoxOpt::default());
    }
    let c = s.cols * 2;
    for i in 0..c {
        let x = -s.span / 2.0 + (i as f64 + 0.5) * s.span / c as f64;
        let col = *r.of(&glaze);
        if i % 2 != 0 {
            bowls(k, [x, s.y, -0.05], s.n(3.0), 0.115, col);
            let px = x + r.within(-0.03, 0.03);
            let tall = r.within(0.14, 0.2);
            let other = *r.of(&glaze);
            jug(k, r, [px, s.y, 0.26], tall, other);
        } else {
            let tall = r.within(0.3, 0.4);
            jug(k, r, [x, s.y, -0.08], tall, col);
            let other = *r.of(&glaze);
            bowls(k, [x, s.y, 0.24], s.n(2.0), 0.13, other);
        }
    }
    for i in [0.0, 2.0] {
        let turn = r.next() * 360.0;
        k.at([(i - 1.0) * s.span * 0.3, 0.33, -0.05], turn, |k| {
            let col = *r.of(&glaze);
            jug(k, r, [0.0; 3], 0.34, col);
        });
    }
}
