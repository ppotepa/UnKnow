//! The tools and the key: each lies on y = 0 along x.
use super::{extra, iron, slab, wood};
use crate::goods::blendc;
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, TAU, V3};
use solid::{Draw, Kit, LatheOpt, Stuff, TubeOpt, Val};

/// A settings list shared by the tools: size and wear.
fn measures() -> Vec<crate::kinds::Range> {
    vec![range("size", "Size", 1.0, 0.75, 1.3, 0.05), range("wear", "Wear", 35.0, 0.0, 100.0, 5.0)]
}
/// A smooth handle of a drawn colour.
fn helve(k: &mut Kit, d: &Val, r: &mut Draw) -> usize {
    let color = blendc(r.of(&["#8a6a42", "#9c7a52", "#7d5a38"]), "#54423a", d.n("wear") / 100.0 * 0.6);
    let seed = r.next() * 9.0;
    wood(k, &color, seed)
}
/// A round handle lying from `x0` to `x1`, a little bent, thicker at `x0`.
#[allow(clippy::too_many_arguments)]
fn haft(k: &mut Kit, name: &str, mat: usize, x0: f64, x1: f64, rad: f64, bend: f64, sides: usize) {
    let pts: Vec<V3> = (0..11)
        .map(|i| {
            let t = f64::from(i) / 10.0;
            [mix(x0, x1, t), rad * 1.2, bend * (t * std::f64::consts::PI).sin()]
        })
        .collect();
    let radii: Vec<f64> = (0..11).map(|i| rad * (1.2 - 0.25 * (f64::from(i) / 10.0 * std::f64::consts::PI).sin() - if i == 10 { 0.15 } else { 0.0 })).collect();
    k.tube(name, mat, &pts, &radii, TubeOpt { sides, ..TubeOpt::default() });
}

/// An axe: a bent haft and a bearded head.
fn axe(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size");
    let wood = helve(k, d, r);
    let head = iron(k, d.n("wear"));
    let edge = k.mat("#a8adb4", Stuff::Metal, None);
    let bend = r.within(-0.025, 0.025) * s;
    haft(k, "haft", wood, -0.34 * s, 0.32 * s, 0.017 * s, bend, 14);
    let x = 0.27 * s;
    let felling = d.is("sort", "felling");
    let reach = if felling { 0.13 } else { 0.1 } * s;
    let cheek = [[x - 0.028 * s, -0.035 * s], [x + 0.028 * s, -0.035 * s], [x + 0.032 * s, 0.035 * s], [x + 0.055 * s, reach], [x - 0.085 * s, reach], [x - 0.03 * s, 0.035 * s]];
    slab(k, "head", head, &[cheek[0], cheek[1], cheek[2], cheek[5]], 0.004, 0.04 * s);
    slab(k, "head", head, &[cheek[5], cheek[2], cheek[3], cheek[4]], 0.008, 0.033 * s);
    slab(k, "edge", edge, &[[x - 0.085 * s, reach], [x + 0.055 * s, reach], [x + 0.035 * s, reach + 0.025 * s], [x - 0.065 * s, reach + 0.025 * s]], 0.014, 0.024 * s);
    k.block("wedge", edge, [x, 0.04 * s, 0.0], [0.03 * s, 0.006, 0.008], solid::BoxOpt::default());
    let leather = k.mat("#5a3b2a", Stuff::Leather, None);
    for i in 0..3 {
        let at = -0.31 * s + f64::from(i) * 0.03 * s;
        k.tube("grip", leather, &[[at, 0.0204 * s, 0.0], [at + 0.02 * s, 0.0204 * s, 0.0]], &[0.0204 * s], TubeOpt { sides: 10, cap: false });
    }
}

