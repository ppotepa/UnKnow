//! A door: one leaf that turns on its hinge.
//!
//! The origin is the foot of the hinge. House and gate leaves open inward (away from +z), a shed's outward: none cuts
//! its frame, wall or step.
//!
//! A fourth make, `inner`, is the lighter door between two rooms (`inside`). It is not among the choices: the mock-up
//! has no such door, and its list is compared with ours.
use super::materials::materials;
use super::parts::{slab, tone};
use crate::shapes::seed_or_one;
use crate::kinds::{plain_of, range, Choice, Kind, Group};
use crate::plan::{house_plan, Plan};
use solid::math::{fixed, rgb, round, TAU};
use solid::tex::{self as t, Wood};
use solid::{BeamOpt, BoxOpt, Draw, Kit, Stuff, TubeOpt, Turn, Val};
use std::f64::consts::PI;

pub(super) fn kind() -> Kind {
    Kind {
        name: "door",
        label: "Door",
        group: Group::Parts,
        range: vec![range("wide", "Width", 1.0, 0.6, 2.3, 0.01), range("high", "Height", 1.96, 1.3, 2.8, 0.01), range("open", "Open", 0.0, 0.0, 1.0, 0.05)],
        choose: vec![Choice::new("hinge", "Hung on the", &["left", "right"]), Choice::new("style", "Make", &["house", "shed", "gate"])],
        make: door,
        parts: None,
    }
}

/// How far a leaf of a style opens, in degrees.
fn swing(style: &str) -> f64 {
    match style {
        "shed" => -100.0,
        "gate" => 95.0,
        _ => 92.0,
    }
}

/// A leaf of a door and what it is built of.
struct Leaf<'a> {
    d: &'a Val,
    dir: f64,
    wide: f64,
    high: f64,
    wear: f64,
    rich: f64,
    wood: Vec<usize>,
    iron: usize,
    dark: usize,
}
impl Leaf<'_> {
    /// The two ends of a span along the leaf, in order.
    fn span(&self, a: f64, b: f64) -> [f64; 2] {
        [(self.dir * a).min(self.dir * b), (self.dir * a).max(self.dir * b)]
    }
    #[allow(clippy::too_many_arguments)]
    fn plank(&self, k: &mut Kit, name: &str, mat: usize, a: f64, b: f64, y0: f64, y1: f64, z0: f64, z1: f64) {
        let [p, q] = self.span(a, b);
        slab(k, name, mat, p, q, y0, y1, z0, z1);
    }
    /// Knuckles of the hinges, on the axis.
    fn knuckle(&self, k: &mut Kit, y: f64, z: f64) {
        k.tube("hinge", self.iron, &[[0.0, y, z], [0.0, y + 0.11, z]], &[0.011], TubeOpt { sides: 6, ..TubeOpt::default() });
    }
    fn brace(&self, k: &mut Kit, name: &str, a: [f64; 3], b: [f64; 3], w: f64, h: f64) {
        k.beam(name, self.dark, a, b, w, h, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
    }
    fn latch(&self, k: &mut Kit, name: &str, p: [f64; 3], size: [f64; 3]) {
        k.block(name, self.iron, p, size, BoxOpt::default());
    }
}

fn door(k: &mut Kit, d: &Val, rnd: &mut Draw) {
    let dir = if d.is("hinge", "right") { -1.0 } else { 1.0 };
    let (lw, h) = (d.n("wide"), d.n("high"));
    let wear = d.at("wear").num_or(0.35);
    let rich = d.at("rich").num_or(0.45);
    let style = d.s("style");
    let coats: Vec<[f64; 3]> = if d.at("coats").truthy() {
        d.at("coats").list().iter().map(Val::row::<3>).collect()
    } else {
        (0..3).map(|i| tone(rgb("#7c5c3e"), 0.92 + f64::from(i) * 0.08)).collect()
    };
    let grain = d.at("grain").num_or(1.3);
    let wood = coats.iter().enumerate().map(|(i, &c)| k.mat(c, Stuff::Wood, t::wood(Wood { grain, seed: i as f64 * 9.0, ..Wood::default() }))).collect();
    let iron = k.mat("#46423f", Stuff::Metal, None);
    let dark = k.mat(tone(coats[0], 0.7), Stuff::Wood, t::wood(Wood { seed: 5.0, ..Wood::default() }));
    let leaf = Leaf { d, dir, wide: lw, high: h, wear, rich, wood, iron, dark };
    let tag = if matches!(style, "gate" | "inner") { "" } else { "front" };
    let turn = dir * swing(style) * d.n("open");
    k.tag(tag, |k| {
        k.at([0.0, 0.0, 0.0], Turn::Y(turn), |k| {
            let n = (round(lw / if style == "gate" { 0.22 } else { 0.2 }) as i64).max(if style == "house" { 3 } else { 4 });
            match style {
                "shed" => shed_leaf(k, &leaf, rnd, n),
                "gate" => gate_leaf(k, &leaf, rnd, n),
                "inner" => inner_leaf(k, &leaf, rnd, n),
                _ => house_leaf(k, &leaf, rnd, n),
            }
        });
    });
}

