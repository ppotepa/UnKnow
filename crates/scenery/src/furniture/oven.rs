//! The bread oven under its dome, and the counter.
use super::fire::fire_part;
use super::parts::{bare, bx, candle_at, goods_on, oak, planks, rough, shifted, sides, stick, wd_seed};
use super::G;
use crate::kinds::{range, Choice, Kind};
use solid::math::{noise, round, V3, RAD};
use solid::tex::{self, Plaster, Stone};
use solid::{BallOpt, Draw, Kit, SheetOpt, Stuff, Val};
use std::f64::consts::PI;

/// The depth of a bread oven.
const DEEP: f64 = 0.95;

/// The mouth: an arch of bricks standing out of the dome, glowing within.
fn mouth(k: &mut Kit, r: &mut Draw, soot: usize, brick: usize) {
    let z = DEEP * 0.43 - 0.02;
    let rad = 0.23;
    let within = |s: f64, t: f64| {
        let a = (t - 0.5) * PI;
        [a.sin() * rad * s, 0.74 + a.cos() * rad * 1.05 * s, z - 0.03]
    };
    k.sheet("mouth", soot, 1, 10, within, SheetOpt::default());
    for i in 0..9 {
        let a = (f64::from(i) / 8.0 - 0.5) * PI * 1.04;
        let p = [a.sin() * (rad + 0.045), 0.775 + a.cos() * (rad + 0.045) * 1.05 - 0.045, z - 0.06];
        k.at(p, [0.0, 0.0, -a / RAD], |k| {
            let size = [0.092, 0.105, 0.17 + r.within(-0.01, 0.01)];
            bx(k, "voussoir", brick, [0.0; 3], size);
        });
    }
    for s in [-1.0, 1.0] {
        bx(k, "jamb", brick, [s * (rad + 0.045), 0.73, z - 0.06], [0.1, 0.07, 0.17]);
    }
}

/// A bread oven.
fn oven(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (w, h) = (d.n("wide"), d.n("high"));
    let stone = k.mat("#877e72", Stuff::Stone, tex::stone(Stone { long: 0.3, high: 0.17, uneven: 0.18, gap: 0.022, ..Stone::default() }));
    let dome = if d.is("clay", "clay") {
        let c = *r.of(&["#ad7c58", "#b0906c", "#9c7254"]);
        k.mat(c, Stuff::Plaster, tex::plaster(Plaster { stains: 2.0, ..Plaster::default() }))
    } else {
        k.mat("#96563d", Stuff::Stone, tex::stone(Stone { long: 0.2, high: 0.085, gap: 0.012, uneven: 0.14, ..Stone::default() }))
    };
    let brick = rough(k, "#8a4e38", Stuff::Stone, 0.06, 0.2, 0.0);
    let soot = bare(k, "#32241e", Stuff::Stone);
    let m = oak(k, r);
    bx(k, "base", stone, [0.0; 3], [w, 0.66, DEEP]);
    bx(k, "cave", soot, [0.0, 0.08, DEEP / 2.0 - 0.025], [w * 0.3, 0.34, 0.065]);
    let bark = rough(k, "#5d432f", Stuff::Bark, 0.06, 0.2, 0.0);
    for i in 0..5 {
        let x = f64::from(i % 3 - 1) * 0.11 + if i > 2 { 0.055 } else { 0.0 };
        let y = 0.135 + if i > 2 { 0.085 } else { 0.0 };
        let end = [x + r.within(-0.02, 0.02), y, DEEP / 2.0 + r.within(0.04, 0.09)];
        stick(k, "log", bark, [x, y, DEEP / 2.0 - 0.16], end, 0.048, 0.046, 7);
    }
    bx(k, "slab", m, [0.0, 0.66, 0.02], [w + 0.08, 0.07, DEEP + 0.08]);
    let bump = |v: V3| 1.0 + 0.04 * (noise(v[0] * 3.0, v[2] * 3.0 + v[1] * 2.0) - 0.5);
    k.ball("dome", dome, [0.0, 0.73, -0.06], [w * 0.46, 0.66, DEEP * 0.43], BallOpt { rows: 8, sides: 20, to: 0.5, bump: Some(&bump), ..BallOpt::default() });
    mouth(k, r, soot, brick);
    if d.is("meets", "chimney of the house") {
        bx(k, "flue", dome, [0.0, 1.24, -0.2], [0.36, 0.294, 0.32]);
    } else {
        bx(k, "flue", dome, [0.0, 1.3, -0.2], [0.36, h - 1.304, 0.32]);
        bx(k, "collar", m, [0.0, 1.62, -0.2], [0.4, 0.07, 0.36]);
    }
    let x = if r.is(0.5) { 1.0 } else { -1.0 } * (w / 2.0 + 0.07);
    stick(k, "peel", m, [x, 0.02, 0.3], [x * 0.93, 1.6, -0.12], 0.02, 0.02, 7);
    k.at([x, 0.0, 0.3], [-14.0, 0.0, 0.0], |k| bx(k, "blade", m, [0.0; 3], [0.02, 0.32, 0.24]));
    for i in 0..3 {
        let side = match i {
            1 => 0.0,
            0 => -1.0,
            _ => 1.0,
        };
        let p = [(f64::from(i) - 1.0) * 0.27 + (w * 0.3) * side * 0.3, 0.73, DEEP / 2.0 - 0.05];
        let turn = r.within(-30.0, 30.0);
        goods_on(k, "loaf", p, turn, r);
    }
}

