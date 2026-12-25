//! The ring of candles and the ladder stair.
use super::parts::{beam, cloth, fire_mats, iron, light, open_rod, round_rod, sides, turned, wd};
use crate::materials::{flame, INDOOR_FLAME};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, round, TAU, V3};
use solid::tex::Wood;
use solid::{Draw, Kit, Val};

/// The radius of the ring of candles.
const RING: f64 = 0.36;

/// A ring of candles hung from the ceiling.
fn candles(k: &mut Kit, d: &Val, r: &mut Draw) {
    let fe = iron(k);
    let iron_ring = d.is("ring", "iron");
    let m = if iron_ring { fe } else { wd(k, "#5c4231", Wood::default()) };
    let h = d.n("high");
    let y = h - 0.52;
    let n = round(d.n("count"));
    let wax = cloth(k, "#ddd0aa");
    let f = fire_mats(k);
    let rose = wd(k, "#54392a", Wood::default());
    k.lathe("rose", rose, [0.0, h - 0.04, 0.0], &[[0.0, 0.0], [0.08, 0.0], [0.1, 0.04], [0.0, 0.04]], sides(10));
    let ring: [V3; 25] = std::array::from_fn(|i| {
        let a = i as f64 / 24.0 * TAU;
        [a.sin() * RING, y, a.cos() * RING]
    });
    k.tube("ring", m, &ring, &[if iron_ring { 0.018 } else { 0.032 }], open_rod(7));
    k.tube("chain", fe, &[[0.0, h - 0.03, 0.0], [0.0, h - 0.2, 0.0]], &[0.011], round_rod(5));
    for i in 0..3 {
        let a = f64::from(i) / 3.0 * TAU + 0.5;
        let pts = [[0.0, h - 0.19, 0.0], [a.sin() * RING * 0.55, y + 0.15, a.cos() * RING * 0.55], [a.sin() * RING, y + 0.012, a.cos() * RING]];
        k.tube("chain", fe, &pts, &[0.008], round_rod(5));
    }
    let lit = !d.is("lit", "no");
    for i in 0..n as usize {
        let a = i as f64 / n * TAU;
        let (x, z) = (a.sin() * RING, a.cos() * RING);
        let tall = r.within(0.07, 0.14);
        k.lathe("cup", fe, [x, y + 0.015, z], &[[0.0, 0.0], [0.042, 0.008], [0.048, 0.025], [0.02, 0.02], [0.0, 0.02]], sides(8));
        k.lathe("candle", wax, [x, y + 0.03, z], &[[0.018, 0.0], [0.017, tall], [0.0, tall + 0.008]], sides(7));
        flame(k, f.yellow, [x, y + 0.035 + tall, z], 0.065, 0.017, d.n("flicker"), r, lit, &INDOOR_FLAME);
    }
    if lit {
        light(k, [0.0, y + 0.16, 0.0], [1.25, 0.86, 0.48], 7.0, 1.5);
    }
}

/// A steep stair of two stringers and treads.
fn ladder(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = super::parts::oak(k, r);
    let dk = wd(k, "#54392a", Wood::default());
    let (h, w) = (d.n("high"), d.n("wide"));
    let run = h * 0.48;
    let n = round(h / 0.25);
    let z_at = |y: f64| run / 2.0 - y / h * run;
    for s in [-1.0, 1.0] {
        beam(k, "stringer", dk, [s * w / 2.0, 0.06, z_at(0.06)], [s * w / 2.0, h - 0.04, z_at(h - 0.04)], 0.05, 0.14);
    }
    let mut i = 1.0;
    while i < n {
        let y = i * h / n;
        let x = r.within(-0.008, 0.008);
        let turn = r.within(-1.0, 1.0);
        let shift = r.next() * 9.0;
        k.block("tread", m, [x, y - 0.02, z_at(y)], [w + 0.02, 0.038, 0.19], turned(turn, shift));
        i += 1.0;
    }
    if d.is("rail", "rope") {
        let x = w / 2.0 + 0.02;
        for y in [0.35, h * 0.6] {
            beam(k, "stanchion", dk, [x, y, z_at(y)], [x, y + 0.7, z_at(y)], 0.04, 0.04);
        }
        let rope = cloth(k, "#a89468");
        let pts = [[x, 1.04, z_at(0.35)], [x, mix(1.05, h * 0.6 + 0.7, 0.5) - 0.08, (z_at(0.35) + z_at(h * 0.6)) / 2.0], [x, h * 0.6 + 0.69, z_at(h * 0.6)]];
        k.tube("rope", rope, &pts, &[0.016], round_rod(6));
    }
}

/// Adds the ring of candles and the ladder stair.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "candles",
        "Ring of candles",
        vec![range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0), range("high", "Ceiling", 2.6, 2.3, 3.2, 0.05), range("count", "Candles", 6.0, 3.0, 8.0, 1.0)],
        vec![Choice::new("lit", "Lit", &["yes", "no"]), Choice::new("ring", "Ring", &["iron", "wood"])],
        candles,
    ));
    all.push(piece(
        "ladderIn",
        "Ladder stair",
        vec![range("high", "Up to", 2.6, 2.0, 3.4, 0.05), range("wide", "Width", 0.72, 0.55, 1.0, 0.02)],
        vec![Choice::new("rail", "Rail", &["rope", "none"])],
        ladder,
    ));
}
