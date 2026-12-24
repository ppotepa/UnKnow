//! Bread, cheese, apples, cabbage and fish.
use super::{blendc, skin, m as kept, POTTERY};
use solid::math::{add, clamp, fixed, hash, noise, round, whole, RAD, TAU, V3};
use solid::mesh;
use solid::tex::{self, seen_at, Wood};
use solid::{BallOpt, BoxOpt, Draw, Kit, LatheOpt, More, SheetOpt, Stuff, TubeOpt, Turn, Val};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The colours of apples of each sort.
pub const APPLE: [(&str, &[&str]); 4] = [
    ("red", &["#9c3c30", "#a84a32", "#8d3434"]),
    ("green", &["#97a04a", "#a8a452", "#879243"]),
    ("yellow", &["#c9a447", "#bf9540", "#cfae5a"]),
    ("mixed", &["#9c3c30", "#b06a36", "#a8a452", "#c9a447"]),
];
/// The colours of fish of no named sort.
pub const FISH: [&str; 4] = ["#66737a", "#7a7560", "#57707a", "#8a6f55"];

/// Bread: a flat underside, a lumpy dome, pale cuts where the crust opened.
pub(super) fn loaf(k: &mut Kit, d: &Val, r: &mut Draw) {
    let size = d.n("size");
    let long = d.is("shape", "long") || (d.is("shape", "any") && r.is(0.45));
    let rx = (if long { 0.2 } else { 0.13 }) * size;
    let rz = (if long { 0.085 } else { 0.125 }) * size;
    let h = (if long { 0.1 } else { 0.115 }) * size * r.within(0.9, 1.1);
    let bend = if long { r.within(-0.02, 0.02) } else { 0.0 };
    let s0 = r.next() * 9.0;
    let crust = blendc("#c99550", "#7d4a28", clamp(d.n("bake") / 100.0 + r.within(-0.1, 0.1), 0.0, 1.0));
    let pale = blendc(&crust, "#ecd3a0", 0.45);
    let n = round(d.n("cuts"));
    let slant = r.within(-0.5, 0.5);
    let crumb = kept(k, &pale, Stuff::Leather, None, "crumb", More::default());
    let bread = mesh::tex(move |u, w, q| {
        q.l += (noise(u * 55.0 + s0, w * 55.0) - 0.5) * 0.45 * seen_at(0.02, q.px) + (noise(u * 14.0 + s0, w * 14.0) - 0.5) * 0.4;
        // u is how far along the loaf, w across: the cuts lie slantwise over the top
        let mut i = 0.0;
        while i < n {
            let at = (i - (n - 1.0) / 2.0) * rx * 1.45 / n.max(1.0);
            let e = (u - at - w * slant).abs();
            if e < 0.007 * size * (1.0 - w.abs() / rz) && w.abs() < rz * 0.65 {
                q.m = crumb;
                if e > 0.004 * size {
                    q.l -= 0.18;
                }
            }
            i += 1.0;
        }
    });
    let mat = k.mat(&crust, Stuff::Wood, bread);
    let at = |s: f64, t: f64| {
        let (a, b) = (s * PI, t * TAU);
        let (sn, c) = (a.sin(), a.cos());
        let (x, z) = (b.sin() * sn, b.cos() * sn);
        let lump = 1.0 + (noise(x * 2.1 + s0, z * 2.1 + c) - 0.5) * 0.16;
        let y = if c > 0.0 { h * 0.3 + h * 0.7 * c.powf(0.8) * lump } else { h * 0.3 * (1.0 - (-c).powf(0.45)) };
        [x * rx * lump, y, z * rz * lump + bend * (x * x - 0.4)]
    };
    let uv = |s: f64, t: f64| {
        let a = s * PI;
        [(t * TAU).sin() * a.sin() * rx, (t * TAU).cos() * a.sin() * rz + if s > 0.5 { 1.0 } else { 0.0 }]
    };
    k.sheet("loaf", mat, 8, 16, at, SheetOpt { uv: Some(&uv), closed: true, out: None });
}

