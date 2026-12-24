//! The shell of a cellar, seen from inside: a floor of earth or flags, four walls of stone, and over them the floor of
//! the house on its beams or a barrel vault.
//!
//! `wide` and `deep` are measured between the walls and `high` from the floor to the underside of what stands above;
//! nothing goes higher. `well`: a box `{x0, x1, z0, z1}` left open above, where a hatch or stairs come down. The front
//! wall has the tag `front` and everything overhead the tag `roof`, as in a house, so that a view can leave them out.
use super::parts::{look_of, proud_stones, Look};
use super::vault::vault;
use super::G;
use crate::goods::goods;
use crate::houses::parts::{in_trimmer, slab, trimmers};
use crate::kinds::{range, Choice, Kind};
use crate::plan::{beam_runs, round_wells, Side, Well};
use crate::street::parts::water;
use solid::math::{noise, round, step, TAU};
use solid::{mesh, BeamOpt, BoxOpt, Draw, Hole, Kit, SheetOpt, Stuff, Val, WallMats};

/// How thick the walls are, and how deep a niche goes into them.
const WALL: f64 = 0.35;
const NICHE: f64 = 0.2;
/// The foot of a niche, its height and its width.
const SILL: f64 = 1.12;
const TALL: f64 = 0.42;
const BROAD: f64 = 0.4;

pub(super) fn kind() -> Kind {
    Kind {
        name: "cellar",
        label: "Cellar",
        group: G,
        range: vec![
            range("wide", "Width", 4.6, 1.8, 9.0, 0.1),
            range("deep", "Depth", 3.6, 1.8, 9.0, 0.1),
            range("high", "Height", 2.2, 1.8, 3.0, 0.05),
            range("damp", "Damp", 40.0, 0.0, 100.0, 1.0),
            range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![
            Choice::new("over", "Overhead", &["beams", "vault"]),
            Choice::new("floor", "Floor", &["earth", "flags"]),
            Choice::new("niches", "Niches", &["lamp", "empty", "none"]),
        ],
        make: cellar,
        parts: None,
    }
}

/// The measures of a cellar.
struct Shell<'a> {
    look: &'a Look,
    wide: f64,
    deep: f64,
    high: f64,
    damp: f64,
    wells: Vec<Well>,
}
/// The stones of the walls, stained by the damp.
pub(super) struct Stones {
    pub wall: usize,
    pub tones: [usize; 3],
}

/// The wall stones of the house with damp in them: it rises from the floor, darkens the stones, runs down in streaks
/// and feeds moss in the joints.
fn damp_stones(k: &mut Kit, look: &Look, damp: f64, seed: f64) -> Stones {
    let (stone, tones) = (look.m.stone, look.m.tones);
    let moss = k.mat("#5b6a41", Stuff::Leaf, None);
    let mut stained = |of: usize, joints: bool| {
        let made = k.mesh.mats[of].clone();
        let was = made.tex.clone();
        k.mat(
            made.c,
            made.kind,
            mesh::tex(move |u, w, q| {
                let own = q.m;
                if let Some(was) = &was {
                    was(u, w, q);
                }
                let foot = step(1.3, 0.0, w);
                let wet = damp * (0.35 + 0.45 * foot + 0.75 * (noise(u * 0.8 + seed, w * 0.9) - 0.3) + 0.4 * (noise(u * 7.0 + seed, w * 0.5) - 0.5));
                q.l -= 0.34 * step(0.25, 0.7, wet) + 0.12 * damp * foot;
                // what is neither the wall's own nor one of its stones is a joint
                if joints && q.m != own && !tones.contains(&q.m) && wet + 0.5 * (noise(u * 3.0, w * 3.0 + seed) - 0.5) > 0.5 {
                    q.m = moss;
                }
            }),
        )
    };
    Stones { wall: stained(stone, true), tones: tones.map(|t| stained(t, false)) }
}

