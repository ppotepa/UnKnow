//! The beehives and the haystack.
use crate::goods::{litter, on_round, snow_m};
use crate::kinds::{range, Choice, Kind};
use crate::street::hay::{hay_mat, straws};
use crate::street::parts::{kept, log, rope, stone, straw, wood};
use crate::street::thing;
use solid::math::{add, mix, noise, round, step, TAU, V3};
use solid::mesh;
use solid::tex::seen_at;
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// One hive of coiled straw, its foot at the origin.
#[allow(clippy::too_many_arguments)]
fn hive(k: &mut Kit, r: &mut Draw, m: usize, prof: &[[f64; 2]], h: f64, rr: f64, w: usize, season: &str, cap: &str) {
    k.lathe("hive", m, [0.0; 3], prof, LatheOpt { sides: 14, ..LatheOpt::default() });
    let e = rr * 0.99;
    let hole = kept(k, "#2a2018", Stuff::Wood, None, "hole");
    let door: Vec<V3> = (0..5)
        .rev()
        .map(|j| {
            let a = f64::from(j) / 4.0 * PI;
            [a.cos() * 0.05, 0.022 + a.sin() * 0.045, e + 0.012]
        })
        .collect();
    k.face("door", hole, &door, None);
    k.block("sill", w, [0.0, 0.0, e + 0.015], [0.14, 0.018, 0.05], BoxOpt::default());
    let thatched = cap == "thatch hat";
    if season != "summer" {
        on_round(k, r, season, [0.0, if thatched { h * 0.6 + h * 0.45 } else { h * 0.93 }, 0.0], rr * if thatched { 0.36 } else { 0.5 });
    }
    if thatched {
        let mat = straw(k);
        k.lathe(
            "hat",
            mat,
            [0.0, h * 0.6, 0.0],
            &[[rr * 1.22, 0.0], [rr * 0.8, h * 0.28], [rr * 0.25, h * 0.52], [0.0, h * 0.58]],
            LatheOpt { sides: 18, ..LatheOpt::default() },
        );
        straws(
            k,
            r,
            110,
            |r| {
                let a = r.next() * TAU;
                ([a.sin() * rr * 1.1, h * 0.66, a.cos() * rr * 1.1], [a.sin() * 0.5, -1.0, a.cos() * 0.5])
            },
            true,
        );
        let mat = rope(k);
        k.lathe(
            "knot",
            mat,
            [0.0, h * 1.08, 0.0],
            &[[0.0, 0.0], [0.045, 0.01], [0.02, 0.05], [0.035, 0.08], [0.0, 0.1]],
            LatheOpt { sides: 8, ..LatheOpt::default() },
        );
    } else {
        let mat = straw(k);
        k.lathe("knob", mat, [0.0, h, 0.0], &[[0.04, 0.0], [0.025, 0.035], [0.0, 0.05]], LatheOpt { sides: 8, ..LatheOpt::default() });
    }
}

