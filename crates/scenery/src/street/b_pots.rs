//! Flower pots, the ladder and the cart wheel.
use crate::goods::{on_round, POTTERY};
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::{disc, hoop, kept, log, staves, wheel, wood};
use crate::street::thing;
use solid::math::{add, cross, mul, noise, round, unit, RAD, TAU, V3};
use solid::mesh;
use solid::tex::{self, Rough};
use solid::{BallOpt, BeamOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt, Val};

/// A leaf of two halves at `p`, growing `dir`.
fn blade(k: &mut Kit, leaf: usize, p: V3, dir: V3, l: f64, w: f64) {
    let u = unit(dir);
    let s = unit(cross(u, [0.0, 1.0, 0.0]));
    let m = add(p, mul(u, l * 0.55));
    let e = add(p, mul(u, l));
    let tip = add(e, [0.0, -l * 0.18, 0.0]);
    k.face("leaf", leaf, &[p, add(m, mul(s, w)), tip], None);
    k.face("leaf", leaf, &[p, tip, add(m, mul(s, -w))], None);
}

/// What grows in a pot of the radius `big` whose soil is at `y`: leaves, and flowers unless it is a herb.
fn plant(k: &mut Kit, r: &mut Draw, big: f64, y: f64, kind: &str, bloom: &str) {
    let green = *r.of(&["#5f7a42", "#70854a", "#4f6b45"]);
    let skin = mesh::tex(|u, v, q| q.l += (noise(u * 40.0, v * 40.0) - 0.5) * 0.3);
    let leaf = kept(k, green, Stuff::Leaf, skin, "pl");
    let stem = kept(k, "#66753f", Stuff::Leaf, None, "stem");
    for _ in 0..16 {
        let a = r.next() * TAU;
        let q = r.next() * big * 0.8;
        let p = [a.sin() * q, y + r.within(0.0, big * 0.5), a.cos() * q];
        let dir = [a.sin(), r.within(0.1, 1.3), a.cos()];
        let l = big * r.within(0.6, 1.15);
        let w = big * r.within(0.18, 0.3);
        blade(k, leaf, p, dir, l, w);
    }
    let col = kept(k, bloom, Stuff::Leaf, None, "bloom");
    let eye = kept(k, "#c99a38", Stuff::Leaf, None, "eyeb");
    let n = match kind {
        "herb" => 0,
        "tall" => 5,
        _ => 8,
    };
    for _ in 0..n {
        let a = r.next() * TAU;
        let q = r.next() * big * 1.05;
        let h = y + big * if kind == "tall" { r.within(1.4, 2.7) } else { r.within(0.65, 1.35) };
        let p = [a.sin() * q, h, a.cos() * q];
        k.tube("stem", stem, &[[p[0] * 0.4, y, p[2] * 0.4], p], &[0.004], TubeOpt { sides: 3, cap: false });
        let s = big * r.within(0.13, 0.2);
        let a0 = r.next() * TAU;
        let petals: Vec<V3> = (0..10)
            .map(|j| {
                let g = a0 + f64::from(j) / 10.0 * TAU;
                let odd = j & 1 == 1;
                let q2 = if odd { s * 0.55 } else { s };
                [p[0] + g.sin() * q2, p[1] + if odd { 0.004 } else { 0.012 }, p[2] + g.cos() * q2]
            })
            .collect();
        k.face("petals", col, &petals, None);
        k.ball(
            "eye",
            eye,
            add(p, [0.0, 0.014, 0.0]),
            [s * 0.28; 3],
            BallOpt {
                rows: 3,
                sides: 5,
                ..BallOpt::default()
            },
        );
    }
}

/// The colours of the flowers by name.
const BLOOMS: [(&str, &str); 4] = [("red", "#a8443c"), ("yellow", "#cda642"), ("blue", "#6272a4"), ("white", "#d9d3c2")];

