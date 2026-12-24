//! A bowl, a pot of stew and a heap of grain.
use super::{extra, iron, ring_at, wood};
use crate::goods::{blendc, handle};
use crate::kinds::{range, Choice, Kind};
use solid::math::{add, noise, TAU, V3};
use solid::tex::{self, Rough};
use solid::{BallOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Val};

/// A flat round face of so many corners at the height `y`, looking up.
fn disc(k: &mut Kit, name: &str, mat: usize, at: V3, rad: f64, sides: usize) {
    let pts: Vec<V3> = (0..sides).map(|i| add(at, ring_at(rad, 0.0, i as f64 / sides as f64))).collect();
    k.face(name, mat, &pts, None);
}

/// An eating bowl, empty or with something in it.
fn bowl(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("wide") / 2.0 * r.within(0.96, 1.04);
    let deep = d.n("deep") * r.within(0.95, 1.05);
    let color = if d.is("of", "wood") { "#8c603a" } else { "#a56a47" };
    let seed = r.next() * 9.0;
    let skin = if d.is("of", "wood") {
        wood(k, color, seed)
    } else {
        k.mat(color, Stuff::Leather, tex::rough(Rough { size: 0.03, much: 0.16, seed }))
    };
    let lip = k.mat(&blendc(color, "#e2cfa8", 0.3), Stuff::Leather, None);
    let profile = [[0.0, 0.0], [big * 0.45, 0.0], [big * 0.5, 0.008], [big * 0.82, deep * 0.35], [big * 0.98, deep * 0.8], [big, deep]];
    k.lathe("bowl", skin, [0.0; 3], &profile, LatheOpt { sides: 20, ..LatheOpt::default() });
    let inner = [[big, deep], [big * 0.9, deep * 0.99], [big * 0.82, deep * 0.6], [big * 0.55, deep * 0.25], [0.0, deep * 0.2]];
    k.lathe("bowl", skin, [0.0; 3], &inner, LatheOpt { sides: 20, ..LatheOpt::default() });
    let rim: Vec<V3> = (0..21).map(|i| ring_at(big * 0.95, deep, f64::from(i) / 20.0)).collect();
    k.tube("rim", lip, &rim, &[big * 0.05], TubeOpt { sides: 4, cap: false });
    let holds = d.s("holds");
    if holds != "nothing" {
        let food = k.mat(if holds == "porridge" { "#c2a874" } else { "#54707c" }, if holds == "porridge" { Stuff::Leather } else { Stuff::Water }, None);
        disc(k, "filling", food, [0.0, deep * 0.72, 0.0], big * 0.86, 18);
    }
}

/// A pot of stew: a round iron pot, the stew with lumps in it and a ladle.
fn stew(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("wide") / 2.0;
    let high = big * 1.35 * r.within(0.94, 1.06);
    let black = iron(k, d.n("wear"));
    let liquid = k.mat(match d.s("of") { "greens" => "#6f7a3c", "fish" => "#a08a5a", _ => "#8a5230" }, Stuff::Leather, tex::rough(Rough { size: 0.03, much: 0.3, seed: r.next() * 9.0 }));
    let lumps = ["#c78a3a", "#7d4a2c", "#8c9a4a", "#d8c68c"].map(|c| k.mat(c, Stuff::Leather, None));
    let spoon = wood(k, "#9c7a52", r.next() * 9.0);
    let belly = [[0.0, 0.0], [big * 0.6, 0.004], [big * 0.92, high * 0.2], [big, high * 0.5], [big * 0.9, high * 0.82], [big * 0.86, high * 0.92], [big * 0.95, high]];
    k.lathe("pot", black, [0.0; 3], &belly, LatheOpt { sides: 18, ..LatheOpt::default() });
    k.lathe("pot", black, [0.0; 3], &[[big * 0.95, high], [big * 0.82, high * 0.98], [big * 0.82, high * 0.7]], LatheOpt { sides: 18, ..LatheOpt::default() });
    let full = d.n("full") / 100.0;
    let level = high * (0.55 + 0.37 * full);
    disc(k, "stew", liquid, [0.0, level, 0.0], big * 0.83, 18);
    let n = r.within(7.0, 11.0).floor() as usize;
    for i in 0..n {
        let a = i as f64 * 0.382 + r.next() * 0.1;
        let q = big * 0.68 * r.next().sqrt();
        let size = big * r.within(0.09, 0.15);
        let lump = *r.of(&lumps);
        k.ball("lump", lump, add(ring_at(q, level, a), [0.0, 0.0, 0.0]), [size, size * 0.55, size], BallOpt { rows: 3, sides: 6, ..BallOpt::default() });
    }
    for s in [-1.0, 1.0] {
        handle(k, black, s * big * 0.95, high * 0.68, high * 0.9, s * big * 0.2, 0.008);
    }
    let a = r.within(0.0, 1.0);
    let end = add(ring_at(big * 1.35, high + big * 0.55, a), [0.0; 3]);
    let dip = add(ring_at(big * 0.3, level, a), [0.0; 3]);
    k.tube("ladle", spoon, &[dip, end], &[0.012, 0.01], TubeOpt { sides: 6, ..TubeOpt::default() });
    k.ball("ladle", spoon, dip, [0.035, 0.018, 0.035], BallOpt { rows: 3, sides: 8, ..BallOpt::default() });
}

