//! Sacks, baskets, buckets, plain crates and small casks: the holders that several kinds set down.
use super::parts::{disc, hoop, iron, kept, rope, staves, water, wood};
use crate::goods::blendc;
use solid::math::{clamp, noise, round, step, TAU, V3};
use solid::mesh;
use solid::tex::{self, seen_at, Rough};
use solid::{BallOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt};
use std::f64::consts::PI;

/// A sack to be built: how full (0 to 1), whether rolled open, the colour of what it holds and of its cloth.
pub(crate) struct Sack<'a> {
    pub fill: f64,
    pub open: bool,
    pub what: &'a str,
    pub col: &'a str,
}

/// A sack `high` tall and of the radius `big`, standing at the origin.
pub(crate) fn sack_at(k: &mut Kit, r: &mut Draw, high: f64, big: f64, o: Sack) {
    let col = o.col;
    let s0 = r.next() * 9.0;
    let weave = mesh::tex(|u, w, q| {
        let cross = (((u * 110.0) % 1.0 + 1.0) % 1.0 < 0.4) != (((w * 110.0) % 1.0 + 1.0) % 1.0 < 0.4);
        q.l += (noise(u * 2.2 + 1.0, w * 9.0) - 0.5) * 0.14 + if cross { 0.1 } else { -0.08 } * seen_at(0.012, q.px);
        if (u - 0.12).abs() < 0.004 {
            q.l -= 0.22;
        }
        let c = noise(u * 24.0 + noise(w * 4.0, u * 3.0) * 2.0, w * 3.0);
        if c < 0.3 {
            q.l -= 0.24;
        } else if c > 0.72 {
            q.l += 0.14;
        }
    });
    let cloth = kept(k, col, Stuff::Cloth, weave, "sack");
    let fill = o.fill;
    // foot flat, belly heavy, then the neck: tied with a ruffle, or rolled open
    let prof: &[[f64; 2]] = if o.open {
        &[[0.0, 0.0], [0.82, 0.004], [1.02, 0.12], [1.05, 0.3], [0.98, 0.55], [0.9, 0.72], [0.88, 0.84], [0.96, 0.86], [0.93, 0.9], [0.82, 0.86]]
    } else {
        &[[0.0, 0.0], [0.82, 0.004], [1.02, 0.12], [1.06, 0.3], [0.96, 0.52], [0.76, 0.7], [0.42, 0.83], [0.24, 0.88], [0.3, 0.93], [0.46, 1.0]]
    };
    let lean = r.within(-0.08, 0.08);
    let fold = r.within(0.08, 0.15);
    let bend = |h: f64| lean * big * h * h * 3.0;
    let last = prof.len() - 1;
    let row = |s: f64| round(s * last as f64) as usize;
    let at = |s: f64, t: f64| {
        let i = row(s);
        let [pr, ph] = prof[i];
        let a = t * TAU;
        let crease = 1.0 + ((a * 7.0 + s0 + ph * 4.0).sin() + 0.6 * (a * 11.0 - s0 * 2.0 - ph * 9.0).sin()) * fold * (0.35 * step(0.05, 0.3, ph) + 0.65 * step(0.45, 0.85, ph))
            + (noise(a.sin() * 2.0 + s0, a.cos() * 2.0 + ph * 5.0) - 0.5) * 0.2 * step(0.02, 0.3, ph);
        let ruffle = if !o.open && i == last { (a * 5.0 + s0).sin() * 0.035 } else { 0.0 };
        let sag = 1.0 + (1.0 - fill) * 0.18 * if ph < 0.35 { 1.0 } else { -1.0 } * step(0.02, 0.2, ph);
        [a.sin() * big * pr * crease * sag + bend(ph), (ph * high * if ph > 0.4 { 0.75 + 0.25 * fill } else { 1.0 } + ruffle * high).max(0.0), a.cos() * big * pr * crease * sag * 0.86]
    };
    let uv = |s: f64, t: f64| [t * TAU * big, prof[row(s)][1] * high];
    k.sheet("sack", cloth, last, 22, at, SheetOpt { uv: Some(&uv), closed: true, out: None });
    let top = 0.75 + 0.25 * fill;
    if o.open {
        let held = |k: &mut Kit| kept(k, o.what, Stuff::Cloth, tex::rough(Rough { size: 0.014, much: 0.5, seed: 0.0 }), "grain");
        let mat = held(k);
        disc(k, "grain", mat, high * 0.855 * top, big * 0.8, 18, bend(0.86), 0.0);
        for _ in 0..10 {
            let a = r.next() * TAU;
            let q = r.next() * big * 0.55;
            let mat = held(k);
            let p = [a.sin() * q + bend(0.86), high * 0.855 * top, a.cos() * q * 0.86];
            k.ball("lump", mat, p, [big * 0.2, big * 0.1, big * 0.2], BallOpt { rows: 3, sides: 6, to: 0.6, ..BallOpt::default() });
        }
    } else {
        let y = high * 0.885 * top;
        let x = bend(0.88);
        let tie: Vec<V3> = (0..13)
            .map(|i| {
                let a = f64::from(i) / 12.0 * TAU;
                [x + a.sin() * big * 0.27, y + (a * 2.0).sin() * 0.005, a.cos() * big * 0.24]
            })
            .collect();
        let mat = rope(k);
        k.tube("tie", mat, &tie, &[0.011], TubeOpt { sides: 5, cap: false });
        let mat = kept(k, &blendc(col, "#4a3a26", 0.45), Stuff::Cloth, None, "mouth");
        disc(k, "mouth", mat, high * 0.965 * top, big * 0.4, 12, bend(1.0), 0.0);
        let mat = rope(k);
        let end = [[x, y, big * 0.25], [x + big * 0.12, y - high * 0.08, big * 0.42], [x + big * 0.1, y - high * 0.17, big * 0.55]];
        k.tube("end", mat, &end, &[0.008], TubeOpt { sides: 4, ..TubeOpt::default() });
    }
}

