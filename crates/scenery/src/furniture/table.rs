//! The table and what is laid on it.
use super::parts::{beam, beam_up, bx, candle_at, cloth, goods_on, iron, oak, out, planks, sides, soft, turned, wd};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::round;
use solid::tex::Wood;
use solid::{Draw, Kit, Val};

/// The top, the legs and what holds them together.
fn frame(k: &mut Kit, d: &Val, r: &mut Draw, m: usize, dk: usize) {
    let (long, deep, wealth) = (d.n("long"), d.n("wide"), d.n("wealth"));
    let (h, th) = (0.76, 0.068 - wealth * 0.00025);
    let n = round(deep / (0.18 + wealth * 0.001)).max(2.0) as usize;
    planks(k, "top", m, [0.0, h - th, 0.0], [long, th, deep], n, r, 0.045 - wealth * 0.0004);
    let trestle = d.is("legs", "trestle");
    for s in [-1.0, 1.0] {
        let x = s * (long / 2.0 - 0.2);
        bx(k, "batten", dk, [x, h - th - 0.05, 0.0], [0.09, 0.05, deep * 0.86]);
        if trestle {
            for z in [-1.0, 1.0] {
                beam_up(k, "leg", dk, [x, 0.0, z * deep * 0.42], [x, h - th - 0.04, z * deep * 0.17], 0.085, 0.07, [1.0, 0.0, 0.0]);
            }
            bx(k, "foot", dk, [x, 0.18, 0.0], [0.06, 0.07, deep * 0.66]);
        } else {
            for z in [-1.0, 1.0] {
                let t = r.within(-0.012, 0.012);
                if wealth > 65.0 {
                    let shape = [[0.035, 0.0], [0.05, 0.04], [0.03, 0.1], [0.055, 0.3], [0.034, 0.55], [0.045, 0.62], [0.045, h - th]];
                    k.lathe("leg", dk, [x, 0.0, z * (deep / 2.0 - 0.1)], &shape, sides(9));
                } else {
                    beam(k, "leg", dk, [x + s * 0.04 + t, 0.0, z * (deep / 2.0 - 0.07)], [x, h - th, z * (deep / 2.0 - 0.11)], 0.075, 0.075);
                }
            }
        }
    }
    if trestle {
        let up = r.within(-0.01, 0.01);
        beam(k, "stretcher", dk, [-long / 2.0 + 0.14, 0.3, 0.0], [long / 2.0 - 0.14, 0.3 + up, 0.0], 0.06, 0.08);
    } else {
        for z in [-1.0, 1.0] {
            bx(k, "apron", dk, [0.0, h - th - 0.11, z * (deep / 2.0 - 0.11)], [long - 0.42, 0.1, 0.03]);
        }
    }
}

/// Plates, mugs, a jug and a loaf.
fn supper(k: &mut Kit, r: &mut Draw, long: f64, at: &dyn Fn(f64, f64) -> [f64; 3]) {
    let n = round(long / 0.8).clamp(1.0, 2.0) as usize;
    for i in 0..n {
        let x = if n > 1 { -0.7 + 1.4 * i as f64 / (n - 1) as f64 } else { -0.35 };
        let p = at(x + r.within(-0.08, 0.08), 0.45);
        let turn = r.next() * 360.0;
        goods_on(k, "plate", p, turn, r);
        let p = at(x + 0.22, 0.25 + r.within(-0.1, 0.2));
        let turn = r.next() * 360.0;
        goods_on(k, "mug", p, turn, r);
    }
    let p = at(r.within(-0.1, 0.2), -0.3);
    let turn = r.next() * 360.0;
    goods_on(k, "jug", p, turn, r);
    let p = at(r.within(0.3, 0.6), -0.2);
    let turn = r.within(-40.0, 40.0);
    goods_on(k, "loaf", p, turn, r);
}

