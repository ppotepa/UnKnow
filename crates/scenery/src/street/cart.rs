//! Cart and lantern post.
use super::hay::{hay_mat, straws};
use super::parts::{hoop, iron, kept, pick, staves, stone, straw, wheel, wood, wood_colour};
use super::thing;
use super::vessels::{sack_at, Sack};
use crate::goods::{blendc, litter, on_round, on_top, snow_m};
use crate::kinds::{range, Choice, Kind};
use solid::math::{add, clamp, mul, noise, sign, step, sub, unit, RAD, TAU, V3};
use solid::mesh::{self, Lamp, When};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, LatheOpt, More, SheetOpt, Stuff, TubeOpt, Turn, Val};
use std::f64::consts::PI;

/// A beam whose height goes toward +z.
fn upright() -> BeamOpt {
    BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() }
}

fn cart(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let load = pick(r, d.s("load"), &["hay", "sacks", "barrels", "none"]);
    let long = d.n("long") * r.within(0.95, 1.05);
    let big = d.n("wheels");
    let wd = r.within(0.9, 1.0);
    let age = d.n("age") / 100.0;
    let tone = *r.of(&["oak", "pine", "weathered", "#7d4f3c", "#5f6b58"]);
    let w = wood(k, tone, age);
    let dk = wood(k, "dark", age);
    let tip = long / 2.0 + 1.25;
    let pitch = clamp((big - 0.02) / tip, 0.0, 0.6).asin() / RAD;
    for s in [-1.0, 1.0] {
        let turn = 90.0 + r.within(-2.0, 2.0);
        k.at([s * (wd / 2.0 + 0.13), big + 0.012, 0.0], turn, |k| {
            let roll = r.next() * 36.0;
            k.at([0.0; 3], [0.0, 0.0, roll], |k| wheel(k, big, 10, "dark"));
        });
    }
    k.beam("axle", dk, [-wd / 2.0 - 0.14, big, 0.0], [wd / 2.0 + 0.14, big, 0.0], 0.085, 0.085, BeamOpt::default());
    k.at([0.0, big, 0.0], [pitch, 0.0, 0.0], |k| {
        let y = 0.11;
        let flat = BeamOpt::default;
        for s in [-1.0, 1.0] {
            k.beam("runner", dk, [s * (wd / 2.0 - 0.06), 0.075, -long / 2.0], [s * (wd / 2.0 - 0.06), 0.075, long / 2.0], 0.08, 0.07, flat());
            k.beam("shaft", w, [s * (wd / 2.0 - 0.1), 0.06, long / 2.0 - 0.3], [s * 0.3, 0.0, tip], 0.07, 0.065, flat());
        }
        k.beam("bar", dk, [-0.34, 0.012, tip - 0.1], [0.34, 0.012, tip - 0.1], 0.045, 0.045, flat());
        let n = 6.0;
        for i in 0..6 {
            let z = r.within(-0.012, 0.012);
            let deep = long + r.within(-0.04, 0.02);
            let shift = r.next() * 5.0;
            k.block("floor", w, [(f64::from(i) - (n - 1.0) / 2.0) * wd / n, y, z], [wd / n - 0.01, 0.035, deep], BoxOpt { shift, ..BoxOpt::default() });
        }
        let sides = d.n("sides");
        for s in [-1.0_f64, 1.0] {
            let x = s * (wd / 2.0);
            for i in 0..4 {
                let z = -long / 2.0 + 0.05 + f64::from(i) * (long - 0.1) / 3.0;
                k.beam("stanchion", dk, [x, y - 0.02, z], [x + s * 0.05, y + sides + 0.07, z], 0.045, 0.045, upright());
            }
            for t in [0.45, 0.98] {
                let rx = x + s * (0.012 + 0.046 * t);
                let far = y + sides * t + r.within(-0.012, 0.012) * age;
                k.beam("rail", w, [rx, y + sides * t, -long / 2.0], [rx, far, long / 2.0], 0.028, 0.075, flat());
            }
            k.block("end", w, [0.0, y + 0.035, s * (long / 2.0 - 0.015)], [wd - 0.03, sides * if s > 0.0 { 0.65 } else { 0.4 }, 0.03], BoxOpt::default());
        }
        let fy = y + 0.035;
        for s in [-1.0, 1.0] {
            on_top(k, r, season, [s * (wd / 2.0 + 0.058), y + sides + 0.035, 0.0], 0.06, long - 0.1, Some(0.045));
        }
        if season != "summer" && load == "none" {
            on_top(k, r, season, [0.0, fy, 0.0], wd - 0.1, long - 0.1, None);
        }
        match load {
            "hay" => hay_load(k, r, season, Bed { wd, long, fy, sides }),
            "sacks" => {
                for i in 0..6 {
                    let up = i > 3;
                    let x = if up {
                        0.0
                    } else if i % 2 != 0 {
                        0.22
                    } else {
                        -0.22
                    };
                    let z = if up {
                        (f64::from(i) - 4.5) * 0.5
                    } else if i < 2 {
                        -long * 0.2
                    } else {
                        long * 0.18
                    };
                    let px = x + r.within(-0.03, 0.03);
                    let turn = r.within(-90.0, 90.0);
                    k.at([px, fy + if up { 0.33 } else { 0.0 }, z], turn, |k| {
                        let tall = if up { 0.42 } else { 0.55 };
                        let col = *r.of(&["#b19870", "#a58a60", "#bca57e"]);
                        sack_at(k, r, tall, 0.19, Sack { fill: 0.85, open: false, what: "#c7a557", col });
                        if up || i < 2 {
                            on_round(k, r, season, [0.0, tall * 0.9, 0.0], 0.09);
                        }
                    });
                }
            }
            "barrels" => {
                for (x, z) in [(-0.22, -long * 0.24), (0.22, -long * 0.18), (-0.02, long * 0.2)] {
                    let turn = r.next() * 360.0;
                    k.at([x, fy, z], turn, |k| {
                        let col = *r.of(&["#8a6340", "#74543a"]);
                        let mat = staves(k, col, 0.072, 1.0);
                        let profile = [[0.0, 0.0], [0.17, 0.0], [0.2, 0.16], [0.215, 0.3], [0.2, 0.44], [0.17, 0.6], [0.15, 0.6], [0.15, 0.56], [0.0, 0.56]];
                        k.lathe("barrel", mat, [0.0; 3], &profile, LatheOpt { sides: 14, ..LatheOpt::default() });
                        hoop(k, 0.08, 0.19, 0.03, 14);
                        hoop(k, 0.46, 0.19, 0.03, 14);
                        on_round(k, r, season, [0.0, 0.56, 0.0], 0.15);
                    });
                }
            }
            _ => {
                for _ in 0..18 {
                    let mat = straw(k);
                    let x0 = r.within(-0.4, 0.4);
                    let z0 = r.within(-long / 2.0 + 0.1, long / 2.0 - 0.1);
                    let x1 = r.within(-0.4, 0.4);
                    let z1 = r.within(-long / 2.0 + 0.1, long / 2.0 - 0.1) * 0.9;
                    let a = [x0, fy + 0.006, z0];
                    let b = add(a, mul(unit(sub([x1, fy + 0.008, z1], a)), 0.11));
                    k.tube("chaff", mat, &[a, b], &[0.004], TubeOpt { sides: 3, cap: false });
                }
            }
        }
    });
}

