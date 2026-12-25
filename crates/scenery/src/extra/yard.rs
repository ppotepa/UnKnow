//! A wicket gate, a fire basket and the den of a beast.
use super::{extra, flame, glows, iron, light, ring_at, rough, season, wood};
use crate::materials::BASKET_FLAME;
use crate::goods::{blendc, on_round, on_top};
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, noise, TAU, V3};
use solid::{BallOpt, BoxOpt, Draw, Kit, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// A wicket gate between two posts, one tile wide, open by 0 to 1.
fn wicket(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall");
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let post = wood(k, &blendc("#57473a", "#746b5c", age), r.next() * 9.0);
    let pale = wood(k, &blendc("#96714a", "#857c6c", age), r.next() * 9.0);
    let edge = wood(k, &blendc("#a88660", "#90877a", age), r.next() * 9.0);
    let iron = iron(k, d.n("age"));
    let stone = rough(k, "#8b847a", Stuff::Stone, 0.07, 0.25, 4.0);
    for s in [-1.0, 1.0] {
        let x = s * 0.45;
        let lean = r.within(-0.02, 0.02) * age;
        let top = h * 1.12;
        k.block("post", post, [x, 0.0, 0.0], [0.1, top, 0.1], BoxOpt { turn: solid::Turn::Y(lean * 90.0), ..BoxOpt::default() });
        k.block("cap", edge, [x, top, 0.0], [0.13, 0.035, 0.13], BoxOpt { taper: [0.4, 0.4], ..BoxOpt::default() });
        for _ in 0..3 {
            let a = r.next() * TAU;
            let size = r.within(0.035, 0.06);
            let p = [x + a.cos() * 0.08, 0.02, a.sin() * 0.08];
            k.ball("stone", stone, p, [size, size * 0.7, size], BallOpt { rows: 4, sides: 7, ..BallOpt::default() });
        }
        on_top(k, r, season, [x, top + 0.03, 0.0], 0.11, 0.11, Some(0.03));
    }
    let open = d.n("open");
    let n = d.n("pales").round() as usize;
    let pointed = d.is("tops", "pointed");
    k.at([-0.4, 0.0, 0.0], -open * 100.0, |k| {
        let long = 0.8;
        for y in [h * 0.28, h * 0.76] {
            k.block("rail", post, [long / 2.0, y, -0.028], [long - 0.02, 0.07, 0.03], BoxOpt::default());
            k.block("hinge", iron, [0.06, y + 0.022, 0.026], [0.16, 0.026, 0.006], BoxOpt::default());
        }
        k.beam("brace", post, [0.04, h * 0.3, -0.028], [long - 0.04, h * 0.78, -0.028], 0.028, 0.05, solid::BeamOpt { up: [0.0, 0.0, 1.0], ..Default::default() });
        let gap = long / n as f64;
        for i in 0..n {
            let x = gap * (i as f64 + 0.5);
            let w = gap * 0.34;
            let high = h * r.within(0.94, 1.03);
            let tip = if pointed { high - gap * 0.45 } else { high };
            let mut outline = vec![[x - w, 0.07], [x + w, 0.07], [x + w, tip]];
            if pointed {
                outline.push([x, high]);
            }
            outline.push([x - w, tip]);
            for side in [1.0, -1.0] {
                let mut pts: Vec<V3> = outline.iter().map(|p| [p[0], p[1], side * 0.012]).collect();
                if side < 0.0 {
                    pts.reverse();
                }
                k.face("pale", pale, &pts, None);
            }
            for j in 0..outline.len() {
                let (a, b) = (outline[j], outline[(j + 1) % outline.len()]);
                k.face("pale", edge, &[[a[0], a[1], -0.012], [b[0], b[1], -0.012], [b[0], b[1], 0.012], [a[0], a[1], 0.012]], None);
            }
            for y in [h * 0.28, h * 0.76] {
                k.ball("nail", iron, [x, y + 0.035, 0.012], [0.009; 3], BallOpt { rows: 2, sides: 5, ..BallOpt::default() });
            }
        }
        k.tube("latch", iron, &[[long - 0.1, h * 0.8, 0.02], [long + 0.03, h * 0.8, 0.02]], &[0.008], TubeOpt { sides: 6, ..TubeOpt::default() });
    });
}

/// A basket of iron on three legs with a fire in it.
fn firebasket(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall");
    let big = d.n("wide") / 2.0;
    let lit = !d.is("lit", "no");
    let iron = iron(k, d.n("wear"));
    let coal = rough(k, "#2e2522", Stuff::Bark, 0.05, 0.25, r.next() * 9.0);
    let glow = glows(k);
    let base = h - 0.3;
    let turn = r.next();
    for i in 0..3 {
        let a = turn + f64::from(i) / 3.0;
        let foot = ring_at(big * 1.5, 0.012, a);
        k.tube("leg", iron, &[foot, ring_at(big * 0.4, base * 0.6, a), ring_at(big * 0.55, base, a)], &[0.018], TubeOpt { sides: 6, ..TubeOpt::default() });
        k.tube("toe", iron, &[foot, ring_at(big * 1.7, 0.01, a)], &[0.015, 0.01], TubeOpt { sides: 5, ..TubeOpt::default() });
    }
    for (y, q) in [(base, 0.65), (base + 0.14, 0.92), (base + 0.3, 1.0)] {
        let ring: Vec<V3> = (0..17).map(|i| ring_at(big * q, y, f64::from(i) / 16.0)).collect();
        k.tube("hoop", iron, &ring, &[0.012], TubeOpt { sides: 5, cap: false });
    }
    for i in 0..10 {
        let a = f64::from(i) / 10.0;
        let pts = [ring_at(big * 0.62, base, a), ring_at(big * 0.92, base + 0.14, a), ring_at(big, base + 0.3, a), ring_at(big * 1.08, base + 0.37, a)];
        k.tube("bar", iron, &pts, &[0.008], TubeOpt { sides: 4, ..TubeOpt::default() });
    }
    let pan: Vec<[f64; 2]> = (0..8).map(|i| ring_at(big * 0.65, 0.0, -f64::from(i) / 8.0)).map(|p| [p[0], p[2]]).collect();
    super::slab(k, "pan", iron, &pan, base - 0.01, base + 0.012);
    for i in 0..10 {
        let a = f64::from(i) * 0.382 + r.next() * 0.1;
        let q = big * 0.65 * r.next().sqrt();
        let size = r.within(0.035, 0.055);
        let y = base + 0.08 + r.within(0.0, 0.09);
        let mat = if lit && i % 3 == 0 { glow[2] } else { coal };
        k.ball("coal", mat, ring_at(q, y, a), [size, size * 0.8, size], BallOpt { rows: 3, sides: 6, ..BallOpt::default() });
    }
    let flicker = d.n("flicker");
    if lit {
        for i in 0..5 {
            let a = f64::from(i) / 5.0 + r.next() * 0.1;
            let q = if i == 0 { 0.0 } else { big * 0.45 };
            let high = if i == 0 { 0.4 } else { r.within(0.18, 0.3) };
            flame(k, glow[usize::from(i == 0 || i % 2 == 0)], ring_at(q, base + 0.14, a), high, 0.055, flicker, r, true, &BASKET_FLAME);
        }
        light(k, [0.0, base + 0.5, 0.0], [1.4, 0.72, 0.3], 6.5, 1.5);
    }
}

/// The den of a beast: a mound with a dark mouth toward +z, framed by rocks or roots, old bones before it.
fn den(k: &mut Kit, d: &Val, r: &mut Draw) {
    let big = d.n("size");
    let winter = d.is("season", "winter");
    let seed = r.next() * 9.0;
    let earth = rough(k, "#5c4a36", Stuff::Earth, 0.1, 0.35, seed);
    let dark = k.mat("#16110e", Stuff::Earth, None);
    let rock = rough(k, "#807a70", Stuff::Stone, 0.12, 0.3, seed);
    let root = rough(k, "#4d3a2a", Stuff::Bark, 0.04, 0.3, seed);
    let bone = rough(k, "#d2c8ae", Stuff::Paper, 0.03, 0.14, 2.0);
    let (rx, ry, rz, cz) = (0.85 * big, 0.62 * big, 0.62 * big, -0.2 * big);
    let mound = |s: f64, t: f64| {
        let a = t % 1.0 * TAU;
        let up = (1.0 - s) * PI / 2.0;
        [up.cos() * a.sin() * rx, up.sin() * ry, cz + up.cos() * a.cos() * rz]
    };
    k.sheet("mound", earth, 8, 18, mound, SheetOpt { closed: true, out: None, uv: None });
    // the mouth lies just outside the mound
    let front = |x: f64, y: f64| cz + rz * (1.0 - (x / rx).powi(2) - (y / ry).powi(2)).max(0.0).sqrt() + 0.025;
    let (mw, mh) = (0.3 * big * r.within(0.9, 1.15), 0.34 * big * r.within(0.9, 1.1));
    let mouth = |s: f64, t: f64| {
        let x = (t - 0.5) * 2.0 * mw * (1.0 - s * s).max(0.0).sqrt();
        let y = s * mh;
        [x, y, front(x, y)]
    };
    k.sheet("mouth", dark, 6, 8, mouth, SheetOpt { out: Some([0.0, 0.0, 1.0]), ..SheetOpt::default() });
    let lintel = |i: usize| {
        let a = i as f64 / 8.0 * PI;
        let (x, y) = (a.cos() * mw * 1.15, a.sin() * mh * 1.12);
        [x, y, front(x, y)]
    };
    if d.is("under", "roots") {
        for _ in 0..3 {
            let lift = r.within(0.0, 0.07);
            let pts: Vec<V3> = (0..9).map(|i| { let p = lintel(i); [p[0] + r.within(-0.03, 0.03), if i == 0 || i == 8 { 0.0 } else { p[1] + lift }, p[2] + r.within(-0.01, 0.04)] }).collect();
            let thick = r.within(0.03, 0.055) * big;
            k.tube("root", root, &pts, &[thick], TubeOpt { sides: 7, ..TubeOpt::default() });
        }
        for _ in 0..4 {
            let x = r.within(-mw * 0.7, mw * 0.7);
            let y = mh * r.within(0.85, 1.1);
            let end = [x + r.within(-0.06, 0.06), y - r.within(0.08, 0.16), front(x, y) + 0.05];
            k.tube("hair root", root, &[[x, y + 0.04, front(x, y)], end], &[0.012, 0.002], TubeOpt { sides: 4, cap: false });
        }
    } else {
        for i in 0..9 {
            let p = lintel(i);
            let size = r.within(0.085, 0.14) * big;
            let s0 = r.next() * 9.0;
            let bump = |v: V3| 1.0 + (noise(v[0] * 2.5 + s0, v[2] * 2.5 + v[1]) - 0.5) * 0.6;
            k.ball("rock", rock, [p[0] * 1.12, (p[1] * 1.08).max(size * 0.3), p[2]], [size, size * 0.8, size * 0.8], BallOpt { rows: 5, sides: 8, bump: Some(&bump), ..BallOpt::default() });
        }
    }
    let n = d.n("bones").round() as usize;
    for _ in 0..n {
        let x = r.within(-0.5, 0.5) * big;
        let z = cz + rz + r.within(0.05, 0.3) * big;
        let a = r.next() * TAU;
        let l = r.within(0.05, 0.1);
        let (c, s) = (a.cos() * l, a.sin() * l);
        k.tube("bone", bone, &[[x - c, 0.014, z - s], [x + c, 0.014, z + s]], &[0.01], TubeOpt { sides: 5, ..TubeOpt::default() });
        for e in [-1.0, 1.0] {
            k.ball("knob", bone, [x + e * c, 0.016, z + e * s], [0.018; 3], BallOpt { rows: 3, sides: 5, ..BallOpt::default() });
        }
    }
    // trodden earth before the mouth
    let path = |s: f64, t: f64| {
        let x = (t - 0.5) * mw * mix(1.8, 2.6, s);
        [x, 0.006 * (PI * t).sin(), cz + rz - 0.1 + s * 0.4 * big]
    };
    k.sheet("trodden", earth, 3, 6, path, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
    if winter {
        on_round(k, r, "winter", [0.0, ry - 0.05 * big, cz], 0.36 * big);
    } else {
        let tuft = k.mat(if d.is("season", "autumn") { "#9a8344" } else { "#647a3c" }, Stuff::Grass, None);
        for _ in 0..24 {
            let s = r.within(0.0, 0.6);
            let p = mound(s, r.within(0.2, 0.8) + 0.5);
            let top = [p[0] + r.within(-0.05, 0.05), p[1] + r.within(0.07, 0.15), p[2] + r.within(-0.05, 0.05)];
            k.tube("tuft", tuft, &[p, top], &[0.012, 0.001], TubeOpt { sides: 3, cap: false });
        }
    }
}

/// Adds the wicket gate, the fire basket and the den.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra(
        "wicket",
        "Wicket gate",
        vec![
            range("tall", "Height", 0.95, 0.7, 1.3, 0.05),
            range("open", "Open", 0.0, 0.0, 1.0, 0.05),
            range("pales", "Pales", 6.0, 4.0, 9.0, 1.0),
            range("age", "Age and wear", 40.0, 0.0, 100.0, 5.0),
        ],
        vec![Choice::new("tops", "Tops", &["pointed", "flat"]), season()],
        wicket,
    ));
    all.push(extra(
        "firebasket",
        "Fire basket",
        vec![
            range("tall", "Height", 1.1, 0.8, 1.4, 0.05),
            range("wide", "Width", 0.42, 0.32, 0.56, 0.02),
            range("flicker", "Flicker", 0.0, 0.0, 7.0, 1.0),
            range("wear", "Wear", 40.0, 0.0, 100.0, 5.0),
        ],
        vec![Choice::new("lit", "Lit", &["yes", "no"])],
        firebasket,
    ));
    all.push(extra(
        "den",
        "Den of a beast",
        vec![range("size", "Size", 1.0, 0.7, 1.4, 0.05), range("bones", "Bones", 3.0, 0.0, 6.0, 1.0)],
        vec![Choice::new("under", "Under", &["rocks", "roots"]), season()],
        den,
    ));
}
