//! Bench and well.
use super::hay::straws;
use super::parts::{disc, iron, kept, log, pick, rope, staves, stone, straw, wood, wood_colour, worn};
use super::thing;
use super::vessels::{bucket_at, Bucket};
use crate::goods::{blendc, litter, on_top, plank, snow_on};
use crate::kinds::{range, Choice, Kind};
use solid::math::{noise, round, V3, RAD, TAU};
use solid::mesh;
use solid::tex::{self, Rough, Stone, Thatch};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Turn, Val};

/// A beam whose height goes toward +z.
fn upright() -> BeamOpt {
    BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() }
}

fn bench(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let back = pick(r, d.s("back"), &["plain", "rails", "none"]);
    let tone = pick(r, d.s("tone"), &["oak", "pine", "dark", "weathered"]);
    let long = d.n("long") * r.within(0.95, 1.05);
    let high = d.n("tall");
    let a = d.n("age") / 100.0;
    let toward = if r.is(0.5) { "#4a3624" } else { "#c0a078" };
    let shade = blendc(wood_colour(tone), toward, r.within(0.0, 0.28));
    let w = wood(k, &shade, a);
    let leg_w = wood(k, &blendc(wood_colour(tone), "#3c2c1e", 0.2), a);
    let deep = 0.34;
    for (z, dz) in [(0.088, deep / 2.0 - 0.006), (-0.088, deep / 2.0 - 0.006)] {
        let x = r.within(-0.02, 0.02);
        let y = high - 0.055 + r.within(-0.004, 0.004) * a;
        let tip = r.within(-2.0, 2.0) * a;
        let yaw = r.within(-0.8, 0.8);
        let roll = r.within(-0.7, 0.7) * a;
        k.at([x, y, z], [tip, yaw, roll], |k| {
            let edge = worn(k, tone, a);
            let wide = long + r.within(-0.09, 0.05);
            let shift = r.next() * 4.0;
            plank(k, w, edge, [0.0; 3], [wide, 0.055, dz], 0.0, shift);
        });
    }
    let ends: &[f64] = if long > 1.7 { &[-1.0, 0.0, 1.0] } else { &[-1.0, 1.0] };
    on_top(k, r, season, [0.0, high, 0.0], long - 0.12, 0.34, None);
    if back != "none" {
        on_top(k, r, season, [0.0, high + if back == "plain" { 0.345 } else { 0.43 - 0.03 }, -0.215], long - 0.1, 0.05, Some(0.045));
    }
    if r.is(0.4) {
        for e in [-1.0, 1.0] {
            k.beam("arm post", leg_w, [e * (long / 2.0 - 0.06), high, 0.13], [e * (long / 2.0 - 0.06), high + 0.22, 0.13], 0.05, 0.05, upright());
            k.beam("arm", w, [e * (long / 2.0 - 0.06), high + 0.235, -0.2], [e * (long / 2.0 - 0.06), high + 0.235, 0.19], 0.07, 0.035, BeamOpt::default());
        }
    }
    for &e in ends {
        let x = e * (long / 2.0 - 0.14);
        k.block("cross", leg_w, [x, high - 0.095, 0.0], [0.07, 0.04, deep - 0.02], BoxOpt::default());
        for s in [-1.0, 1.0] {
            let foot = x + e * 0.05 + r.within(-0.012, 0.012);
            k.beam("leg", leg_w, [foot, 0.0, s * 0.16], [x, high - 0.07, s * 0.11], 0.065, 0.06, upright());
        }
        k.beam("brace", leg_w, [x + e * 0.028, high * 0.33, -0.14], [x + e * 0.028, high * 0.33, 0.14], 0.035, 0.045, BeamOpt::default());
    }
    let z = r.within(-0.015, 0.015);
    k.beam("stretcher", w, [-(long / 2.0 - 0.12), high * 0.33, 0.0], [long / 2.0 - 0.12, high * 0.33, z], 0.035, 0.05, BeamOpt::default());
    if back != "none" {
        let top = high + 0.43;
        for &e in ends {
            let x = e * (long / 2.0 - 0.1);
            k.beam("upright", leg_w, [x, high - 0.14, -0.185], [x, top, -0.25], 0.055, 0.045, upright());
            k.block("knob", leg_w, [x, top - 0.006, -0.251], [0.07, 0.035, 0.06], BoxOpt { taper: [0.5, 0.5], ..BoxOpt::default() });
        }
        if back == "plain" {
            for (y, h) in [(high + 0.15, 0.1), (high + 0.29, 0.11)] {
                let z = -0.185 - 0.065 * (y - high + 0.14) / 0.57 + 0.033;
                let y0 = y + r.within(-0.008, 0.008);
                let y1 = y + r.within(-0.008, 0.008);
                let shift = r.next() * 3.0;
                k.beam("board", w, [-long / 2.0 + 0.02, y0, z], [long / 2.0 - 0.02, y1, z], 0.022, h, BeamOpt { shift, ..BeamOpt::default() });
            }
        } else {
            let z_at = |y: f64| -0.185 - 0.065 * (y - high + 0.14) / 0.57;
            let right = top - 0.07 + r.within(-0.008, 0.008);
            let z = z_at(top - 0.07) + 0.032;
            k.beam("rail", w, [-long / 2.0 + 0.03, top - 0.07, z], [long / 2.0 - 0.03, right, z], 0.02, 0.08, BeamOpt::default());
            let n = round(long / 0.16);
            let mut i = 1.0;
            while i < n {
                let x = -long / 2.0 + i * long / n;
                let far = x + r.within(-0.008, 0.008);
                k.beam("slat", w, [x, high - 0.02, -0.15], [far, top - 0.06, z_at(top - 0.06) + 0.03], 0.045, 0.016, upright());
                i += 1.0;
            }
        }
    }
}