/// A saw: a hand saw with a wooden grip, or a bow saw in its frame.
fn saw(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size");
    let wood = helve(k, d, r);
    let steel = iron(k, d.n("wear"));
    let long = 0.56 * s;
    let bow = d.is("sort", "bow");
    let (near, far) = if bow { (0.025 * s, 0.025 * s) } else { (0.11 * s, 0.05 * s) };
    let x0 = -long / 2.0;
    slab(k, "blade", steel, &[[x0, 0.0], [x0 + long, 0.0], [x0 + long, far], [x0, near]], 0.006, 0.01);
    let teeth = 30;
    let step = long / f64::from(teeth);
    for i in 0..teeth {
        let x = x0 + f64::from(i) * step;
        let deep = r.within(0.009, 0.012);
        slab(k, "teeth", steel, &[[x + step * 0.8, -deep], [x + step, 0.0], [x, 0.0]], 0.006, 0.01);
    }
    if bow {
        let arm = 0.22 * s;
        for x in [x0, x0 + long] {
            k.tube("arm", wood, &[[x, 0.016, -0.03], [x, 0.016, arm]], &[0.016], TubeOpt { sides: 8, ..TubeOpt::default() });
        }
        k.tube("stretcher", wood, &[[x0, 0.016, arm * 0.45], [x0 + long, 0.016, arm * 0.45]], &[0.013], TubeOpt { sides: 8, ..TubeOpt::default() });
        let cord = k.mat("#b5a27a", Stuff::Cloth, None);
        k.tube("cord", cord, &[[x0, 0.016, arm * 0.92], [x0 + long / 2.0, 0.018, arm * 0.9], [x0 + long, 0.016, arm * 0.92]], &[0.006], TubeOpt { sides: 5, ..TubeOpt::default() });
        k.tube("toggle", wood, &[[x0 + long * 0.5, 0.02, arm * 0.5], [x0 + long * 0.55, 0.02, arm * 1.0]], &[0.007], TubeOpt { sides: 6, ..TubeOpt::default() });
    } else {
        let loop_pts: Vec<V3> = (0..15)
            .map(|i| {
                let a = f64::from(i) / 14.0 * TAU;
                [x0 - 0.045 * s + a.cos() * 0.055 * s, 0.018, near * 0.55 + a.sin() * 0.075 * s]
            })
            .collect();
        k.tube("grip", wood, &loop_pts, &[0.017 * s], TubeOpt { sides: 8, cap: false });
        for z in [near * 0.25, near * 0.75] {
            k.lathe("rivet", steel, [x0 + 0.01, 0.008, z], &[[0.0, 0.0], [0.009, 0.0], [0.006, 0.014], [0.0, 0.016]], LatheOpt { sides: 7, ..LatheOpt::default() });
        }
    }
}

/// A hammer: a short haft and a head with a flat face and a narrow peen.
fn hammer(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size");
    let wood = helve(k, d, r);
    let mallet = d.is("sort", "mallet");
    let head = if mallet { helve(k, d, r) } else { iron(k, d.n("wear")) };
    let rad = if mallet { 0.052 * s } else { 0.026 * s };
    let bend = r.within(-0.008, 0.008);
    let x = 0.13 * s;
    haft(k, "haft", wood, -0.17 * s, x + 0.02 * s, 0.014 * s, bend, 14);
    let half = if mallet { 0.09 * s } else { 0.065 * s };
    let profile = if mallet {
        [[0.0, -half], [rad * 0.9, -half], [rad, -half * 0.7], [rad * 1.05, 0.0], [rad, half * 0.7], [rad * 0.9, half], [0.0, half]]
    } else {
        [[0.0, -half], [rad * 0.55, -half], [rad * 0.75, -half * 0.45], [rad, 0.0], [rad * 1.05, half * 0.8], [rad * 0.9, half], [0.0, half]]
    };
    // the head is turned on its side: its axis lies along z
    let turn = r.within(-3.0, 3.0);
    k.at([x, rad, 0.0], [90.0, turn, 0.0], |k| {
        k.lathe("head", head, [0.0; 3], &profile, LatheOpt { sides: 12, ..LatheOpt::default() });
    });
    let leather = k.mat("#5a3b2a", Stuff::Leather, None);
    k.tube("grip", leather, &[[-0.16 * s, 0.0168 * s, 0.0], [-0.08 * s, 0.0168 * s, bend * 0.3]], &[0.0172 * s], TubeOpt { sides: 12, cap: false });
}

