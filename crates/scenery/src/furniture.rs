//! Furniture: whole solids of the inside of a house (`furniture.js` of `spikes/world-2d5`).
//!
//! Every piece stands on y = 0 with its front toward +z, so that a room can push its back against a wall. Only the
//! stool is translated yet, as the worked example; the rest is packet K2 of `docs/masterplan.md` section 12.
use crate::kinds::{range, Choice, Kind};
use solid::math::{mix, RAD, V3};
use solid::tex::{self, Wood};
use solid::{BoxOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt, Turn, Val};

const G: &str = "furniture";
const OAK: [&str; 6] = ["#80593a", "#66462f", "#96714a", "#5e4334", "#9c7a52", "#855a38"];

/// Wood of a colour with a grain of its own.
fn wd(k: &mut Kit, c: &str, o: Wood) -> usize {
    k.mat(c, Stuff::Wood, tex::wood(o))
}
fn oak(k: &mut Kit, r: &mut Draw) -> usize {
    // the colour is drawn before the seed of the grain, as the mock-up's call works its arguments out
    let c = *r.of(&OAK);
    let seed = r.next() * 9.0;
    wd(k, c, Wood { grain: 1.2, seed, ..Wood::default() })
}
#[allow(clippy::too_many_arguments)]
fn stick(k: &mut Kit, name: &str, m: usize, a: V3, b: V3, ra: f64, rb: f64, sides: usize) {
    k.tube(name, m, &[a, b], &[ra, rb], TubeOpt { sides, ..TubeOpt::default() });
}
/// Boards side by side along x, each a little its own: no top is one perfect slab.
#[allow(clippy::too_many_arguments)]
fn planks(k: &mut Kit, name: &str, m: usize, [cx, y, cz]: V3, [long, th, deep]: V3, n: usize, r: &mut Draw, jit: f64) {
    let w = deep / n as f64;
    for i in 0..n {
        let x = cx + r.within(-jit, jit) * 0.5;
        let up = y + r.within(-0.003, 0.003);
        let l = long + r.within(-jit, jit);
        let turn = r.within(-0.35, 0.35);
        let shift = r.next() * 9.0;
        k.block(name, m, [x, up, cz - deep / 2.0 + w * (i as f64 + 0.5)], [l, th, w - 0.007], BoxOpt { turn: Turn::Y(turn), shift, ..BoxOpt::default() });
    }
}

fn stool(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let h = d.n("tall");
    let n = if d.is("seat", "round") { 3 } else { 4 };
    let a0 = r.next() * 90.0;
    let rad = r.within(0.14, 0.19);
    let th = r.within(0.04, 0.07);
    let sp = r.within(0.85, 1.25);
    if n == 3 {
        let profile = [[0.0, 0.0], [rad - 0.02, 0.0], [rad, 0.012], [rad, th - 0.012], [rad - 0.02, th], [0.0, th - 0.006]];
        k.lathe("seat", m, [0.0, h - th, 0.0], &profile, LatheOpt { sides: 12, ..LatheOpt::default() });
    } else {
        planks(k, "seat", m, [0.0, h - 0.05, 0.0], [rad * 2.1, 0.05, rad * 1.8], 2, r, 0.02);
    }
    let deep = if n == 4 { 0.13 } else { 0.16 };
    let mut feet = Vec::with_capacity(n);
    for i in 0..n {
        let a = (a0 + i as f64 * 360.0 / n as f64) * RAD;
        let c = if n == 4 { [if i % 3 != 0 { 1.0 } else { -1.0 }, if i < 2 { 1.0 } else { -1.0 }] } else { [a.sin(), a.cos()] };
        stick(k, "leg", m, [c[0] * 0.16 * sp, 0.0, c[1] * deep * sp], [c[0] * 0.09, h - 0.045, c[1] * 0.09], 0.022, 0.03, 7);
        feet.push([c[0] * mix(0.16 * sp, 0.09, 0.3), h * 0.3, c[1] * mix(deep * sp, 0.09, 0.3)]);
    }
    if h > 0.4 {
        for i in 0..n {
            stick(k, "rung", m, feet[i], feet[(i + 1) % n], 0.012, 0.012, 5);
        }
    }
}

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "stool",
        label: "Stool",
        group: G,
        range: vec![range("tall", "Height", 0.45, 0.3, 0.7, 0.05)],
        choose: vec![Choice::new("seat", "Seat", &["round", "square"])],
        make: stool,
        parts: None,
    });
}