fn shed_leaf(k: &mut Kit, l: &Leaf, rnd: &mut Draw, n: i64) {
    let (dir, lw, h) = (l.dir, l.wide, l.high);
    for i in 0..n {
        let (a, b) = (i as f64 * lw / n as f64 + 0.004, (i + 1) as f64 * lw / n as f64 - 0.004);
        let y0 = rnd.next() * 0.03;
        let y1 = h - rnd.next() * 0.03;
        l.plank(k, "door board", l.wood[(i % 3) as usize], a, b, y0, y1, -0.057, -0.027);
    }
    for y in [0.25, h - 0.3] {
        l.plank(k, "door rail", l.dark, 0.02, lw - 0.03, y, y + 0.09, -0.03, 0.0);
        l.knuckle(k, y - 0.01, -0.012);
    }
    l.brace(k, "door brace", [dir * 0.06, 0.33, -0.014], [dir * (lw - 0.08), h - 0.3, -0.014], 0.07, 0.028);
    l.latch(k, "latch", [dir * (lw - 0.1), h * 0.52, -0.012], [0.12, 0.035, 0.03]);
    l.latch(k, "latch", [dir * (lw - 0.12), h * 0.52, -0.065], [0.04, 0.12, 0.02]);
}

fn gate_leaf(k: &mut Kit, l: &Leaf, rnd: &mut Draw, n: i64) {
    let (dir, lw, h, wear) = (l.dir, l.wide, l.high, l.wear);
    for i in 0..n {
        let a = i as f64 * lw / n as f64 + 0.01;
        let b = (i + 1) as f64 * lw / n as f64 + 0.002;
        let y = h + ((i as f64 + 0.5) / n as f64 * PI / 2.0).sin() * 0.3 - rnd.next() * 0.04;
        let m = *rnd.of(&l.wood);
        let y0 = rnd.next() * 0.05 * wear;
        l.plank(k, "leaf board", m, a, b, y0, y, 0.036, 0.091 + (i & 1) as f64 * 0.007);
        for (z, s) in [(0.086, 1.0), (0.046, -1.0)] {
            let [p, q] = l.span(a, b);
            let pts = [[if s > 0.0 { p } else { q }, y - 0.005, z], [if s > 0.0 { q } else { p }, y - 0.005, z], [(p + q) / 2.0, y + 0.08, z]];
            k.face("leaf tip", l.dark, &pts, None);
        }
    }
    for y in [0.28, h - 0.3] {
        l.plank(k, "leaf rail", l.dark, 0.0, lw - 0.02, y, y + 0.13, 0.0, 0.038);
        l.plank(k, "band", l.iron, 0.0, lw * 0.8, y + 0.03, y + 0.1, 0.096, 0.114);
        l.knuckle(k, y + 0.01, 0.012);
    }
    l.brace(k, "leaf brace", [dir * 0.08, 0.4, 0.021], [dir * (lw - 0.12), h - 0.3, 0.021], 0.11, 0.03);
    l.latch(k, "latch", [dir * (lw - 0.14), 1.15, 0.104], [0.22, 0.05, 0.02]);
    l.latch(k, "latch", [dir * (lw - 0.14), 1.15, 0.024], [0.06, 0.12, 0.03]);
}

/// A door between two rooms: thinner boards, short straps, two ledges and a brace behind, a wooden latch on both sides.
fn inner_leaf(k: &mut Kit, l: &Leaf, rnd: &mut Draw, n: i64) {
    let (dir, lw, h) = (l.dir, l.wide, l.high);
    for i in 0..n {
        let gap = rnd.next() * 0.014 * (0.3 + l.wear);
        let m = *rnd.of(&l.wood);
        let top = h - rnd.next() * 0.01;
        l.plank(k, "door board", m, i as f64 * lw / n as f64 + 0.003, (i + 1) as f64 * lw / n as f64 - 0.003, gap, top, 0.012, 0.038 + (i & 1) as f64 * 0.003);
    }
    let rails = [0.2, h - 0.32];
    for y in rails {
        l.plank(k, "ledge", l.dark, 0.03, lw - 0.04, y, y + 0.1, -0.012, 0.014);
        l.plank(k, "band", l.iron, 0.0, lw * 0.6, y + 0.03, y + 0.065, 0.034, 0.046);
        for q in [0.12, 0.3, 0.5] {
            l.latch(k, "nail", [dir * lw * q, y + 0.036, 0.049], [0.022, 0.022, 0.008]);
        }
        l.knuckle(k, y - 0.01, 0.008);
    }
    l.brace(k, "brace", [dir * 0.07, rails[0] + 0.1, 0.002], [dir * (lw - 0.1), rails[1], 0.002], 0.085, 0.022);
    let y = (h * 0.52).min(1.02);
    for (z0, z1) in [(-0.018, 0.014), (0.036, 0.058)] {
        l.plank(k, "latch", l.dark, lw - 0.24, lw - 0.02, y, y + 0.045, z0, z1);
        l.plank(k, "handle", l.dark, lw - 0.13, lw - 0.1, y + 0.07, y + 0.2, z0 - if z0 < 0.0 { 0.02 } else { 0.0 }, z1 + if z0 < 0.0 { 0.0 } else { 0.02 });
    }
}

