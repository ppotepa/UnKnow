//! Jug, mug, plate, candle and bottle: pottery, pewter, wax and glass.
use super::{blendc, m as kept, skin};
use solid::math::{add, noise, step, whole, TAU, V3};
use solid::mesh::{self, Lamp, When};
use solid::tex::{self, seen_at, Wood};
use solid::{BallOpt, Draw, Kit, LatheOpt, More, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// The glazes of pottery, each with its colour.
pub const POTTERY: [(&str, &str); 5] = [("earth", "#a56a47"), ("cream", "#cdb98f"), ("green", "#6d7f55"), ("blue", "#53708a"), ("brown", "#7a4c35")];

/// The colour of a glaze.
fn glaze_of(name: &str) -> &'static str {
    POTTERY.iter().find(|(n, _)| *n == name).map_or("", |p| p.1)
}
/// The colour of the glaze a description asks for, drawn when it says any.
fn glaze(d: &Val, r: &mut Draw) -> &'static str {
    if d.is("glaze", "any") {
        r.of(&POTTERY).1
    } else {
        glaze_of(d.s("glaze"))
    }
}
/// The settings of a turned part with so many sides.
fn sides(sides: usize) -> LatheOpt {
    LatheOpt { sides, ..LatheOpt::default() }
}

/// The handle of a vessel whose side is at `x`, from `y0` to `y1`, standing `out` from it.
#[allow(clippy::too_many_arguments)]
pub fn handle(k: &mut Kit, mat: usize, x: f64, y0: f64, y1: f64, out: f64, rad: f64) {
    let pts = [[x * 0.96, y1, 0.0], [x + out * 0.65, y1 + 0.006, 0.0], [x + out, (y0 + y1) / 2.0 + (y1 - y0) * 0.12, 0.0], [x + out * 0.75, y0 + (y1 - y0) * 0.14, 0.0], [x * 0.96, y0, 0.0]];
    k.tube("handle", mat, &pts, &[rad], TubeOpt { sides: 5, ..TubeOpt::default() });
}
/// The glazed clay of a pot; `band`: from and to a height, in another material.
pub fn pot(k: &mut Kit, glaze: &str, band: Option<(f64, f64, usize)>, seed: f64) -> usize {
    let key = band.map_or_else(String::new, |(a, b, to)| format!("{a},{b},{to}"));
    let surface = mesh::tex(move |u, w, q| {
        if let Some((a, b, to)) = band {
            if w > a && w < b {
                q.m = to;
            }
        }
        q.l += (noise(u * 18.0 + seed, w * 18.0) - 0.5) * 0.12 + (noise(u * 60.0 + seed, w * 60.0) - 0.5) * 0.1 * seen_at(0.015, q.px);
    });
    kept(k, glaze, Stuff::Leather, surface, &format!("pot{seed}{key}"), More::default())
}

/// A jug: a hollow turned shape with a handle and a lip.
pub(super) fn jug(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall") * r.within(0.95, 1.05);
    let big = h * (0.22 + 0.16 * d.n("belly") / 100.0);
    let neck = h * (0.16 + r.within(0.0, 0.03));
    let col = glaze(d, r);
    let s0 = whole(r.next() * 9.0) as f64;
    let dip = kept(k, &blendc(col, "#3a2b22", 0.4), Stuff::Leather, None, "dip", More::default());
    let band = if r.is(0.6) { Some((h * 0.55, h * r.within(0.6, 0.66), dip)) } else { None };
    let body = pot(k, col, band, s0);
    let dark = kept(k, &blendc(col, "#1d1612", 0.65), Stuff::Leather, None, "in", More::default());
    let foot = big * 0.72;
    let prof = [
        [0.0, 0.0],
        [foot, 0.0],
        [foot * 1.06, h * 0.04],
        [big, h * 0.3],
        [big * 0.96, h * 0.46],
        [big * 0.62, h * 0.66],
        [neck, h * 0.76],
        [neck * 0.97, h * 0.86],
        [neck * 1.22, h * 0.98],
        [neck * 1.24, h],
        [neck * 1.08, h],
    ];
    let first = k.nv();
    k.lathe("jug", body, [0.0; 3], &prof, sides(14));
    k.lathe("inside", dark, [0.0; 3], &[[neck * 1.08, h], [neck * 0.85, h * 0.86], [big * 0.6, h * 0.55], [0.0, h * 0.5]], sides(14));
    pull_lip(k, first, h, d.n("lip"));
    handle(k, body, neck * 1.02, h * 0.42, h * 0.9, big * 0.78 + h * 0.04, h * 0.028);
}

