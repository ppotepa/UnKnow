//! The shop awning, the pile of goods and the wheelbarrow.
use crate::goods::{cabbage, on_top};
use crate::kinds::{range, Choice, Kind};
use crate::street::cloth::{roof_cloth, Roof, DYE, VALANCE};
use crate::street::hay::{hay_mat, straws};
use crate::street::parts::{kept, log, pick, stone, wheel, wood};
use crate::street::thing;
use crate::street::vessels::{crate_box, sack_at, small_cask, Sack};
use crate::street::wares::{flat, lump};
use solid::math::{noise, round, unit, TAU, V3};
use solid::tex::{self, Rough};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, Val};
use std::f64::consts::PI;

/// A cloth roof before a shop: two poles, its back on two wall battens.
fn awning(k: &mut Kit, d: &Val, r: &mut Draw) {
    let width = d.n("wide") * r.within(0.95, 1.05);
    let z = d.n("out") / 2.0;
    let y0 = d.n("tall");
    let y1 = y0 - r.within(0.35, 0.6);
    let tone = *r.of(&["dark", "oak", "weathered"]);
    let dk = wood(k, tone, 0.3);
    let px = width / 2.0 - 0.04;
    let up = BeamOpt {
        up: [0.0, 0.0, 1.0],
        ..BeamOpt::default()
    };
    for s in [-1.0, 1.0] {
        k.block("batten", dk, [s * px, 0.0, -z], [0.09, y0 + 0.06, 0.05], BoxOpt::default());
        let x = s * px + r.within(-0.03, 0.03);
        k.beam("pole", dk, [s * (px + 0.02), 0.0, z], [x, y1, z], 0.075, 0.075, up);
        let mat = stone(k, 1);
        let turn = r.within(-15.0, 15.0).into();
        k.block(
            "foot",
            mat,
            [s * (px + 0.02), 0.0, z],
            [0.18, 0.09, 0.18],
            BoxOpt {
                taper: [0.8, 0.8],
                turn,
                ..BoxOpt::default()
            },
        );
        k.beam("side", dk, [s * px, y0 - 0.04, -z], [s * px, y1 - 0.04, z], 0.045, 0.05, BeamOpt { over: 0.04, ..BeamOpt::default() });
        k.beam("brace", dk, [s * px, y0 - 0.6, -z + 0.02], [s * px, y0 - 0.2, -z + 0.5], 0.03, 0.04, BeamOpt::default());
    }
    k.beam("rail", dk, [-px, y0 - 0.04, -z], [px, y0 - 0.04, -z], 0.05, 0.06, BeamOpt { over: 0.08, ..BeamOpt::default() });
    k.beam("rail", dk, [-px, y1 - 0.04, z], [px, y1 - 0.04, z], 0.05, 0.05, BeamOpt { over: 0.08, ..BeamOpt::default() });
    let sag = r.within(0.05, 0.14);
    let dyes = DYE.map(|d| d.0);
    let col = pick(r, d.s("colour"), &dyes);
    let weave = pick(r, d.s("weave"), &["striped", "plain", "edged"]);
    let valance = *r.of(&VALANCE);
    let roof = Roof {
        cw: width + 0.16,
        z0: -z - 0.02,
        z1: z + 0.05,
        y0: y0 + 0.06,
        y1: y1 + 0.01,
        sag,
        col,
        weave,
        valance,
        season: d.s("season"),
    };
    roof_cloth(k, r, roof);
}

/// A sack of the pile, `high` tall.
fn pile_sack(k: &mut Kit, r: &mut Draw, high: f64) {
    let fill = r.within(0.7, 1.0);
    let open = r.is(0.2);
    let col = *r.of(&["#b19870", "#a58a60", "#bca57e", "#97805c"]);
    sack_at(k, r, high, high * 0.29, Sack { fill, open, what: "#c7a557", col });
}

/// Where a shut crate of the pile may carry something: its place, and its length and depth.
type Top = [f64; 5];