/// A heap of threshed grain with loose grains round it and a wooden scoop.
fn grainheap(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("wide") / 2.0;
    let high = d.n("high") * r.within(0.9, 1.1);
    let color = match d.s("of") {
        "barley" => "#c3a866",
        "oats" => "#cbb98a",
        "rye" => "#a88a55",
        _ => "#c89c4c",
    };
    let s0 = r.next() * 9.0;
    let heap = k.mat(color, Stuff::Leather, tex::rough(Rough { size: 0.012, much: 0.3, seed: s0 }));
    let loose = k.mat(&blendc(color, "#efe0b0", 0.3), Stuff::Leather, None);
    let at = |s: f64, t: f64| {
        let a = t % 1.0 * TAU;
        let rim = 1.0 + (noise(a.cos() * 1.7 + s0, a.sin() * 1.7) - 0.5) * 0.35;
        let q = big * s * rim;
        let y = high * (1.0 - s).powf(0.8) * (1.0 + (noise(q * 14.0 * a.cos() + s0, q * 14.0 * a.sin()) - 0.5) * 0.25);
        [a.sin() * q, y.max(0.0), a.cos() * q]
    };
    k.sheet("heap", heap, 8, 20, at, SheetOpt { closed: true, out: Some([0.0, 1.0, 0.0]), uv: None });
    for _ in 0..60 {
        let a = r.next();
        let q = big * r.within(0.85, 1.25);
        let p = ring_at(q, 0.004, a);
        let turn = r.next() * TAU;
        let (c, s) = (turn.cos() * 0.009, turn.sin() * 0.009);
        k.face("grains", loose, &[[p[0] - c, 0.004, p[2] - s], [p[0] + c, 0.004, p[2] + s], [p[0] + s * 0.5, 0.008, p[2] - c * 0.5]], None);
    }
    let scoop = wood(k, "#80593a", s0);
    let turn = r.within(-60.0, 60.0);
    k.at([big * 0.55, high * 0.28, big * 0.55], [0.0, turn, 16.0], |k| {
        k.lathe("scoop", scoop, [0.0; 3], &[[0.0, 0.0], [0.06, 0.004], [0.08, 0.05], [0.07, 0.052], [0.05, 0.015], [0.0, 0.012]], LatheOpt { sides: 10, ..LatheOpt::default() });
        k.tube("scoop", scoop, &[[0.07, 0.035, 0.0], [0.2, 0.055, 0.0]], &[0.014, 0.018], TubeOpt { sides: 6, ..TubeOpt::default() });
    });
}

/// Adds the bowl, the stew and the grain.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra(
        "bowl",
        "Bowl",
        vec![range("wide", "Width", 0.2, 0.14, 0.3, 0.01), range("deep", "Depth", 0.075, 0.05, 0.12, 0.005)],
        vec![Choice::new("of", "Made of", &["clay", "wood"]), Choice::new("holds", "Holds", &["nothing", "porridge", "water"])],
        bowl,
    ));
    all.push(extra(
        "stew",
        "Pot of stew",
        vec![range("wide", "Width", 0.32, 0.22, 0.46, 0.01), range("full", "How full", 75.0, 0.0, 100.0, 5.0), range("wear", "Wear", 30.0, 0.0, 100.0, 5.0)],
        vec![Choice::new("of", "Cooked of", &["meat", "greens", "fish"])],
        stew,
    ));
    all.push(extra(
        "grainheap",
        "Heap of grain",
        vec![range("wide", "Width", 0.6, 0.35, 0.9, 0.05), range("high", "Height", 0.2, 0.1, 0.35, 0.01)],
        vec![Choice::new("of", "Grain", &["wheat", "barley", "oats", "rye"])],
        grainheap,
    ));
}