fn cellar(k: &mut Kit, d: &Val, r: &mut Draw) {
    let look = look_of(k, d);
    let seed = r.next() * 40.0;
    let well = d.at("well");
    let wells = if well.is_null() { Vec::new() } else { vec![Well { storey: 0, x0: well.n("x0"), x1: well.n("x1"), z0: well.n("z0"), z1: well.n("z1") }] };
    let c = Shell { look: &look, wide: d.n("wide"), deep: d.n("deep"), high: d.n("high"), damp: d.n("damp") / 100.0, wells };
    let stones = damp_stones(k, &look, c.damp, seed);
    if d.is("floor", "flags") {
        flags(k, &c, r);
    } else {
        earth(k, &c, r, seed);
    }
    if c.damp > 0.5 {
        puddles(k, &c, r);
    }
    walls(k, &c, r, &stones, d.s("niches"));
    k.tag("roof", |k| {
        if d.is("over", "vault") {
            overhead_vault(k, &c, &stones);
        } else {
            beams(k, &c, r);
        }
    });
}

/// Beaten earth, a little uneven, with stones trodden into it.
fn earth(k: &mut Kit, c: &Shell, r: &mut Draw, seed: f64) {
    let (x, z) = (c.wide / 2.0 + 0.02, c.deep / 2.0 + 0.02);
    let high = |a: f64, b: f64| 0.002 + 0.022 * noise(a * 1.4 + seed, b * 1.4);
    let made = k.mesh.mats[c.look.m.earth].clone();
    let (was, damp) = (made.tex.clone(), c.damp);
    let mat = k.mat(
        made.c,
        made.kind,
        mesh::tex(move |u, w, q| {
            if let Some(was) = &was {
                was(u, w, q);
            }
            q.l -= damp * 0.3 * step(0.4, 0.75, noise(u * 1.1 + seed, w * 1.1)) + damp * 0.08;
        }),
    );
    let cells = |l: f64| (round(l / 0.45) as usize).clamp(5, 14);
    let uv = |s: f64, t: f64| [t * 2.0 * x, s * 2.0 * z];
    k.sheet("floor", mat, cells(c.deep), cells(c.wide), |s, t| [(t * 2.0 - 1.0) * x, high((t * 2.0 - 1.0) * x, (s * 2.0 - 1.0) * z), (s * 2.0 - 1.0) * z], SheetOpt { uv: Some(&uv), out: Some([0.0, 1.0, 0.0]), closed: false });
    for _ in 0..round((c.wide * c.deep).sqrt() * 3.0) as usize {
        let (a, b) = (r.within(-x + 0.1, x - 0.1), r.within(-z + 0.1, z - 0.1));
        let big = r.within(0.02, 0.06);
        let mat = *r.of(&c.look.m.tones);
        let turn = r.next() * 180.0;
        k.at([a, high(a, b) - 0.002, b], turn, |k| {
            k.block("pebble", mat, [0.0; 3], [big * 1.5, big * 0.25, big], BoxOpt { taper: [0.6, 0.6], ..BoxOpt::default() });
        });
    }
}

/// Flags laid in rows over a dark bed.
fn flags(k: &mut Kit, c: &Shell, r: &mut Draw) {
    let (x, z, m) = (c.wide / 2.0 + 0.01, c.deep / 2.0 + 0.01, &c.look.m);
    k.face("floor bed", m.under, &[[-x, 0.0, z], [x, 0.0, z], [x, 0.0, -z], [-x, 0.0, -z]], None);
    let mut a = -z;
    while a < z - 0.02 {
        let mut w = r.within(0.42, 0.66);
        if z - a - w < 0.25 {
            w = z - a;
        }
        let mut from = -x;
        while from < x - 0.02 {
            let mut l = r.within(0.4, 0.85);
            if x - from - l < 0.25 {
                l = x - from;
            }
            let mat = *r.of(&m.slabs);
            let (x0, x1, z0, z1) = (from + 0.008, from + l - 0.008, a + 0.008, a + w - 0.008);
            let h = 0.012 + r.next() * 0.006;
            let shift = r.next() * 9.0;
            // the edges are trodden round
            let e = 0.014;
            let (low, top) = ([[x0, z1], [x1, z1], [x1, z0], [x0, z0]], [[x0 + e, z1 - e], [x1 - e, z1 - e], [x1 - e, z0 + e], [x0 + e, z0 + e]]);
            k.face("flag", mat, &top.map(|p| [p[0], h, p[1]]), Some(&top.map(|p| [p[0] + shift, p[1]])));
            // a large floor does without them: they are many
            for s in 0..if c.wide * c.deep > 24.0 { 0 } else { 4 } {
                let t = (s + 1) % 4;
                let pts = [[low[s][0], 0.002, low[s][1]], [low[t][0], 0.002, low[t][1]], [top[t][0], h, top[t][1]], [top[s][0], h, top[s][1]]];
                k.face("flag", mat, &pts, None);
            }
            from += l;
        }
        a += w;
    }
}

