//! The chest, and what lies in it.
use super::parts::{beam, bx, cloth, iron, oak, out, planks, round_rod, shifted, sides, soft, turned, wd, PAINT, bare, rough};
use super::piece;
use crate::shapes::seed_or_one;
use crate::goods::goods;
use crate::kinds::{range, Choice, Kind};
use solid::math::{RAD, V3};
use solid::tex::Wood;
use solid::{Draw, Kit, Stuff, Val};
use std::f64::consts::PI;

/// The depth of a chest.
const DEEP: f64 = 0.48;
/// The dyes of the linen in a chest.
const LINEN: [&str; 6] = ["#8e4c42", "#4c6584", "#a4813f", "#5c7050", "#c9bb98", "#6c4f6e"];

/// What the lid and the hinges of a chest are made from.
struct Lid {
    wood: usize,
    fe: usize,
    long: f64,
    high: f64,
    rise: f64,
    straps: &'static [f64],
}

/// The boards of the lid: domed with end pieces and bands, or flat.
fn lid_of(k: &mut Kit, d: &Val, r: &mut Draw, l: &Lid) {
    let (long, h, rise) = (l.long, l.high, l.rise);
    if d.is("lid", "domed") {
        let rad = DEEP / 2.0 + 0.005;
        let arc = |t: f64| {
            let a = (t - 0.5) * PI;
            [a.sin() * rad, a.cos() * rise]
        };
        let top = |s: f64, t: f64| {
            let [z, y] = arc(t);
            [(s - 0.5) * long, h + 0.005 + y, z]
        };
        k.sheet("lid", l.wood, 1, 10, top, out([0.0, 1.0, 0.0]));
        for s in [-1.0, 1.0] {
            let end: Vec<V3> = (0..11)
                .map(|i| {
                    let [z, y] = arc(if s > 0.0 { 1.0 - f64::from(i) / 10.0 } else { f64::from(i) / 10.0 });
                    [s * long / 2.0, h + 0.005 + y, z]
                })
                .collect();
            k.face("end", l.wood, &end, None);
        }
        let y = h + 0.005;
        k.face("under", l.wood, &[[-long / 2.0, y, -rad], [long / 2.0, y, -rad], [long / 2.0, y, rad], [-long / 2.0, y, rad]], None);
        for &x in l.straps {
            let band = |s: f64, t: f64| {
                let [z, y] = arc(t);
                [x * long + (s - 0.5) * 0.05, h + 0.016 + y, z * 1.045]
            };
            k.sheet("band", l.fe, 1, 10, band, out([0.0, 1.0, 0.0]));
        }
    } else {
        planks(k, "lid", l.wood, [0.0, h + 0.006, 0.0], [long, 0.05, DEEP], 3, r, 0.005);
        for &x in l.straps {
            bx(k, "band", l.fe, [x * long, h + 0.056, 0.0], [0.05, 0.012, DEEP + 0.02]);
        }
    }
}

/// The hollow body: courses of boards on four sides round a floor, behind them a darker lining that shows in the gaps.
fn body(k: &mut Kit, r: &mut Draw, m: usize, long: f64, h: f64) {
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            bx(k, "foot", m, [x * (long / 2.0 - 0.05), 0.0, z * (DEEP / 2.0 - 0.05)], [0.09, 0.07, 0.09]);
        }
    }
    let core = wd(k, "#4a3526", Wood::default());
    bx(k, "bottom", core, [0.0, 0.06, 0.0], [long - 0.07, 0.04, DEEP - 0.07]);
    for i in 0..3 {
        let n = f64::from(i);
        let y = 0.06 + n * (h - 0.06) / 3.0;
        let tall = (h - 0.06) / 3.0 - 0.006;
        let w = long - 0.04 + r.within(-0.006, 0.006);
        let s0 = r.next() * 9.0;
        for s in [-1.0, 1.0] {
            k.block("body", m, [0.0, y, s * (DEEP / 2.0 - 0.035)], [w, tall, 0.03], shifted(s0));
            k.block("body", m, [s * (w / 2.0 - 0.015), y, 0.0], [0.03, tall, DEEP - 0.1], shifted(s0 + s));
        }
    }
    for s in [-1.0, 1.0] {
        bx(k, "core", core, [0.0, 0.07, s * (DEEP / 2.0 - 0.058)], [long - 0.07, h - 0.09, 0.016]);
        bx(k, "core", core, [s * (long / 2.0 - 0.058), 0.07, 0.0], [0.016, h - 0.09, DEEP - 0.132]);
    }
}