/// Pulls the lip out at the side away from the handle, over the corners from `first` on.
fn pull_lip(k: &mut Kit, first: usize, h: f64, lip: f64) {
    let pull = h * 0.09 * lip / 100.0;
    // where the thing being built stands, and the way each of its axes goes
    let origin = k.put([0.0; 3]);
    let axes: [V3; 3] = std::array::from_fn(|i| {
        let end = k.put(std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
        std::array::from_fn(|j| end[j] - origin[j])
    });
    for n in first..k.nv() {
        let o = n * 8;
        let q: V3 = std::array::from_fn(|i| f64::from(k.mesh.v[o + i]) - origin[i]);
        let p: V3 = std::array::from_fn(|i| axes[i][0] * q[0] + axes[i][1] * q[1] + axes[i][2] * q[2]);
        let up = step(h * 0.86, h, p[1]);
        let long = p[0].hypot(p[2]);
        let to = (-p[0] / if long == 0.0 { 1.0 } else { long }).max(0.0);
        let w = pull * up * to.powf(10.0);
        if w > 0.0 {
            let moved = k.put([p[0] - w, p[1] + w * 0.25, p[2] * (1.0 - 0.5 * w / pull * 0.5)]);
            for (slot, v) in k.mesh.v[o..o + 3].iter_mut().zip(moved) {
                *slot = v as f32;
            }
        }
    }
}

/// A mug of clay, wood or pewter, full of ale or empty.
pub(super) fn mug(k: &mut Kit, d: &Val, r: &mut Draw) {
    let sort = if d.is("sort", "any") { *r.of(&["clay", "clay", "wood", "pewter"]) } else { d.s("sort") };
    let h = d.n("tall") * r.within(0.93, 1.07);
    let big = d.n("wide") / 2.0;
    let s0 = whole(r.next() * 9.0) as f64;
    let col = match sort {
        "wood" => "#86603e",
        "pewter" => "#8a8a86",
        _ => glaze(d, r),
    };
    let body = match sort {
        "wood" => {
            let staves = mesh::tex(move |u, w, q| {
                let s = u / 0.024;
                if s - s.floor() < 0.12 {
                    q.l -= 0.16;
                }
                q.l += (noise(u * 20.0, w * 90.0 + s0) - 0.5) * 0.14;
            });
            kept(k, col, Stuff::Wood, staves, "stave", More::default())
        }
        "pewter" => kept(k, col, Stuff::Metal, None, "pew", More::default()),
        _ => pot(k, col, None, s0),
    };
    let bulge = r.within(0.94, 1.14);
    let inner = kept(k, &blendc(col, "#1d1612", 0.55), Stuff::Leather, None, "in", More::default());
    k.lathe("mug", body, [0.0; 3], &[[0.0, 0.0], [big * 0.94, 0.0], [big, h * 0.05], [big * bulge, h * 0.45], [big * 0.97, h], [big * 0.84, h]], sides(12));
    k.lathe("inside", inner, [0.0; 3], &[[big * 0.84, h], [big * 0.82, h * 0.2], [0.0, h * 0.18]], sides(12));
    if d.is("full", "ale") {
        let foam = mesh::tex(|u, w, q| q.l += 0.1 * noise(u * 50.0, w * 50.0));
        let ale = kept(k, "#a8782f", Stuff::Water, foam, "ale", More::default());
        k.lathe("ale", ale, [0.0; 3], &[[big * 0.84, h * 0.86], [0.0, h * 0.87]], sides(12));
    }
    if sort == "wood" {
        for y in [h * 0.16, h * 0.76] {
            let hoop = kept(k, "#5a5650", Stuff::Metal, None, "hoop", More::default());
            let ring = [[big * bulge + 0.0015, 0.0], [big * bulge + 0.003, 0.006], [big * bulge + 0.0015, 0.012]];
            k.lathe("hoop", hoop, [0.0, y, 0.0], &ring, sides(12));
        }
    }
    handle(k, body, big * 0.97, h * 0.2, h * 0.82, big * 0.7, h * 0.06);
}

/// A plate with what is left on it.
pub(super) fn plate(k: &mut Kit, d: &Val, r: &mut Draw) {
    let sort = if d.is("sort", "any") { *r.of(&["wood", "earth", "cream", "blue", "pewter"]) } else { d.s("sort") };
    let big = d.n("wide") / 2.0;
    let h = d.n("deep");
    let col = match sort {
        "wood" => "#946c46",
        "pewter" => "#8d8c87",
        _ => glaze_of(sort),
    };
    let rim = kept(k, &blendc(col, "#2e241c", 0.3), Stuff::Leather, None, "rim", More::default());
    let body = match sort {
        "wood" => kept(k, col, Stuff::Wood, tex::wood(Wood { grain: 1.3, seed: 5.0, ..Wood::default() }), "plw", More::default()),
        "pewter" => kept(k, col, Stuff::Metal, None, "pew", More::default()),
        _ => pot(k, col, None, 3.0),
    };
    k.lathe("plate", body, [0.0; 3], &[[0.0, 0.0], [big * 0.62, 0.0], [big * 0.66, h * 0.15], [big, h * 0.85], [big, h]], sides(16));
    k.lathe("rim", rim, [0.0; 3], &[[big, h], [big * 0.9, h * 1.04]], sides(16));
    k.lathe("dish", body, [0.0; 3], &[[big * 0.9, h * 1.04], [big * 0.66, h * 0.5], [0.0, h * 0.45]], sides(16));
    let crumbs = d.n("crumbs");
    let mut i = 0.0;
    while i < crumbs {
        let a = r.next() * TAU;
        let q = if crumbs > 1.0 { big * 0.33 } else { 0.0 };
        let p = [(a + i * 2.1).sin() * q, h * 0.45, (a + i * 2.1).cos() * q];
        let what = *r.of(&["bread", "meat", "egg", "greens"]);
        let s = big * r.within(0.3, 0.42);
        let (c, hi, w) = match what {
            "bread" => ("#c4944f", 0.7, 1.0),
            "meat" => ("#8a4a36", 0.45, 0.8),
            "egg" => ("#ded2b4", 0.55, 0.75),
            _ => ("#718048", 0.45, 1.0),
        };
        let food = kept(k, c, Stuff::Leather, skin(i, 0.24, 0.012), what, More::default());
        let bump = |v: V3| 1.0 + (noise(v[0] * 4.0 + i, v[2] * 4.0) - 0.5) * 0.35;
        let opt = BallOpt { rows: 5, sides: 8, bump: Some(&bump), ..BallOpt::default() };
        k.ball("food", food, add(p, [0.0, s * hi * 0.55, 0.0]), [s * w, s * hi, s * 0.8], opt);
        i += 1.0;
    }
}

/// A candle: a dish or stick, wax with runs down it, a wick and its flame.
pub(super) fn candle(k: &mut Kit, d: &Val, r: &mut Draw) {
    let hold = if d.is("holder", "any") { *r.of(&["dish", "stick"]) } else { d.s("holder") };
    let h = d.n("tall");
    let big = d.n("thick") / 2.0;
    let col = *r.of(&["#9a7c46", "#6d6a64", "#8a6a3e"]);
    let metal = kept(k, col, Stuff::Metal, None, &format!("stick{hold}"), More::default());
    let lit = !d.is("lit", "no");
    let shine = if lit { More { glow: 0.4, always: true, ..More::default() } } else { More::default() };
    let wax = kept(k, "#dccb9d", Stuff::Leather, skin(2.0, 0.08, 0.02), &format!("wax{}", d.s("lit")), shine);
    let y = if hold == "dish" {
        k.lathe("dish", metal, [0.0; 3], &[[0.0, 0.0], [0.062, 0.0], [0.075, 0.012], [0.07, 0.016], [0.055, 0.008], [0.0, 0.008]], sides(14));
        handle(k, metal, 0.07, 0.002, 0.022, 0.03, 0.005);
        0.008
    } else {
        let stick = [[0.0, 0.0], [0.06, 0.0], [0.055, 0.012], [0.016, 0.03], [0.011, 0.07], [0.022, 0.085], [0.011, 0.1], [0.014, 0.13], [0.036, 0.145], [0.033, 0.152], [0.0, 0.15]];
        k.lathe("stick", metal, [0.0; 3], &stick, sides(14));
        0.15
    };
    k.lathe("wax", wax, [0.0, y, 0.0], &[[big, 0.0], [big * 0.96, h * 0.9], [big * 1.02, h], [big * 0.7, h * 1.0], [0.0, h * 0.95]], sides(12));
    let drips = d.n("drips");
    let mut i = 0.0;
    while i < drips {
        let a = r.next() * TAU;
        let l = h * r.within(0.15, 0.75);
        let (x, z) = (a.sin() * big, a.cos() * big);
        let run = [[x * 0.85, y + h * 1.0, z * 0.85], [x * 1.04, y + h - l * 0.5, z * 1.04], [x * 1.1, y + h - l, z * 1.1]];
        k.tube("run", wax, &run, &[big * 0.14, big * 0.17, big * 0.28], TubeOpt { sides: 5, ..TubeOpt::default() });
        i += 1.0;
    }
    let wick = kept(k, "#2e2620", Stuff::Cloth, None, "wick", More::default());
    let pts = [[0.0, y + h * 0.95, 0.0], [0.001, y + h + 0.008, 0.0], [0.005, y + h + 0.013, 0.0]];
    k.tube("wick", wick, &pts, &[0.0018], TubeOpt { sides: 4, ..TubeOpt::default() });
    if lit {
        let p = d.n("flicker") / 8.0 * TAU;
        let lean = r.within(-0.004, 0.004) + 0.004 * p.sin();
        let up = 0.007 * (p * 2.0 + 1.0).sin();
        let flame = kept(k, "#f3b64c", Stuff::Glow, None, "flame", More { glow: 1.0, always: true, ..More::default() });
        let pts = [[0.0, y + h + 0.01, 0.0], [0.0, y + h + 0.022, 0.0], [lean * 0.6, y + h + 0.038 + up * 0.4, 0.0], [lean * 1.6, y + h + 0.058 + up, 0.0]];
        k.tube("flame", flame, &pts, &[0.003, 0.01, 0.007, 0.0005], TubeOpt { sides: 8, ..TubeOpt::default() });
        k.lamp(Lamp { p: [0.0, y + h + 0.035, 0.0], when: When::Always, reach: 3.0, strength: 0.8, ..Lamp::default() });
    }
}

/// A bottle of glass or glazed clay, corked.
pub(super) fn bottle(k: &mut Kit, d: &Val, r: &mut Draw) {
    let sort = if d.is("sort", "any") { *r.of(&["green glass", "brown glass", "clay", "flask"]) } else { d.s("sort") };
    let flask = sort == "flask";
    let h = d.n("tall") * r.within(0.95, 1.05);
    let big = d.n("wide") / 2.0;
    let nl = h * (0.12 + 0.24 * d.n("neck") / 100.0);
    let sh = h - nl;
    let neck = big * 0.3;
    let s0 = whole(r.next() * 9.0) as f64;
    let body_m = if sort == "clay" {
        let col = *r.of(&["#8d5a3c", "#b09a74", "#6c5b48"]);
        pot(k, col, None, s0)
    } else {
        let col = match sort {
            "green glass" => "#587052",
            "brown glass" => "#7c5130",
            _ => "#5f7672",
        };
        let ripple = mesh::tex(move |u, w, q| q.l += (noise(u * 30.0 + s0, w * 8.0) - 0.5) * 0.1);
        kept(k, col, Stuff::Glass, ripple, "glass", More::default())
    };
    let mut body = if flask {
        vec![[0.0, 0.0], [big * 0.6, 0.0], [big * 0.95, sh * 0.2], [big * 1.1, sh * 0.45], [big * 0.8, sh * 0.75], [neck * 1.1, sh]]
    } else {
        vec![[0.0, 0.0], [big * 0.9, 0.0], [big, sh * 0.06], [big, sh * 0.68], [big * 0.8, sh * 0.82], [neck * 1.1, sh]]
    };
    body.extend([[neck, h - 0.02], [neck * 1.3, h - 0.012], [neck * 1.3, h], [0.0, h]]);
    k.lathe("bottle", body_m, [0.0; 3], &body, sides(14));
    let cork = kept(k, "#a07a4e", Stuff::Wood, skin(4.0, 0.2, 0.008), "cork", More::default());
    k.lathe("cork", cork, [0.0, h, 0.0], &[[neck * 0.85, 0.0], [neck * 0.95, 0.022], [0.0, 0.024]], sides(8));
    if r.is(0.55) {
        let writing = mesh::tex(|u, w, q| {
            if q.px < 0.004 && w > 0.008 && w < 0.04 && (w / 0.012 % 1.0) < 0.3 && noise(u * 120.0, w * 40.0) > 0.4 {
                q.l -= 0.3;
            }
        });
        let label = kept(k, "#cfbf98", Stuff::Paper, writing, "label", More::default());
        let y = sh * r.within(0.28, 0.4);
        let ring = [[big * (if flask { 1.11 } else { 1.012 }), 0.0], [big * (if flask { 1.1 } else { 1.012 }), 0.05]];
        k.lathe("label", label, [0.0, y, 0.0], &ring, LatheOpt { sides: 14, from: -70.0, to: 70.0 });
    }
    if flask || (sort == "clay" && r.is(0.5)) {
        let cord = kept(k, "#8a7450", Stuff::Cloth, None, "cord", More::default());
        let ring: Vec<V3> = (0..13)
            .map(|i| {
                let a = f64::from(i) / 12.0 * (PI * 2.0);
                [a.sin() * neck * 1.25, sh + 0.012, a.cos() * neck * 1.25]
            })
            .collect();
        k.tube("cord", cord, &ring, &[0.005], TubeOpt { sides: 5, cap: false });
    }
}