/// The bed of a cart, as its load sees it.
struct Bed {
    wd: f64,
    long: f64,
    fy: f64,
    sides: f64,
}

/// A load of hay heaped on the bed, with straws sticking out of it.
fn hay_load(k: &mut Kit, r: &mut Draw, season: &str, bed: Bed) {
    let Bed { wd, long, fy, sides } = bed;
    let hx = wd / 2.0 + 0.01;
    let hz = long / 2.0 - 0.04;
    let top = (sides + 0.36) * r.within(0.82, 1.2);
    let h0 = r.next() * 9.0;
    let off = r.within(-0.2, 0.2);
    let heap = |s: f64, t: f64| -> V3 {
        let a = t * TAU;
        let c = ((1.0 - s) * PI / 2.0).cos();
        let si = ((1.0 - s) * PI / 2.0).sin();
        let sq = |v: f64| sign(v) * v.abs().powf(0.6);
        let j = 1.0 + (noise(a.sin() * 4.0 + s * 7.0 + h0, a.cos() * 4.0) - 0.5) * 0.42 * if s > 0.02 { 1.0 } else { 0.0 };
        [
            sq(a.sin()) * si.powf(0.5) * hx * j * if s > 0.55 { 1.12 } else { 1.0 },
            fy + c * top * (1.0 + (noise(a.sin() * 2.0 + h0, s * 5.0) - 0.5) * 0.3 * si) * (1.0 + off * a.cos() * si),
            sq(a.cos()) * si.powf(0.5) * hz * j,
        ]
    };
    let mat = hay_mat(k);
    k.sheet("hay", mat, 10, 22, heap, SheetOpt { closed: true, ..SheetOpt::default() });
    if season == "winter" {
        let th = r.within(0.05, 0.08);
        let snow = snow_m(k);
        let lie = |a: f64, b: f64| {
            let p = heap(0.6 + 0.4 * a, b);
            let e = step(0.0, 0.4, a) * (0.7 + 0.6 * noise(b * 17.0, a * 6.0));
            [p[0], p[1] + th * e + 0.012, p[2]]
        };
        k.sheet("snow", snow, 5, 18, lie, SheetOpt { closed: true, out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
    } else if season != "summer" {
        litter(k, r, season, 10.0, |r| {
            let s = r.within(0.6, 0.95);
            heap(s, r.next())
        });
    }
    straws(
        k,
        r,
        480,
        |r| {
            let s = r.within(0.1, 1.0);
            let p = heap(s, r.next());
            (p, unit([p[0], 0.3, p[2] * 0.5]))
        },
        true,
    );
}

fn lantern(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let high = d.n("tall") * r.within(0.96, 1.04);
    let arm = d.n("arm") * r.within(0.9, 1.12);
    let s = d.n("size") * r.within(0.94, 1.06);
    let base = wood_colour(if d.s("post") == "oak" { "oak" } else { "dark" });
    let toward = if r.is(0.5) { "#857c6c" } else { "#4a3624" };
    let col = blendc(base, toward, r.within(0.0, 0.4));
    let w = wood(k, &col, 0.3);
    let ir = iron(k);
    let yaw = r.within(-5.0, 5.0);
    let lx = arm;
    let top = high - 0.12;
    let h = 0.27 * s;
    let half = 0.095 * s;
    let y0 = top - 0.1 - h - 0.05 * s;
    k.at([0.0; 3], yaw, |k| {
        let lean = r.within(-0.012, 0.012);
        k.beam("post", w, [0.0; 3], [lean, high, 0.0], 0.11, 0.11, upright());
        on_top(k, r, season, [0.0, high + 0.048, 0.0], 0.08, 0.08, Some(0.05));
        k.block("cap", w, [0.0, high, 0.0], [0.15, 0.05, 0.15], BoxOpt { taper: [0.4, 0.4], ..BoxOpt::default() });
        if d.s("post") == "stone footed" {
            let mat = stone(k, 0);
            k.block("foot", mat, [0.0; 3], [0.3, 0.24, 0.3], BoxOpt { taper: [0.8, 0.8], turn: Turn::Y(12.0), ..BoxOpt::default() });
        } else {
            for i in 0..5 {
                let a = f64::from(i) * 1.3 + r.next();
                let mat = stone(k, i as usize % 4);
                k.ball("stone", mat, [a.sin() * 0.1, 0.045, a.cos() * 0.1], [0.07, 0.05, 0.06], BallOpt { rows: 4, sides: 7, ..BallOpt::default() });
            }
        }
        let hook = [[0.03, top, 0.0], [lx, top, 0.0], [lx + 0.05, top + 0.015, 0.0], [lx + 0.055, top + 0.05, 0.0], [lx + 0.025, top + 0.062, 0.0]];
        k.tube("arm", ir, &hook, &[0.017], TubeOpt { sides: 6, ..TubeOpt::default() });
        let scroll: Vec<V3> = (0..12)
            .map(|i| {
                let t = f64::from(i) / 11.0;
                [0.05 + (lx * 0.72) * t, top - 0.34 * (1.0 - t) * (1.0 - t) - (t * PI * 2.0).sin() * 0.03, 0.0]
            })
            .collect();
        k.tube("scroll", ir, &scroll, &[0.011], TubeOpt { sides: 5, ..TubeOpt::default() });
        for y in [top, top - 0.34] {
            k.block("collar", ir, [0.0, y - 0.025, 0.0], [0.128, 0.05, 0.128], BoxOpt::default());
        }
        k.tube("hook", ir, &[[lx, top, 0.0], [lx, top - 0.1, 0.0]], &[0.008], TubeOpt { sides: 5, ..TubeOpt::default() });
        let turn = r.within(-20.0, 20.0);
        k.at([lx, y0, 0.0], turn, |k| {
            let sides = if d.s("shape") == "round" { 8 } else { 4 };
            let pt = |i: i32, rr: f64, y: f64| -> V3 {
                let a = (f64::from(i) + 0.5) / f64::from(sides) * TAU;
                [a.sin() * rr, y, a.cos() * rr]
            };
            let r0 = half * if sides == 4 { 1.1 } else { 0.95 };
            let r1 = r0 * 1.22;
            let eight = LatheOpt { sides: 8, ..LatheOpt::default() };
            k.lathe("base", ir, [0.0; 3], &[[0.0, -0.025 * s], [0.02 * s, -0.02 * s], [r0 * 1.15, 0.0], [r0 * 1.15, 0.022 * s], [0.0, 0.022 * s]], eight);
            let lit = d.s("lit") != "no";
            let speck = mesh::tex(|u, v, q| q.l += (noise(u * 25.0, v * 25.0) - 0.5) * 0.16);
            let more = if lit { More { glow: 0.75, ..More::default() } } else { More::default() };
            let (col, kind) = if lit { ("#e8b860", Stuff::Glow) } else { ("#6f6a58", Stuff::Glass) };
            let glass = crate::goods::m(k, col, kind, speck, "glass", more);
            for i in 0..sides {
                k.face("glass", glass, &[pt(i, r0 * 0.93, 0.022 * s), pt(i + 1, r0 * 0.93, 0.022 * s), pt(i + 1, r1 * 0.93, h), pt(i, r1 * 0.93, h)], None);
                k.beam("rib", ir, pt(i, r0, 0.02 * s), pt(i, r1, h), 0.016 * s, 0.016 * s, BeamOpt::default());
                k.beam("ledge", ir, pt(i, r1, h), pt(i + 1, r1, h), 0.018 * s, 0.018 * s, BeamOpt::default());
            }
            let hat = [[0.0, 0.004], [r1 * 1.32, 0.0], [r1 * 0.55, 0.07 * s], [r1 * 0.2, 0.085 * s], [r1 * 0.22, 0.11 * s], [0.0, 0.125 * s]];
            k.lathe("hat", ir, [0.0, h, 0.0], &hat, eight);
            on_round(k, r, season, [0.0, h + 0.04 * s, 0.0], r1 * 1.1);
            k.tube("ring", ir, &[[0.0, h + 0.11 * s, 0.0], [0.0, h + 0.155 * s, 0.0]], &[0.008], TubeOpt { sides: 5, ..TubeOpt::default() });
            let wax = kept(k, "#dccb9d", Stuff::Leather, None, "wax");
            k.tube("candle", wax, &[[0.0, 0.022 * s, 0.0], [0.0, 0.09 * s, 0.0]], &[0.022 * s], TubeOpt { sides: 7, ..TubeOpt::default() });
            if !lit {
                return;
            }
            let p = d.n("flicker") / 8.0 * TAU;
            let lx2 = 0.006 * p.sin();
            let tall = 1.0 + 0.16 * (p * 2.0 + 1.0).sin();
            let flame = crate::goods::m(k, "#ffd27a", Stuff::Glow, None, "flame", More { glow: 1.0, ..More::default() });
            let way = [[0.0, 0.095 * s, 0.0], [lx2 * 0.4, (0.095 + 0.03 * tall) * s, 0.0], [0.003 + lx2, (0.095 + 0.08 * tall) * s, 0.0]];
            k.tube("flame", flame, &way, &[0.008, 0.022 * s, 0.001], TubeOpt { sides: 7, ..TubeOpt::default() });
            // the light is just outside the glass, so that its own frame does not shut it in
            k.lamp(Lamp { p: [0.0, -0.06, 0.0], reach: 7.0, strength: 1.15, when: When::Night, ..Lamp::default() });
        });
    });
}

/// Adds the kinds of this file, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    all.push(thing(
        "cart",
        "Cart",
        vec![range("long", "Length", 1.7, 1.3, 2.3, 0.05), range("wheels", "Wheel size", 0.55, 0.4, 0.72, 0.01), range("sides", "Side height", 0.36, 0.2, 0.55, 0.02), range("age", "Age", 40.0, 0.0, 100.0, 1.0)],
        vec![c("load", "Load", &["any", "hay", "sacks", "barrels", "none"])],
        cart,
        true,
    ));
    all.push(thing(
        "lantern",
        "Lantern post",
        vec![range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0), range("tall", "Height", 2.5, 1.8, 3.2, 0.05), range("arm", "Arm", 0.45, 0.3, 0.7, 0.02), range("size", "Lantern size", 1.0, 0.7, 1.4, 0.05)],
        vec![c("lit", "Lit", &["yes", "no"]), c("post", "Post", &["oak", "dark", "stone footed"]), c("shape", "Glass", &["square", "round"])],
        lantern,
        true,
    ));
}
