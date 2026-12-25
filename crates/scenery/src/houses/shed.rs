//! A shed: a lean-to of boards, high at the back.
use super::parts::{slab, tone};
use crate::shapes::seed_or_one;
use crate::shapes::SEASON;
use crate::kinds::{plain_of, range, Choice, Kind, Group};
use crate::roofs::{roof_mats, roof_slope, Slope};
use solid::math::{add, clamp, fixed, mul, rgb, round, TAU};
use solid::tex::{self as t, Rough, Wood};
use solid::{BeamOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt, Turn, Val};
use std::f64::consts::PI;

const BOARDS: [&str; 3] = ["#866a4c", "#77624d", "#8d7a62"];

pub(super) fn kind() -> Kind {
    Kind {
        name: "shed",
        label: "Shed",
        group: Group::Houses,
        range: vec![
            range("open", "Door open", 0.0, 0.0, 1.0, 0.05),
            range("wide", "Width", 2.6, 1.6, 5.0, 0.1),
            range("deep", "Depth", 1.8, 1.2, 3.5, 0.1),
            range("high", "Height at the front", 2.0, 1.7, 2.8, 0.05),
            range("age", "Age and wear", 45.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![
            Choice::new("season", "Season", &SEASON),
            Choice::new("front", "Front", &["open", "door"]),
            Choice::new("roof", "Roof", &["shingles", "thatch", "tiles", "slate"]),
        ],
        make: shed,
        parts: Some(shed_parts),
    }
}

/// Where a board goes: from a to b, from low to high, of a wood, set out or in by j.
type Place<'a> = &'a mut dyn FnMut(&mut Kit, [f64; 4], usize, f64);

/// Boards one by one, none as long or as straight as its neighbour.
#[allow(clippy::too_many_arguments)]
fn boards(k: &mut Kit, rnd: &mut Draw, wood: &[usize; 3], wear: f64, from: f64, len: f64, place: Place, high: &dyn Fn(f64) -> f64) {
    let mut x = from;
    while x < from + len - 0.03 {
        let b = (from + len - x).min(0.14 + rnd.next() * 0.1);
        let h = high(x + b / 2.0) - rnd.next() * 0.05 - 0.03;
        let low = 0.02 + rnd.next() * 0.07 * wear;
        let m = *rnd.of(wood);
        let j = (rnd.next() - 0.5) * 0.012;
        place(k, [x + 0.006, x + b - 0.004, low, h], m, j);
        x += b;
    }
}

fn shed(k: &mut Kit, d: &Val, rnd: &mut Draw) {
    let (w, dp, wear) = (d.n("wide"), d.n("deep"), d.n("age") / 100.0);
    let front = d.n("high");
    let back = front + dp * 0.34;
    let e = 0.28;
    let wood = std::array::from_fn::<usize, 3, _>(|i| k.mat(tone(rgb(BOARDS[i]), 1.0 - wear * 0.08), Stuff::Wood, t::wood(Wood { grain: 1.5, seed: i as f64 * 7.0, ..Wood::default() })));
    let post = k.mat("#5a4a3a", Stuff::Wood, t::wood(Wood::default()));
    let _iron = k.mat("#46423f", Stuff::Metal, None);
    let earth = k.mat("#75634c", Stuff::Earth, t::rough(Rough { size: 0.15, much: 0.2, ..Rough::default() }));
    let stone = k.mat("#8f877a", Stuff::Stone, t::rough(Rough { size: 0.1, much: 0.15, ..Rough::default() }));
    let ends = k.mat("#b39268", Stuff::Wood, t::rough(Rough { size: 0.03, much: 0.2, ..Rough::default() }));
    let pitch = ((back - front) / dp).atan();
    let (cos, sin) = (pitch.cos(), pitch.sin());
    let (x0, x1, z0, z1) = (-w / 2.0, w / 2.0, -dp / 2.0, dp / 2.0);
    let top_at = |z: f64| back - (z - z0) * (back - front) / dp;
    slab(k, "floor", earth, x0, x1, 0.0, 0.04, z0, z1);
    let up = BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() };
    for x in [x0 + 0.07, x1 - 0.07] {
        for z in [z0 + 0.07, z1 - 0.07] {
            let lean = x + (rnd.next() - 0.5) * 0.03 * wear;
            k.beam("post", post, [lean, 0.08, z], [x, top_at(z), z], 0.13, 0.13, up);
            slab(k, "pad", stone, x - 0.12, x + 0.12, 0.0, 0.1, z - 0.12, z + 0.12);
        }
    }
    for z in [z0 + 0.07, z1 - 0.07] {
        k.beam("plate", post, [x0 - 0.05, top_at(z) - 0.07, z], [x1 + 0.05, top_at(z) - 0.07, z], 0.11, 0.12, BeamOpt::default());
    }
    boards(k, rnd, &wood, wear, x0, w, &mut |k, [a, b, l, h], m, j| slab(k, "board", m, a, b, l, h, z0 - 0.03 + j, z0 + j), &|_| back - 0.08);
    for s in [-1.0, 1.0] {
        boards(
            k,
            rnd,
            &wood,
            wear,
            z0,
            dp,
            &mut |k, [a, b, l, h], m, j| {
                let x = s * (w / 2.0) + j;
                k.at([x, 0.0, 0.0], Turn::Y(90.0), |k| slab(k, "board", m, -b, -a, l, h - 0.04, if s < 0.0 { -0.03 } else { 0.0 }, if s < 0.0 { 0.0 } else { 0.03 }));
            },
            &top_at,
        );
    }
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 + 0.045);
        k.beam("rail", post, [x, 0.5, z0], [x, 0.5, z1], 0.035, 0.1, BeamOpt::default());
        k.beam("rail", post, [x, 0.55, z0 + 0.05], [x, top_at(z1) - 0.3, z1 - 0.05], 0.028, 0.09, BeamOpt::default());
    }
    if d.is("front", "door") {
        let dw = 1.0f64.min(w - 0.7);
        let h = front - 0.2;
        let place: Place = &mut |k, [a, b, l, hh], m, j| {
            for [p, q] in [[a, b.min(-dw / 2.0 - 0.02)], [a.max(dw / 2.0 + 0.02), b]] {
                if q - p > 0.03 {
                    slab(k, "board", m, p, q, l, hh, z1 + j, z1 + 0.03 + j);
                }
            }
        };
        boards(k, rnd, &wood, wear, x0, w, place, &|_| front - 0.08);
        slab(k, "door head", post, -dw / 2.0 - 0.06, dw / 2.0 + 0.06, h + 0.05, front - 0.08, z1 - 0.01, z1 + 0.034);
        // the leaf is its own thing (see the shed's parts); the draws stay
        for _ in 0..9 {
            rnd.next();
        }
    } else {
        // open: firewood stacked at the back
        let r = 0.075;
        for row in 0..6 {
            let rf = f64::from(row);
            let mut x = x0 + 0.18 + f64::from(row & 1) * r;
            while x < x0 + w * 0.62 {
                let here = x;
                x += r * 2.02;
                if row > 2 && rnd.is(0.18 * (rf - 2.0)) {
                    continue;
                }
                let y = 0.04 + r + rf * r * 1.76;
                let l = 0.42 + rnd.next() * 0.14;
                let m = *rnd.of(&wood);
                let rr = r * (0.85 + rnd.next() * 0.14);
                k.tube("wood", m, &[[here, y, z0 + 0.04], [here, y, z0 + 0.04 + l]], &[rr], TubeOpt { sides: 7, cap: false });
                let end: Vec<[f64; 3]> = (0..7)
                    .map(|i| {
                        let g = f64::from(i) / 7.0 * TAU;
                        [here + g.sin() * rr, y + g.cos() * rr, z0 + 0.04 + l]
                    })
                    .collect();
                k.face("wood end", ends, &end, None);
            }
        }
        k.lathe("block", post, [w * 0.26, 0.04, 0.1], &[[0.2, 0.0], [0.17, 0.36], [0.0, 0.37]], LatheOpt { sides: 10, ..LatheOpt::default() });
    }
    let kind = d.s("roof");
    let mats = roof_mats(k, kind, d, rnd);
    let l = (dp + e * 2.0) / cos;
    let n = [0.0, cos, sin];
    let sag = wear * 0.05;
    let lift = 0.02;
    let at = |u: f64, a: f64| [u, top_at(z0 - e) + lift - a * sin - sag * (PI * clamp((u - x0) / w, 0.0, 1.0)).sin() * 0.6, z0 - e + a * cos];
    let slope = Slope { at: &at, n, u0: x0 - 0.22, u1: x1 + 0.22, l, mats: &mats, moss: wear, worn: wear, t: Some(if kind == "thatch" { 0.2 } else { 0.06 }), avoid: None };
    roof_slope(k, &slope, rnd);
    let mut u = x0 + 0.2;
    while u < x1 {
        k.beam("rafter", post, add(at(u, 0.05), mul(n, -0.045)), add(at(u, l - 0.08), mul(n, -0.045)), 0.07, 0.09, BeamOpt { up: n, ..BeamOpt::default() });
        u += 0.6;
    }
}

/// The door of a shed that has one.
pub fn shed_parts(t: &Val) -> Vec<Val> {
    let d = plain_of("shed").with(t);
    if !d.is("front", "door") {
        return Vec::new();
    }
    let dw = 1.0f64.min(d.n("wide") - 0.7);
    let wear = d.n("age") / 100.0;
    let seed = d.n("seed");
    let mut v = Val::map();
    v.set("kind", "door").set("name", "door").set("at", [-dw / 2.0, 0.04, d.n("deep") / 2.0 + 0.082]).set("turn", 0.0);
    v.set("seed", seed_or_one(seed) * 13.0 + 3.0).set("wide", dw).set("high", fixed(d.n("high") - 0.2, 3));
    v.set("hinge", "left").set("style", "shed");
    match t.at("open") {
        Val::Null => v.set("open", 0.0),
        open => v.set("open", open.clone()),
    };
    let coats: Vec<Val> = BOARDS.iter().map(|c| Val::from(tone(rgb(c), 1.0 - wear * 0.08).map(round))).collect();
    v.set("coats", Val::List(coats)).set("grain", 1.5).set("wear", wear);
    vec![v]
}