/// The house's door: upright boards, iron straps and a ring outside, ledges, a brace and a wooden latch inside.
fn house_leaf(k: &mut Kit, l: &Leaf, rnd: &mut Draw, n: i64) {
    let (dir, lw, h, wear, rich) = (l.dir, l.wide, l.high, l.wear, l.rich);
    for i in 0..n {
        let gap = rnd.next() * 0.03 * wear * (1.0 - rich);
        let m = *rnd.of(&l.wood);
        let top = h - rnd.next() * 0.012;
        l.plank(k, "door board", m, i as f64 * lw / n as f64 + 0.004, (i + 1) as f64 * lw / n as f64 - 0.004, gap, top, 0.02, 0.068 + (i & 1) as f64 * 0.006);
    }
    let rails = [0.28, h - 0.34];
    for y in rails {
        l.plank(k, "ledge", l.dark, 0.02, lw - 0.03, y - 0.02, y + 0.085, 0.0, 0.022);
        l.plank(k, "band", l.iron, 0.0, lw * 0.86, y, y + 0.065, 0.062, 0.086);
        let mut q = 0.14;
        while q < lw * 0.86 {
            l.latch(k, "nail", [dir * q, y + 0.015, 0.09], [0.035, 0.035, 0.012]);
            q += l.d.at("nails").num_or(0.19);
        }
        l.knuckle(k, y - 0.025, 0.012);
    }
    l.brace(k, "brace", [dir * 0.07, rails[0] + 0.09, 0.01], [dir * (lw - 0.1), rails[1] - 0.03, 0.01], 0.1, 0.02);
    l.plank(k, "latch", l.dark, lw - 0.28, lw - 0.02, 1.04, 1.09, -0.008, 0.022);
    l.plank(k, "latch", l.iron, lw - 0.11, lw - 0.07, 1.0, 1.15, -0.012, 0.022);
    if rich < 0.35 && wear > 0.45 {
        k.at([dir * lw * 0.45, 0.75, 0.08], Turn::Xyz([0.0, 0.0, 9.0 * dir]), |k| slab(k, "patch", l.dark, -0.26, 0.26, 0.0, 0.2, 0.0, 0.016));
    }
    let ring: Vec<[f64; 3]> = (0..=8)
        .map(|i| {
            let g = f64::from(i) / 8.0 * TAU;
            [dir * (lw - 0.13) + g.sin() * 0.055, 1.02 + g.cos() * 0.055, 0.09]
        })
        .collect();
    k.tube("handle", l.iron, &ring, &[0.012], TubeOpt { sides: 5, cap: false });
    l.latch(k, "handle", [dir * (lw - 0.13), 1.055, 0.078], [0.05, 0.05, 0.024]);
}

/// The leaves of a house's doorway, in the house's metres. A smithy stands open unless told otherwise.
pub fn door_parts(t: &Val) -> Vec<Val> {
    door_parts_with(t, &house_plan(&plain_of("house").with(t)))
}

/// The leaves of the doorway of a plan the caller gives; `t` is the house's description as it was said.
pub fn door_parts_with(t: &Val, p: &Plan) -> Vec<Val> {
    let d = plain_of("house").with(t);
    let seed = d.n("seed");
    let seed = seed_or_one(seed);
    let Some(h) = p.front_door() else { return Vec::new() };
    let mut k = Kit::new();
    let m = materials(&mut k, &d, p, &mut Draw::new(seed));
    let wide = h.kind == "wide";
    let w = h.x1 - h.x0;
    let one = |name: &str, x: f64, lw: f64, hinge: &str| {
        let mut v = Val::map();
        v.set("kind", "door").set("name", name).set("at", [x, h.y0 + 0.022, p.d / 2.0 - 0.12]).set("turn", 0.0);
        v.set("seed", seed * 13.0 + if hinge == "left" { 1.0 } else { 2.0 }).set("wide", fixed(lw, 3)).set("high", fixed(h.y1 - h.y0 - 0.04, 3));
        v.set("hinge", hinge).set("style", "house");
        match t.at("open") {
            Val::Null => v.set("open", if d.is("trade", "smith") { 1.0 } else { 0.0 }),
            open => v.set("open", open.clone()),
        };
        let coats: Vec<Val> = m.door.iter().map(|&i| Val::from(k.mesh.mats[i].c.map(round))).collect();
        v.set("coats", Val::List(coats)).set("grain", if m.painted { 0.5 } else { 1.3 }).set("wear", p.wear).set("rich", p.rich);
        v.set("nails", if d.is("walls", "log") { 0.36 } else { 0.19 });
        v
    };
    if wide {
        vec![one("door", h.x0 + 0.012, w / 2.0 - 0.02, "left"), one("door right", h.x1 - 0.012, w / 2.0 - 0.02, "right")]
    } else {
        vec![one("door", h.x0 + 0.012, w - 0.024, "left")]
    }
}
