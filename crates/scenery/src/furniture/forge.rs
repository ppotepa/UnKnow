//! The forge with its bellows, and the anvil on its stump.
use super::fire::fire_part;
use super::parts::{beam, bx, frust, iron, lump, oak, round_rod, rough, sides, stick, tapered, turned, wd, wd_seed};
use super::G;
use crate::kinds::{range, Choice, Kind};
use solid::math::{fixed, mix, V3};
use solid::mesh;
use solid::tex::{self, Stone, Wood};
use solid::{Draw, Kit, Stuff, Val};

/// The depth of a forge.
const DEEP: f64 = 0.8;
/// The outline of a bellows board seen from above: along, across.
const SHAPE: [[f64; 2]; 11] = [[0.07, 0.035], [0.2, 0.12], [0.36, 0.19], [0.5, 0.18], [0.58, 0.11], [0.6, 0.0], [0.58, -0.11], [0.5, -0.18], [0.36, -0.19], [0.2, -0.12], [0.07, -0.035]];

/// The outline of one fold of the bellows, at the height `a` at its nose and `b` at its end.
fn rim(x0: f64, s: f64, a: f64, b: f64, pinch: f64) -> [V3; 11] {
    SHAPE.map(|[u, w]| [x0 + s * u, mix(a, b, (u - 0.07) / 0.53), w * pinch])
}

/// The bellows on a stand, nose into the side of the hearth.
#[allow(clippy::too_many_arguments)]
fn bellows(k: &mut Kit, s: f64, w: f64, m: usize, fe: usize, lea: usize) {
    let x0 = s * (w / 2.0 + 0.02);
    for z in [-0.16, 0.16] {
        beam(k, "stand", m, [x0 + s * 0.34, 0.0, z], [x0 + s * 0.34, 0.62, z], 0.06, 0.06);
    }
    beam(k, "bar", m, [x0 + s * 0.34, 0.6, -0.2], [x0 + s * 0.34, 0.6, 0.2], 0.06, 0.05);
    let wood = wd_seed(k, "#5a3d2a", 3.0);
    let low = rim(x0, s, 0.7, 0.66, 1.0);
    let up = rim(x0, s, 0.76, 0.9, 1.0);
    let folds = [low, rim(x0, s, 0.715, 0.72, 0.86), rim(x0, s, 0.73, 0.76, 1.0), rim(x0, s, 0.745, 0.83, 0.86), up];
    for f in 0..4 {
        for i in 0..SHAPE.len() {
            let j = (i + 1) % SHAPE.len();
            k.face("skin", lea, &[folds[f][i], folds[f][j], folds[f + 1][j]], None);
            k.face("skin", lea, &[folds[f][i], folds[f + 1][j], folds[f + 1][i]], None);
        }
    }
    for [a, b, c, e] in [[0.675, 0.635, 0.7, 0.66], [0.76, 0.9, 0.785, 0.925]] {
        let lower = rim(x0, s, a, b, 1.06);
        let upper = rim(x0, s, c, e, 1.06);
        k.face("board", wood, &upper, None);
        let mut under = lower;
        under.reverse();
        k.face("board", wood, &under, None);
        for i in 0..SHAPE.len() {
            let j = (i + 1) % SHAPE.len();
            k.face("edge", wood, &[lower[i], lower[j], upper[j], upper[i]], None);
        }
    }
    stick(k, "nose", fe, [x0 + s * 0.09, 0.735, 0.0], [s * w * 0.34, 0.76, 0.0], 0.03, 0.022, 7);
    stick(k, "handle", m, [x0 + s * 0.58, 0.9, 0.0], [x0 + s * 0.86, 1.0, 0.0], 0.022, 0.022, 7);
}

/// A forge: a brick hearth with a bed of coal, a hood and bellows.
fn forge(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (w, h) = (d.n("wide"), d.n("high"));
    let colour = *r.of(&["#94583f", "#8c6250", "#7f6a5c"]);
    let brick = k.mat(colour, Stuff::Stone, tex::stone(Stone { long: 0.24, high: 0.085, gap: 0.012, ragged: 0.2, uneven: 0.14, ..Stone::default() }));
    let stone = rough(k, "#827a70", Stuff::Stone, 0.1, 0.18, 0.0);
    let fe = iron(k);
    let m = oak(k, r);
    let lea = rough(k, "#6a4430", Stuff::Leather, 0.12, 0.12, 0.0);
    let soot = rough(k, "#4a3e37", Stuff::Stone, 0.25, 0.2, 0.0);
    bx(k, "base", brick, [0.0; 3], [w, 0.7, DEEP]);
    bx(k, "arch", soot, [0.0, 0.06, DEEP / 2.0 - 0.02], [w * 0.36, 0.36, 0.06]);
    let rims = [[0.0, DEEP / 2.0 - 0.05, w + 0.06, 0.13], [0.0, -DEEP / 2.0 + 0.07, w + 0.06, 0.15], [-w / 2.0 + 0.04, 0.0, 0.13, DEEP - 0.2], [w / 2.0 - 0.04, 0.0, 0.13, DEEP - 0.2]];
    for [x, z, wide, dp] in rims {
        k.block("rim", stone, [x, 0.7, z], [wide, 0.1, dp], tapered(0.98, 0.98));
    }
    bx(k, "bed", soot, [0.0, 0.7, 0.0], [w - 0.2, 0.03, DEEP - 0.22]);
    // cold coal heaped round the fire's place
    for _ in 0..14 {
        let e = if r.is(0.5) { 1.0 } else { -1.0 };
        let p = [e * r.within(w * 0.2, w * 0.36), 0.735, r.within(-DEEP * 0.3, DEEP * 0.3)];
        let size = r.within(0.025, 0.05);
        k.ball("coal", soot, p, [size; 3], lump(3, 5));
    }
    let built = d.is("meets", "chimney of the house");
    bx(k, "screen", brick, [0.0, 0.8, -DEEP / 2.0 + 0.07], [w * 0.86, if built { 0.734 } else { 0.62 }, 0.13]);
    if !built {
        frust(k, "hood", soot, 1.55, 2.0, [w * 0.95, DEEP * 0.95, -0.02], [0.46, 0.36, -DEEP / 2.0 + 0.2], 0.0);
        bx(k, "lip", fe, [0.0, 1.5, -0.02], [w * 0.97, 0.07, DEEP * 0.97]);
        bx(k, "flue", soot, [0.0, 2.0, -DEEP / 2.0 + 0.2], [0.44, h - 2.004, 0.34]);
        for s in [-1.0, 1.0] {
            beam(k, "strut", fe, [s * w * 0.4, 1.1, -DEEP / 2.0 + 0.14], [s * w * 0.44, 1.52, DEEP * 0.3], 0.024, 0.024);
        }
    }
    let s = if d.is("bellows", "left") { -1.0 } else { 1.0 };
    bellows(k, s, w, m, fe, lea);
    for i in 0..3 {
        let x = -s * (w * 0.27 + f64::from(i) * 0.075);
        for e in [-1.0, 1.0] {
            let pts = [[x + e * 0.018, 0.0, DEEP / 2.0 + 0.09], [x - e * 0.008, 0.56, DEEP / 2.0 + 0.03], [x + e * 0.02, 0.79, DEEP / 2.0 + 0.03]];
            k.tube("tongs", fe, &pts, &[0.009], round_rod(5));
        }
    }
    bx(k, "hook", fe, [-s * w * 0.34, 0.72, DEEP / 2.0 + 0.015], [0.24, 0.03, 0.03]);
}