/// A pile of goods: every piece in its own place, small ones only on crates.
fn crates(k: &mut Kit, d: &Val, r: &mut Draw) {
    let season = d.s("season");
    let mixed = pick(r, d.s("mix"), &["mixed", "mixed", "crates", "casks", "sacks"]);
    let n = round(d.n("count"));
    let places: [[f64; 2]; 5] = [[0.0, -0.3], [-0.62, -0.26], [0.62, -0.3], [-0.31, 0.34], [0.34, 0.36]];
    let rest = n - 1.0;
    let ground = f64::min(
        n,
        if n > 5.0 {
            5.0
        } else if rest != 0.0 {
            rest
        } else {
            1.0
        },
    );
    let mut tops: Vec<Top> = Vec::new();
    let mut i = 0;
    while (i as f64) < ground {
        let what = if mixed == "mixed" || r.is(0.25) { *r.of(&["crates", "casks", "sacks"]) } else { mixed };
        let kind = if i == 0 { "crates" } else { what };
        let [x, z] = places[i];
        let h = r.within(0.34, 0.46);
        let px = x + r.within(-0.02, 0.02);
        let pz = z + r.within(-0.02, 0.02);
        let turn = r.within(-9.0, 9.0);
        k.at([px, 0.0, pz], turn, |k| {
            if kind == "crates" {
                let long = r.within(0.46, 0.52);
                let deep = r.within(0.4, 0.46);
                let shut = r.is(0.7);
                crate_box(k, r, long, deep, h, shut);
                if shut {
                    tops.push([x, h + 0.022, z, long, deep]);
                } else {
                    let col = *r.of(&["#a83a30", "#c6a040", "#6f9048"]);
                    for j in 0..9 {
                        let mat = flat(k, col, &format!("ci{col}"));
                        let lift = r.within(-0.015, 0.02);
                        let p = [(f64::from(j % 3) - 1.0) * long * 0.27, h - 0.04 + lift, (f64::from(j / 3) - 1.0) * deep * 0.26];
                        lump(k, mat, p, 0.06, 0.06, 4, 6);
                    }
                }
            } else if kind == "casks" {
                let big = r.within(0.2, 0.24);
                let high = r.within(0.58, 0.72);
                small_cask(k, r, big, high);
            } else {
                let high = r.within(0.55, 0.72);
                pile_sack(k, r, high);
            }
        });
        i += 1;
    }
    let mut up = 0;
    for &[x, y, z, long, deep] in &tops {
        if f64::from(up) >= n - ground {
            break;
        }
        up += 1;
        let px = x + r.within(-0.02, 0.02);
        let turn = r.within(-14.0, 14.0);
        k.at([px, y, z], turn, |k| {
            if r.is(0.5) {
                crate_box(k, r, long * 0.78, deep * 0.8, 0.28, true);
                on_top(k, r, season, [0.0, 0.3, 0.0], long * 0.72, deep * 0.74, None);
            } else {
                let high = r.within(0.4, 0.5);
                pile_sack(k, r, high);
            }
        });
    }
    for (i, t) in tops.iter().enumerate() {
        if i >= up as usize {
            on_top(k, r, season, [t[0], t[1], t[2]], t[3] * 0.9, t[4] * 0.9, None);
        }
    }
}

/// A heap of hay in the tray, its middle at the height `fy`.
fn barrow_hay(k: &mut Kit, r: &mut Draw, long: f64, fy: f64) {
    let s0 = r.next() * 9.0;
    let surface = |s: f64, t: f64| -> V3 {
        let a = t * TAU;
        let el = s * PI / 2.0;
        let j = 1.0 + (noise(a.sin() * 4.0 + s0, a.cos() * 4.0 + s * 5.0) - 0.5) * 0.6 * s;
        [
            a.sin() * 0.32 * el.sin().powf(0.5) * j,
            fy + el.cos() * 0.24 * j,
            a.cos() * (long / 2.0 + 0.08) * el.sin().powf(0.5) * j,
        ]
    };
    let mat = hay_mat(k);
    k.sheet("hay", mat, 7, 16, surface, SheetOpt { closed: true, ..SheetOpt::default() });
    straws(
        k,
        r,
        90,
        |r| {
            let s = r.within(0.3, 1.0);
            let t = r.next();
            let p = surface(s, t);
            (p, unit([p[0], 0.2, p[2] * 0.5]))
        },
        true,
    );
}