/// Water that stands on the floor.
fn puddles(k: &mut Kit, c: &Shell, r: &mut Draw) {
    let wet = water(k);
    for i in 0..1 + ((c.damp - 0.5) * 6.0) as usize {
        let big = r.within(0.16, 0.36);
        let (x, z) = (r.within(-0.5, 0.5) * (c.wide - 1.2), r.within(-0.5, 0.5) * (c.deep - 1.2));
        let (oval, s) = (r.within(0.55, 0.9), r.next() * 9.0);
        let ring: Vec<[f64; 3]> = (0..12)
            .map(|q| f64::from(q) / 12.0 * TAU)
            .map(|a| (a, big * (0.75 + 0.5 * noise(a.sin() * 1.6 + s, a.cos() * 1.6 + s))))
            .map(|(a, b)| [x + a.sin() * b, 0.0255 + i as f64 * 0.0004, z + a.cos() * b * oval])
            .collect();
        k.face("puddle", wet, &ring, None);
    }
}

/// The four walls, a niche in each of the two that end the longer way of the cellar.
fn walls(k: &mut Kit, c: &Shell, r: &mut Draw, s: &Stones, niches: &str) {
    let long_x = c.wide >= c.deep;
    let area = 2.0 * (c.wide + c.deep) * c.high;
    let much = (15.0 / area).clamp(0.06, 0.24);
    for side in Side::ALL {
        let across = matches!(side, Side::Front | Side::Back);
        let (long, dist) = if across { (c.wide, c.deep / 2.0) } else { (c.deep, c.wide / 2.0) };
        // seen from inside: the face looks to the middle
        let turn = side.turn() + 180.0;
        let p = match side {
            Side::Front => [0.0, 0.0, dist],
            Side::Back => [0.0, 0.0, -dist],
            Side::Left => [-dist, 0.0, 0.0],
            Side::Right => [dist, 0.0, 0.0],
        };
        let mut holes = Vec::new();
        if niches != "none" && across != long_x {
            let x = r.within(-0.12, 0.12) * long;
            holes.push(Hole { x0: x - BROAD / 2.0, x1: x + BROAD / 2.0, y0: SILL, y1: SILL + TALL });
        }
        k.tag(if side == Side::Front { "front" } else { "" }, |k| {
            k.at(p, turn, |k| {
                let half = if across { long / 2.0 + WALL } else { long / 2.0 };
                k.wall("wall", s.wall, -half, half, 0.0, c.high, WALL, &holes, WallMats { back: None, edge: Some(s.tones[1]), end: None });
                proud_stones(k, r, &s.tones, [-long / 2.0, long / 2.0, 0.0, c.high], &holes, much);
                for h in &holes {
                    niche(k, c, r, s, h, niches == "lamp");
                }
            });
        });
    }
}