/// Cloth, a length being cut and the shears.
fn sewing(k: &mut Kit, r: &mut Draw, long: f64, deep: f64, y: f64, at: &dyn Fn(f64, f64) -> [f64; 3]) {
    for i in 0..3 {
        let p = at(-0.5 + i as f64 * 0.4, -0.2 + r.within(-0.1, 0.1));
        let turn = r.within(60.0, 120.0);
        goods_on(k, "cloth", p, turn, r);
    }
    let colour = *r.of(&["#8e4c42", "#4c6584", "#a4813f"]);
    let c = cloth(k, colour);
    let length = |s: f64, t: f64| {
        let u = s * 0.75 - 0.05;
        let z = (t - 0.5) * 0.34 + deep * 0.22 + (s * 9.0).sin() * 0.01;
        if u < 0.45 {
            [long * 0.02 + u, y + 0.006 + 0.005 * (t * 11.0 + s * 7.0).sin(), z]
        } else {
            [long * 0.02 + u, y + 0.006, z]
        }
    };
    k.sheet("length", c, 8, 6, length, out([0.0, 1.0, 0.0]));
    let s = iron(k);
    beam(k, "shears", s, [-0.2, y + 0.012, deep * 0.25], [-0.02, y + 0.012, deep * 0.33], 0.014, 0.008);
    beam(k, "shears", s, [-0.2, y + 0.022, deep * 0.33], [-0.02, y + 0.022, deep * 0.25], 0.014, 0.008);
}

/// A table on trestles or legs.
fn table(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd(k, "#5c4231", Wood { grain: 1.0, seed: 4.0, ..Wood::default() });
    frame(k, d, r, m, dk);
    let (long, deep) = (d.n("long"), d.n("wide"));
    let y = 0.76 + 0.003;
    let at = move |x: f64, z: f64| [x * long / 2.0, y, z * deep / 2.0];
    if d.is("laid", "supper") {
        supper(k, r, long, &at);
    }
    if d.is("light", "candle") {
        candle_at(k, -long * 0.06, y, deep * 0.06, r);
    }
    if d.is("laid", "work") {
        goods_on(k, "bottle", at(0.7, -0.5), 0.0, r);
        let turn = r.within(-30.0, 30.0);
        goods_on(k, "book", at(-0.5, 0.1), turn, r);
        let turn = r.within(-20.0, 20.0);
        k.block("board", dk, at(0.05, 0.15), [0.34, 0.025, 0.22], turned(turn, 0.0));
        let fe = iron(k);
        beam(k, "knife", fe, [0.12 * long, y + 0.03, 0.1 * deep], [0.12 * long + 0.16, y + 0.03, 0.1 * deep + 0.05], 0.028, 0.008);
    }
    if d.is("laid", "bread") {
        let n = round(long * 3.0).min(4.0);
        for _ in 0..n.max(0.0) as usize {
            let p = at(r.within(-0.8, 0.75), r.within(-0.55, 0.5));
            let turn = r.within(-60.0, 60.0);
            goods_on(k, "loaf", p, turn, r);
        }
        let dough = cloth(k, "#d9c9a0");
        let seed = r.next() * 9.0;
        soft(k, "dough", dough, [long * 0.28, y + 0.05, 0.0], [0.17, 0.08, 0.14], seed, 5, 9, 0.16);
    }
    if d.is("laid", "cloth") {
        sewing(k, r, long, deep, y, &at);
    }
}

/// Adds the table.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "table",
        "Table",
        vec![range("long", "Length", 1.5, 0.8, 2.8, 0.1), range("wide", "Width", 0.8, 0.55, 1.1, 0.05), range("wealth", "Wealth", 40.0, 0.0, 100.0, 1.0)],
        vec![
            Choice::new("light", "Candle", &["none", "candle"]),
            Choice::new("legs", "Legs", &["trestle", "legs"]),
            Choice::new("laid", "On it", &["supper", "bare", "work", "bread", "cloth"]),
        ],
        table,
    ));
}
