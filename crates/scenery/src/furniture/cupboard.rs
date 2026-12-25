//! The cupboard with two pairs of doors, and the crockery behind them.
use super::parts::{bare, bx, cloth, frust, goods_on, iron, oak, open_rod, shifted, sides, turned, wd, wd_seed, PAINT};
use super::piece;
use crate::shapes::seed_or_one;
use crate::goods::blendc;
use crate::kinds::{range, Choice, Kind};
use solid::math::{add, round, whole, V3};
use solid::tex::Wood;
use solid::{Draw, Kit, Stuff, Val};

/// The depth of a cupboard.
const DEEP: f64 = 0.45;

/// The measures and materials the parts of a cupboard share.
struct Box3 {
    wood: usize,
    dark: usize,
    fe: usize,
    long: f64,
    high: f64,
    rich: bool,
}

/// The carcass: feet, sides, floor, top and the boards of the back.
fn carcass(k: &mut Kit, r: &mut Draw, c: &Box3) {
    let (long, h, m, dk) = (c.long, c.high, c.wood, c.dark);
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            bx(k, "foot", dk, [x * (long / 2.0 - 0.05), 0.0, z * (DEEP / 2.0 - 0.05)], [0.08, 0.1, 0.08]);
        }
    }
    for s in [-1.0, 1.0] {
        bx(k, "body", dk, [s * (long / 2.0 - 0.025), 0.1, -0.012], [0.03, h - 0.18, DEEP - 0.05]);
    }
    for y in [0.1, h - 0.115] {
        bx(k, "body", dk, [0.0, y, -0.012], [long - 0.08, 0.035, DEEP - 0.05]);
    }
    bx(k, "plinth", m, [0.0, 0.09, 0.0], [long + 0.03, 0.07, DEEP + 0.02]);
    bx(k, "cornice", m, [0.0, h - 0.09, 0.0], [long + 0.08, 0.055, DEEP + 0.05]);
    bx(k, "crown", dk, [0.0, h - 0.035, 0.0], [long + 0.13, 0.035, DEEP + 0.08]);
    let n = round(long / 0.2);
    let w = (long - 0.04) / n;
    for i in 0..n as usize {
        let shift = r.next() * 9.0;
        k.block("back", m, [-long / 2.0 + 0.02 + w * (i as f64 + 0.5), 0.14, -DEEP / 2.0 + 0.004], [w - 0.012, h - 0.25, 0.016], shifted(shift));
    }
}

/// One door from `y0` to `y1`, at the side `s`, with what is fixed to it.
#[allow(clippy::too_many_arguments)]
fn door(k: &mut Kit, r: &mut Draw, c: &Box3, s: f64, w: f64, y0: f64, y1: f64, z: f64) {
    let (dk, fe) = (c.dark, c.fe);
    let x = s * (w / 2.0 + 0.008);
    let shift = r.next() * 9.0;
    k.block("door", c.wood, [x, y0, z - 0.015], [w, y1 - y0, 0.028], shifted(shift));
    let (pw, ph) = (w - 0.11, y1 - y0 - 0.13);
    for e in [-1.0, 1.0] {
        bx(k, "frame", dk, [x + e * (pw / 2.0 + 0.012), y0 + 0.05, z + 0.002], [0.022, ph + 0.03, 0.016]);
        bx(k, "frame", dk, [x, y0 + 0.055 + if e > 0.0 { ph } else { 0.0 }, z + 0.003], [pw + 0.02, 0.022, 0.016]);
    }
    if c.rich {
        frust(k, "panel", c.wood, y0 + 0.11, y1 - 0.12, [pw * 0.55, 0.02, z + 0.006], [pw * 0.55, 0.02, z + 0.006], x);
    }
    k.lathe("knob", fe, [s * 0.04, (y0 + y1) / 2.0 - 0.015, z + 0.012], &[[0.0, 0.0], [0.022, 0.008], [0.022, 0.024], [0.0, 0.032]], sides(8));
    for e in [y0 + 0.07, y1 - 0.09] {
        bx(k, "hinge", fe, [x + s * (w / 2.0 - 0.05), e, z + 0.004], [0.09, 0.022, 0.012]);
    }
}

/// The two rows of doors, each turning about its outer front edge and taking what is fixed to it along.
fn doors(k: &mut Kit, r: &mut Draw, c: &Box3, open: f64, mid: f64) {
    let (long, h) = (c.long, c.high);
    let w = (long - 0.14) / 2.0;
    let z = DEEP / 2.0 - 0.02;
    for [y0, y1] in [[0.18, mid - 0.04], [mid + 0.03, h - 0.11]] {
        for s in [-1.0, 1.0] {
            let (hx, hz) = (s * (w + 0.008), z + 0.009);
            k.at([hx, 0.0, hz], s * open * 95.0, |k| {
                k.at([-hx, 0.0, -hz], 0.0, |k| door(k, r, c, s, w, y0, y1, z));
            });
        }
        for x in [-long / 2.0 + 0.035, 0.0, long / 2.0 - 0.035] {
            bx(k, "stile", c.dark, [x, y0, z - 0.02], [if x != 0.0 { 0.05 } else { 0.012 }, y1 - y0, 0.03]);
        }
    }
    bx(k, "rail", c.dark, [0.0, mid - 0.035, z - 0.006], [long - 0.02, 0.06, 0.03]);
}