/// The straps down the front, the lock and the handles.
fn ironwork(k: &mut Kit, l: &Lid, wealth: f64) {
    let (long, h, fe) = (l.long, l.high, l.fe);
    for &x in l.straps {
        bx(k, "strap", fe, [x * long, 0.07, DEEP / 2.0 - 0.014], [0.05, h - 0.07, 0.012]);
        for y in [0.14, h - 0.14] {
            bx(k, "nail", fe, [x * long, y, DEEP / 2.0 - 0.005], [0.02, 0.02, 0.012]);
        }
    }
    let lock = bare(k, if wealth > 65.0 { "#b8964c" } else { "#5b5c62" }, Stuff::Metal);
    bx(k, "lock", lock, [0.0, h - 0.1, DEEP / 2.0 + 0.004], [0.1, 0.11, 0.018]);
    for s in [-1.0, 1.0] {
        let pts = [[s * (long / 2.0 - 0.02), 0.3, -0.07], [s * (long / 2.0 + 0.035), 0.26, -0.05], [s * (long / 2.0 + 0.035), 0.26, 0.05], [s * (long / 2.0 - 0.02), 0.3, 0.07]];
        k.tube("handle", fe, &pts, &[0.012], round_rod(5));
    }
}

/// A chest with a lid that opens about its back edge.
fn chest(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = if r.is(0.3) {
        let c = *r.of(&PAINT);
        let seed = r.next() * 9.0;
        wd(k, c, Wood { grain: 0.8, seed, ..Wood::default() })
    } else {
        oak(k, r)
    };
    let fe = if r.is(0.6) { iron(k) } else { bare(k, "#3c3a3a", Stuff::Metal) };
    let long = d.n("long");
    let h = r.within(0.37, 0.48);
    let rise = r.within(0.1, 0.21);
    let straps: &'static [f64] = r.of(&[&[-0.32, 0.32][..], &[-0.36, 0.0, 0.36][..], &[-0.24, 0.24][..]]);
    body(k, r, m, long, h);
    let open = d.n("open");
    if open > 0.0 {
        let seed = d.n("seed");
        load(k, d, &mut Draw::new(seed_or_one(seed) * 13.0 + 5.0), long);
    }
    // the lid and all that is fixed to it turn about the back edge of the body
    // (chests stand at walls, so the hinge arms bring the lid forward as it rises: it never goes more than 2 cm behind the back)
    let (hy, hz, th) = (h + 0.006, -DEEP / 2.0, open * 80.0);
    let (c, sn) = ((th * RAD).cos(), (th * RAD).sin());
    let back = if d.is("lid", "domed") {
        ((DEEP / 2.0 + 0.015) * c).hypot((rise + 0.012) * sn) - (DEEP / 2.0 + 0.015) * c - 0.015
    } else {
        0.062 * sn - 0.015
    };
    let slide = back.max(0.0);
    let l = Lid { wood: m, fe, long, high: h, rise, straps };
    k.at([0.0, hy, hz + slide], [-th, 0.0, 0.0], |k| {
        k.at([0.0, -hy, -hz], 0.0, |k| lid_of(k, d, r, &l));
    });
    // hinge knuckles at the back
    for &x in straps {
        k.tube("hinge", fe, &[[x * long - 0.035, hy, hz], [x * long + 0.035, hy, hz]], &[0.011], round_rod(6));
        if slide > 0.005 {
            beam(k, "hinge", fe, [x * long, hy, hz], [x * long, hy, hz + slide], 0.04, 0.012);
            k.tube("hinge", fe, &[[x * long - 0.028, hy, hz + slide], [x * long + 0.028, hy, hz + slide]], &[0.01], round_rod(6));
        }
    }
    ironwork(k, &l, d.n("wealth"));
}