/// A spade: a long shaft, a grip and a blade that lies flat.
fn spade(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size");
    let wood = helve(k, d, r);
    let steel = iron(k, d.n("wear"));
    let square = d.is("blade", "square");
    let bend = r.within(-0.012, 0.012);
    haft(k, "shaft", wood, -0.42 * s, 0.24 * s, 0.017 * s, bend, 10);
    let x = -0.42 * s;
    let ring: Vec<V3> = [[0.0, 0.0], [-0.04, 0.055], [-0.095, 0.05], [-0.095, -0.05], [-0.04, -0.055], [0.0, 0.0]].iter().map(|p| [x + p[0] * s, 0.02 * s, p[1] * s]).collect();
    k.tube("grip", wood, &ring, &[0.015 * s], TubeOpt { sides: 8, cap: false });
    k.tube("socket", steel, &[[0.2 * s, 0.022 * s, 0.0], [0.3 * s, 0.018 * s, 0.0]], &[0.024 * s, 0.02 * s], TubeOpt { sides: 10, ..TubeOpt::default() });
    let w = 0.085 * s;
    let top = 0.27 * s;
    let end = 0.47 * s;
    slab(k, "blade", steel, &[[top, -w], [end, -w * 0.9], [end, w * 0.9], [top, w]], 0.004, 0.012);
    if !square {
        slab(k, "blade", steel, &[[end, -w * 0.9], [end + 0.07 * s, 0.0], [end, w * 0.9]], 0.004, 0.012);
    }
    for z in [-w * 0.7, w * 0.7] {
        k.block("tread", steel, [top + 0.006, 0.012, z], [0.02, 0.008, w * 0.55], solid::BoxOpt::default());
    }
}

/// An iron or brass key: a ring, a shank with collars and a bit with wards.
fn key(k: &mut Kit, d: &Val, r: &mut Draw) {
    let s = d.n("size");
    let metal = if d.is("of", "brass") { k.mat("#b08d46", Stuff::Metal, solid::tex::rough(solid::tex::Rough { size: 0.02, much: 0.1, seed: 5.0 })) } else { iron(k, d.n("wear")) };
    let t = 0.006 * s;
    let bow = 0.022 * s * r.within(0.92, 1.1);
    let clover = r.is(0.5);
    let ring: Vec<V3> = (0..25)
        .map(|i| {
            let a = f64::from(i) / 24.0 * TAU;
            let q = bow * if clover { 1.0 + 0.18 * (a * 3.0).cos() } else { 1.0 };
            [-0.045 * s + a.cos() * q, t, a.sin() * q]
        })
        .collect();
    k.tube("bow", metal, &ring, &[t * 0.9], TubeOpt { sides: 7, cap: false });
    let start = -0.045 * s + bow * 0.9;
    let end = 0.075 * s;
    k.tube("shank", metal, &[[start, t, 0.0], [end, t, 0.0]], &[t * 0.8], TubeOpt { sides: 8, ..TubeOpt::default() });
    for x in [start + 0.01 * s, start + 0.022 * s] {
        k.tube("collar", metal, &[[x, t, 0.0], [x + 0.005 * s, t, 0.0]], &[t * 1.05], TubeOpt { sides: 8, ..TubeOpt::default() });
    }
    let mut x = end - 0.028 * s;
    for i in 0..3 {
        let long = if i == 1 { r.within(0.01, 0.016) } else { r.within(0.018, 0.024) } * s;
        slab(k, "bit", metal, &[[x, 0.0], [x + 0.008 * s, 0.0], [x + 0.008 * s, long], [x, long]], t * 0.4, t * 1.4);
        x += 0.01 * s;
    }
}

/// Adds the tools and the key.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra("axe", "Axe", measures(), vec![Choice::new("sort", "Sort", &["felling", "hatchet"])], axe));
    all.push(extra("saw", "Saw", measures(), vec![Choice::new("sort", "Sort", &["hand", "bow"])], saw));
    all.push(extra("hammer", "Hammer", measures(), vec![Choice::new("sort", "Sort", &["iron", "mallet"])], hammer));
    all.push(extra("spade", "Spade", measures(), vec![Choice::new("blade", "Blade", &["pointed", "square"])], spade));
    all.push(extra("key", "Key", measures(), vec![Choice::new("of", "Made of", &["iron", "brass"])], key));
}