/// One wheel in front, two legs, two handles, and a load in the tray.
fn wheelbarrow(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long");
    let deep = d.n("deep");
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let tone = *r.of(&["oak", "pine", "weathered"]);
    let w = wood(k, tone, age);
    let dk = wood(k, "dark", age);
    let big = r.within(0.2, 0.24);
    let zw = long / 2.0 + 0.2;
    let y = 0.34;
    let load = pick(r, d.s("load"), &["nothing", "earth", "hay", "cabbages", "logs"]);
    k.at([0.0, big + 0.014, zw], 90.0, |k| {
        let turn = r.next() * 60.0;
        k.at([0.0; 3], [0.0, 0.0, turn], |k| wheel(k, big, 6, "dark"));
    });
    k.beam("axle", dk, [-0.2, big + 0.014, zw], [0.2, big + 0.014, zw], 0.035, 0.035, BeamOpt::default());
    let up = BeamOpt {
        up: [0.0, 0.0, 1.0],
        ..BeamOpt::default()
    };
    for s in [-1.0, 1.0] {
        k.beam("handle", w, [s * 0.16, big + 0.014, zw], [s * 0.27, y - 0.02, -long / 2.0], 0.05, 0.06, BeamOpt::default());
        k.beam(
            "grip",
            w,
            [s * 0.27, y - 0.02, -long / 2.0],
            [s * 0.3, 0.5, -long / 2.0 - 0.42],
            0.045,
            0.045,
            BeamOpt { over: 0.02, ..BeamOpt::default() },
        );
        k.beam("leg", dk, [s * 0.27, 0.0, -long * 0.32], [s * 0.23, y, -long * 0.28], 0.05, 0.05, up);
    }
    for i in 0..3 {
        let shift = r.next() * 4.0;
        k.block("floor", w, [(f64::from(i) - 1.0) * 0.14, y, 0.0], [0.132, 0.03, long], BoxOpt { shift, ..BoxOpt::default() });
    }
    let corner = |x: f64, z: f64, up: f64| [x * (0.22 + up * 0.09), y + 0.03 + up * deep, z * (long / 2.0 + up * 0.1)];
    let sides: [[[f64; 2]; 2]; 4] = [[[-1.0, 1.0], [1.0, 1.0]], [[1.0, 1.0], [1.0, -1.0]], [[1.0, -1.0], [-1.0, -1.0]], [[-1.0, -1.0], [-1.0, 1.0]]];
    for [a, b] in sides {
        for j in 0..2 {
            let m = if j == 1 { w } else { dk };
            let lo = f64::from(j) / 2.0;
            let hi = lo + 0.46;
            k.face("side", m, &[corner(a[0], a[1], lo), corner(b[0], b[1], lo), corner(b[0], b[1], hi), corner(a[0], a[1], hi)], None);
        }
    }
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            k.beam(
                "post",
                dk,
                [s * 0.222, y, t * (long / 2.0 - 0.004)],
                [s * 0.314, y + deep + 0.02, t * (long / 2.0 + 0.098)],
                0.035,
                0.035,
                BeamOpt::default(),
            );
        }
    }
    let fy = y + deep * 0.75;
    match load {
        "earth" => {
            let mat = kept(k, "#5c4430", Stuff::Earth, tex::rough(Rough { size: 0.03, much: 0.7, seed: 0.0 }), "load");
            let bump = |v: V3| 1.0 + (noise(v[0] * 4.0, v[2] * 4.0) - 0.5) * 0.4;
            k.ball(
                "earth",
                mat,
                [0.0, fy, 0.0],
                [0.27, 0.14, long / 2.0],
                BallOpt {
                    rows: 7,
                    sides: 12,
                    to: 0.55,
                    bump: Some(&bump),
                    ..BallOpt::default()
                },
            );
        }
        "hay" => barrow_hay(k, r, long, fy),
        "cabbages" => {
            for i in 0..7 {
                let top = i > 4;
                let x = (f64::from(i % 2) - 0.5) * 0.26 + r.within(-0.03, 0.03);
                let h = fy - 0.11 + if top { 0.11 } else { 0.0 };
                let z = if top { (f64::from(i) - 5.5) * 0.24 } else { (f64::from(i / 2) - 1.0) * long * 0.3 };
                let turn = r.next() * 360.0;
                k.at([x, h, z], turn, |k| {
                    let col = *r.of(&["#6f9048", "#93a066"]);
                    cabbage(k, r, 0.09, col, 2.0, f64::from(i));
                });
            }
        }
        "logs" => {
            for i in 0..9 {
                let x = (f64::from(i % 4) - 1.5) * 0.11 + if i > 7 { 0.05 } else { 0.0 };
                let yy = fy - 0.07 + f64::from(i / 4) * 0.095;
                let far = x + r.within(-0.03, 0.03);
                log(k, [x, yy, -long * 0.45], [far, yy, long * 0.45], 0.052, 6, "#6e5338");
            }
        }
        _ => {}
    }
    if load == "nothing" {
        on_top(k, r, season, [0.0, y + 0.03, 0.0], 0.4, long - 0.06, None);
    } else if season != "summer" {
        on_top(k, r, season, [0.0, fy + if load == "hay" { 0.22 } else { 0.08 }, 0.0], 0.26, long * 0.5, Some(0.05));
    }
}

/// The shop awning.
pub(super) fn awning_kind() -> Kind {
    let c = Choice::new;
    thing(
        "awning",
        "Shop awning",
        vec![
            range("wide", "Width", 2.4, 1.4, 4.0, 0.1),
            range("out", "Reaches out", 1.3, 0.8, 2.0, 0.05),
            range("tall", "Back height", 2.6, 2.2, 3.1, 0.05),
        ],
        vec![
            c("colour", "Cloth", &["any", "red", "blue", "green", "ochre", "plum", "undyed"]),
            c("weave", "Weave", &["any", "striped", "plain", "edged"]),
        ],
        awning,
        true,
    )
}

/// The pile of goods.
pub(super) fn crates_kind() -> Kind {
    let c = Choice::new;
    thing(
        "crates",
        "Pile of goods",
        vec![range("count", "Pieces", 5.0, 3.0, 7.0, 1.0), range("age", "Age", 30.0, 0.0, 100.0, 1.0)],
        vec![c("mix", "Mostly", &["any", "crates", "casks", "sacks"])],
        crates,
        true,
    )
}

/// The wheelbarrow.
pub(super) fn wheelbarrow_kind() -> Kind {
    let c = Choice::new;
    thing(
        "wheelbarrow",
        "Wheelbarrow",
        vec![
            range("long", "Tray length", 0.8, 0.6, 1.1, 0.05),
            range("deep", "Tray depth", 0.26, 0.16, 0.4, 0.02),
            range("age", "Age", 40.0, 0.0, 100.0, 1.0),
        ],
        vec![c("load", "Load", &["any", "nothing", "earth", "hay", "cabbages", "logs"])],
        wheelbarrow,
        true,
    )
}
