//! Things of a yard: the fence, the woodpile and the chopping block.
use crate::goods::{blendc, on_round, on_top};
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::{kept, log, pick, wood, wood_colour};
use crate::street::thing;
use solid::math::{mix, noise, round, TAU, V3};
use solid::mesh;
use solid::tex::{self, seen_at, Rough, Wood};
use solid::{BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// A board with a slanted, broken or pointed top, its foot at the origin.
#[allow(clippy::too_many_arguments)]
fn pale(k: &mut Kit, m: usize, w: f64, h: f64, t: f64, tip_l: f64, tip_r: f64, point: bool) {
    let a = w / 2.0;
    let outline: Vec<[f64; 2]> = if point {
        vec![[-a, 0.0], [a, 0.0], [a, h - tip_r], [0.0, h], [-a, h - tip_l]]
    } else {
        vec![[-a, 0.0], [a, 0.0], [a, h - tip_r], [-a, h - tip_l]]
    };
    let n = outline.len();
    for s in [1.0, -1.0] {
        let mut q: Vec<V3> = outline.iter().map(|p| [p[0], p[1], s * t / 2.0]).collect();
        if s < 0.0 {
            q.reverse();
        }
        let uv: Vec<[f64; 2]> = q.iter().map(|p| [p[1], p[0]]).collect();
        k.face("pale", m, &q, Some(&uv));
    }
    for i in 0..n {
        let (p, q) = (outline[i], outline[(i + 1) % n]);
        k.face("edge", m, &[[p[0], p[1], -t / 2.0], [q[0], q[1], -t / 2.0], [q[0], q[1], t / 2.0], [p[0], p[1], t / 2.0]], None);
    }
}

/// A grey wood of one of three tones for a fence.
fn fence_tone(k: &mut Kit, r: &mut Draw, age: f64) -> usize {
    let name = *r.of(&["oak", "weathered", "pine"]);
    let col = blendc(wood_colour(name), "#80786a", age * 0.6);
    wood(k, &col, age * 0.5)
}

/// Stakes with withies woven round them.
fn wattle(k: &mut Kit, r: &mut Draw, long: f64, high: f64, age: f64, post: usize) {
    let ns = round(long / 0.34).max(3.0);
    let gap = long / ns;
    let ns = ns as usize;
    for i in 0..=ns {
        let x = -long / 2.0 + i as f64 * gap;
        let h = high * r.within(0.95, 1.12);
        let x1 = x + r.within(-0.02, 0.02);
        let z1 = r.within(-0.01, 0.01);
        let x2 = x + r.within(-0.04, 0.04);
        let z2 = r.within(-0.03, 0.03) * age;
        k.tube(
            "stake",
            post,
            &[[x, 0.0, 0.0], [x1, h * 0.6, z1], [x2, h, z2]],
            &[0.032, 0.028, 0.022],
            TubeOpt { sides: 6, ..TubeOpt::default() },
        );
    }
    let rows = ((high - 0.08) / 0.052).floor() as i64;
    for j in 0..rows {
        let miss = j > rows - 3 && r.is(age * 0.6);
        let x0 = -long / 2.0 - r.within(0.0, 0.08);
        let x1 = if miss { r.within(-long / 4.0, long / 4.0) } else { long / 2.0 + r.within(0.0, 0.08) };
        let which = (r.next() * 4.0) as usize;
        let col = ["#8a6c48", "#76593b", "#9a7b52", "#6b5138"][which];
        let weave = mesh::tex(|u, w, q| q.l += (noise(u * 25.0, w * 90.0) - 0.5) * 0.3 * seen_at(0.03, q.px) + (noise(u * 3.0, w * 9.0) - 0.5) * 0.2);
        let m = kept(k, col, Stuff::Bark, weave, &format!("withy{which}"));
        let pts: Vec<V3> = (0..ns * 2 + 3)
            .map(|i| {
                let x = mix(x0, x1, i as f64 / (ns * 2 + 2) as f64);
                let ph = (x + long / 2.0) / gap;
                [x, 0.07 + j as f64 * 0.052 + r.within(-0.008, 0.008), ((ph + 0.5 + (j & 1) as f64) * PI).sin() * 0.04]
            })
            .collect();
        let thick = r.within(0.019, 0.027);
        k.tube("withy", m, &pts, &[thick], TubeOpt { sides: 4, ..TubeOpt::default() });
    }
}

/// A fence of pales, of rails or of wattle.
fn fence(k: &mut Kit, d: &Val, r: &mut Draw) {
    let sort = pick(r, d.s("sort"), &["pales", "rails", "wattle"]);
    let (long, high, age) = (d.n("long"), d.n("tall"), d.n("age") / 100.0);
    let season = d.s("season");
    let post = wood(k, "dark", age);
    let n = round(long / 1.5).max(1.0);
    let step = long / n;
    let n = n as usize;
    if sort == "wattle" {
        wattle(k, r, long, high, age, post);
    } else {
        let pales = sort == "pales";
        let upright = BeamOpt {
            up: [0.0, 0.0, 1.0],
            ..BeamOpt::default()
        };
        for i in 0..=n {
            let x = -long / 2.0 + i as f64 * step;
            let z = if pales { -0.065 } else { 0.0 };
            let h = high * if pales { 0.95 } else { 1.05 } * r.within(0.95, 1.05);
            let lx = r.within(-0.05, 0.05) * age;
            let lz = r.within(-0.04, 0.04) * age;
            k.beam("post", post, [x, 0.0, z], [x + lx, h, z + lz], 0.1, 0.09, upright);
            on_top(k, r, season, [x + lx, h, z + lz], 0.1, 0.09, Some(0.06));
        }
        if pales {
            for y in [high * 0.22, high * 0.7] {
                for i in 0..n {
                    let x = -long / 2.0 + i as f64 * step;
                    let y0 = y + r.within(-0.02, 0.02);
                    let y1 = y + r.within(-0.02, 0.02);
                    k.beam("rail", post, [x, y0, -0.012], [x + step, y1, -0.012], 0.03, 0.075, BeamOpt::default());
                    on_top(k, r, season, [x + step / 2.0, y + 0.04, -0.012], step - 0.1, 0.04, Some(0.035));
                }
            }
            let c = round(long / 0.14);
            let w = long / c;
            for i in 0..c as usize {
                let gone = r.is(age * 0.14);
                let broke = !gone && r.is(age * 0.18);
                let x = -long / 2.0 + (i as f64 + 0.5) * w;
                if gone {
                    continue;
                }
                let y = r.within(0.03, 0.07);
                let z = 0.018 + r.within(-0.003, 0.003);
                let tx = r.within(-3.0, 3.0) * age;
                let ty = r.within(-5.0, 5.0) * age;
                let mut tz = r.within(-5.0, 5.0) * age;
                tz += if r.is(age * 0.08) { r.within(-14.0, 14.0) } else { 0.0 };
                k.at([x, y, z], [tx, ty, tz], |k| {
                    let m = fence_tone(k, r, age);
                    let pw = w * r.within(0.62, 0.82);
                    let ph = (high - 0.07) * if broke { r.within(0.45, 0.75) } else { r.within(0.93, 1.03) };
                    let tl = if broke { r.within(0.0, 0.15) } else { 0.06 };
                    let tr = if broke { r.within(0.0, 0.15) } else { 0.06 };
                    pale(k, m, pw, ph, 0.022, tl, tr, !broke);
                });
            }
        } else {
            for y in [high * 0.34, high * 0.62, high * 0.9] {
                for i in 0..n {
                    let x = -long / 2.0 + i as f64 * step;
                    let z = if i & 1 == 1 { 0.058 } else { -0.058 };
                    if r.is(age * 0.12) {
                        let far = x + step * r.within(0.55, 0.8);
                        log(k, [x + 0.03, y, z], [far, 0.05, z + 0.14], 0.04, 6, "#806448");
                        continue;
                    }
                    let y0 = y + r.within(-0.035, 0.035);
                    let y1 = y + r.within(-0.035, 0.035);
                    let thick = r.within(0.034, 0.047);
                    let col = *r.of(&["#806448", "#6e5640", "#8c7052"]);
                    log(k, [x - 0.08, y0, z], [x + step + 0.08, y1, z], thick, 6, col);
                    if y > high * 0.85 {
                        on_top(k, r, season, [x + step / 2.0, y + 0.04, z], step - 0.06, 0.07, Some(0.05));
                    }
                }
            }
        }
    }
    if season != "summer" && sort != "rails" {
        let wattled = sort == "wattle";
        let p = [0.0, if wattled { high * 0.93 } else { high * 0.9 }, if wattled { 0.0 } else { 0.02 }];
        on_top(k, r, season, p, long, 0.07, Some(0.045));
    }
}

/// Split logs stacked between four posts, with a cover of boards.
fn woodpile(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (long, high, big) = (d.n("long"), d.n("tall"), d.n("logs"));
    let season = d.s("season");
    let len = 0.5;
    let w = wood(k, "dark", 0.4);
    for z in [-len * 0.3, len * 0.3] {
        log(k, [-long / 2.0 - 0.04, 0.045, z], [long / 2.0 + 0.04, 0.045, z], 0.045, 6, "#5f4a35");
    }
    let mut y = 0.09 + big * 0.9;
    let mut row: i64 = 0;
    while y + big * 0.6 < high {
        let n = ((long - 0.06) / (big * 2.02)).floor() - (row & 1) as f64;
        let x0 = -(n - 1.0) * big * 1.01;
        let mut i = 0.0;
        while i < n {
            let at = i;
            i += 1.0;
            if y > high - big * 2.6 && r.is(0.25) {
                continue;
            }
            let kind = if d.is("timber", "mixed") { *r.of(&["birch", "oak", "pine", "oak"]) } else { d.s("timber") };
            let z = r.within(-0.04, 0.04);
            let rr = big * r.within(0.82, 1.04);
            let x = x0 + at * big * 2.02 + r.within(-0.01, 0.01);
            let ya = y + r.within(-0.01, 0.01);
            let xb = x + r.within(-0.012, 0.012);
            let yb = y + r.within(-0.01, 0.01);
            let col = match kind {
                "birch" => "#c9c0ad",
                "oak" => "#6b5036",
                _ => "#8c5f3d",
            };
            log(k, [x, ya, -len / 2.0 + z], [xb, yb, len / 2.0 + z], rr, 7, col);
        }
        row += 1;
        y += big * 1.72;
    }
    for s in [-1.0, 1.0] {
        for z in [-len * 0.3, len * 0.3] {
            let o = BeamOpt {
                up: [0.0, 0.0, 1.0],
                ..BeamOpt::default()
            };
            k.beam("post", w, [s * (long / 2.0 + 0.01), 0.0, z], [s * (long / 2.0 + 0.03), high + 0.04, z], 0.055, 0.055, o);
        }
    }
    if d.is("roof", "boards") {
        k.at([0.0, high + 0.09, 0.0], [9.0, 0.0, 0.0], |k| {
            for s in [-1.0, 1.0] {
                k.block("batten", w, [s * (long / 2.0 + 0.02), -0.04, 0.0], [0.06, 0.04, len + 0.06], BoxOpt::default());
            }
            let n = round((long + 0.2) / 0.16);
            for i in 0..n as usize {
                let tone = *r.of(&["weathered", "oak"]);
                let m = wood(k, tone, 0.5);
                let p = [(i as f64 - (n - 1.0) / 2.0) * (long + 0.22) / n, 0.002 * (i & 1) as f64, r.within(-0.03, 0.03)];
                let turn = r.within(-1.5, 1.5).into();
                k.block("board", m, p, [(long + 0.22) / n - 0.008, 0.025, len + 0.2], BoxOpt { turn, ..BoxOpt::default() });
            }
            on_top(k, r, season, [0.0, 0.027, 0.0], long + 0.2, len + 0.18, None);
        });
    } else {
        on_top(k, r, season, [0.0, high - big, 0.0], long - 0.1, len - 0.04, None);
    }
    for _ in 0..5 {
        let x = r.within(-long / 2.0, long / 2.0);
        let z = len / 2.0 + r.within(0.08, 0.3);
        let a = r.within(-0.6, 0.6);
        log(k, [x, 0.028, z], [x + a.cos() * 0.22, 0.028, z + a.sin() * 0.22], 0.028, 5, "#9a7048");
    }
}

/// The axe in its own frame: the edge at the origin pointing down, the helve going up and away along +x.
fn axe(k: &mut Kit, steel: usize, helve: usize) {
    let p: [[f64; 2]; 6] = [[-0.045, 0.0], [0.045, 0.0], [0.028, 0.07], [0.033, 0.125], [-0.033, 0.125], [-0.028, 0.07]];
    let z = |y: f64| {
        if y < 0.01 {
            0.002
        } else if y < 0.1 {
            0.012
        } else {
            0.022
        }
    };
    for s in [1.0, -1.0] {
        let mut q: Vec<V3> = p.iter().map(|p| [p[0], p[1], s * z(p[1])]).collect();
        if s < 0.0 {
            q.reverse();
        }
        k.face("axe", steel, &q, None);
    }
    for i in 0..6 {
        let (a, b) = (p[i], p[(i + 1) % 6]);
        k.face("axe edge", steel, &[[a[0], a[1], -z(a[1])], [b[0], b[1], -z(b[1])], [b[0], b[1], z(b[1])], [a[0], a[1], z(a[1])]], None);
    }
    let pts = [[-0.04, 0.095, 0.0], [0.18, 0.11, 0.0], [0.42, 0.098, 0.0], [0.6, 0.115, 0.0], [0.65, 0.1, 0.0]];
    k.tube("helve", helve, &pts, &[0.019, 0.017, 0.016, 0.022, 0.018], TubeOpt { sides: 7, ..TubeOpt::default() });
}

/// A split quarter of a log: two flat pale sides and a round back of bark.
fn quarter(k: &mut Kit, cut: usize, bark: usize, len: f64, big: f64) {
    let a = |t: f64| [((t - 0.5) * 1.9).sin() * big, ((t - 0.5) * 1.9).cos() * big - big * 0.45];
    let c = [0.0, -big * 0.45];
    let (l, h, z) = (a(0.0), a(1.0), len / 2.0);
    let back = |s: f64, t: f64| {
        let q = a(t);
        [q[0], q[1], (s - 0.5) * len]
    };
    k.sheet("bark", bark, 1, 5, back, SheetOpt::default());
    for (p, q) in [(c, l), (h, c)] {
        k.face("split", cut, &[[p[0], p[1], -z], [q[0], q[1], -z], [q[0], q[1], z], [p[0], p[1], z]], None);
    }
    for s in [-1.0, 1.0] {
        let mut end: Vec<V3> = [c, l, a(0.2), a(0.4), a(0.6), a(0.8), h].iter().map(|p| [p[0], p[1], s * z]).collect();
        if s > 0.0 {
            end.reverse();
        }
        k.face("end", cut, &end, None);
    }
}

/// The chopping block with its axe, the split quarters and the chips.
fn chopping(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (big, high) = (d.n("wide") / 2.0, d.n("tall"));
    let season = d.s("season");
    if season == "winter" {
        k.at([-big * 0.35, 0.0, 0.0], 0.0, |k| on_round(k, r, season, [0.0, high, 0.0], big * 0.55));
    } else if season != "summer" {
        on_round(k, r, season, [0.0, high, 0.0], big);
    }
    let tx = r.within(-0.02, 0.02);
    let tz = r.within(-0.02, 0.02);
    log(k, [0.0, 0.0, 0.0], [tx, high, tz], big, 14, "#63492f");
    for _ in 0..4 {
        let a = r.next() * TAU;
        let m = kept(k, "#63492f", Stuff::Bark, None, "root");
        let pts = [[a.sin() * big * 0.8, high * 0.2, a.cos() * big * 0.8], [a.sin() * big * 1.25, big * 0.075, a.cos() * big * 1.25]];
        k.tube("root", m, &pts, &[big * 0.2, big * 0.06], TubeOpt { sides: 5, ..TubeOpt::default() });
    }
    let helve = wood(k, "pine", 0.0);
    let steel = kept(k, "#77797b", Stuff::Metal, None, "steel");
    if d.is("axe", "in the block") {
        let turn = r.within(-25.0, 25.0);
        k.at([0.0, high - 0.03, 0.0], turn, |k| {
            k.at([0.0; 3], [0.0, 0.0, 26.0], |k| axe(k, steel, helve));
        });
    } else {
        let z = r.within(-0.05, 0.1);
        k.at([big + 0.2, 0.0, z], 0.0, |k| {
            k.at([0.0, 0.075, 0.0], [0.0, 0.0, 73.0], |k| axe(k, steel, helve));
        });
    }
    let cut = kept(
        k,
        "#c9a36e",
        Stuff::Wood,
        tex::wood(Wood {
            grain: 2.0,
            seed: 8.0,
            ..Wood::default()
        }),
        "split",
    );
    let bark = kept(k, "#63492f", Stuff::Bark, tex::rough(Rough { size: 0.02, much: 0.4, seed: 0.0 }), "sbark");
    let split = d.n("split");
    let mut i = 0.0;
    while i < split {
        let a = (i / split.max(1.0)) * 4.4 + 1.0 + r.within(-0.25, 0.25);
        let q = big + 0.22 + r.within(0.0, 0.24) + (i % 3.0) * 0.08;
        let rr = r.within(0.085, 0.12);
        let roll: f64 = *r.of(&[180.0, 180.0, 125.0, -125.0, 0.0]);
        let p = [a.sin() * q, rr * if roll != 0.0 { 0.64 } else { 0.46 } + 0.004, a.cos() * q];
        let ty = r.next() * 360.0;
        let tz = roll + r.within(-6.0, 6.0);
        k.at(p, [0.0, ty, tz], |k| {
            let len = r.within(0.26, 0.36);
            quarter(k, cut, bark, len, rr);
        });
        i += 1.0;
    }
    for _ in 0..14 {
        let a = r.next() * TAU;
        let q = big + r.within(0.03, 0.45);
        let turn = r.next() * 360.0;
        k.at([a.sin() * q, 0.006, a.cos() * q], turn, |k| {
            k.face("chip", cut, &[[-0.03, 0.0, -0.012], [-0.02, 0.0, 0.015], [0.035, 0.004, 0.006], [0.02, 0.0, -0.015]], None);
        });
    }
}

/// Adds the kinds of this file.
pub(super) fn register(all: &mut Vec<Kind>) {
    let c = Choice::new;
    all.push(thing(
        "fence",
        "Fence",
        vec![
            range("long", "Length", 3.0, 1.0, 6.0, 0.25),
            range("tall", "Height", 1.0, 0.6, 1.6, 0.05),
            range("age", "Age", 45.0, 0.0, 100.0, 1.0),
        ],
        vec![c("sort", "Sort", &["any", "pales", "rails", "wattle"])],
        fence,
        true,
    ));
    all.push(thing(
        "woodpile",
        "Woodpile",
        vec![
            range("long", "Length", 1.6, 0.8, 3.0, 0.1),
            range("tall", "Height", 0.9, 0.4, 1.5, 0.05),
            range("logs", "Log thickness", 0.085, 0.06, 0.13, 0.005),
        ],
        vec![c("roof", "Cover", &["boards", "none"]), c("timber", "Wood", &["mixed", "birch", "oak", "pine"])],
        woodpile,
        true,
    ));
    all.push(thing(
        "chopping",
        "Chopping block",
        vec![
            range("wide", "Block width", 0.46, 0.3, 0.65, 0.02),
            range("tall", "Block height", 0.46, 0.3, 0.65, 0.02),
            range("split", "Split logs", 7.0, 0.0, 14.0, 1.0),
        ],
        vec![c("axe", "Axe", &["in the block", "leaning"])],
        chopping,
        true,
    ));
}