/// Cheese: a wheel with a wedge cut out, and the wedge beside it.
pub(super) fn cheese(k: &mut Kit, d: &Val, r: &mut Draw) {
    let rad = 0.15 * d.n("size");
    let h = d.n("tall");
    let a = d.n("cut");
    let sort = if d.is("rind", "any") { *r.of(&["yellow", "orange", "white", "red wax"]) } else { d.s("rind") };
    let col = match sort {
        "yellow" => "#c99a45",
        "orange" => "#bd7a37",
        "white" => "#d5c9a6",
        _ => "#8e3f33",
    };
    let s0 = r.next() * 9.0;
    let rind = kept(k, col, Stuff::Leather, skin(s0, 0.28, 0.035), "rind", More::default());
    let holes = mesh::tex(|u, w, q| {
        let (i, j) = ((u / 0.028).floor(), (w / 0.028).floor());
        let h = hash(i * 7.7 + j * 13.1);
        if h > 0.7 && (u / 0.028 - i - 0.5).hypot(w / 0.028 - j - 0.5) < (h - 0.7) * 1.1 + 0.08 {
            q.l -= 0.2;
        }
    });
    let paste = kept(k, "#e3c471", Stuff::Leather, holes, "paste", More::default());
    let prof = [[0.0, 0.0], [rad * 0.93, 0.0], [rad, h * 0.18], [rad * 1.015, h * 0.5], [rad, h * 0.82], [rad * 0.93, h], [0.0, h]];
    let piece = |k: &mut Kit, from: f64, to: f64, off: V3| {
        k.at(off, 0.0, |k| {
            let sides = round((to - from) / 15.0).max(3.0) as usize;
            k.lathe("cheese", rind, [0.0; 3], &prof, LatheOpt { sides, from, to });
            if to - from < 360.0 {
                for (first, g) in [(true, from), (false, to)] {
                    let (x, z) = ((g * RAD).sin(), (g * RAD).cos());
                    let mut pts: Vec<V3> = prof.iter().map(|&[rr, y]| [x * rr, y, z * rr]).collect();
                    let mut uv = prof.to_vec();
                    if !first {
                        pts.reverse();
                        uv.reverse();
                    }
                    k.face("cut", paste, &pts, Some(&uv));
                }
            }
        });
    };
    let turn = r.within(-25.0, 25.0);
    if a < 5.0 {
        piece(k, 0.0, 360.0, [0.0; 3]);
    } else {
        piece(k, turn + a / 2.0, turn + 360.0 - a / 2.0, [0.0; 3]);
        let g = turn * RAD;
        let far = rad * 0.3;
        piece(k, turn - a / 2.0, turn + a / 2.0, [g.sin() * far, 0.0, g.cos() * far]);
    }
}

/// One apple; used by the bowl, the barrel and the stall.
pub fn apple(k: &mut Kit, p: V3, rad: f64, col: &str, r: &mut Draw, low: bool) {
    let body = kept(k, col, Stuff::Leather, skin(3.0, 0.14, 0.025), "apple", More::default());
    let lean = r.within(-0.25, 0.25);
    let back = r.within(-0.25, 0.25);
    let profile = [[0.0, 0.1 * rad], [rad * 0.7, 0.06 * rad], [rad, rad * 0.9], [rad * 0.75, rad * 1.65], [0.0, rad * 1.6]];
    k.lathe("apple", body, p, &profile, LatheOpt { sides: 6, ..LatheOpt::default() });
    if low {
        return;
    }
    let stalk = kept(k, "#5e4429", Stuff::Wood, None, "stalk", More::default());
    let ends = [add(p, [0.0, rad * 1.6, 0.0]), add(p, [lean * rad, rad * 2.15, back * rad])];
    k.tube("stalk", stalk, &ends, &[rad * 0.08], TubeOpt { sides: 3, cap: false });
}

/// A heap of `n`: layers of rings, each on the hollows of the one below; `f` puts one at a place.
pub fn heap(n: f64, big: f64, rad: f64, y: f64, r: &mut Draw, mut f: impl FnMut(&mut Draw, V3)) {
    let mut done = 0.0;
    let mut l = 0;
    while done < n && l < 5 {
        let rl = big - f64::from(l) * rad * 0.95;
        let up = y + f64::from(l) * rad * 1.45;
        if rl <= rad * 0.3 {
            let x = r.within(-0.3, 0.3) * rad;
            let z = r.within(-0.3, 0.3) * rad;
            f(r, [x, up, z]);
            return;
        }
        let mut rings = Vec::new();
        let mut ring = rl - rad * 0.85;
        while ring > -rad * 0.6 {
            rings.push(ring);
            ring -= rad * 1.85;
        }
        rings.reverse();
        for ring in rings {
            let c = if ring < rad * 0.8 { 1.0 } else { (TAU * ring / (rad * 1.9)).floor() };
            let a0 = r.next() * TAU;
            let left = c.min(n - done);
            let mut i = 0.0;
            while i < left {
                let a = a0 + i / left * TAU;
                let q = if c == 1.0 { 0.0 } else { ring * if left < c * 0.5 { 0.6 } else { 1.0 } };
                let x = a.sin() * q + r.within(-0.1, 0.1) * rad;
                let h = up + r.within(-0.12, 0.18) * rad;
                let z = a.cos() * q + r.within(-0.1, 0.1) * rad;
                f(r, [x, h, z]);
                i += 1.0;
                done += 1.0;
            }
        }
        l += 1;
    }
}