/// A basket to be built: how much longer than deep, its handle (`arch`, `ears`, `none`) and its colour.
pub(crate) struct Basket<'a> {
    pub oval: f64,
    pub handle: &'a str,
    pub col: &'a str,
}

/// A basket woven round stakes with a thick rim, of the radius `big` and `high` tall.
pub(crate) fn basket_at(k: &mut Kit, big: f64, high: f64, o: Basket) {
    let col = o.col;
    let weft = || {
        mesh::tex(|u, w, q| {
            let row = (w / 0.022).floor();
            let x = u / 0.038 + (row as i64 & 1) as f64;
            let f = x - x.floor();
            let fy = w / 0.022 - row;
            let f2 = seen_at(0.02, q.px);
            q.l += (if x.floor() as i64 & 1 != 0 { 0.16 } else { -0.14 } + if fy < 0.18 { -0.34 } else { 0.0 } + if f < 0.1 { -0.25 } else { 0.0 }) * f2 + (noise(u * 9.0, w * 40.0) - 0.5) * 0.2;
        })
    };
    let outer = kept(k, col, Stuff::Wood, weft(), "weave");
    let dark = kept(k, &blendc(col, "#2b1d10", 0.4), Stuff::Wood, weft(), "weavein");
    let twist = mesh::tex(|u, w, q| {
        if ((u * 26.0 + w * 30.0) % 1.0 + 1.0) % 1.0 < 0.3 && q.px < 0.01 {
            q.l -= 0.3;
        }
    });
    let rim = kept(k, &blendc(col, "#4a3018", 0.25), Stuff::Wood, twist, "rim");
    let ov = o.oval;
    let wall = |k: &mut Kit, name: &str, mat: usize, prof: &[[f64; 2]]| {
        let last = prof.len() - 1;
        let row = |s: f64| round(s * last as f64) as usize;
        let at = |s: f64, t: f64| {
            let [pr, ph] = prof[row(s)];
            let a = t * TAU;
            let wob = 1.0 + (a * 11.0).sin() * 0.012 + (noise(a * 3.0, ph * 9.0) - 0.5) * 0.04;
            [a.sin() * pr * big * ov * wob, ph * high, a.cos() * pr * big * wob]
        };
        let uv = |s: f64, t: f64| [t * TAU * big, prof[row(s)][1] * high];
        k.sheet(name, mat, last, 14, at, SheetOpt { uv: Some(&uv), closed: true, out: None });
    };
    wall(k, "basket", outer, &[[0.0, 0.02], [0.7, 0.0], [0.84, 0.22], [0.95, 0.6], [1.0, 1.0]]);
    wall(k, "inside", dark, &[[0.94, 1.0], [0.86, 0.55], [0.72, 0.12], [0.0, 0.1]]);
    for (y, s, thick) in [(high, 0.975, 0.018), (0.015, 0.72, 0.012)] {
        let ring: Vec<V3> = (0..15)
            .map(|i| {
                let a = f64::from(i) / 14.0 * TAU;
                [a.sin() * big * s * ov, y, a.cos() * big * s]
            })
            .collect();
        k.tube("rim", rim, &ring, &[thick], TubeOpt { sides: 4, cap: false });
    }
    if o.handle == "arch" {
        let arch: Vec<V3> = (0..11)
            .map(|i| {
                let a = (f64::from(i) / 10.0 - 0.5) * PI;
                [a.sin() * big * ov * 0.98, high + a.cos() * big * 1.05, 0.0]
            })
            .collect();
        k.tube("handle", rim, &arch, &[0.016], TubeOpt { sides: 6, ..TubeOpt::default() });
    }
    if o.handle == "ears" {
        for s in [-1.0, 1.0] {
            let ear: Vec<V3> = (0..7)
                .map(|i| {
                    let a = f64::from(i) / 6.0 * PI;
                    [s * (big * ov * 0.97 + a.sin() * big * 0.2), high - 0.01 + a.sin() * 0.025, -a.cos() * big * 0.3]
                })
                .collect();
            k.tube("ear", rim, &ear, &[0.013], TubeOpt { sides: 5, ..TubeOpt::default() });
        }
    }
}

