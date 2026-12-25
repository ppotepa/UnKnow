//! The lantern on its arm.
use super::{alone, wall_thing};
use crate::furniture::parts::{beam, bx, cloth, fire_mats, iron, light, round_rod, sides, stick};
use crate::materials::{flame, INDOOR_FLAME};
use crate::kinds::{range, Choice, Kind};
use solid::{Draw, Kit, Val};
use std::f64::consts::PI;

/// A wall lantern.
fn lantern(k: &mut Kit, d: &Val, r: &mut Draw) {
    alone(k, d, r);
    let fe = iron(k);
    let f = fire_mats(k);
    let (y, z) = (d.n("high"), 0.17);
    bx(k, "plate", fe, [0.0, y - 0.02, 0.012], [0.09, 0.3, 0.02]);
    k.tube("arm", fe, &[[0.0, y + 0.02, 0.02], [0.0, y + 0.2, 0.06], [0.0, y + 0.23, z], [0.0, y + 0.17, z]], &[0.011], round_rod(5));
    beam(k, "stay", fe, [0.0, y + 0.02, 0.02], [0.0, y + 0.19, 0.1], 0.012, 0.012);
    k.lathe("cap", fe, [0.0, y + 0.08, z], &[[0.0, 0.0], [0.095, 0.0], [0.02, 0.07], [0.0, 0.085]], sides(8));
    k.lathe("foot", fe, [0.0, y - 0.14, z], &[[0.0, 0.0], [0.045, 0.01], [0.075, 0.035], [0.0, 0.04]], sides(8));
    for i in 0..4 {
        let a = (f64::from(i) + 0.5) * PI / 2.0;
        stick(k, "bar", fe, [a.sin() * 0.066, y - 0.1, z + a.cos() * 0.066], [a.sin() * 0.078, y + 0.08, z + a.cos() * 0.078], 0.007, 0.007, 4);
    }
    let wax = cloth(k, "#ddd0aa");
    k.lathe("wax", wax, [0.0, y - 0.1, z], &[[0.02, 0.0], [0.018, 0.07], [0.0, 0.075]], sides(7));
    let lit = !d.is("lit", "no");
    flame(k, f.yellow, [0.0, y - 0.025, z], 0.08, 0.026, d.n("flicker"), r, lit, &INDOOR_FLAME);
    if lit {
        light(k, [0.0, y, z + 0.16], [1.28, 0.82, 0.42], 6.8, 1.45);
    }
}

/// Adds the wall lantern.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(wall_thing(
        "wallLamp",
        "Wall lantern",
        vec![range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0), range("high", "Height", 1.8, 1.5, 2.1, 0.05)],
        vec![Choice::new("lit", "Lit", &["yes", "no"])],
        lantern,
    ));
}