/// Coiled hives on a bench or on stone slabs, with their bees.
fn beehive(k: &mut Kit, d: &Val, r: &mut Draw) {
    let n = round(d.n("count"));
    let big = 0.23 * d.n("size");
    let tall = 0.46 * d.n("size");
    let step_x = big * 2.0 + 0.14;
    let bench = d.is("stand", "bench");
    let y = if bench { 0.42 } else { 0.05 };
    let w = wood(k, "weathered", 0.5);
    let width = n * step_x;
    let season = d.s("season");
    if bench {
        for i in 0..2 {
            let p = [r.within(-0.02, 0.02), y - 0.05, (f64::from(i) - 0.5) * big * 1.15];
            let shift = r.next() * 3.0;
            k.block("plank", w, p, [width + 0.1, 0.05, big * 1.1], BoxOpt { shift, ..BoxOpt::default() });
        }
        for x in [-width / 2.0 + 0.08, 0.0, width / 2.0 - 0.08] {
            k.block("cross", w, [x, y - 0.1, 0.0], [0.08, 0.05, big * 2.1], BoxOpt::default());
            for z in [-1.0, 1.0] {
                let o = BeamOpt {
                    up: [0.0, 0.0, 1.0],
                    ..BeamOpt::default()
                };
                k.beam("leg", w, [x, 0.0, z * big * 1.05], [x, y - 0.08, z * big * 0.8], 0.07, 0.07, o);
            }
        }
    } else {
        for i in 0..n as usize {
            let mat = stone(k, i % 4);
            let turn = r.within(-9.0, 9.0).into();
            k.block(
                "slab",
                mat,
                [(i as f64 - (n - 1.0) / 2.0) * step_x, 0.0, 0.0],
                [big * 2.2, y, big * 2.2],
                BoxOpt {
                    turn,
                    taper: [0.9, 0.9],
                    ..BoxOpt::default()
                },
            );
        }
    }
    let coils = d.n("coils");
    let cap = d.s("cap");
    for i in 0..n as usize {
        let x = (i as f64 - (n - 1.0) / 2.0) * step_x;
        let h = tall * r.within(0.9, 1.12);
        let rr = big * r.within(0.93, 1.04);
        let rows = round(h / coils).max(5.0);
        let col = *r.of(&["#b89650", "#a8874a", "#c0a05c"]);
        let weave = mesh::tex(|u, v, q| {
            q.l += (noise(u * 40.0 + v * 90.0, v * 25.0) - 0.5) * 0.3 * seen_at(0.03, q.px)
                + (noise(u * 6.0, v * 6.0) - 0.5) * 0.16
                + if ((u * 22.0 + v * 55.0) % 1.0 + 1.0) % 1.0 < 0.16 && q.px < 0.008 { -0.22 } else { 0.0 };
        });
        let m = kept(k, col, Stuff::Cloth, weave, &format!("hive{col}"));
        let mut prof = vec![[0.0, 0.0]];
        let q = |t: f64| rr * (1.0 - t.powf(2.6)).max(0.0).sqrt();
        for j in 0..rows as usize {
            let (t0, t1) = (j as f64 / rows, (j + 1) as f64 / rows);
            prof.push([q(t0) * 0.93, t0 * h + 0.002]);
            prof.push([q((t0 + t1) / 2.0) * 1.035, (t0 + t1) / 2.0 * h]);
            prof.push([q(t1) * 0.93 + if j as f64 == rows - 1.0 { 0.02 } else { 0.0 }, t1 * h]);
        }
        prof.push([0.0, h + 0.008]);
        let turn = r.within(-20.0, 20.0);
        k.at([x, y, 0.0], turn, |k| hive(k, r, m, &prof, h, rr, w, season, cap));
    }
    for _ in 0..(n * 4.0) as usize {
        let px = r.within(-width / 2.0, width / 2.0);
        let py = y + r.within(0.05, 0.6);
        let pz = r.within(big, 0.6);
        let mat = kept(k, "#a07c2c", Stuff::Leather, None, "bee");
        k.ball(
            "bee",
            mat,
            [px, py, pz],
            [0.012, 0.008, 0.008],
            BallOpt {
                rows: 3,
                sides: 5,
                ..BallOpt::default()
            },
        );
    }
}