/// A bucket to be built: the colour of its staves, whether it holds water and whether the bail stands up.
pub(crate) struct Bucket<'a> {
    pub col: &'a str,
    pub water: bool,
    pub up: bool,
}

/// A bucket of the radius `big` at the rim and `high` tall.
pub(crate) fn bucket_at(k: &mut Kit, big: f64, high: f64, o: Bucket) {
    let w = staves(k, o.col, TAU * big / 12.0, 2.0);
    let outer = [[0.0, 0.02], [big * 0.74, 0.02], [big * 0.74, 0.0], [big * 0.82, 0.0], [big, high], [big * 0.88, high], [big * 0.86, high - 0.02]];
    let fourteen = LatheOpt { sides: 14, ..LatheOpt::default() };
    k.lathe("bucket", w, [0.0; 3], &outer, fourteen);
    let inner = kept(k, "#5b432e", Stuff::Wood, None, "in");
    k.lathe("inside", inner, [0.0; 3], &[[big * 0.86, high - 0.02], [big * 0.76, high * 0.12], [0.0, high * 0.12]], fourteen);
    if o.water {
        let mat = water(k);
        disc(k, "water", mat, high * 0.82, big * 0.85, 14, 0.0, 0.0);
    }
    for t in [0.14, 0.74] {
        // the mock-up adds `.08/H*0` to `t`, which is nothing
        hoop(k, high * t, big * (0.82 + 0.18 * t) + 0.004, 0.025, 14);
    }
    for s in [-1.0, 1.0] {
        k.block("ear", w, [s * big * 0.935, high - 0.012, 0.0], [0.022, 0.07, 0.05], BoxOpt::default());
    }
    let up = o.up;
    let bail: Vec<V3> = (0..11)
        .map(|i| {
            let a = (f64::from(i) / 10.0 - 0.5) * PI;
            let out = a.cos() * big * 1.05;
            let flare = if i == 0 {
                -0.016
            } else if i == 10 {
                0.016
            } else {
                0.0
            };
            [a.sin() * big * 0.96 + flare, high + 0.04 + if up { out } else { -out * 0.55 }, if up { 0.0 } else { a.cos().powf(0.6) * big * 1.14 }]
        })
        .collect();
    let mat = iron(k);
    k.tube("bail", mat, &bail, &[0.006], TubeOpt { sides: 5, ..TubeOpt::default() });
    if up {
        let mat = wood(k, "pine", 0.0);
        let grip = [[-big * 0.3, high + 0.04 + big * 1.01, 0.0], [big * 0.3, high + 0.04 + big * 1.01, 0.0]];
        k.tube("grip", mat, &grip, &[0.014], TubeOpt { sides: 6, ..TubeOpt::default() });
    }
}