/// A bowl of apples.
pub(super) fn apples(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("wide") / 2.0;
    let rad = 0.04 * d.n("ripe");
    let wood = d.is("bowl", "wood");
    let col = if wood { "#8c603a" } else { POTTERY.iter().find(|(n, _)| *n == d.s("bowl")).map_or("", |p| p.1) };
    let surface = if wood { tex::wood(Wood { grain: 1.2, seed: 4.0, ..Wood::default() }) } else { skin(2.0, 0.16, 0.03) };
    let bowl = kept(k, col, if wood { Stuff::Wood } else { Stuff::Leather }, surface, "bowl", More::default());
    let profile = [
        [0.0, 0.0],
        [big * 0.52, 0.0],
        [big * 0.55, 0.012],
        [big * 0.86, 0.04],
        [big, 0.085],
        [big * 1.02, 0.095],
        [big * 0.94, 0.097],
        [big * 0.82, 0.052],
        [0.0, 0.024],
    ];
    k.lathe("bowl", bowl, [0.0; 3], &profile, LatheOpt { sides: 12, ..LatheOpt::default() });
    let cols: &[&str] = APPLE.iter().find(|(n, _)| *n == d.s("colour")).map_or(&[], |p| p.1);
    heap(round(d.n("count")), big * 0.86, rad, 0.035, r, |r, p| {
        let size = rad * r.within(0.9, 1.08);
        let col = *r.of(cols);
        apple(k, p, size, col, r, false);
    });
}