/// One pot of the radius `big` and `high` tall with its flowers.
fn one_pot(k: &mut Kit, r: &mut Draw, d: &Val, big: f64, high: f64) {
    let season = d.s("season");
    if d.is("pot", "wood") {
        let col = *r.of(&["#7a5a3c", "#8a6a48"]);
        let w = staves(k, col, big * 0.5, 3.0);
        let profile = [[0.0, 0.0], [big * 0.86, 0.0], [big, high], [big * 0.88, high], [big * 0.86, high * 0.85]];
        k.lathe("tub", w, [0.0; 3], &profile, LatheOpt { sides: 12, ..LatheOpt::default() });
        for t in [0.18, 0.72] {
            hoop(k, high * t, big * (0.86 + 0.14 * t) + 0.002, 0.018, 12);
        }
    } else {
        let col = if d.is("pot", "clay") { *r.of(&["#a9633f", "#b5724a", "#955538"]) } else { r.of(&POTTERY).1 };
        let m = kept(k, col, Stuff::Leather, tex::rough(Rough { size: 0.03, much: 0.2, seed: 0.0 }), "fp");
        let profile = [
            [0.0, 0.0],
            [big * 0.68, 0.0],
            [big * 0.92, high * 0.82],
            [big * 1.06, high * 0.84],
            [big * 1.08, high],
            [big * 0.9, high],
            [big * 0.87, high * 0.85],
        ];
        k.lathe("pot", m, [0.0; 3], &profile, LatheOpt { sides: 14, ..LatheOpt::default() });
    }
    if season == "winter" {
        let soil = kept(k, "#4a3626", Stuff::Earth, None, "soilw");
        disc(k, "soil", soil, high * 0.88, big * 0.88, 12, 0.0, 0.0);
        on_round(k, r, season, [0.0, high * 0.9, 0.0], big * 0.86);
        return;
    }
    let soil = kept(k, "#4a3626", Stuff::Earth, tex::rough(Rough { size: 0.015, much: 0.6, seed: 0.0 }), "soil");
    disc(k, "soil", soil, high * 0.88, big * 0.88, 12, 0.0, 0.0);
    let kind = *r.of(&["bush", "bush", "tall", "herb"]);
    let flower = d.s("flower");
    let bloom = if flower == "mixed" {
        r.of(&BLOOMS).1
    } else {
        BLOOMS.iter().find(|b| b.0 == flower).map_or("", |b| b.1)
    };
    plant(k, r, big, high * 0.88, kind, bloom);
}

/// A row of flower pots.
fn pots(k: &mut Kit, d: &Val, r: &mut Draw) {
    let n = round(d.n("count"));
    let size = d.n("size");
    let mut x = 0.0;
    let mut row = Vec::new();
    for _ in 0..n as usize {
        let big = 0.12 * size * r.within(0.75, 1.2);
        row.push((big, x + big));
        x += big * 2.0 + 0.09 * size;
    }
    for (i, (big, cx)) in row.into_iter().enumerate() {
        let high = big * r.within(1.4, 2.1);
        let z = if i & 1 == 1 { -1.0 } else { 1.0 } * big * 0.55;
        let turn = r.next() * 360.0;
        k.at([cx - x / 2.0, 0.0, z], turn, |k| one_pot(k, r, d, big, high));
    }
}

/// The two stiles and the rungs of a ladder standing at the origin.
fn rungs(k: &mut Kit, r: &mut Draw, long: f64, wide: f64, age: f64, w: usize, dk: usize) {
    for s in [-1.0, 1.0] {
        let o = BeamOpt {
            up: [0.0, 0.0, 1.0],
            ..BeamOpt::default()
        };
        k.beam("stile", w, [s * wide * 0.55, 0.0, 0.0], [s * wide * 0.45, long, 0.0], 0.045, 0.075, o);
    }
    let n = ((long - 0.25) / r.within(0.25, 0.31)).floor();
    for i in 0..n as usize {
        let y = 0.22 + i as f64 * (long - 0.4) / (n - 1.0).max(1.0);
        let hw = wide * (0.55 - 0.1 * y / long);
        if r.is(age * 0.08) {
            let end = -hw + r.within(0.07, 0.15);
            k.tube("stub", dk, &[[-hw, y, 0.0], [end, y - 0.03, 0.0]], &[0.02], TubeOpt { sides: 6, ..TubeOpt::default() });
            continue;
        }
        let y0 = y + r.within(-0.012, 0.012);
        let y1 = y + r.within(-0.012, 0.012);
        let thick = r.within(0.018, 0.024);
        k.tube("rung", dk, &[[-hw - 0.035, y0, 0.0], [hw + 0.035, y1, 0.0]], &[thick], TubeOpt { sides: 6, ..TubeOpt::default() });
    }
}