/// A plain crate, for piles.
pub(crate) fn crate_box(k: &mut Kit, r: &mut Draw, long: f64, deep: f64, high: f64, shut: bool) {
    let tone = *r.of(&["pine", "oak", "weathered"]);
    let mat = wood(k, tone, 0.0);
    let dk = wood(k, "dark", 0.0);
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            k.block("post", dk, [x * (long / 2.0 - 0.026), 0.0, z * (deep / 2.0 - 0.026)], [0.036, high - 0.004, 0.036], BoxOpt::default());
        }
    }
    for i in 0..3 {
        let i = f64::from(i);
        for s in [-1.0, 1.0] {
            let shift = r.next() * 5.0;
            k.block("slat", mat, [0.0, i * high / 3.0, s * (deep / 2.0 - 0.007)], [long, high / 3.0 - 0.016, 0.014], BoxOpt { shift, ..BoxOpt::default() });
            let shift = r.next() * 5.0;
            k.block("slat", mat, [s * (long / 2.0 - 0.007), i * high / 3.0 + 0.001, 0.0], [0.012, high / 3.0 - 0.018, deep - 0.03], BoxOpt { shift, ..BoxOpt::default() });
        }
    }
    if shut {
        for i in 0..3 {
            let shift = r.next() * 5.0;
            k.block("lid", mat, [(f64::from(i) - 1.0) * long / 3.0, high, 0.0], [long / 3.0 - 0.008, 0.022, deep + 0.01], BoxOpt { shift, ..BoxOpt::default() });
        }
    } else {
        k.block("floor", dk, [0.0, 0.012, 0.0], [long - 0.04, 0.018, deep - 0.04], BoxOpt::default());
    }
}

/// A small cask of the radius `big` and `high` tall, for piles.
pub(crate) fn small_cask(k: &mut Kit, r: &mut Draw, big: f64, high: f64) {
    let col = *r.of(&["#8a6340", "#74543a", "#97764c"]);
    let w = staves(k, col, TAU * big / 14.0, 1.0);
    let profile = [
        [0.0, 0.0],
        [big * 0.8, 0.0],
        [big * 0.93, high * 0.22],
        [big, high * 0.5],
        [big * 0.93, high * 0.78],
        [big * 0.8, high],
        [big * 0.72, high],
        [big * 0.72, high - 0.03],
        [0.0, high - 0.03],
    ];
    k.lathe("barrel", w, [0.0; 3], &profile, LatheOpt { sides: 14, ..LatheOpt::default() });
    for t in [0.1, 0.3, 0.68, 0.88] {
        let at = clamp(t + if t > 0.5 { 0.02 } else { -0.02 }, 0.0, 1.0);
        hoop(k, high * t - 0.015, big * (0.8 + 0.2 * (PI * at).sin()), 0.03, 14);
    }
}
