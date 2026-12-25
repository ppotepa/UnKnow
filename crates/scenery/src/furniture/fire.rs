//! A fire: what lives in a hearth, a forge or a bread oven. The masonry round it is background (the fire is a part of
//! its own). Flames, embers that glow stronger and weaker, logs, ash and the kettle over them; unlit: ash, logs and
//! the kettle.
use super::parts::{bare, fire_mats, iron, light, lump, rough, round_rod, sides, soft, stick, FireMats};
use crate::shapes::seed_or_one;
use crate::kinds::{range, Choice, Group, Kind};
use crate::materials::{flame, INDOOR_FLAME};
use solid::math::TAU;
use solid::{Draw, Kit, Stuff, Val};

/// The lamps of a fire by what it is in: place, colour, reach, strength.
type Lamps = [([f64; 3], [f64; 3], f64, f64); 2];
/// The lamps of a fire in `of`.
fn lamps(of: &str) -> Lamps {
    match of {
        "hearth" => [([0.0, 0.48, 0.35], [1.4, 0.74, 0.32], 7.0, 1.7), ([0.0, 1.01, 1.15], [1.15, 0.7, 0.4], 6.5, 0.65)],
        "forge" => [([0.0, 0.39, 0.34], [1.4, 0.66, 0.26], 6.5, 1.6), ([0.0, 0.52, 1.15], [1.15, 0.62, 0.3], 5.0, 0.45)],
        _ => [([0.0, 0.2, 0.297], [1.4, 0.72, 0.3], 6.0, 1.5), ([0.0, 0.55, 0.872], [1.1, 0.66, 0.34], 5.0, 0.45)],
    }
}

/// What the flames of one fire share.
struct Fire {
    mats: FireMats,
    lit: bool,
    flicker: f64,
}
impl Fire {
    /// The material of the `i`th ember at this moment.
    fn glow(&self, i: usize) -> usize {
        let p = self.flicker / 8.0 * TAU;
        let v = (p + i as f64 * 2.4).sin() + 0.5 * (2.0 * p + i as f64 * 4.1).sin();
        if !self.lit {
            self.mats.charred
        } else if v > 0.55 {
            self.mats.hot
        } else if v > -0.35 {
            self.mats.red
        } else {
            self.mats.ember
        }
    }
    /// One tongue of flame.
    #[allow(clippy::too_many_arguments)]
    fn tongue(&self, k: &mut Kit, m: usize, x: f64, y: f64, z: f64, h: f64, w: f64, r: &mut Draw) {
        flame(k, m, [x, y, z], h, w, self.flicker, r, self.lit, &INDOOR_FLAME);
    }
}

/// The fire of a bread oven: a few embers and small flames.
fn in_oven(k: &mut Kit, f: &Fire, r: &mut Draw) {
    for i in 0..8 {
        let x = r.within(-0.14, 0.14);
        let z = r.within(-0.008, 0.012);
        k.ball("ember", f.glow(i), [x, 0.0, z], [0.04, 0.028, 0.025], lump(3, 6));
    }
    for i in 0..4 {
        let h = r.within(0.08, 0.17);
        let m = if i % 2 != 0 { f.mats.hot } else { f.mats.yellow };
        f.tongue(k, m, (i as f64 - 1.5) * 0.07, 0.0, -0.005, h, 0.028, r);
    }
}