fn well(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let roof = pick(r, d.s("roof"), &["shingles", "thatch", "shingles", "thatch", "none"]);
    let pail = pick(r, d.s("bucket"), &["hanging", "on the rim"]);
    let big = d.n("wide") / 2.0;
    let high = d.n("wall");
    let thick = 0.22;
    let courses = round(high / 0.19).max(3.0);
    let ch = (high - 0.08) / courses;
    let age = d.n("age") / 100.0;
    let moss = kept(k, "#6c7446", Stuff::Leaf, tex::rough(Rough { size: 0.03, much: 0.5, seed: 0.0 }), "moss");
    // courses of single stones, the joints never above one another; dark mortar behind
    for c in 0..courses as usize {
        let n = round(TAU * big / (big * 0.45).max(0.34));
        let a0 = (c % 2) as f64 * 0.5 + r.within(-0.15, 0.15);
        for i in 0..n as usize {
            let a = (i as f64 + a0) / n * 360.0;
            let w = TAU * (big - 0.04) / n * r.within(0.86, 0.98);
            let out = r.within(-0.022, 0.022);
            let h = ch * r.within(0.9, 1.03);
            k.at([0.0, c as f64 * ch, 0.0], a, |k| {
                let shade = (r.next() * 4.0) as usize;
                let mat = stone(k, shade);
                let tx = r.within(0.9, 0.98);
                let tz = r.within(0.9, 1.0);
                let turn = r.within(-3.0, 3.0);
                k.block("stone", mat, [0.0, 0.0, big - thick / 2.0 + out], [w, h, thick * 0.8], BoxOpt { turn: Turn::Y(turn), taper: [tx, tz], ..BoxOpt::default() });
            });
        }
    }
    let mortar = kept(k, "#6a6258", Stuff::Stone, tex::rough(Rough { size: 0.05, much: 0.3, seed: 0.0 }), "mortar");
    let profile = [[big - 0.06, 0.0], [big - 0.06, high - 0.08], [big - thick + 0.02, high - 0.08], [big - thick + 0.02, high * 0.1]];
    let round24 = LatheOpt { sides: 24, ..LatheOpt::default() };
    k.lathe("mortar", mortar, [0.0; 3], &profile, round24);
    let shaft = kept(k, "#3d3a34", Stuff::Stone, tex::stone(Stone { long: 0.24, high: 0.13, ..Stone::default() }), "shaft");
    k.lathe("shaft", shaft, [0.0; 3], &[[big - thick + 0.02, high * 0.4], [big - thick + 0.01, 0.04]], round24);
    let ripple = mesh::tex(|u, w, q| q.l += (noise(u * 7.0, w * 11.0) - 0.5) * 0.3);
    let deep = kept(k, "#1f3436", Stuff::Water, ripple, "deep");
    disc(k, "water", deep, high * 0.42, big - thick + 0.015, 24, 0.0, 0.0);
    let cap = round(TAU * big / 0.42);
    for i in 0..cap as usize {
        let a = (i as f64 + r.within(-0.08, 0.08)) / cap * 360.0;
        k.at([0.0, high - 0.085, 0.0], a, |k| {
            let mat = stone(k, if i % 3 == 0 { 2 } else { 0 });
            let y = r.within(0.0, 0.012);
            let turn = r.within(-2.0, 2.0);
            k.block("cap", mat, [0.0, y, big - thick / 2.0 + 0.01], [TAU * (big - 0.1) / cap * 0.93, 0.085, thick + 0.09], BoxOpt { turn: Turn::Y(turn), taper: [0.95, 0.93], ..BoxOpt::default() });
        });
    }
    let mut i = 0.0;
    while i < 22.0 * age {
        let a = r.next() * TAU;
        let q = r.next();
        let y = q * r.next() * high * 0.5;
        k.at([0.0, y + 0.05, 0.0], a / RAD, |k| {
            let rx = r.within(0.04, 0.1);
            let ry = r.within(0.015, 0.045);
            let tuft = |v: V3| 1.0 + (noise(v[0] * 4.0 + i, v[1] * 4.0) - 0.5) * 0.9;
            k.ball("moss", moss, [0.0, 0.0, big + 0.004], [rx, ry, 0.022], BallOpt { rows: 4, sides: 8, bump: Some(&tuft), ..BallOpt::default() });
        });
        i += 1.0;
    }
    if season != "summer" {
        for i in 0..8 {
            let a = (f64::from(i) + 0.5) / 8.0 * TAU;
            k.at([a.sin() * (big - thick / 2.0), high + 0.008, a.cos() * (big - thick / 2.0)], a / RAD, |k| on_top(k, r, season, [0.0; 3], big * 0.62, thick, Some(0.055)));
        }
    }
    let tone = *r.of(&["dark", "oak", "weathered"]);
    let w = wood(k, tone, age * 0.6);
    let px = big - 0.03;
    let top = high + d.n("posts") * 0.72;
    let full = top.max(high + 0.75);
    for s in [-1.0, 1.0] {
        let turn = r.within(-3.0, 3.0);
        k.block("post", w, [s * (px + 0.11), 0.0, 0.0], [0.11, full + 0.16, 0.11], BoxOpt { turn: Turn::Y(turn), ..BoxOpt::default() });
        k.beam("strut", w, [s * (px + 0.11), full - 0.3, 0.0], [s * (px - 0.18), full + 0.09, 0.0], 0.05, 0.05, upright());
        let foot = stone(k, 1);
        let lumpy = |v: V3| 1.0 + (noise(v[0] * 3.0, v[2] * 3.0) - 0.5) * 0.5;
        k.ball("foot", foot, [s * (px + 0.13), 0.085, 0.0], [0.13, 0.09, 0.13], BallOpt { rows: 4, sides: 8, bump: Some(&lumpy), ..BallOpt::default() });
    }
    let ay = high + d.n("posts") * 0.42;
    log(k, [-px - 0.06, ay, 0.0], [px + 0.06, ay, 0.0], 0.085, 10, "#8a6a48");
    k.beam("tie", w, [-px - 0.2, full + 0.12, 0.0], [px + 0.2, full + 0.12, 0.0], 0.09, 0.09, BeamOpt::default());
    let ir = iron(k);
    let ex = px + 0.19;
    k.tube("crank", ir, &[[px, ay, 0.0], [ex, ay, 0.0], [ex, ay - 0.2, 0.06], [ex + 0.14, ay - 0.2, 0.06]], &[0.017], TubeOpt { sides: 6, ..TubeOpt::default() });
    let grip = wood(k, "pine", 0.0);
    k.tube("grip", grip, &[[ex + 0.035, ay - 0.2, 0.06], [ex + 0.13, ay - 0.2, 0.06]], &[0.028], TubeOpt { sides: 7, ..TubeOpt::default() });
    for i in 0..6 {
        let x = -0.13 + f64::from(i) * 0.024;
        let mat = rope(k);
        let coil: Vec<V3> = (0..11)
            .map(|j| {
                let j = f64::from(j);
                let a = j / 10.0 * TAU;
                [x + j * 0.0022, ay + a.cos() * 0.096, a.sin() * 0.096]
            })
            .collect();
        k.tube("coil", mat, &coil, &[0.012], TubeOpt { sides: 5, cap: false });
    }
    if pail == "hanging" {
        let by = high + 0.06;
        let mat = rope(k);
        k.tube("rope", mat, &[[0.0, ay, 0.096], [0.0, by + 0.5, 0.02], [0.0, by + 0.48, 0.0]], &[0.011], TubeOpt { sides: 5, ..TubeOpt::default() });
        let turn = r.within(-30.0, 30.0);
        k.at([0.0, by, 0.0], turn, |k| {
            let water = r.is(0.5);
            bucket_at(k, 0.15, 0.26, Bucket { col: "#7a5a3c", water, up: true });
        });
    } else {
        let a = r.within(0.5, 0.9);
        let (x, z) = (a.sin() * (big - 0.1), a.cos() * (big - 0.1));
        let turn = r.within(-30.0, 30.0);
        k.at([x, high + 0.014, z], turn, |k| bucket_at(k, 0.14, 0.25, Bucket { col: "#7a5a3c", water: true, up: false }));
        let mat = rope(k);
        let way = [[0.0, ay, 0.096], [x * 0.45, high + 0.2, z * 0.6], [x - 0.05, high + 0.27, z - 0.05], [x, high + 0.2, z]];
        k.tube("rope", mat, &way, &[0.011], TubeOpt { sides: 5, ..TubeOpt::default() });
    }
    if roof != "none" {
        let eave = full + 0.17;
        let half = big * 0.78;
        let rise = 0.42_f64;
        let slope = rise.atan2(half) / RAD;
        let len = rise.hypot(half) + 0.1;
        let wide = d.n("wide") + 0.55;
        let n = round(wide / 0.17) as usize;
        let thatch = roof == "thatch";
        for s in [-1.0, 1.0] {
            k.beam("plate", w, [s * (px + 0.11), eave - 0.01, -half + 0.05], [s * (px + 0.11), eave - 0.01, half - 0.05], 0.07, 0.07, BeamOpt::default());
            k.beam("king", w, [s * (px + 0.11), eave, 0.0], [s * (px + 0.11), eave + rise - 0.02, 0.0], 0.07, 0.07, upright());
            let gable = staves(k, "#7d6048", 0.14, 4.0);
            k.face("gable", gable, &[[s * (px + 0.105), eave + 0.025, half - 0.12], [s * (px + 0.105), eave + rise - 0.04, 0.0], [s * (px + 0.105), eave + 0.025, -half + 0.12]], None);
        }
        for s in [-1.0_f64, 1.0] {
            k.at([0.0, eave + rise + 0.02, 0.0], [s * slope, 0.0, 0.0], |k| {
                if thatch {
                    let straws_of = tex::thatch(Thatch { rows: 0.19, ..Thatch::default() });
                    let ragged = mesh::tex(move |u, w, q| {
                        straws_of(w, u, q);
                        q.l += (noise(u * 24.0, w * 3.0) - 0.5) * 0.4 + (noise(u * 3.0, w * 9.0) - 0.5) * 0.3;
                    });
                    let mat = kept(k, "#a88c50", Stuff::Cloth, ragged, "roofst");
                    let lie = |t: f64, u: f64| {
                        let x = (u - 0.5) * wide;
                        let z = s * t * (len + 0.03 + noise(u * 14.0, s) * 0.07);
                        let ridge = if t > 0.99 { -0.045 } else { 0.0 };
                        [x, 0.05 + (1.0 - t) * 0.03 + (u * 31.0 + s).sin() * 0.008 + ridge + noise(u * 9.0, t * 5.0) * 0.035, z]
                    };
                    let uv = |t: f64, u: f64| [u * wide, t * len];
                    k.sheet("thatch", mat, 6, 14, lie, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
                    k.block("under", w, [0.0, -0.01, s * len / 2.0], [wide - 0.04, 0.035, len], BoxOpt::default());
                    straws(
                        k,
                        r,
                        120,
                        |r| {
                            let x = r.within(-0.5, 0.5) * wide;
                            let z = s * (len - 0.01 + r.within(0.0, 0.06));
                            ([x, 0.05, z], [0.0, -0.6, s])
                        },
                        false,
                    );
                } else {
                    for row in 0..4 {
                        for i in 0..n {
                            let z = s * (len * (f64::from(row) + 0.62) / 4.0);
                            let col = *r.of(&["#7c5c42", "#6d5240", "#8a6a4a", "#75604c"]);
                            let mat = wood(k, col, age * 0.5);
                            let x = (i as f64 - (n - 1) as f64 / 2.0) * wide / n as f64 + f64::from(row % 2) * 0.04;
                            let back = z + r.within(-0.012, 0.025) * s;
                            let yaw = r.within(-2.0, 2.0);
                            k.at([x, 0.016 + f64::from(3 - row) * 0.012, back], [-s * 2.5, yaw, 0.0], |k| {
                                let shift = r.next() * 3.0;
                                k.block("shingle", mat, [0.0; 3], [wide / n as f64 - 0.012, 0.024, len / 4.0 + 0.07], BoxOpt { shift, ..BoxOpt::default() });
                            });
                        }
                    }
                }
                if season == "winter" {
                    let t = r.within(0.06, 0.085);
                    snow_on(k, r, [0.0, if thatch { 0.11 } else { 0.062 }, s * (len * 0.5 + 0.01)], wide - 0.03, len + 0.02, Some(t));
                } else if season != "summer" {
                    litter(k, r, season, 8.0, |r| {
                        let x = r.within(-0.45, 0.45) * wide;
                        let z = s * r.within(0.05, 0.95) * len;
                        [x, if thatch { 0.1 } else { 0.06 }, z]
                    });
                }
            });
        }
        if thatch {
            let mat = straw(k);
            let way = [[-wide / 2.0, eave + rise + 0.07, 0.0], [0.0, eave + rise + 0.08, 0.0], [wide / 2.0, eave + rise + 0.07, 0.0]];
            k.tube("ridge", mat, &way, &[0.075], TubeOpt { sides: 8, ..TubeOpt::default() });
        } else {
            k.beam("ridge", w, [-wide / 2.0 - 0.03, eave + rise + 0.085, 0.0], [wide / 2.0 + 0.03, eave + rise + 0.085, 0.0], 0.09, 0.07, BeamOpt::default());
        }
    }
}

/// Adds the kinds of this file, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    all.push(thing(
        "bench",
        "Bench",
        vec![range("long", "Length", 1.5, 0.8, 2.4, 0.05), range("tall", "Seat height", 0.46, 0.36, 0.55, 0.01), range("age", "Age", 35.0, 0.0, 100.0, 1.0)],
        vec![c("back", "Back", &["any", "plain", "rails", "none"]), c("tone", "Wood", &["any", "oak", "pine", "dark", "weathered"])],
        bench,
        true,
    ));
    all.push(thing(
        "well",
        "Well",
        vec![range("wide", "Width", 1.5, 1.1, 2.2, 0.05), range("wall", "Wall height", 0.8, 0.55, 1.1, 0.05), range("posts", "Post height", 1.55, 1.2, 2.0, 0.05), range("age", "Age", 45.0, 0.0, 100.0, 1.0)],
        vec![c("roof", "Roof", &["any", "shingles", "thatch", "none"]), c("bucket", "Bucket", &["any", "hanging", "on the rim"])],
        well,
        true,
    ));
}