/// An anvil of the size `big` on a stump.
fn anvil(k: &mut Kit, d: &Val, r: &mut Draw) {
    let bark = rough(k, "#6a4c34", Stuff::Bark, 0.07, 0.25, 0.0);
    let rings = mesh::tex(|_, _, q| {
        q.l += ((q.x % 9.0).hypot(q.z % 9.0) * 120.0).sin() * 0.02;
    });
    let ring = k.mat("#9a7750", Stuff::Wood, rings);
    let fe = rough(k, "#6a6e76", Stuff::Metal, 0.08, 0.07, 0.0);
    let dk = iron(k);
    let b = d.n("big");
    let (h, rad) = (0.46, 0.23 * b);
    k.lathe("stump", bark, [0.0; 3], &[[rad * 1.16, 0.0], [rad * 1.02, 0.07], [rad * 0.96, h * 0.6], [rad, h], [rad, h]], sides(13));
    k.lathe("cut", ring, [0.0, h, 0.0], &[[rad, 0.0], [0.0, 0.008]], sides(13));
    k.lathe("hoop", dk, [0.0, h - 0.1, 0.0], &[[rad + 0.012, 0.0], [rad + 0.012, 0.045]], sides(13));
    let turn = r.within(-12.0, 12.0);
    k.at([0.0, h, 0.0], turn, |k| {
        frust(k, "base", fe, 0.004, 0.07 * b, [0.3 * b, 0.19 * b, 0.0], [0.24 * b, 0.14 * b, 0.0], 0.0);
        frust(k, "waist", fe, 0.07 * b, 0.15 * b, [0.18 * b, 0.1 * b, 0.0], [0.14 * b, 0.085 * b, 0.0], 0.0);
        frust(k, "swell", fe, 0.15 * b, 0.19 * b, [0.14 * b, 0.085 * b, 0.0], [0.36 * b, 0.13 * b, 0.0], 0.0);
        bx(k, "face", fe, [0.01 * b, 0.19 * b, 0.0], [0.38 * b, 0.075 * b, 0.135 * b]);
        let horn = [[0.19 * b, 0.227 * b, 0.0], [0.29 * b, 0.235 * b, 0.0], [0.4 * b, 0.252 * b, 0.0]];
        k.tube("horn", fe, &horn, &[0.065 * b, 0.038 * b, 0.004], round_rod(9));
        bx(k, "heel", fe, [-0.22 * b, 0.214 * b, 0.0], [0.09 * b, 0.05 * b, 0.11 * b]);
        let haft = wd(k, "#8a6a44", Wood::default());
        stick(k, "haft", haft, [-0.12, 0.265 * b + 0.02, 0.1], [0.08, 0.265 * b + 0.02, -0.06], 0.017, 0.017, 7);
        k.block("hammer", dk, [0.08, 0.265 * b, -0.06], [0.06, 0.06, 0.12], turned(-50.0, 0.0));
    });
}

/// The fire that lives in a forge.
fn parts(t: &Val) -> Vec<Val> {
    let mut more = Val::map();
    more.set("of", "forge").set("wide", fixed(t.at("wide").num_or(1.35) * 0.46, 2)).set("much", 0.75);
    vec![fire_part(t, [0.0, 0.73, 0.0], &more)]
}

/// Adds the forge and the anvil.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "forge",
        label: "Forge",
        group: G,
        range: vec![range("wide", "Width", 1.35, 1.0, 1.7, 0.05), range("high", "Up to the ceiling", 2.6, 2.2, 3.2, 0.05)],
        choose: vec![
            Choice::new("lit", "Lit", &["yes", "no"]),
            Choice::new("bellows", "Bellows", &["left", "right"]),
            Choice::new("meets", "Above", &["own hood", "chimney of the house"]),
        ],
        make: forge,
        parts: Some(parts),
    });
    all.push(super::piece("anvil", "Anvil", vec![range("big", "Size", 1.0, 0.8, 1.3, 0.05)], Vec::new(), anvil));
}
