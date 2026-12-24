//! A hatch: the frame round an opening in the floor, a ladder down through it, and the lid.
//!
//! `wide` and `long` are the opening itself, the same box as the well of the floor; the frame lies on the floor round
//! it. The lid is hung at the back (-z) and lives by itself (`hatchLid`), so one steps off the ladder toward the front.
use super::parts::shades;
use super::{G, WOOD};
use crate::goods::plank;
use crate::kinds::{plain_of, range, Choice, Kind};
use crate::street::parts::{iron, worn};
use solid::math::{add, app, rx, round, RAD, TAU};
use solid::{BeamOpt, BoxOpt, Draw, Kit, TubeOpt, Turn, Val};

/// How wide and how high the frame is on the floor.
const RIM: f64 = 0.09;
const HIGH: f64 = 0.04;
/// How far the lid opens, in degrees: short of upright, held by its stay.
const SWING: f64 = 84.0;
/// The gap round the lid.
const GAP: f64 = 0.008;

pub(super) fn kind() -> Kind {
    Kind {
        name: "hatch",
        label: "Hatch and ladder",
        group: G,
        range: vec![
            range("wide", "Width of the opening", 0.8, 0.5, 1.4, 0.05),
            range("long", "Length of the opening", 0.9, 0.5, 1.6, 0.05),
            range("drop", "Down to the floor below", 2.3, 1.6, 3.4, 0.05),
            range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0),
            range("open", "Open", 0.0, 0.0, 1.0, 0.05),
        ],
        choose: vec![Choice::new("wood", "Wood", &WOOD)],
        make: hatch,
        parts: Some(lid_of),
    }
}
pub(super) fn lid_kind() -> Kind {
    Kind {
        name: "hatchLid",
        label: "Lid of a hatch",
        group: G,
        range: vec![range("wide", "Width", 0.78, 0.45, 1.4, 0.01), range("long", "Length", 0.88, 0.45, 1.6, 0.01), range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0), range("open", "Open", 0.0, 0.0, 1.0, 0.05)],
        choose: vec![Choice::new("wood", "Wood", &WOOD)],
        make: lid,
        parts: None,
    }
}

