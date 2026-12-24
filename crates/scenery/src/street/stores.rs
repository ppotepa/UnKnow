//! Barrel, crate, sacks, basket and bucket.
use super::parts::{disc, hoop, kept, pick, staves, straw, water, wood, wood_colour};
use super::thing;
use super::vessels::{basket_at, bucket_at, sack_at, Basket, Bucket, Sack};
use crate::goods::{apple, blendc, cabbage, fish, goods, heap, litter, on_round, on_top, snow_m, APPLE, FISH};
use crate::kinds::{range, Choice, Kind};
use solid::math::{clamp, noise, round, whole, RAD, TAU};
use solid::tex::{self, Rough, Thatch, Wood};
use solid::{BallOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Turn, Val};
use std::f64::consts::PI;

/// The colours of a sort of apple.
fn apples_of(name: &str) -> &'static [&'static str] {
    APPLE.iter().find(|a| a.0 == name).map_or(&[], |a| a.1)
}

fn barrel(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let holds = pick(r, d.s("holds"), &["closed", "closed", "water", "apples", "closed", "fish"]);
    let tone = pick(r, d.s("tone"), &["oak", "pine", "dark", "weathered"]);
    let lying = holds == "closed" && pick(r, d.s("pose"), &["upright", "upright", "lying"]) == "lying";
    let high = d.n("tall") * r.within(0.95, 1.05);
    let big = high * (0.27 + 0.11 * d.n("girth") / 100.0) * r.within(0.9, 1.1);
    let age = d.n("age") / 100.0;
    let toward = if r.is(0.5) { "#4a3624" } else { "#b89a70" };
    let shade = blendc(wood_colour(tone), toward, r.within(0.0, 0.3));
    let col = blendc(&shade, "#857c6c", age * 0.6);
    let seed = whole(r.next() * 9.0) as f64;
    let w = staves(k, &col, TAU * big / 18.0, seed);
    let open = holds != "closed";
    let turn = r.next() * 360.0;
    let rad = |y: f64| big * (0.82 + 0.18 * (PI * clamp(y / high, 0.0, 1.0)).sin());
    let body = |k: &mut Kit, r: &mut Draw| {
        let mut profile = vec![[0.0, 0.03], [big * 0.77, 0.03], [big * 0.77, 0.0]];
        profile.extend([0.0, 0.17, 0.34, 0.5, 0.66, 0.83, 1.0].map(|t| [rad(t * high), t * high]));
        profile.extend([[big * 0.75, high], [big * 0.74, high - 0.07]]);
        k.lathe("barrel", w, [0.0; 3], &profile, LatheOpt { sides: 18, ..LatheOpt::default() });
        let n = round(d.n("hoops")) as usize;
        for i in 0..n {
            let side = (i as f64) < n as f64 / 2.0;
            let j = if side { i } else { n - 1 - i } as f64;
            // the first half lie at the foot, the rest at the head
            let y = if side { 0.05 + j * high * 0.17 } else { high - 0.09 - j * high * 0.17 };
            let at = y + r.within(-0.022, 0.022);
            hoop(k, at, rad(y).max(rad(y + 0.035)), 0.035, 18);
        }
        if !open {
            let lid = blendc(wood_colour(tone), "#3a2c20", 0.15);
            let mat = kept(k, &lid, Stuff::Wood, tex::wood(Wood { board: big * 0.36, grain: 1.5, seed: 5.0, ..Wood::default() }), "lid");
            disc(k, "lid", mat, high - 0.045, big * 0.77, 18, 0.0, 0.0);
            let ba = r.next() * TAU;
            if r.is(0.5) {
                let mat = wood(k, "dark", age);
                let z = r.within(-0.3, 0.3) * big;
                k.block("batten", mat, [0.0, high - 0.045, z], [big * 1.25, 0.022, 0.06], BoxOpt::default());
            }
            let mat = wood(k, "dark", 0.0);
            let p = [ba.sin() * big * 0.4, high - 0.046, ba.cos() * big * 0.4];
            k.lathe("bung", mat, p, &[[0.0, 0.0], [0.03, 0.0], [0.026, 0.02], [0.0, 0.022]], LatheOpt { sides: 8, ..LatheOpt::default() });
        } else {
            let inner = kept(k, "#5b432e", Stuff::Wood, None, "in");
            let profile = [[big * 0.74, high - 0.07], [big * 0.8, high * 0.55], [0.0, high * 0.55]];
            k.lathe("inside", inner, [0.0; 3], &profile, LatheOpt { sides: 18, ..LatheOpt::default() });
            if holds == "water" {
                let mat = water(k);
                disc(k, "water", mat, high - 0.09, big * 0.775, 18, 0.0, 0.0);
                if r.is(0.6) {
                    let turn = r.next() * 360.0;
                    k.at([big * 0.25, high - 0.085, -big * 0.2], turn, |k| {
                        let leaf = kept(k, "#9b8a45", Stuff::Leaf, None, "float");
                        k.face("leaf", leaf, &[[-0.05, 0.0, 0.0], [0.0, 0.0, -0.028], [0.055, 0.0, 0.0], [0.0, 0.0, 0.03]], None);
                    });
                }
            } else {
                let col = if holds == "apples" { "#6b3a2a" } else { "#4d5654" };
                let mat = kept(k, col, Stuff::Leather, tex::rough(Rough { size: 0.06, much: 0.4, seed: 0.0 }), "heap");
                disc(k, "heap", mat, high - 0.1, big * 0.775, 18, 0.0, 0.0);
                if holds == "apples" {
                    let col = *r.of(&["red", "mixed", "green"]);
                    heap(14.0, big * 0.72, 0.043, high - 0.095, r, |r, p| {
                        let size = 0.043 * r.within(0.9, 1.1);
                        let c = *r.of(apples_of(col));
                        apple(k, p, size, c, r, false);
                    });
                } else {
                    let col = *r.of(&FISH);
                    for i in 0..5 {
                        let i = f64::from(i);
                        let a = i / 5.0 * TAU + r.within(-0.3, 0.3);
                        let tip = r.within(-6.0, 6.0);
                        let yaw = a / RAD + r.within(-25.0, 25.0);
                        let roll = r.within(-6.0, 6.0);
                        let p = [a.sin() * big * 0.24, high - 0.075 + i * 0.012, a.cos() * big * 0.24];
                        k.at(p, [tip, yaw, roll], |k| fish(k, r, big * 1.1, col, 0.6, false));
                    }
                }
            }
        }
    };
    if !lying {
        k.at([0.0; 3], turn, |k| body(k, r));
    } else {
        let under = rad(high / 2.0);
        for x in [-high * 0.3, high * 0.3] {
            for z in [-1.0, 1.0] {
                let mat = wood(k, "dark", age);
                k.block("chock", mat, [x, 0.0, z * under * 0.62], [0.09, under * 0.34, 0.14], BoxOpt { taper: [1.0, 0.5], ..BoxOpt::default() });
            }
        }
        k.at([high / 2.0, under + 0.008, 0.0], [0.0, 0.0, 90.0], |k| body(k, r));
        if season == "winter" {
            let th = r.within(0.05, 0.08);
            let f = |v: f64| (1.0 - v * v * v * v).max(0.0).powf(0.45);
            let snow = snow_m(k);
            let lie = |a: f64, b: f64| {
                let (u, v) = (-(b * PI).cos(), -(a * PI).cos());
                let x = u * high * 0.4;
                let q = rad(high / 2.0 + x) + 0.008 + th * f(u) * f(v) * (0.7 + 0.6 * noise(b * 7.0, a * 5.0));
                [x, under + 0.008 + (v * 0.85).cos() * q, (v * 0.85).sin() * q]
            };
            k.sheet("snow", snow, 6, 10, lie, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
        } else if season != "summer" {
            on_top(k, r, season, [0.0, under * 2.0, 0.0], high * 0.66, big * 0.5, None);
        }
    }
    if !lying && season != "summer" {
        if holds == "closed" {
            on_round(k, r, season, [0.0, high - 0.045, 0.0], big * 0.74);
        } else if holds == "water" && season == "winter" {
            let ice = kept(k, "#b9ccd4", Stuff::Water, tex::rough(Rough { size: 0.08, much: 0.4, seed: 0.0 }), "ice");
            disc(k, "ice", ice, high - 0.08, big * 0.77, 18, 0.0, 0.0);
        } else {
            litter(k, r, season, 5.0, |r| {
                let x = r.within(-0.5, 0.5) * big;
                let z = r.within(-0.5, 0.5) * big;
                [x, high - 0.08, z]
            });
        }
    }
}

/// Calls `f` at the places of a grid of things `w` apart in a crate `long` by `deep`.
fn in_cells(k: &mut Kit, r: &mut Draw, w: f64, long: f64, deep: f64, mut f: impl FnMut(&mut Kit, &mut Draw, f64, f64)) {
    let nx = round((long - 0.06) / w).max(1.0);
    let nz = round((deep - 0.06) / w).max(1.0);
    for i in 0..nx as usize {
        for j in 0..nz as usize {
            let x = (i as f64 - (nx - 1.0) / 2.0) * (long - 0.07) / nx + r.within(-0.012, 0.012);
            let z = (j as f64 - (nz - 1.0) / 2.0) * (deep - 0.07) / nz + r.within(-0.012, 0.012);
            f(k, r, x, z);
        }
    }
}

fn crate_of(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let fill = pick(r, d.s("fill"), &["empty", "apples", "cabbages", "bottles", "straw", "shut"]);
    let long = d.n("long") * r.within(0.9, 1.08);
    let deep = d.n("deep") * r.within(0.9, 1.1);
    let high = d.n("tall") * r.within(0.9, 1.1);
    let n = round(high / 0.12).max(2.0);
    let g = 0.004 + 0.035 * d.n("gap") / 100.0;
    let h = (high - g * (n - 1.0)) / n;
    let tone = *r.of(&["pine", "oak", "weathered", "pine"]);
    let post = wood(k, if tone == "oak" { "dark" } else { "oak" }, 0.0);
    let turn = r.within(-7.0, 7.0);
    k.at([0.0; 3], turn, |k| {
        for x in [-1.0, 1.0] {
            for z in [-1.0, 1.0] {
                k.block("post", post, [x * (long / 2.0 - 0.028), 0.0, z * (deep / 2.0 - 0.028)], [0.04, high - 0.004, 0.04], BoxOpt::default());
            }
        }
        for i in 0..n as usize {
            let y = i as f64 * (h + g);
            let board = |k: &mut Kit, r: &mut Draw| {
                let toward = if r.is(0.5) { "#4a3624" } else { "#c7a87c" };
                let col = blendc(wood_colour(tone), toward, r.within(0.0, 0.18));
                wood(k, &col, 0.0)
            };
            for s in [-1.0, 1.0] {
                let skew = if r.is(0.08) { r.within(-3.0, 3.0) } else { r.within(-0.7, 0.7) };
                k.at([0.0, y, s * (deep / 2.0 - 0.007)], [0.0, 0.0, skew], |k| {
                    let mat = board(k, r);
                    let x = r.within(-0.006, 0.006);
                    let wide = long + r.within(-0.012, 0.012);
                    let shift = r.next() * 5.0;
                    k.block("slat", mat, [x, 0.0, 0.0], [wide, h, 0.014], BoxOpt { shift, ..BoxOpt::default() });
                });
                let mat = board(k, r);
                let shift = r.next() * 5.0;
                k.block("slat", mat, [s * (long / 2.0 - 0.007), y + 0.001, 0.0], [0.012, h - 0.002, deep - 0.03], BoxOpt { shift, ..BoxOpt::default() });
            }
        }
        for i in 0..4 {
            k.block("floor", post, [(f64::from(i) - 1.5) * (long - 0.07) / 4.0, 0.012, 0.0], [(long - 0.07) / 4.0 - 0.008, 0.018, deep - 0.035], BoxOpt::default());
        }
        if fill == "shut" {
            let w = (long + 0.02) / 4.0;
            for i in 0..4 {
                let mat = wood(k, tone, 0.0);
                let shift = r.next() * 5.0;
                k.block("lid", mat, [(f64::from(i) - 1.5) * w, high, 0.0], [w - 0.008, 0.022, deep + 0.02], BoxOpt { shift, ..BoxOpt::default() });
            }
            for z in [-1.0, 1.0] {
                k.block("cleat", post, [0.0, high + 0.022, z * deep * 0.3], [long, 0.014, 0.04], BoxOpt::default());
            }
            on_top(k, r, season, [0.0, high + 0.04, 0.0], long, deep, None);
        } else if fill != "empty" {
            let bed = high * if fill == "bottles" { 0.02 } else { 0.55 };
            let col = if fill == "straw" { "#a88a48" } else { "#57432e" };
            let mat = kept(k, col, Stuff::Cloth, tex::thatch(Thatch { rows: 0.09, seed: 2.0 }), &format!("bed{fill}"));
            if fill != "bottles" {
                k.block("bed", mat, [0.0, 0.03, 0.0], [long - 0.04, (bed - 0.03).max(0.02), deep - 0.04], BoxOpt::default());
            }
            if fill == "apples" {
                let col = *r.of(&["red", "mixed", "yellow", "green"]);
                let mut count = 0;
                in_cells(k, r, 0.11, long, deep, |k, r, x, z| {
                    if count < 18 {
                        let y = high - 0.095 + r.within(-0.01, 0.035);
                        let c = *r.of(apples_of(col));
                        apple(k, [x, y, z], 0.048, c, r, false);
                    }
                    count += 1;
                });
            } else if fill == "cabbages" {
                let col = *r.of(&["#5f7a45", "#93a066"]);
                let mut count = 0;
                in_cells(k, r, 0.21, long, deep, |k, r, x, z| {
                    let first = count < 4;
                    count += 1;
                    if first {
                        let turn = r.next() * 360.0;
                        k.at([x, bed - 0.04, z], turn, |k| cabbage(k, r, 0.085, col, 3.0, f64::from(count)));
                    }
                });
            } else if fill == "bottles" {
                in_cells(k, r, 0.15, long, deep, |k, r, x, z| {
                    let turn = r.next() * 360.0;
                    let mut o = Val::map();
                    o.set("tall", (high + 0.08).min(0.4) * r.within(0.85, 1.0)).set("sort", "any").set("wide", 0.095);
                    goods(k, "bottle", [x, 0.03, z], turn, Some(r), &o);
                });
            } else {
                for _ in 0..50 {
                    let x = r.within(-0.44, 0.44) * long;
                    let z = r.within(-0.42, 0.42) * deep;
                    let a = r.next() * TAU;
                    let y = bed + r.within(0.0, 0.03);
                    let l = r.within(0.04, 0.1);
                    let mat = straw(k);
                    let far = [clamp(x + a.cos() * l, -long / 2.0 + 0.03, long / 2.0 - 0.03), y + r.within(-0.015, 0.05), clamp(z + a.sin() * l, -deep / 2.0 + 0.03, deep / 2.0 - 0.03)];
                    k.tube("blade", mat, &[[x, y, z], far], &[0.0045], TubeOpt { sides: 3, cap: false });
                }
            }
        }
        if fill != "shut" {
            for s in [-1.0, 1.0] {
                on_top(k, r, season, [0.0, high, s * (deep / 2.0 - 0.01)], long, 0.04, Some(0.04));
                on_top(k, r, season, [s * (long / 2.0 - 0.01), high, 0.0], 0.04, deep - 0.08, Some(0.04));
            }
            if fill != "empty" {
                on_top(k, r, season, [0.0, high - 0.06, 0.0], long * 0.7, deep * 0.65, Some(0.05));
            }
        }
    });
}

fn sacks(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let n = round(d.n("count"));
    let what = match d.s("what") {
        "grain" => "#c7a557",
        "flour" => "#e0d6bd",
        _ => "#7c4a36",
    };
    let tall = d.n("tall");
    let tied = d.s("neck") != "open";
    for i in 0..n as usize {
        let high = tall * if i != 0 { r.within(0.75, 1.05) } else { r.within(0.88, 1.1) };
        let big = high * r.within(0.24, 0.35);
        let x = (i as f64 - (n - 1.0) / 2.0) * tall * 0.55;
        let z = if i % 2 != 0 { -tall * 0.22 } else { tall * 0.08 };
        let turn = r.within(-40.0, 40.0);
        k.at([x, 0.0, z], turn, |k| {
            let open = d.s("neck") == "open" && (i == 0 || r.is(0.4));
            let col = *r.of(&["#b19870", "#a58a60", "#bca57e", "#97805c"]);
            sack_at(k, r, high, big, Sack { fill: d.n("fill") / 100.0, open, what, col });
        });
        if season == "winter" && tied {
            on_round(k, r, season, [x, high * 0.9, z], big * 0.3);
        }
    }
}

fn basket(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let (big, high, oval) = (d.n("wide") / 2.0, d.n("tall"), d.n("oval"));
    if season != "summer" {
        on_top(k, r, season, [0.0, high * 0.82, 0.0], big * 1.3 * oval, big * 1.1, Some(0.055));
    }
    let turn = r.within(-20.0, 20.0);
    k.at([0.0; 3], turn, |k| {
        let col = *r.of(&["#a8804a", "#96713f", "#b8935a", "#8a6a44"]);
        basket_at(k, big, high, Basket { oval, handle: d.s("handle"), col });
        let f = d.s("fill");
        if f == "empty" {
            return;
        }
        let col = if f == "apples" { "#6d3b2a" } else { "#b59c5e" };
        let bed = kept(k, col, Stuff::Cloth, tex::rough(Rough { size: 0.05, much: 0.4, seed: 0.0 }), &format!("bed{f}"));
        disc(k, "bed", bed, high * 0.62, big * 0.86, 16, 0.0, 0.0);
        match f {
            "apples" => {
                let col = *r.of(&["red", "mixed", "yellow"]);
                heap(9.0, big * 0.8, 0.047, high * 0.64, r, |r, p| {
                    let c = *r.of(apples_of(col));
                    apple(k, [p[0] * oval, p[1], p[2]], 0.047, c, r, true);
                });
            }
            "eggs" => {
                let egg = kept(k, "#dbc6a0", Stuff::Leather, tex::rough(Rough { size: 0.008, much: 0.2, seed: 0.0 }), "egg");
                heap(14.0, big * 0.75, 0.03, high * 0.64, r, |_, p| {
                    k.ball("egg", egg, [p[0] * oval, p[1] + 0.02, p[2]], [0.027, 0.022, 0.021], BallOpt { rows: 5, sides: 7, ..BallOpt::default() });
                });
            }
            "bread" => {
                for i in 0..3 {
                    let z = r.within(-0.02, 0.02);
                    let p = [(f64::from(i) - 1.0) * big * 0.5 * oval, high * 0.72 + f64::from(i % 2) * 0.035, z];
                    let tip = r.within(-12.0, 12.0);
                    let yaw = 90.0 + r.within(-25.0, 25.0);
                    let roll = r.within(-10.0, 10.0);
                    k.at(p, [tip, yaw, roll], |k| {
                        let mut o = Val::map();
                        o.set("shape", "long").set("size", clamp(big * 3.6, 0.6, 1.0)).set("cuts", 3.0);
                        goods(k, "loaf", [0.0; 3], 0.0, Some(r), &o);
                    });
                }
            }
            "cabbages" => {
                for s in [-1.0, 1.0] {
                    let z = r.within(-0.03, 0.03);
                    let turn = r.next() * 360.0;
                    k.at([s * big * 0.42 * oval, high * 0.5, z], turn, |k| cabbage(k, r, big * 0.36, "#77914f", 4.0, s + 2.0));
                }
            }
            _ => {
                let turn = r.within(-15.0, 15.0);
                let mut o = Val::map();
                o.set("long", big * 1.5 * oval).set("thick", clamp(big * 0.7, 0.1, 0.24)).set("loose", 0.0).set("colour", "any");
                goods(k, "cloth", [0.0, high * 0.63, 0.0], Turn::Y(turn), Some(r), &o);
            }
        }
    });
}

fn bucket(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let holds = d.s("holds") == "water";
    if season != "summer" && holds {
        let winter = season == "winter";
        let ice = kept(k, if winter { "#b9ccd4" } else { "#9a7a3a" }, Stuff::Water, None, &format!("ice{season}"));
        disc(k, "ice", ice, d.n("tall") * 0.84, d.n("wide") * if winter { 0.41 } else { 0.1 }, 12, 0.0, 0.0);
    }
    let turn = r.within(-45.0, 45.0);
    k.at([0.0; 3], turn, |k| {
        let high = d.n("tall") * r.within(0.96, 1.04);
        let col = *r.of(&["#8a6340", "#98734c", "#74543a"]);
        let col = blendc(col, "#857c6c", d.n("age") / 140.0);
        bucket_at(k, d.n("wide") / 2.0, high, Bucket { col: &col, water: holds, up: d.s("handle") == "up" });
    });
}

/// Adds the kinds of this file, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    all.push(thing(
        "barrel",
        "Barrel",
        vec![range("tall", "Height", 0.95, 0.6, 1.25, 0.05), range("girth", "Girth", 50.0, 0.0, 100.0, 1.0), range("hoops", "Hoops", 4.0, 2.0, 6.0, 1.0), range("age", "Age", 30.0, 0.0, 100.0, 1.0)],
        vec![c("holds", "Holds", &["any", "closed", "water", "apples", "fish"]), c("tone", "Wood", &["any", "oak", "pine", "dark", "weathered"]), c("pose", "Stands", &["any", "upright", "lying"])],
        barrel,
        true,
    ));
    all.push(thing(
        "crate",
        "Crate",
        vec![range("long", "Length", 0.65, 0.4, 1.0, 0.05), range("deep", "Depth", 0.45, 0.3, 0.7, 0.05), range("tall", "Height", 0.38, 0.2, 0.7, 0.02), range("gap", "Gaps", 40.0, 0.0, 100.0, 1.0)],
        vec![c("fill", "Holds", &["any", "empty", "apples", "cabbages", "bottles", "straw", "shut"])],
        crate_of,
        true,
    ));
    all.push(thing(
        "sack",
        "Sacks",
        vec![range("count", "How many", 1.0, 1.0, 4.0, 1.0), range("tall", "Height", 0.7, 0.4, 1.0, 0.02), range("fill", "How full", 80.0, 20.0, 100.0, 1.0)],
        vec![c("neck", "Neck", &["tied", "open"]), c("what", "Holds", &["grain", "flour", "beans"])],
        sacks,
        true,
    ));
    all.push(thing(
        "basket",
        "Basket",
        vec![range("wide", "Width", 0.46, 0.28, 0.75, 0.02), range("tall", "Height", 0.24, 0.12, 0.5, 0.02), range("oval", "Oval", 1.15, 1.0, 1.8, 0.05)],
        vec![c("handle", "Handle", &["arch", "ears", "none"]), c("fill", "Holds", &["apples", "eggs", "bread", "cabbages", "cloth", "empty"])],
        basket,
        true,
    ));
    all.push(thing(
        "bucket",
        "Bucket",
        vec![range("wide", "Width", 0.34, 0.22, 0.5, 0.02), range("tall", "Height", 0.32, 0.2, 0.5, 0.02), range("age", "Age", 30.0, 0.0, 100.0, 1.0)],
        vec![c("holds", "Holds", &["water", "nothing"]), c("handle", "Handle", &["up", "down"])],
        bucket,
        true,
    ));
}