/// A ladder lying or leaning on a rack.
fn ladder(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long");
    let wide = d.n("wide") * r.within(0.92, 1.08);
    let age = d.n("age") / 100.0;
    let tone = *r.of(&["pine", "weathered", "oak"]);
    let w = wood(k, tone, age);
    let dk = wood(k, "oak", age);
    if d.is("rest", "lying") {
        k.at([0.0, 0.0395, long / 2.0], [-90.0, 0.0, 0.0], |k| rungs(k, r, long, wide, age, w, dk));
        return;
    }
    let lean = r.within(18.0, 24.0);
    let h = f64::min(1.5, long * 0.72);
    let zf = long * (lean * RAD).sin() / 2.0;
    let z = zf - h * (lean * RAD).tan() - 0.082;
    k.at([0.0, 0.015, zf], [-lean, 0.0, 0.0], |k| rungs(k, r, long, wide, age, w, dk));
    for s in [-1.0, 1.0] {
        let o = BeamOpt {
            up: [0.0, 0.0, 1.0],
            ..BeamOpt::default()
        };
        let x = s * (wide / 2.0 + 0.2);
        k.beam("post", dk, [x, 0.0, z], [x, h + 0.06, z], 0.085, 0.085, o);
    }
    k.beam("rail", dk, [-wide / 2.0 - 0.32, h, z], [wide / 2.0 + 0.32, h, z], 0.08, 0.08, BeamOpt::default());
}

/// A cart wheel lying on the ground or leaning on a stake, with grass round it.
fn cart_wheel(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("size") * r.within(0.93, 1.05);
    let tone = *r.of(&["oak", "dark", "weathered", "pine"]);
    let spokes = round(d.n("spokes")) as usize;
    if d.is("rest", "lying") {
        k.at([0.0, 0.105, 0.0], [90.0, 0.0, 0.0], |k| wheel(k, big, spokes, tone));
        let turn = r.next() * 180.0;
        k.at([big * 0.5, 0.0, big * 1.05], turn, |k| log(k, [-0.2, 0.04, 0.0], [0.2, 0.04, 0.0], 0.04, 6, "#6e5338"));
    } else {
        let lean = d.n("lean");
        let a = lean * RAD;
        let cy = (big + 0.014) * a.cos() + 0.032 * a.sin();
        let zc = big * a.sin() / 2.0;
        k.at([0.0, cy, zc], [-lean, 0.0, 0.0], |k| {
            let turn = r.next() * 360.0;
            k.at([0.0; 3], [0.0, 0.0, turn], |k| wheel(k, big, spokes, tone));
        });
        // the stake stands where the back of the rim comes to it
        let h = cy + big * 0.45 * a.cos();
        let z = zc - (h - cy) * a.tan() - 0.032 / a.cos() - 0.05;
        let mat = wood(k, "dark", 0.6);
        let o = BeamOpt {
            up: [0.0, 0.0, 1.0],
            ..BeamOpt::default()
        };
        k.beam("stake", mat, [0.04, 0.0, z], [0.04, h + 0.08, z], 0.075, 0.075, o);
    }
    for _ in 0..22 {
        let x = r.within(-big, big);
        let z = r.within(-0.2, 0.3);
        let mat = kept(k, "#6f7f45", Stuff::Grass, None, "tuft");
        let tx = x + r.within(-0.05, 0.05);
        let ty = r.within(0.05, 0.14);
        let tz = z + r.within(-0.05, 0.05);
        k.tube("tuft", mat, &[[x, 0.0, z], [tx, ty, tz]], &[0.011, 0.001], TubeOpt { sides: 3, cap: false });
    }
}

/// The flower pots.
pub(super) fn pots_kind() -> Kind {
    let c = Choice::new;
    thing(
        "pots",
        "Flower pots",
        vec![range("count", "Pots", 3.0, 1.0, 6.0, 1.0), range("size", "Size", 1.0, 0.6, 1.6, 0.05)],
        vec![c("flower", "Flowers", &["mixed", "red", "yellow", "blue", "white"]), c("pot", "Pots of", &["clay", "painted", "wood"])],
        pots,
        true,
    )
}

/// The ladder.
pub(super) fn ladder_kind() -> Kind {
    let c = Choice::new;
    thing(
        "ladder",
        "Ladder",
        vec![
            range("long", "Length", 2.6, 1.4, 4.0, 0.1),
            range("wide", "Width", 0.46, 0.34, 0.65, 0.01),
            range("age", "Age", 40.0, 0.0, 100.0, 1.0),
        ],
        vec![c("rest", "Rests", &["on a rack", "lying"])],
        ladder,
        false,
    )
}

/// The cart wheel.
pub(super) fn wheel_kind() -> Kind {
    let c = Choice::new;
    thing(
        "wheel",
        "Cart wheel",
        vec![
            range("size", "Size", 0.55, 0.35, 0.8, 0.01),
            range("spokes", "Spokes", 10.0, 6.0, 14.0, 1.0),
            range("lean", "Lean", 16.0, 5.0, 35.0, 1.0),
        ],
        vec![c("rest", "Rests", &["on a stake", "lying"])],
        cart_wheel,
        false,
    )
}