fn hatch(k: &mut Kit, d: &Val, r: &mut Draw) {
    let age = d.n("age") / 100.0;
    let wood = shades(k, d.s("wood"), age);
    let edge = worn(k, d.s("wood"), age);
    let fe = iron(k);
    let (wide, long, drop) = (d.n("wide"), d.n("long"), d.n("drop"));
    for s in [-1.0, 1.0] {
        plank(k, wood[0], edge, [s * (wide + RIM) / 2.0, 0.0, 0.0], [long + 2.0 * RIM, HIGH, RIM], 90.0, r.next() * 9.0);
        plank(k, wood[0], edge, [0.0, 0.0, s * (long + RIM) / 2.0], [wide, HIGH, RIM], 0.0, r.next() * 9.0);
        for z in [-1.0, 1.0] {
            // an iron angle over each corner
            let p = [s * (wide + RIM) / 2.0, HIGH, z * (long + RIM) / 2.0];
            k.block("angle", fe, [p[0], HIGH - 0.002, p[2] - z * 0.05], [0.035, 0.006, 0.19], BoxOpt::default());
            k.block("angle", fe, [p[0] - s * 0.07, HIGH - 0.002, p[2]], [0.13, 0.006, 0.035], BoxOpt::default());
        }
    }
    // the ladder leans from the front edge of the opening to under its back edge, never out of the box
    let run = (long - 0.2).min(drop * 0.4);
    let top = long / 2.0 - 0.035;
    let z_at = |y: f64| top + y / drop * run;
    let half = (wide / 2.0 - 0.05).min(0.27);
    for s in [-1.0, 1.0] {
        k.beam("stringer", wood[0], [s * half, 0.02 - drop, z_at(0.02 - drop)], [s * half, -0.03, z_at(-0.03)], 0.045, 0.09, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
    }
    let n = round(drop / 0.26).max(2.0);
    for i in 1..n as usize {
        let y = -(i as f64) * drop / n;
        let mat = wood[1 + i % 2];
        let turn = r.within(-0.8, 0.8);
        let x = r.within(-0.004, 0.004);
        // the front edge of a rung wears first
        plank(k, mat, edge, [x, y - 0.018, z_at(y)], [half * 2.0 + 0.05, 0.034, 0.1], turn, r.next() * 9.0);
    }
}

/// Where the lid is hung, in the metres of the hatch.
fn lid_of(t: &Val) -> Vec<Val> {
    let d = plain_of("hatch").with(t);
    let mut v = Val::map();
    v.set("kind", "hatchLid").set("name", "lid").set("at", [0.0, 0.0, -d.n("long") / 2.0 + GAP]).set("turn", 0.0).set("seed", super::parts::seed_of(&d) * 13.0 + 1.0);
    v.set("wide", d.n("wide") - 2.0 * GAP).set("long", d.n("long") - 2.0 * GAP).set("age", d.n("age")).set("wood", d.s("wood")).set("open", d.n("open"));
    vec![v]
}

/// The lid: its origin is the middle of the hinge, and shut it lies toward +z.
fn lid(k: &mut Kit, d: &Val, r: &mut Draw) {
    let age = d.n("age") / 100.0;
    let wood = shades(k, d.s("wood"), age);
    let edge = worn(k, d.s("wood"), age);
    let fe = iron(k);
    let (wide, long) = (d.n("wide"), d.n("long"));
    let turn = d.n("open") * SWING;
    let n = round(wide / 0.17).max(3.0);
    let board = wide / n;
    // the axis of the hinge is at the upper side of the boards: standing, the lid is clear of the frame behind it
    let (y, thick) = (0.014, 0.024);
    let top = y + thick;
    k.at([0.0, top, 0.0], Turn::Xyz([-turn, 0.0, 0.0]), |k| {
        k.at([0.0, -top, 0.0], 0.0, |k| {
            for i in 0..n as usize {
                let mat = *r.of(&wood);
                let l = long - r.next() * 0.006;
                let shift = r.next() * 9.0;
                plank(k, mat, edge, [-wide / 2.0 + (i as f64 + 0.5) * board, y, l / 2.0], [l, thick, board - 0.004], 90.0, shift);
            }
            for z in [long * 0.2, long * 0.8] {
                k.block("ledge", wood[0], [0.0, 0.0, z], [wide - 0.05, y, 0.08], BoxOpt::default());
            }
            for s in [-1.0, 1.0] {
                let x = s * wide * 0.32;
                k.block("strap", fe, [x, top - 0.001, long * 0.36], [0.04, 0.006, long * 0.68], BoxOpt::default());
                for z in [0.12, 0.35, 0.6] {
                    k.block("nail", fe, [x, top + 0.004, long * z], [0.018, 0.005, 0.018], BoxOpt::default());
                }
            }
            // the ring lies in the front
            let at = long - 0.12;
            k.block("staple", fe, [0.0, top - 0.002, at - 0.045], [0.05, 0.014, 0.022], BoxOpt::default());
            let ring: Vec<[f64; 3]> = (0..=10).map(|i| f64::from(i) / 10.0 * TAU).map(|a| [a.sin() * 0.045, top + 0.008, at + a.cos() * 0.045]).collect();
            k.tube("ring", fe, &ring, &[0.007], TubeOpt { sides: 5, cap: false });
        });
    });
    for s in [-1.0, 1.0] {
        let x = s * wide * 0.32;
        k.tube("hinge", fe, &[[x - 0.04, top, 0.0], [x + 0.04, top, 0.0]], &[0.011], TubeOpt { sides: 6, ..TubeOpt::default() });
    }
    // the stay: from the side of the frame to the edge of the lid
    let x = wide / 2.0 - 0.014;
    let to = add(app(&rx(-turn * RAD), [x, 0.008 - top, long * 0.42]), [0.0, top, 0.0]);
    let from = [x, 0.008, long * 0.42 * (1.0 - 0.45 * d.n("open"))];
    if turn > 1.0 {
        k.tube("stay", fe, &[from, to], &[0.007], TubeOpt { sides: 5, ..TubeOpt::default() });
    }
}