/// A haystack round a pole.
fn hay(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (big, high) = (d.n("wide") / 2.0, d.n("tall"));
    let logs = d.is("foot", "logs");
    let y0 = if logs { 0.14 } else { 0.0 };
    let s0 = r.next() * 9.0;
    let lean = r.within(-0.08, 0.08);
    let season = d.s("season");
    let wild = d.n("wild");
    if logs {
        for x in [-0.66, -0.22, 0.22, 0.66] {
            log(k, [x * big, 0.07, -big * 0.95], [x * big, 0.07, big * 0.95], 0.07, 7, "#6e5338");
        }
    }
    let prof: [[f64; 2]; 9] = [[0.001, 0.0], [0.86, 0.0], [0.99, 0.14], [1.0, 0.3], [0.93, 0.48], [0.76, 0.66], [0.52, 0.8], [0.24, 0.93], [0.02, 1.0]];
    let surface = |s: f64, t: f64| -> V3 {
        let f = s * (prof.len() - 1) as f64;
        let i = (prof.len() - 2).min(f.trunc() as usize);
        let u = f - i as f64;
        let pr = mix(prof[i][0], prof[i + 1][0], u);
        let ph = mix(prof[i][1], prof[i + 1][1], u);
        let a = t * TAU;
        let j = 1.0
            + (noise(a.sin() * 3.0 + s0, a.cos() * 3.0 + ph * 5.0) - 0.5) * 0.26
            + (noise(a.sin() * 11.0 + s0, a.cos() * 11.0 + ph * 17.0) - 0.5) * 0.12
            + (((ph * 5.5 + noise(a * 2.0 + s0, ph * 3.0) * 0.8) % 1.0) - 0.5) * -0.17 * step(0.03, 0.2, ph)
            + (noise(a.sin() * 23.0 + s0, a.cos() * 23.0 + ph * 31.0) - 0.5) * 0.13;
        [a.sin() * big * pr * j + lean * ph * ph, y0 + ph * (high - y0) * (1.0 + (j - 1.0) * 0.3), a.cos() * big * pr * j]
    };
    let mat = hay_mat(k);
    k.sheet("stack", mat, 18, 34, surface, SheetOpt { closed: true, ..SheetOpt::default() });
    straws(
        k,
        r,
        round(350.0 + 900.0 * wild / 100.0) as usize,
        |r| {
            let s = r.within(0.1, 0.96);
            let t = r.next();
            let p = surface(s, t);
            let a = t * TAU;
            (add(p, [-a.sin() * 0.02, 0.0, -a.cos() * 0.02]), [a.sin() * 0.6, -0.5, a.cos() * 0.6])
        },
        true,
    );
    straws(
        k,
        r,
        round(60.0 + 160.0 * wild / 100.0) as usize,
        |r| {
            let a = r.next() * TAU;
            let q = big * r.within(0.9, 1.25);
            ([a.sin() * q, 0.012, a.cos() * q], [a.cos(), 0.0, -a.sin()])
        },
        true,
    );
    if season == "winter" {
        let t = r.within(0.06, 0.09);
        let snow = snow_m(k);
        let at = |a: f64, b: f64| {
            let p = surface(0.56 + 0.44 * a, b);
            let e = step(0.0, 0.35, a) * (0.8 + 0.4 * noise(b * 19.0, a * 6.0));
            [p[0] * (1.0 + 0.05 * e), p[1] + t * e + 0.008, p[2] * (1.0 + 0.05 * e)]
        };
        k.sheet(
            "snow",
            snow,
            6,
            20,
            at,
            SheetOpt {
                closed: true,
                out: Some([0.0, 1.0, 0.0]),
                ..SheetOpt::default()
            },
        );
    } else if season != "summer" {
        litter(k, r, season, 14.0, |r| {
            let s = r.within(0.55, 0.95);
            let t = r.next();
            surface(s, t)
        });
    }
    if d.is("pole", "pole") {
        let w = wood(k, "weathered", 0.6);
        k.tube(
            "pole",
            w,
            &[[lean, high - 0.3, 0.0], [lean * 1.3, high + 0.42, 0.0]],
            &[0.045, 0.03],
            TubeOpt { sides: 7, ..TubeOpt::default() },
        );
        let mat = rope(k);
        let band: Vec<V3> = (0..19)
            .map(|i| {
                let p = surface(0.82, f64::from(i) / 18.0);
                [p[0] * 1.04 - lean * 0.03, p[1], p[2] * 1.04]
            })
            .collect();
        k.tube("band", mat, &band, &[0.022], TubeOpt { sides: 4, cap: false });
    }
}

/// The beehives.
pub(super) fn beehive_kind() -> Kind {
    let c = Choice::new;
    thing(
        "beehive",
        "Beehives",
        vec![
            range("count", "Hives", 2.0, 1.0, 4.0, 1.0),
            range("size", "Size", 1.0, 0.7, 1.4, 0.05),
            range("coils", "Coil thickness", 0.06, 0.04, 0.09, 0.005),
        ],
        vec![c("stand", "Stand", &["bench", "ground"]), c("cap", "Top", &["bare", "thatch hat"])],
        beehive,
        true,
    )
}

/// The haystack.
pub(super) fn hay_kind() -> Kind {
    let c = Choice::new;
    thing(
        "hay",
        "Haystack",
        vec![
            range("wide", "Width", 1.9, 1.2, 3.0, 0.05),
            range("tall", "Height", 2.0, 1.2, 3.0, 0.05),
            range("wild", "Loose straw", 50.0, 0.0, 100.0, 1.0),
        ],
        vec![c("pole", "Pole", &["pole", "none"]), c("foot", "Foot", &["ground", "logs"])],
        hay,
        true,
    )
}