/// A niche: its back, a sill, a lintel and perhaps a lamp in it.
fn niche(k: &mut Kit, c: &Shell, r: &mut Draw, s: &Stones, h: &Hole, lamp: bool) {
    let cut = c.look.m.cut;
    let back = [[h.x0, h.y0, -NICHE], [h.x1, h.y0, -NICHE], [h.x1, h.y1, -NICHE], [h.x0, h.y1, -NICHE]];
    k.face("niche", s.tones[0], &back, None);
    slab(k, "niche sill", cut, h.x0 - 0.06, h.x1 + 0.06, h.y0 - 0.08, h.y0 + 0.006, -NICHE, 0.045);
    slab(k, "niche lintel", cut, h.x0 - 0.1, h.x1 + 0.1, h.y1 - 0.004, h.y1 + 0.13, -NICHE, 0.028);
    if lamp {
        let mut o = Val::map();
        o.set("holder", "dish").set("drips", 2.0);
        let p = [(h.x0 + h.x1) / 2.0 + r.within(-0.06, 0.06), h.y0 + 0.006, -0.085];
        let turn = r.next() * 360.0;
        goods(k, "candle", p, turn, Some(r), &o);
    }
}

/// The floor of the house over the cellar: its boards on joists, those on corbels, and a beam under them where the
/// cellar is deep.
fn beams(k: &mut Kit, c: &Shell, r: &mut Draw) {
    let (x, z, m) = (c.wide / 2.0, c.deep / 2.0, &c.look.m);
    let under = c.high - 0.028;
    let mut a = -z - 0.02;
    while a < z + 0.02 {
        let mut w = r.within(0.19, 0.31);
        if z + 0.02 - a - w < 0.1 {
            w = z + 0.02 - a;
        }
        let mat = *r.of(&m.plank);
        let lift = r.next() * 0.003;
        for [x0, x1, z0, z1] in round_wells([-x - 0.02, x + 0.02, a + 0.002, a + w - 0.002], &c.wells) {
            slab(k, "floor over", mat, x0, x1, under + lift, c.high, z0, z1);
        }
        a += w;
    }
    let y = under - 0.075;
    let n = round(c.wide / 0.72).max(2.0) as usize;
    for i in 0..n {
        let at = -x + (i as f64 + 0.5) * c.wide / n as f64 + r.within(-0.04, 0.04);
        let wide = r.within(0.1, 0.125);
        if in_trimmer(at, &c.wells) {
            continue;
        }
        for [p, q] in beam_runs('z', [-z - 0.04, z + 0.04], [at - wide / 2.0, at + wide / 2.0], &c.wells) {
            k.beam("joist", m.beam, [at, y, p], [at, y, q], wide, 0.15, BeamOpt::default());
            for (end, s) in [(p, -1.0), (q, 1.0)] {
                // only an end in the wall has a stone under it
                if end * s > z {
                    k.block("corbel", m.cut, [at, y - 0.075 - 0.12, s * (z - 0.05)], [0.15, 0.121, 0.13], BoxOpt { taper: [1.0, 1.15], ..BoxOpt::default() });
                }
            }
        }
    }
    trimmers(k, m.beam, y - 0.003, 0.15, [-x, x, -z, z], &c.wells);
    if c.deep > 4.2 {
        let y = under - 0.15 - 0.095;
        for [p, q] in beam_runs('x', [-x - 0.04, x + 0.04], [-0.1, 0.1], &c.wells) {
            k.beam("summer beam", m.beam2, [p, y, 0.0], [q, y, 0.0], 0.2, 0.2, BeamOpt::default());
        }
    }
}

/// The vault runs the longer way of the cellar.
fn overhead_vault(k: &mut Kit, c: &Shell, s: &Stones) {
    let cut = c.look.m.cut;
    if c.wide >= c.deep {
        vault(k, s.wall, cut, [c.wide, c.deep, c.high], &c.wells);
    } else {
        // turned by a quarter: what was x is z toward the front, what was z is x
        let wells: Vec<Well> = c.wells.iter().map(|w| Well { x0: -w.z1, x1: -w.z0, z0: w.x0, z1: w.x1, ..*w }).collect();
        k.at([0.0; 3], 90.0, |k| vault(k, s.wall, cut, [c.deep, c.wide, c.high], &wells));
    }
}
