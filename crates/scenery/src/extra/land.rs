//! A tile of water with its banks, a footbridge over it and a patch of field.
use super::{extra, ring_at, rough, season, wood};
use crate::goods::{blendc, grain, on_top, plank, snow_m};
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, noise, TAU, V3};
use solid::mesh;
use solid::tex;
use solid::{BallOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// The side of a tile of the map, in metres.
const TILE: f64 = 1.0;
/// The ways a stretch of water may go on: the sides it joins, `n` being toward -z.
const JOINS: [&str; 16] = ["ew", "ns", "ne", "es", "sw", "nw", "nes", "esw", "nsw", "new", "nesw", "n", "e", "s", "w", "none"];

/// Grass tufts and pebbles of a bank that lies along the side toward +z.
fn bank(k: &mut Kit, earth: usize, stone: usize, reed: usize, r: &mut Draw, reeds: f64) {
    let s0 = r.next() * 9.0;
    let h = TILE / 2.0;
    let wide = 0.2;
    let at = |s: f64, t: f64| {
        let x = (t - 0.5) * TILE;
        // the same height at both ends, so that the banks of two tiles meet
        let free = (1.0 - (2.0 * t - 1.0).powi(8)).max(0.0);
        let y = 0.085 * (PI * (s * 0.85 + 0.08)).sin() * (1.0 + (noise(x * 7.0 + s0, s * 3.0) - 0.5) * 0.7 * free);
        let z = h - s * wide * (1.0 + (noise(x * 4.0 + s0, 5.0) - 0.5) * 0.6 * free);
        [x, if s <= 0.0 { 0.0 } else { y.max(0.004) }, z]
    };
    k.sheet("bank", earth, 4, 10, at, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
    for _ in 0..3 {
        let x = r.within(-0.42, 0.42);
        let z = h - r.within(0.12, 0.2);
        let size = r.within(0.025, 0.06);
        k.ball("pebble", stone, [x, 0.02, z], [size, size * 0.6, size * 0.8], BallOpt { rows: 3, sides: 6, ..BallOpt::default() });
    }
    let n = (reeds * r.within(0.6, 1.4)).round() as usize;
    for _ in 0..n {
        let x = r.within(-0.45, 0.45);
        let z = h - r.within(0.05, 0.17);
        let high = r.within(0.14, 0.34);
        let lean = [r.within(-0.06, 0.06), r.within(-0.06, 0.06)];
        k.tube("reed", reed, &[[x, 0.02, z], [x + lean[0], high, z + lean[1]]], &[0.007, 0.001], TubeOpt { sides: 3, cap: false });
    }
}

/// One tile of water. `join` names the sides where it goes on; the others have banks.
fn water(k: &mut Kit, d: &Val, r: &mut Draw) {
    let join = d.s("join");
    let winter = d.is("season", "winter");
    let ripples = mesh::tex(move |u, w, q| {
        q.l += (noise(u * 9.0, w * 14.0) - 0.5) * 0.2 + (noise(u * 3.0, w * 4.0) - 0.5) * 0.12;
    });
    let surface = if winter {
        rough(k, "#b9ccd4", Stuff::Water, 0.12, 0.45, 1.0)
    } else {
        k.mat("#435a5e", Stuff::Water, ripples)
    };
    let earth = rough(k, "#6b543c", Stuff::Earth, 0.08, 0.3, 3.0);
    let stone = rough(k, "#8b847a", Stuff::Stone, 0.06, 0.25, 4.0);
    let reed_color = match d.s("season") {
        "autumn" => "#9a8344",
        "winter" => "#8f8566",
        _ => "#5f7c40",
    };
    let reed = k.mat(reed_color, Stuff::Grass, None);
    let calm = if winter { 0.0 } else { 1.0 };
    let top = |s: f64, t: f64| {
        let (x, z) = ((t - 0.5) * TILE, (s - 0.5) * TILE);
        let edge = (1.0 - (2.0 * t - 1.0).powi(4)) * (1.0 - (2.0 * s - 1.0).powi(4));
        [x, 0.014 + (noise(x * 6.0, z * 9.0) - 0.5) * 0.012 * edge * calm, z]
    };
    let flat = |s: f64, t: f64| [(t - 0.5) * TILE, (s - 0.5) * TILE];
    k.sheet("water", surface, 12, 12, top, SheetOpt { uv: Some(&flat), closed: false, out: Some([0.0, 1.0, 0.0]) });
    let reeds = d.n("reeds") / 100.0 * 16.0;
    for (side, turn) in [("s", 0.0), ("e", 90.0), ("n", 180.0), ("w", -90.0)] {
        if join == "none" || !join.contains(side) {
            k.at([0.0; 3], turn, |k| {
                bank(k, earth, stone, reed, r, reeds);
                if winter {
                    on_top(k, r, "winter", [0.0, 0.07, TILE / 2.0 - 0.11], TILE - 0.06, 0.12, Some(0.025));
                }
            });
        }
    }
    let pad = k.mat("#4f7040", Stuff::Leaf, None);
    let n = if winter { 0 } else { r.within(1.0, 4.0).floor() as usize };
    for _ in 0..n {
        let x = r.within(-0.2, 0.2);
        let z = r.within(-0.2, 0.2);
        let rad = r.within(0.035, 0.07);
        let gap = r.next();
        let pts: Vec<V3> = (0..9).map(|i| { let a = gap + f64::from(i) / 10.0; let p = ring_at(rad, 0.0, a); [x + p[0], 0.024, z + p[2]] }).collect();
        k.face("lily", pad, &pts, None);
    }
    // a stone that breaks the surface
    let x = r.within(-0.22, 0.22);
    let z = r.within(-0.22, 0.22);
    let size = r.within(0.025, 0.07);
    k.ball("rock", stone, [x, 0.012, z], [size, size * 0.55, size * 0.85], BallOpt { rows: 4, sides: 8, ..BallOpt::default() });
}

/// A footbridge of planks over a tile of water, walked from north to south or from east to west.
fn footbridge(k: &mut Kit, d: &Val, r: &mut Draw) {
    let wide = d.n("wide");
    let wear = d.n("wear") / 100.0;
    let face = k.mat(&blendc("#96714a", "#857c6c", wear), Stuff::Wood, grain(r.next() * 17.0));
    let edge = wood(k, &blendc("#b08c62", "#9a917f", wear), r.next() * 9.0);
    let dark = wood(k, &blendc("#5c4231", "#655a4c", wear), r.next() * 9.0);
    let rail = d.s("rail");
    let season = d.s("season");
    let turn = if d.is("way", "ew") { 90.0 } else { 0.0 };
    k.at([0.0; 3], turn, |k| {
        let half = TILE / 2.0 + 0.08;
        let rise = |z: f64| 0.14 + 0.07 * (1.0 - (z / half).powi(2)).max(0.0);
        for z in [-half + 0.06, half - 0.06] {
            k.block("sill", dark, [0.0, 0.0, z], [wide + 0.1, 0.11, 0.12], solid::BoxOpt::default());
        }
        for x in [-wide / 2.0 + 0.09, wide / 2.0 - 0.09] {
            let pts: Vec<V3> = (0..9).map(|i| { let z = mix(-half, half, f64::from(i) / 8.0); [x, rise(z) - 0.05, z] }).collect();
            k.tube("stringer", dark, &pts, &[0.045], TubeOpt { sides: 8, ..TubeOpt::default() });
        }
        let n = 8;
        let step = half * 2.0 / f64::from(n);
        for i in 0..n {
            let z = -half + step * (f64::from(i) + 0.5);
            let x = r.within(-0.025, 0.025) * (1.0 + wear);
            let skew = r.within(-1.5, 1.5) * (1.0 + 2.0 * wear);
            let shift = r.next() * 9.0;
            plank(k, face, edge, [x, rise(z) - 0.01, z], [wide, 0.038, step - 0.012], skew, shift);
            for s in [-1.0, 1.0] {
                let peg = [s * (wide / 2.0 - 0.09), rise(z) + 0.026, z];
                k.lathe("peg", dark, peg, &[[0.012, 0.0], [0.01, 0.007], [0.0, 0.008]], LatheOpt { sides: 6, ..LatheOpt::default() });
            }
        }
        for s in [-1.0, 1.0] {
            if rail == "none" || (rail == "one" && s < 0.0) {
                continue;
            }
            let x = s * (wide / 2.0 + 0.02);
            let mut tops = Vec::new();
            for z in [-half + 0.08, 0.0, half - 0.08] {
                let lean = r.within(-0.012, 0.012);
                let top = [x + lean, rise(z) + 0.62, z];
                k.tube("post", dark, &[[x, 0.0, z], top], &[0.035, 0.03], TubeOpt { sides: 7, ..TubeOpt::default() });
                tops.push(top);
            }
            k.tube("rail", face, &tops, &[0.028], TubeOpt { sides: 7, ..TubeOpt::default() });
        }
        on_top(k, r, season, [0.0, rise(0.0) + 0.02, 0.0], wide - 0.1, TILE * 0.5, Some(0.03));
    });
}

/// A patch of field one tile wide: furrows along x, and on them what the stage says.
fn field(k: &mut Kit, d: &Val, r: &mut Draw) {
    let stage = d.s("stage");
    let winter = d.is("season", "winter");
    let s0 = r.next() * 9.0;
    let soil = rough(k, if winter { "#5d5048" } else { "#6f5136" }, Stuff::Earth, 0.05, 0.35, s0);
    let ridge = |z: f64| 0.012 + 0.05 * (0.5 - 0.5 * ((z + 0.1) * TAU * 5.0).cos());
    let at = |s: f64, t: f64| {
        let (x, z) = ((t - 0.5) * TILE, (s - 0.5) * TILE);
        let y = ridge(z) + (noise(x * 11.0 + s0, z * 13.0) - 0.5) * 0.016;
        [x, y.max(0.0), z]
    };
    k.sheet("soil", soil, 30, 8, at, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
    let clods = rough(k, "#5e432d", Stuff::Earth, 0.03, 0.3, 2.0);
    for _ in 0..6 {
        let x = r.within(-0.46, 0.46);
        let z = r.within(-0.46, 0.46);
        let size = r.within(0.015, 0.035);
        k.ball("clod", clods, [x, ridge(z), z], [size, size * 0.7, size], BallOpt { rows: 3, sides: 5, ..BallOpt::default() });
    }
    let rows = [-0.4, -0.2, 0.0, 0.2, 0.4];
    if stage != "ploughed" {
        let color = match stage {
            "growing" => "#6d8c42",
            "ripe" => "#c6a24e",
            _ => "#b59a62",
        };
        let stalk = k.mat(color, Stuff::Grass, None);
        let ear = k.mat("#d3ac52", Stuff::Grass, tex::rough(tex::Rough { size: 0.015, much: 0.3, seed: 6.0 }));
        let high = d.n("tall");
        for row in rows {
            let z0 = row;
            for i in 0..8 {
                let x = -0.44 + 0.125 * f64::from(i) + r.within(-0.025, 0.025);
                let z = z0 + r.within(-0.02, 0.02);
                let y = ridge(z) - 0.012;
                for _ in 0..3 {
                    let a = r.next() * TAU;
                    let out = r.within(0.02, 0.07);
                    let tall = match stage {
                        "growing" => r.within(0.3, 0.55),
                        "ripe" => r.within(0.85, 1.15),
                        _ => r.within(0.07, 0.14),
                    } * high;
                    let top = [x + a.cos() * out, y + tall, z + a.sin() * out];
                    let base = [x + a.cos() * 0.008, y, z + a.sin() * 0.008];
                    if stage == "growing" {
                        let side = [a.sin() * 0.014, 0.0, -a.cos() * 0.014];
                        k.face("blade", stalk, &[[base[0] - side[0], y, base[2] - side[2]], [base[0] + side[0], y, base[2] + side[2]], top], None);
                    } else {
                        k.tube("stalk", stalk, &[base, top], &[0.006, 0.004], TubeOpt { sides: 3, cap: false });
                    }
                    if stage == "ripe" {
                        k.lathe("ear", ear, [top[0], top[1] - 0.015, top[2]], &[[0.0, 0.0], [0.014, 0.025], [0.0, 0.085]], LatheOpt { sides: 4, ..LatheOpt::default() });
                    }
                }
            }
        }
    }
    if winter {
        let snow = snow_m(k);
        for row in rows {
            let z = row - 0.1;
            let drift = |s: f64, t: f64| {
                let x = (t - 0.5) * TILE;
                let dz = (s - 0.5) * 0.11;
                [x, ridge(z + dz).max(0.012) * 0.3 + 0.01 + (noise(x * 6.0 + s0, s * 3.0 + z * 7.0)) * 0.02 * (PI * s).sin(), z + dz]
            };
            k.sheet("snow", snow, 2, 8, drift, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
        }
    }
}

/// Adds the water, the footbridge and the field.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra("water", "Water", vec![range("reeds", "Reeds", 40.0, 0.0, 100.0, 5.0)], vec![Choice::new("join", "Goes on to", &JOINS), season()], water));
    all.push(extra(
        "footbridge",
        "Footbridge",
        vec![range("wide", "Width", 0.86, 0.7, 1.0, 0.02), range("wear", "Wear", 35.0, 0.0, 100.0, 5.0)],
        vec![Choice::new("way", "Walked", &["ns", "ew"]), Choice::new("rail", "Rails", &["both", "one", "none"]), season()],
        footbridge,
    ));
    all.push(extra(
        "field",
        "Field",
        vec![range("tall", "Height of the crop", 0.6, 0.4, 0.85, 0.05)],
        vec![Choice::new("stage", "Stage", &["ploughed", "growing", "ripe", "stubble"]), season()],
        field,
    ));
}