/// A cupboard, its doors open as far as `open`.
fn cupboard(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = if r.is(0.3) {
        let c = *r.of(&PAINT);
        let seed = r.next() * 9.0;
        wd(k, c, Wood { grain: 0.7, seed, ..Wood::default() })
    } else {
        oak(k, r)
    };
    let dark = *r.of(&["#543b2b", "#4a3428", "#66462f"]);
    let dk = wd_seed(k, dark, 2.0);
    let fe = iron(k);
    let (long, h) = (d.n("long"), d.n("tall"));
    let rich = d.n("wealth") > 60.0;
    let split = r.within(0.36, 0.55);
    let c = Box3 { wood: m, dark: dk, fe, long, high: h, rich };
    carcass(k, r, &c);
    let mid = 0.2 + (h - 0.3) * split;
    let open = d.n("open");
    if open > 0.0 {
        let seed = d.n("seed");
        load(k, d, &mut Draw::new(seed_or_one(seed) * 13.0 + 7.0), long, h, mid);
    }
    doors(k, r, &c, open, mid);
    if h < 1.6 {
        goods_on(k, "jug", [-long * 0.25, h, 0.0], 30.0, r);
        goods_on(k, "plate", [long * 0.1, h, 0.0], 0.0, r);
        goods_on(k, "bottle", [long * 0.33, h, 0.0], 0.0, r);
    } else if r.is(0.6) {
        let what = *r.of(&["jug", "bottle", "book"]);
        let p = [r.within(-0.3, 0.3) * long, h, 0.0];
        let turn = r.next() * 360.0;
        goods_on(k, what, p, turn, r);
    }
}

/// One thing on a shelf behind the doors: a jug, a crock, folded cloth or a stack of plates.
fn ware(k: &mut Kit, r: &mut Draw, p: V3, room: f64, rich: bool, clay: &[usize; 4]) {
    let t = whole(r.next() * 4.0);
    let m = *r.of(clay);
    let h = r.within(0.13, 0.24).min(room - 0.05);
    if t == 0 {
        k.lathe("jug", m, p, &[[0.0, 0.0], [0.05, 0.0], [0.08, h * 0.4], [0.035, h * 0.75], [0.047, h], [0.0, h * 0.96]], sides(9));
        let handle = [add(p, [0.04, h * 0.9, 0.0]), add(p, [0.1, h * 0.68, 0.0]), add(p, [0.065, h * 0.4, 0.0])];
        k.tube("handle", m, &handle, &[0.01], open_rod(4));
    } else if t == 1 {
        k.lathe("crock", m, p, &[[0.0, 0.0], [0.06, 0.0], [0.085, h * 0.3], [0.065, h * 0.6], [0.074, h * 0.66], [0.0, h * 0.7]], sides(9));
    } else if t == 2 {
        let colour = *r.of(&["#c9bb98", "#8e4c42", "#4c6584", "#a4813f"]);
        let c = cloth(k, colour);
        let mut j = 0;
        while j < if rich { 3 } else { 2 } && f64::from(j) * 0.04 < room - 0.05 {
            let turn = r.within(-4.0, 4.0);
            k.block("fold", c, add(p, [0.0, f64::from(j) * 0.04, 0.0]), [0.15, 0.036, 0.2], turned(turn, 0.0));
            j += 1;
        }
    } else {
        for j in 0..if rich { 4 } else { 2 } {
            k.lathe("plate", m, add(p, [0.0, f64::from(j) * 0.014, 0.0]), &[[0.0, 0.0], [0.06, 0.0], [0.092, 0.018], [0.078, 0.018], [0.0, 0.008]], sides(11));
        }
    }
}

/// Shelves and crockery behind the cupboard's doors; a poor house has little.
fn load(k: &mut Kit, d: &Val, r: &mut Draw, long: f64, h: f64, mid: f64) {
    let wealth = d.n("wealth");
    let (rich, poor) = (wealth > 60.0, wealth < 34.0);
    let m = wd_seed(k, "#8a6a48", 9.0);
    let lining = wd_seed(k, "#6a4e38", 4.0);
    let (lo, up) = (0.135, mid + 0.025);
    bx(k, "lining", lining, [0.0, 0.135, -DEEP / 2.0 + 0.02], [long - 0.08, h - 0.25, 0.01]);
    bx(k, "shelf", m, [0.0, mid - 0.022, -0.02], [long - 0.07, 0.03, DEEP - 0.08]);
    let shelves = [[lo, mid - 0.022], [up, up + (h - 0.115 - up) * 0.5], [up + (h - 0.115 - up) * 0.5 + 0.025, h - 0.115]];
    bx(k, "shelf", m, [0.0, shelves[1][1], -0.02], [long - 0.07, 0.025, DEEP - 0.08]);
    // cheap pots of its own: a shelf full of goods would be too many triangles
    let clay = ["#9a6a46", "#5f6a5a", "#b39a74", "#53677a"].map(|c| {
        let c = if rich { blendc(c, "#b8bcc0", 0.25) } else { c.to_string() };
        bare(k, &c, Stuff::Stone)
    });
    for [y0, y1] in shelves {
        let room = y1 - y0;
        let mut x = -long / 2.0 + 0.18;
        while x < long / 2.0 - 0.13 {
            if !(poor && r.is(0.55)) {
                let p = [x, y0, r.within(-0.02, 0.08)];
                ware(k, r, p, room, rich, &clay);
            }
            x += r.within(0.2, 0.28);
        }
    }
}

/// Adds the cupboard.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "cupboard",
        "Cupboard",
        vec![
            range("long", "Width", 1.0, 0.7, 1.6, 0.05),
            range("tall", "Height", 1.75, 1.1, 2.1, 0.05),
            range("wealth", "Wealth", 50.0, 0.0, 100.0, 1.0),
            range("open", "Open", 0.0, 0.0, 1.0, 0.05),
        ],
        Vec::<Choice>::new(),
        cupboard,
    ));
}