/// The fire of a hearth or a forge: ash, embers, crossed logs and flames.
fn in_hearth(k: &mut Kit, d: &Val, f: &Fire, r: &mut Draw) {
    let (wide, much) = (d.n("wide"), d.n("much"));
    let bark = rough(k, "#5d432f", Stuff::Bark, 0.06, 0.2, 0.0);
    let seed = r.next() * 9.0;
    soft(k, "ash", f.mats.charred, [0.0; 3], [wide * 0.48, 0.045, 0.17], seed, 4, 12, 0.16);
    for i in 0..9 {
        let x = r.within(-wide * 0.38, wide * 0.38);
        let z = r.within(-0.1, 0.13);
        let size = [r.within(0.025, 0.05), 0.025, r.within(0.025, 0.045)];
        k.ball("ember", f.glow(i), [x, 0.04, z], size, lump(3, 6));
    }
    for i in 0..3 {
        let n = i as f64;
        let a = r.within(-0.35, 0.35) + (n - 1.0) * 0.5;
        let l = wide * r.within(0.6, 0.78);
        let (dx, dz) = (a.cos() * l / 2.0, a.sin() * l / 2.0 * 0.5);
        let yy = 0.07 + n * 0.045;
        let c = [(n - 1.0) * 0.05, yy, (n - 1.0) * 0.02];
        let up = r.within(-0.02, 0.05);
        stick(k, "log", bark, [c[0] - dx, yy, c[2] - dz], [c[0] + dx, yy + up, c[2] + dz], 0.042, 0.036, 7);
    }
    for i in 0..7 {
        let n = i as f64;
        let x = (n - 3.0) * wide * 0.09 + r.within(-0.03, 0.03);
        let h = (0.34 - (n - 3.0).abs() * 0.05) * r.within(0.7, 1.15) * much;
        let z = r.within(-0.06, 0.04);
        let w = r.within(0.035, 0.06);
        f.tongue(k, if i % 2 != 0 { f.mats.hot } else { f.mats.red }, x, 0.08, z, h, w, r);
    }
    for i in 0..3 {
        let h = r.within(0.12, 0.2) * much;
        f.tongue(k, f.mats.yellow, (i as f64 - 1.0) * 0.08, 0.1, 0.055, h, 0.028, r);
    }
    // tongues that part from the others, rise and are gone
    if f.lit {
        for i in 0..3 {
            let n = i as f64;
            let t = ((f.flicker + n * 3.0) % 8.0) / 8.0;
            let x = (n - 1.0) * wide * 0.14 + (t * 5.0 + n).sin() * 0.03;
            let m = if i % 2 != 0 { f.mats.yellow } else { f.mats.hot };
            f.tongue(k, m, x, 0.2 + 0.24 * t * much, 0.0, 0.11 * (1.0 - t) + 0.02, 0.024 * (1.0 - t) + 0.006, r);
        }
    }
}

/// The kettle on its bail over the flames.
fn kettle(k: &mut Kit, px: f64) {
    let pot = bare(k, "#41434a", Stuff::Metal);
    let fe = iron(k);
    let (ky, z) = (0.29, 0.09);
    let bail = [[px - 0.13, ky + 0.2, z], [px - 0.08, ky + 0.29, z], [px, ky + 0.315, z], [px + 0.08, ky + 0.29, z], [px + 0.13, ky + 0.2, z]];
    k.tube("bail", fe, &bail, &[0.008], round_rod(5));
    let shape = [[0.0, 0.0], [0.08, 0.01], [0.14, 0.06], [0.155, 0.13], [0.13, 0.2], [0.14, 0.23], [0.12, 0.235], [0.06, 0.26], [0.0, 0.265]];
    k.lathe("kettle", pot, [px, ky, z], &shape, sides(14));
}

/// A fire in a hearth, a forge or an oven.
fn fire(k: &mut Kit, d: &Val, r: &mut Draw) {
    let mats = fire_mats(k);
    let f = Fire { mats, lit: !d.is("lit", "no"), flicker: d.n("flicker") };
    let of = d.s("of");
    if of == "oven" {
        in_oven(k, &f, r);
    } else {
        in_hearth(k, d, &f, r);
    }
    if d.is("pot", "yes") {
        kettle(k, d.n("px"));
    }
    if f.lit {
        for (at, color, reach, strength) in lamps(of) {
            light(k, at, color, reach, strength);
        }
    }
}

/// The fire as a part of the thing `t` it burns in, at `at`, with its own settings `more`.
pub(super) fn fire_part(t: &Val, at: [f64; 3], more: &Val) -> Val {
    let seed = t.n("seed");
    let mut out = Val::map();
    out.set("kind", "fire").set("name", "fire").set("at", at).set("turn", 0.0).set("seed", seed_or_one(seed) * 7.0 + 2.0);
    let lit = t.at("lit");
    out.set("lit", if lit.is_null() { Val::from("yes") } else { lit.clone() });
    let flicker = t.at("flicker");
    out.set("flicker", if flicker.is_null() { Val::from(0.0) } else { flicker.clone() });
    out.with(more)
}

/// Adds the fire.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "fire",
        label: "Fire",
        group: Group::Parts,
        range: vec![
            range("wide", "Width", 0.8, 0.3, 1.6, 0.02),
            range("much", "Height of the flames", 1.0, 0.4, 1.3, 0.05),
            range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0),
        ],
        choose: vec![
            Choice::new("lit", "Lit", &["yes", "no"]),
            Choice::new("of", "In a", &["hearth", "forge", "oven"]),
            Choice::new("pot", "Kettle", &["no", "yes"]),
        ],
        make: fire,
        parts: None,
    });
}