/// Cabbage: a tight head inside loose leaves that open outward.
pub fn cabbage(k: &mut Kit, r: &mut Draw, big: f64, col: &str, leaves: f64, s0: f64) {
    let inner = blendc(col, "#e4e0bc", 0.42);
    let veins = mesh::tex(move |u, w, q| {
        let v = ((u * 16.0 + (w * 30.0 + s0).sin() * 0.6 + s0) % 1.0 + 1.0) % 1.0;
        q.l += if v < 0.08 {
            0.4
        } else if v < 0.3 {
            -0.14
        } else {
            0.0
        } + (noise(u * 40.0 + s0, w * 20.0) - 0.5) * 0.25 * seen_at(0.04, q.px);
    });
    let head = kept(k, &inner, Stuff::Leather, veins, &format!("head{s0}"), More::default());
    let ribs = mesh::tex(move |u, w, q| {
        let rib = u.abs();
        let vein = (((w * 34.0 + rib * 40.0) % 1.0 + 1.0) % 1.0 - 0.5).abs();
        q.l += if rib < 0.006 + 0.008 * (1.0 - w / (big * 2.0)) {
            0.5
        } else if vein < 0.1 && q.px < 0.006 {
            0.28
        } else {
            0.0
        } + (noise(u * 30.0 + s0, w * 30.0) - 0.5) * 0.3;
    });
    let leaf = kept(k, col, Stuff::Leather, ribs, &format!("leaf{s0}"), More::default());
    let y0 = big * 0.92;
    let bump = |v: V3| 1.0 + (noise(v[0] * 3.0 + s0, v[2] * 3.0 + v[1] * 2.0) - 0.5) * 0.14;
    k.ball("head", head, [0.0, y0, 0.0], [big * 0.82, big * 0.86, big * 0.82], BallOpt { rows: 8, sides: 14, bump: Some(&bump), ..BallOpt::default() });
    let mut i = 0.0;
    while i < leaves {
        let a = i / leaves * TAU * (if leaves > 6.0 { 2.0 } else { 1.0 }) + r.within(-0.4, 0.4);
        let wide = r.within(0.8, 1.1);
        let low = i < leaves / 2.0;
        let reach = r.within(0.45, 1.2) * (if low { 1.2 } else { 0.25 });
        let up = r.within(0.7, 1.05) * (if low { 0.45 } else { 1.25 });
        // from the foot, round the head, then curling away at its edge
        let at = |s: f64, t: f64| {
            let e = t * 2.0 - 1.0;
            let g = a + e * wide * (0.35 + 0.75 * ((s * 1.15).min(1.0) * PI * 0.62).sin());
            let el = -1.45 + s * (1.45 + up);
            let rr = big * (0.88 + 0.1 * (if low { 1.0 } else { 0.0 })) + big * 0.55 * reach * s.powf(4.0) + big * 0.05 * noise(e * 4.0 + i * 9.0, s * 4.0) * s;
            let edge = 1.0 - e.abs().powf(3.0) * 0.35 * s;
            [g.sin() * (el * edge).cos() * rr, (y0 + (el * edge).sin() * big * 0.93 + big * 0.07 * (e * 7.0 + i).sin() * s * s).max(0.004), g.cos() * (el * edge).cos() * rr]
        };
        let uv = |s: f64, t: f64| [(t - 0.5) * big * 2.0, s * big * 2.0];
        k.sheet("leaf", leaf, 7, 8, at, SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
        i += 1.0;
    }
}

/// A cabbage by itself.
pub(super) fn cabbage_alone(k: &mut Kit, d: &Val, r: &mut Draw) {
    let sort = match d.s("colour") {
        "green" => "#5f7a45",
        "red" => "#6e4766",
        _ => "#93a066",
    };
    let col = blendc(sort, "#3f5a4a", d.n("tint") / 250.0);
    let leaves = round(d.n("leaves"));
    let s0 = whole(r.next() * 9.0) as f64;
    cabbage(k, r, 0.11 * d.n("size"), &col, leaves, s0);
}

/// One fish lying on its side, head toward +x; `long` along, about a quarter as high.
pub fn fish(k: &mut Kit, r: &mut Draw, long: f64, col: &str, bendy: f64, low: bool) {
    let belly = "#c9c2ae";
    let (big, thick) = (long * 0.14, long * 0.055);
    let bend = r.within(-0.07, 0.07) * long * bendy;
    let s0 = whole(r.next() * 9.0) as f64;
    // the belly's material is made after the skin that names it
    let under = Arc::new(AtomicUsize::new(0));
    let named = under.clone();
    let scales = mesh::tex(move |u, w, q| {
        let t = u / long;
        let side = w.sin();
        if side < -0.25 {
            q.m = named.load(Ordering::Relaxed);
        } else {
            q.l += if side > 0.55 { -0.14 } else { 0.02 };
        }
        let sx = u / 0.018 + ((w / 0.42).floor() as i64 & 1) as f64 * 0.5;
        let f = sx - sx.floor();
        if f < 0.22 && t < 0.74 && q.px < 0.007 {
            q.l -= 0.12;
        }
        if (t - 0.77).abs() < 0.012 {
            q.l -= 0.22;
        }
        q.l += (noise(u * 30.0 + s0, w * 6.0) - 0.5) * 0.1;
    });
    let skin_m = kept(k, col, Stuff::Metal, scales, &format!("fish{:.2}", fixed(long, 2)), More::default());
    under.store(kept(k, belly, Stuff::Leather, None, "belly", More::default()), Ordering::Relaxed);
    let mid = |t: f64| bend * (t * PI * 1.1).sin();
    let hh = |t: f64| big * (PI * clamp(t * 0.86 + 0.04, 0.0, 1.0)).sin().powf(0.75).max(0.14) * if t > 0.97 { 0.4 } else { 1.0 };
    let at = |s: f64, t: f64| {
        let x = (s - 0.5) * long;
        let g = t * TAU;
        let h = if s >= 1.0 { 0.0 } else { hh(s) * if s <= 0.0 { 0.6 } else { 1.0 } };
        let th = thick * (h / big);
        [x, thick + g.cos() * th, g.sin() * h + mid(s)]
    };
    let uv = |s: f64, t: f64| [s * long, t * TAU];
    k.sheet("fish", skin_m, if low { 6 } else { 11 }, if low { 7 } else { 10 }, at, SheetOpt { uv: Some(&uv), closed: true, out: None });
    let rays = mesh::tex(|u, w, q| {
        if ((u + w) * 90.0 % 1.0) < 0.35 && q.px < 0.006 {
            q.l -= 0.14;
        }
    });
    let fin = kept(k, &blendc(col, "#3a3a3a", 0.3), Stuff::Leather, rays, "fin", More::default());
    let (x0, z0, y) = (-0.5 * long, mid(0.0), thick);
    let tail = [
        [x0 + 0.012, y, z0 - big * 0.14],
        [x0 - long * 0.17, y * 0.5, z0 - big * 1.05],
        [x0 - long * 0.1, y * 0.8, z0],
        [x0 - long * 0.17, y * 0.5, z0 + big * 1.05],
        [x0 + 0.012, y, z0 + big * 0.14],
    ];
    k.face("tail", fin, &tail, None);
    if low {
        return;
    }
    for (t, side, hi, w) in [(0.55, -1.0, 0.55, 0.2), (0.4, 1.0, 0.35, 0.12)] {
        let x = (t - 0.5) * long;
        let h = hh(t);
        let z = mid(t) + side * h * 0.82;
        k.face("fin", fin, &[[x + w * long * 0.5, y * 0.9, z], [x - w * long * 0.5, y * 0.4, z + side * big * hi], [x - w * long * 0.4, y * 0.9, z - side * big * 0.1]], None);
    }
    let e = 0.36 * long;
    let ez = mid(0.86) - hh(0.86) * 0.38;
    let ey = thick + thick * (hh(0.86) / big) * 0.93;
    let eye = kept(k, "#d8c98a", Stuff::Leather, None, "eye", More::default());
    let round_opt = BallOpt { rows: 3, sides: 6, ..BallOpt::default() };
    k.ball("eye", eye, [e, ey, ez], [long * 0.028, long * 0.012, long * 0.028], round_opt);
    let pupil = kept(k, "#2a2420", Stuff::Glass, None, "pupil", More::default());
    k.ball("pupil", pupil, [e, ey + long * 0.009, ez], [long * 0.015, long * 0.007, long * 0.015], round_opt);
}

/// Some fish, on a board or on nothing.
pub(super) fn fishes(k: &mut Kit, d: &Val, r: &mut Draw) {
    let n = round(d.n("count"));
    let long = d.n("long");
    let col = match d.s("colour") {
        "herring" => Some("#66737a"),
        "trout" => Some("#8a6f55"),
        "perch" => Some("#72764f"),
        _ => None,
    };
    let row = long * 0.32;
    let y = if d.is("on", "board") { 0.025 } else { 0.0 };
    if y != 0.0 {
        let board = kept(k, "#8f6a44", Stuff::Wood, tex::wood(Wood { board: 0.09, seed: 2.0, ..Wood::default() }), "fboard", More::default());
        let turn = Turn::Y(r.within(-4.0, 4.0));
        k.block("board", board, [0.0; 3], [long * 1.45, y, row * n + 0.06], BoxOpt { turn, ..BoxOpt::default() });
    }
    let mut i = 0.0;
    while i < n {
        let x = r.within(-0.05, 0.05) * long + 0.03 * long;
        let turn = r.within(-9.0, 9.0) + if r.is(0.18) { 180.0 } else { 0.0 };
        k.at([x, y, (i - (n - 1.0) / 2.0) * row], turn, |k| {
            let size = long * r.within(0.86, 1.06);
            let col = match col {
                Some(col) => col,
                None => *r.of(&FISH),
            };
            fish(k, r, size, col, 1.0, false);
        });
        i += 1.0;
    }
}

/// A small loaf for heaps, cheap enough for dozens. `long`: its shape, drawn when not said.
pub fn bun(k: &mut Kit, r: &mut Draw, p: V3, size: f64, turn: impl Into<Turn>, long: Option<bool>) {
    let long = long.unwrap_or_else(|| r.is(0.5));
    let rx = (if long { 0.19 } else { 0.125 }) * size;
    let rz = (if long { 0.075 } else { 0.115 }) * size;
    let h = 0.11 * size;
    let col = *r.of(&["#c08a46", "#ab6e34", "#cd9d58", "#96592c"]);
    let pale = kept(k, "#e0bf85", Stuff::Leather, None, "crumb", More::default());
    let s0 = r.next() * 9.0;
    let crust = mesh::tex(move |u, w, q| {
        q.l += (noise(u * 30.0 + s0, w * 30.0) - 0.5) * 0.3;
        if w.abs() < rz * 0.6 && ((((u - w * 0.4) / (0.075 * size) + 9.5) % 1.0) - 0.5).abs() < 0.09 * (1.0 - w.abs() / rz) && u.abs() < rx * 0.75 {
            q.m = pale;
        }
    });
    let bread = kept(k, col, Stuff::Wood, crust, &format!("bun{col}{long}"), More::default());
    let at = |s: f64, t: f64| {
        let (a, b) = (s * PI, t * TAU);
        let (sn, c) = (a.sin(), a.cos());
        let y = if c > 0.0 { h * 0.3 + h * 0.7 * c.powf(0.7) } else { h * 0.3 * (1.0 - (-c).powf(0.5)) };
        [b.sin() * sn * rx, y, b.cos() * sn * rz]
    };
    let uv = |s: f64, t: f64| [(t * TAU).sin() * (s * PI).sin() * rx, (t * TAU).cos() * (s * PI).sin() * rz];
    k.at(p, turn, |k| k.sheet("bun", bread, 4, 8, at, SheetOpt { uv: Some(&uv), closed: true, out: None }));
}