/// A counter with its wares.
fn counter(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd_seed(k, "#54392a", 5.0);
    let long = d.n("long");
    let (h, deep) = (1.02, 0.56);
    for x in [-long / 2.0 + 0.05, 0.0, long / 2.0 - 0.05] {
        for z in [-deep / 2.0 + 0.08, deep / 2.0 - 0.09] {
            bx(k, "post", dk, [x, 0.0, z], [0.09, h - 0.06, 0.09]);
        }
    }
    let n = round(long / 0.19);
    let w = (long - 0.08) / n;
    for i in 0..n as usize {
        let size = [w - 0.008, h - 0.17 + r.within(-0.006, 0.006), 0.03];
        let shift = r.next() * 9.0;
        k.block("plank", m, [-long / 2.0 + 0.04 + w * (i as f64 + 0.5), 0.09, deep / 2.0 - 0.075], size, shifted(shift));
    }
    for y in [0.07, h - 0.15] {
        bx(k, "rail", dk, [0.0, y, deep / 2.0 - 0.04], [long + 0.01, 0.09, 0.04]);
    }
    for s in [-1.0, 1.0] {
        bx(k, "side", m, [s * (long / 2.0 - 0.04), 0.09, -0.005], [0.035, h - 0.17, deep - 0.16]);
    }
    planks(k, "shelf", dk, [0.0, 0.45, -0.04], [long - 0.14, 0.03, deep - 0.18], 2, r, 0.02);
    planks(k, "top", m, [0.0, h - 0.065, 0.02], [long + 0.14, 0.065, deep + 0.1], 3, r, 0.02);
    let clay = bare(k, "#9a6a46", Stuff::Stone);
    let mut x = -long / 2.0 + 0.22;
    while x < long / 2.0 - 0.18 {
        let t = r.within(0.12, 0.22);
        k.lathe("crock", clay, [x, 0.484, -0.08], &[[0.0, 0.0], [0.06, 0.0], [0.085, t * 0.45], [0.05, t * 0.9], [0.062, t], [0.0, t]], sides(9));
        x += r.within(0.24, 0.42);
    }
    let list: &[&str] = match d.s("wares") {
        "tavern" => &["jug", "mug", "mug", "mug", "bottle", "loaf"],
        "food" => &["loaf", "cheese", "loaf", "loaf", "cheese", "jug"],
        "cloth" => &["cloth", "cloth", "cloth", "book", "cloth"],
        _ => &["bottle", "cheese", "cloth", "jug", "book", "mug", "bottle"],
    };
    if d.is("light", "candle") {
        candle_at(k, long / 2.0 - 0.2, h, -0.12, r);
    }
    let m2 = round(long / 0.45);
    for i in 0..m2 as usize {
        let name = list[(i + (r.next() * list.len() as f64) as usize) % list.len()];
        let p = [-long / 2.0 + 0.22 + (long - 0.44) * i as f64 / (m2 - 1.0).max(1.0), h, r.within(-0.1, 0.14)];
        let turn = r.within(-50.0, 50.0);
        goods_on(k, name, p, turn, r);
    }
}

/// The fire that lives in a bread oven.
fn parts(t: &Val) -> Vec<Val> {
    let mut more = Val::map();
    more.set("of", "oven");
    vec![fire_part(t, [0.0, 0.75, 0.95 * 0.43 - 0.03], &more)]
}

/// Adds the bread oven and the counter.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "oven",
        label: "Bread oven",
        group: G,
        range: vec![range("wide", "Width", 1.4, 1.1, 1.8, 0.05), range("high", "Up to the ceiling", 2.6, 2.2, 3.2, 0.05)],
        choose: vec![
            Choice::new("lit", "Lit", &["yes", "no"]),
            Choice::new("clay", "Make", &["clay", "brick"]),
            Choice::new("meets", "Above", &["own flue", "chimney of the house"]),
        ],
        make: oven,
        parts: Some(parts),
    });
    all.push(super::piece(
        "counter",
        "Counter",
        vec![range("long", "Length", 1.8, 1.0, 3.0, 0.1)],
        vec![Choice::new("wares", "Wares", &["tavern", "food", "cloth", "goods"]), Choice::new("light", "Candle", &["none", "candle"])],
        counter,
    ));
}
