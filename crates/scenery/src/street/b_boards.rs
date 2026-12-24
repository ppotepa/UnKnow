//! Things that are read: the notice board and the signpost.
use crate::goods::on_top;
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::{iron, kept, staves, stone, wood};
use crate::street::thing;
use solid::math::{clamp, fixed, noise, round, RAD, TAU};
use solid::mesh;
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};

/// The upright way of a post's height.
const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A beam whose height goes toward +z.
fn post_beam(k: &mut Kit, name: &str, mat: usize, a: [f64; 3], b: [f64; 3], w: f64, h: f64) {
    k.beam(name, mat, a, b, w, h, BeamOpt { up: UP, ..BeamOpt::default() });
}

/// One paper pinned to the board.
#[allow(clippy::too_many_arguments)]
fn paper(k: &mut Kit, r: &mut Draw, i: usize, width: f64, ink: usize, nail: usize, y0: f64, top: f64) {
    let pw = r.within(0.13, 0.23);
    let ph = r.within(0.16, 0.3);
    let cols = (width / 0.27).floor().max(1.0);
    let at = i as f64;
    let x = -width / 2.0 + 0.17 + (at % cols) * (width - 0.34) / (cols - 1.0).max(1.0) + r.within(-0.06, 0.06);
    let x = clamp(x, -width / 2.0 + pw / 2.0 + 0.01, width / 2.0 - pw / 2.0 - 0.01);
    let y = top - 0.19 - ((at / cols).floor() % 2.0) * 0.34 + r.within(-0.08, 0.06);
    let y = clamp(y, y0 + ph / 2.0 + 0.02, top - ph / 2.0 - 0.02);
    let curl = r.within(0.01, 0.05);
    let s0 = r.next() * 9.0;
    let col = *r.of(&["#ddd0ae", "#d2c196", "#c9b98e", "#e0d6bb"]);
    let writing = mesh::tex(move |u, w, q| {
        let row = w / 0.024;
        let x = u + s0;
        if q.px < 0.007
            && w > 0.03
            && w < ph - 0.02
            && u > 0.018
            && u < pw - 0.018
            && (row - row.floor() - 0.5).abs() < 0.17 + if w > ph - 0.06 { 0.12 } else { 0.0 }
            && noise(x * 55.0, row.floor() * 7.0) > 0.38
        {
            q.m = ink;
        }
        q.l += (noise(u * 14.0 + s0, w * 14.0) - 0.5) * 0.14;
    });
    let m = kept(k, col, Stuff::Paper, writing, &format!("paper{:.3}", fixed(pw, 3)));
    let turn = r.within(-7.0, 7.0);
    k.at([x, y, 0.021 + (i % 4) as f64 * 0.003], [0.0, 0.0, turn], |k| {
        let sheet = |s: f64, t: f64| [(t - 0.5) * pw, (s - 0.5) * ph, ((0.5 - s).max(0.0) * 2.0).powf(3.0) * curl * (0.4 + t)];
        let uv = |s: f64, t: f64| [t * pw, s * ph];
        k.sheet("paper", m, 4, 4, sheet, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
        k.block("nail", nail, [0.0, ph / 2.0 - 0.03, 0.003], [0.018, 0.018, 0.012], BoxOpt::default());
    });
}

/// A board on two posts with papers, under a little roof.
fn notice(k: &mut Kit, d: &Val, r: &mut Draw) {
    let width = d.n("wide");
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let post = wood(k, "dark", age * 0.5);
    let (top, y0) = (1.78, 0.95);
    let h = top - y0;
    for s in [-1.0, 1.0] {
        let x = s * (width / 2.0 + 0.05);
        post_beam(k, "post", post, [x, 0.0, 0.0], [x, top + 0.14, 0.0], 0.1, 0.1);
        k.beam("strut", post, [x, 0.02, -0.3], [x, 0.6, -0.04], 0.05, 0.05, BeamOpt::default());
        k.beam("sill", post, [x, 0.025, -0.34], [x, 0.025, 0.14], 0.07, 0.05, BeamOpt::default());
    }
    let n = round(h / 0.17);
    for i in 0..n as usize {
        let tone = *r.of(&["oak", "weathered", "pine"]);
        let m = wood(k, tone, age * 0.4);
        let p = [r.within(-0.004, 0.004), y0 + i as f64 * h / n, 0.0];
        let shift = r.next() * 4.0;
        k.block("board", m, p, [width, h / n - 0.008, 0.035], BoxOpt { shift, ..BoxOpt::default() });
    }
    for y in [y0 - 0.03, top] {
        k.block("frame", post, [0.0, y, 0.0], [width + 0.02, 0.04, 0.07], BoxOpt::default());
    }
    let ink = kept(k, "#55463a", Stuff::Paper, None, "ink");
    let nail = iron(k);
    let papers = d.n("papers");
    let mut i = 0;
    while (i as f64) < papers {
        paper(k, r, i, width, ink, nail, y0, top);
        i += 1;
    }
    let roof = d.s("roof");
    if roof != "none" {
        roof_over(k, r, season, roof == "gabled", width, top, age, post);
    } else {
        on_top(k, r, season, [0.0, top + 0.04, 0.0], width, 0.07, None);
    }
}

/// The notice board's roof, gabled or flat.
#[allow(clippy::too_many_arguments)]
fn roof_over(k: &mut Kit, r: &mut Draw, season: &str, gabled: bool, width: f64, top: f64, age: f64, post: usize) {
    let eave = top + 0.2;
    let deep = 0.22;
    let rise: f64 = if gabled { 0.14 } else { 0.0 };
    let run = width / 2.0 + 0.2;
    let a = rise.atan2(run) / RAD;
    k.beam(
        "plate",
        post,
        [-width / 2.0 - 0.12, top + 0.16, 0.0],
        [width / 2.0 + 0.12, top + 0.16, 0.0],
        0.1,
        0.07,
        BeamOpt::default(),
    );
    if gabled {
        for s in [-1.0, 1.0] {
            let m = staves(k, "#7d6048", 0.11, 6.0);
            let z = s * 0.04;
            k.face("gable", m, &[[-run + 0.09, eave - 0.008, z], [run - 0.09, eave - 0.008, z], [0.0, eave + rise - 0.02, z]], None);
            k.at([0.0, eave + rise, 0.0], [0.0, 0.0, -s * a], |k| {
                for i in 0..4 {
                    let i = f64::from(i);
                    let tone = *r.of(&["oak", "dark", "weathered"]);
                    let m = wood(k, tone, age * 0.6);
                    let p = [s * (i + 0.5) * (run + 0.04) / 4.0, 0.006 * (3.0 - i), r.within(-0.008, 0.008)];
                    k.block("roof", m, p, [(run + 0.04) / 4.0 + 0.022, 0.025, deep * 2.0], BoxOpt::default());
                }
            });
        }
        k.block("ridge", post, [0.0, eave + rise + 0.02, 0.0], [0.07, 0.04, deep * 2.0 + 0.03], BoxOpt::default());
        if season != "summer" {
            for s in [-1.0, 1.0] {
                k.at([0.0, eave + rise, 0.0], [0.0, 0.0, -s * a], |k| {
                    on_top(k, r, season, [s * (run + 0.04) / 2.0, 0.045, 0.0], run, deep * 2.0 - 0.02, None);
                });
            }
        }
    } else {
        k.at([0.0, eave, 0.0], [10.0, 0.0, 0.0], |k| {
            let m = wood(k, "dark", age * 0.5);
            k.block("roof", m, [0.0; 3], [width + 0.34, 0.04, deep * 2.0], BoxOpt::default());
        });
    }
    if season != "summer" {
        k.at([0.0, eave, 0.0], [10.0, 0.0, 0.0], |k| {
            on_top(k, r, season, [0.0, 0.04, 0.0], width + 0.32, deep * 2.0 - 0.02, None);
        });
    }
}

/// One arrow board of the signpost, pointing along +x from the post.
#[allow(clippy::too_many_arguments)]
fn arm(k: &mut Kit, r: &mut Draw, season: &str, len: f64, marks: usize, m: usize) {
    let (h, t) = (0.18, 0.035);
    let tip = r.within(-0.01, 0.01);
    let p: [[f64; 2]; 5] = [[-0.09, -h / 2.0], [len - 0.14, -h / 2.0], [len, tip], [len - 0.14, h / 2.0], [-0.09, h / 2.0]];
    for s in [1.0, -1.0] {
        let mut q: Vec<[f64; 3]> = p.iter().map(|p| [p[0], p[1], 0.062 + s * t / 2.0]).collect();
        if s < 0.0 {
            q.reverse();
        }
        let uv: Vec<[f64; 2]> = q.iter().map(|p| [if s > 0.0 { p[0] + 0.09 } else { len - 0.09 - p[0] }, p[1] + h / 2.0]).collect();
        k.face("sign", marks, &q, Some(&uv));
    }
    for j in 0..5 {
        let (a, b) = (p[j], p[(j + 1) % 5]);
        let (near, far) = (0.062 - t / 2.0, 0.062 + t / 2.0);
        k.face("sign edge", m, &[[a[0], a[1], near], [b[0], b[1], near], [b[0], b[1], far], [a[0], a[1], far]], None);
    }
    on_top(k, r, season, [len * 0.45, h / 2.0, 0.062], len - 0.2, 0.04, Some(0.04));
    for x in [-0.03, 0.035] {
        let nail = iron(k);
        k.block("nail", nail, [x, -0.01, 0.08], [0.018, 0.018, 0.012], BoxOpt::default());
    }
}

/// A post with arrow boards, stones and grass at its foot.
fn signpost(k: &mut Kit, d: &Val, r: &mut Draw) {
    let high = d.n("tall");
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let post = wood(k, "oak", age);
    let lx = r.within(-0.05, 0.05) * age;
    post_beam(k, "post", post, [0.0; 3], [lx, high, 0.0], 0.12, 0.12);
    let cap = wood(k, "dark", age);
    k.block(
        "cap",
        cap,
        [lx, high - 0.005, 0.0],
        [0.17, 0.07, 0.17],
        BoxOpt {
            taper: [0.25, 0.25],
            ..BoxOpt::default()
        },
    );
    on_top(k, r, season, [lx, high + 0.065, 0.0], 0.1, 0.1, Some(0.06));
    let paint = kept(k, "#4f4136", Stuff::Wood, None, "paint");
    // the first turn is drawn and then every board sets its own
    r.within(-25.0, 25.0);
    let boards = d.n("boards");
    let mut i: usize = 0;
    while (i as f64) < boards {
        let y = high - 0.2 - i as f64 * 0.23;
        let len = r.within(0.65, 0.95);
        let x = lx * y / high;
        let tone = *r.of(&["pine", "weathered", "oak"]);
        let m = wood(k, tone, age * 0.6);
        let s0 = r.next() * 9.0;
        let writing = mesh::tex(move |u, v, q| {
            if u > 0.13 && u < len - 0.16 && v > 0.055 && v < 0.125 && q.px < 0.012 && noise((u + s0) * 42.0, ((v - 0.055) / 0.07 * 2.0).floor() * 3.0) > 0.52 {
                q.m = paint;
            }
            q.l += (noise(u * 3.0 + s0, v * 60.0) - 0.5) * 0.2;
        });
        let marks = kept(k, "#b9a47e", Stuff::Wood, writing, &format!("sign{i}{:.2}", fixed(len, 2)));
        let a = if i & 1 == 1 { 180.0 } else { 0.0 } + r.within(-35.0, 35.0) + if i > 1 { 30.0 } else { 0.0 };
        k.at([x, y, 0.0], a, |k| arm(k, r, season, len, marks, m));
        i += 1;
    }
    if d.is("foot", "stones") {
        for i in 0..8usize {
            let g = i as f64 * 0.8 + r.next();
            let q = r.within(0.1, 0.19);
            let m = stone(k, i % 4);
            let half = [r.within(0.06, 0.11), r.within(0.05, 0.09), r.within(0.06, 0.11)];
            let bump = |v: [f64; 3]| 1.0 + (noise(v[0] * 3.0 + i as f64, v[2] * 3.0 + v[1]) - 0.5) * 0.6;
            k.ball(
                "stone",
                m,
                [g.sin() * q, 0.075, g.cos() * q],
                half,
                BallOpt {
                    rows: 4,
                    sides: 7,
                    bump: Some(&bump),
                    ..BallOpt::default()
                },
            );
        }
    }
    for _ in 0..26 {
        let g = r.next() * TAU;
        let q = r.within(0.08, 0.3);
        let (x, z) = (g.sin() * q, g.cos() * q);
        let m = kept(k, "#6f7f45", Stuff::Grass, None, "tuft");
        let up = r.within(0.07, 0.2);
        k.tube("tuft", m, &[[x, 0.0, z], [x * 1.2, up, z * 1.2]], &[0.011, 0.001], TubeOpt { sides: 3, cap: false });
    }
}

/// The notice board.
pub(super) fn notice_kind() -> Kind {
    let c = Choice::new;
    thing(
        "notice",
        "Notice board",
        vec![
            range("wide", "Width", 1.15, 0.7, 1.8, 0.05),
            range("papers", "Papers", 7.0, 0.0, 14.0, 1.0),
            range("age", "Age", 40.0, 0.0, 100.0, 1.0),
        ],
        vec![c("roof", "Roof", &["gabled", "flat", "none"])],
        notice,
        true,
    )
}

/// The signpost.
pub(super) fn signpost_kind() -> Kind {
    let c = Choice::new;
    thing(
        "signpost",
        "Signpost",
        vec![
            range("tall", "Height", 2.3, 1.6, 3.0, 0.05),
            range("boards", "Boards", 3.0, 1.0, 4.0, 1.0),
            range("age", "Age", 45.0, 0.0, 100.0, 1.0),
        ],
        vec![c("foot", "Foot", &["stones", "plain"])],
        signpost,
        true,
    )
}
