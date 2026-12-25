//! A gateway of the town's fence: two posts, two leaves and a little roof.
use super::parts::{slab, tone};
use crate::shapes::seed_or_one;
use crate::shapes::SEASON;
use crate::kinds::{plain_of, range, Choice, Kind, Group};
use crate::roofs::{roof_mats, roof_slope, Slope};
use solid::math::{clamp, fixed, rgb, round, RAD};
use solid::tex::{self as t, Rough, Stone, Wood};
use solid::{BeamOpt, Draw, Kit, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

const LEAVES: [&str; 3] = ["#806548", "#725e4b", "#877058"];

pub(super) fn kind() -> Kind {
    Kind {
        name: "gate",
        label: "Gate",
        group: Group::Houses,
        range: vec![
            range("wide", "Opening", 3.0, 2.2, 4.5, 0.1),
            range("high", "Height", 3.0, 2.6, 4.0, 0.1),
            range("open", "Open", 0.35, 0.0, 1.0, 0.05),
            range("age", "Age and wear", 40.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![
            Choice::new("season", "Season", &SEASON),
            Choice::new("posts", "Posts", &["timber", "stone"]),
            Choice::new("roof", "Roof", &["shingles", "tiles", "thatch", "slate"]),
        ],
        make: gate,
        parts: Some(gate_parts),
    }
}

fn gate(k: &mut Kit, d: &Val, rnd: &mut Draw) {
    let (w, h, wear) = (d.n("wide"), d.n("high"), d.n("age") / 100.0);
    let stone = d.is("posts", "stone");
    let px = w / 2.0 + if stone { 0.27 } else { 0.14 };
    let post = k.mat("#57473a", Stuff::Wood, t::wood(Wood::default()));
    let wood = std::array::from_fn::<usize, 3, _>(|i| k.mat(tone(rgb(LEAVES[i]), 1.0 - wear * 0.08), Stuff::Wood, t::wood(Wood { grain: 1.4, seed: i as f64 * 5.0, ..Wood::default() })));
    let _iron = k.mat("#46423f", Stuff::Metal, None);
    let rock = k.mat("#948b7c", Stuff::Stone, t::stone(Stone { long: 0.34, high: 0.22, ragged: 0.7, ..Stone::default() }));
    let cut = k.mat("#a89f8e", Stuff::Stone, t::rough(Rough { size: 0.1, much: 0.12, ..Rough::default() }));
    let up = BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() };
    for s in [-1.0, 1.0] {
        let x = s * px;
        if stone {
            slab(k, "pillar", rock, x - 0.25, x + 0.25, 0.0, h, -0.25, 0.25);
            let mut y = 0.0;
            let mut i = 0;
            while y < h - 0.2 {
                let q = 0.24 + rnd.next() * 0.07;
                let l = if i & 1 != 0 { 0.3 } else { 0.22 };
                slab(k, "quoin", cut, x + s * (0.262 - l), x + s * 0.262, y + 0.01, h.min(y + q) - 0.01, 0.19, 0.265);
                y += q;
                i += 1;
            }
            slab(k, "capital", cut, x - 0.31, x + 0.31, h, h + 0.12, -0.31, 0.31);
        } else {
            let lean = x + (rnd.next() - 0.5) * 0.04 * wear;
            k.beam("post", post, [x, 0.0, 0.0], [lean, h + 0.12, 0.0], 0.26, 0.26, up);
            slab(k, "base", cut, x - 0.2, x + 0.2, 0.0, 0.2, -0.2, 0.2);
        }
    }
    let top = h + if stone { 0.12 } else { 0.1 };
    let half = px + if stone { 0.34 } else { 0.3 };
    slab(k, "lintel", post, -half, half, top, top + 0.22, -0.15, 0.15);
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.02);
        k.beam("brace", post, [x, h - 0.62, 0.0], [x - s * 0.55, h + 0.14, 0.0], 0.12, 0.14, up);
    }
    // the leaves are their own things (see the gate's parts); the draws stay
    let boards = (round((w / 2.0 - 0.02) / 0.22) as i64).max(4);
    for _ in 0..2 {
        for _ in 0..boards * 3 + 1 {
            rnd.next();
        }
    }
    let kind = d.s("roof");
    let mats = roof_mats(k, kind, d, rnd);
    let pitch = 38.0 * RAD;
    let high = 0.55;
    let (cos, sin) = (pitch.cos(), pitch.sin());
    let ridge = top + 0.22 + high * pitch.tan();
    let l = high / cos;
    let sag = wear * 0.05;
    let ends = half + 0.14;
    for s in [1.0, -1.0] {
        let n = [0.0, cos, s * sin];
        let at = |u: f64, a: f64| [u, ridge - a * sin - sag * (PI * clamp((u + ends) / (2.0 * ends), 0.0, 1.0)).sin(), s * a * cos];
        let slope = Slope {
            at: &at,
            n,
            u0: -ends,
            u1: ends,
            l,
            mats: &mats,
            moss: wear * if s < 0.0 { 1.0 } else { 0.5 },
            worn: wear,
            t: Some(if kind == "thatch" { 0.16 } else { 0.05 }),
            avoid: None,
        };
        roof_slope(k, &slope, rnd);
    }
    let pts = [[-ends, ridge + 0.07 - sag * 0.1, 0.0], [0.0, ridge + 0.07 - sag, 0.0], [ends, ridge + 0.07 - sag * 0.1, 0.0]];
    k.tube("ridge", mats.ridge, &pts, &[if kind == "thatch" { 0.14 } else { 0.075 }], TubeOpt { sides: 8, ..TubeOpt::default() });
    for s in [-1.0, 1.0] {
        let x = s * (half - 0.06);
        k.face("gable", wood[1], &[[x, top + 0.22, high - 0.02], [x, top + 0.22, -high + 0.02], [x, ridge - sag * 0.4, 0.0]], None);
        k.beam("king post", post, [x + s * 0.02, top + 0.2, 0.0], [x + s * 0.02, ridge - 0.06, 0.0], 0.09, 0.09, up);
    }
}

/// The two leaves of a gate.
pub fn gate_parts(t: &Val) -> Vec<Val> {
    let d = plain_of("gate").with(t);
    let wear = d.n("age") / 100.0;
    let lw = d.n("wide") / 2.0 - 0.02;
    let lh = (d.n("high") - 0.95).min(2.4);
    let seed = d.n("seed");
    let seed = seed_or_one(seed);
    [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            let left = s < 0.0;
            let mut v = Val::map();
            v.set("kind", "door").set("name", if left { "left leaf" } else { "right leaf" }).set("at", [s * d.n("wide") / 2.0, 0.07, -0.066]).set("turn", 0.0);
            v.set("seed", seed * 13.0 + 4.0 + if left { 0.0 } else { 1.0 }).set("wide", fixed(lw, 3)).set("high", fixed(lh, 3));
            v.set("hinge", if left { "left" } else { "right" }).set("style", "gate").set("open", d.at("open").clone());
            let coats: Vec<Val> = LEAVES.iter().map(|c| Val::from(tone(rgb(c), 1.0 - wear * 0.08).map(round))).collect();
            v.set("coats", Val::List(coats)).set("grain", 1.4).set("wear", wear);
            v
        })
        .collect()
}