/// Rags and a bowl: what a poor house keeps in its chest.
fn rags(k: &mut Kit, r: &mut Draw, w: f64, dp: f64, y: f64) {
    let c = cloth(k, "#8d7b5e");
    let seed = r.next() * 9.0;
    soft(k, "rags", c, [-w * 0.18, y + 0.05, 0.0], [w * 0.28, 0.075, dp * 0.45], seed, 5, 10, 0.35);
    let c = cloth(k, "#6e5c48");
    let turn = r.within(-10.0, 10.0);
    k.block("rags", c, [w * 0.22, y, 0.0], [w * 0.34, 0.05, dp * 0.8], turned(turn, 0.0));
    let bowl = wd(k, "#8a6a44", Wood::default());
    k.lathe("bowl", bowl, [w * 0.25, y + 0.048, 0.0], &[[0.0, 0.0], [0.045, 0.0], [0.075, 0.045], [0.065, 0.045], [0.0, 0.015]], sides(9));
}

/// What lies in a chest: the richer the house, the more and the finer.
fn load(k: &mut Kit, d: &Val, r: &mut Draw, long: f64) {
    let wealth = d.n("wealth");
    let (rich, poor) = (wealth > 65.0, wealth < 34.0);
    let (y, w, dp) = (0.1, long - 0.14, DEEP - 0.15);
    if poor {
        rags(k, r, w, dp, y);
        return;
    }
    let stack = |k: &mut Kit, r: &mut Draw, x: f64, n: usize, colour: Option<&str>| {
        let mut h = y;
        for _ in 0..n {
            let t = r.within(0.04, 0.065);
            let c = match colour {
                Some(c) => c,
                None => *r.of(&LINEN),
            };
            let c = cloth(k, c);
            let p = [x + r.within(-0.015, 0.015), h, r.within(-0.015, 0.015)];
            let size = [w * 0.3 + r.within(-0.02, 0.02), t - 0.004, dp - 0.03];
            let turn = r.within(-4.0, 4.0);
            k.block("linen", c, p, size, turned(turn, 0.0));
            h += t - 0.004;
        }
        h
    };
    let top = stack(k, r, -w * 0.3, if rich { 5 } else { 3 }, if rich { None } else { Some("#c9bb98") });
    stack(k, r, 0.02, if rich { 4 } else { 2 }, None);
    if rich {
        coffer(k, r, w, dp, y);
        let mut o = Val::map();
        o.set("tall", 0.2).set("glaze", "blue");
        let turn = r.within(-60.0, 60.0);
        goods(k, "jug", [-w * 0.3, top, 0.0], turn, Some(r), &o);
    } else {
        let mut o = Val::map();
        o.set("size", 0.85);
        let turn = r.within(-15.0, 15.0);
        goods(k, "book", [w * 0.3, y, 0.0], turn, Some(r), &o);
        let mut o = Val::map();
        o.set("tall", 0.22).set("sort", "clay");
        let turn = r.next() * 360.0;
        goods(k, "bottle", [w * 0.34, y + 0.06, 0.02], turn, Some(r), &o);
        let purse = cloth(k, "#7a5a3a");
        soft(k, "purse", purse, [w * 0.2, y + 0.1, 0.05], [0.055, 0.045, 0.05], 3.0, 4, 8, 0.3);
    }
}

/// A coffer of coins.
fn coffer(k: &mut Kit, r: &mut Draw, w: f64, dp: f64, y: f64) {
    let gold = rough(k, "#d8b252", Stuff::Metal, 0.012, 0.4, 0.0);
    let silver = bare(k, "#b9bcc0", Stuff::Metal);
    let box_wood = wd(k, "#5a3424", Wood::default());
    bx(k, "coffer", box_wood, [w * 0.32, y, 0.0], [w * 0.3, 0.1, dp * 0.85]);
    for i in 0..40 {
        let x = w * 0.32 + r.within(-0.4, 0.4) * w * 0.27;
        let z = r.within(-0.38, 0.38) * dp;
        let up = y + 0.098 + r.next() * 0.035 * (1.0 - z.abs() / dp);
        k.lathe("coin", if i % 4 != 0 { gold } else { silver }, [x, up, z], &[[0.0, 0.0], [0.019, 0.0], [0.019, 0.006], [0.0, 0.007]], sides(7));
    }
}

/// Adds the chest.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "chest",
        "Chest",
        vec![range("long", "Length", 1.0, 0.6, 1.5, 0.05), range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0), range("open", "Open", 0.0, 0.0, 1.0, 0.05)],
        vec![Choice::new("lid", "Lid", &["domed", "flat"])],
        chest,
    ));
}
