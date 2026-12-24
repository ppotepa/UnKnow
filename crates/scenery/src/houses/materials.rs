//! What a house is made of, and how well it is kept.
use super::parts::tone;
use crate::plan::{Plan, Side};
use solid::math::{hash, mix, noise, rgb, round};
use solid::mesh::{tex, Tex};
use solid::tex::{self as t, Cloth, Plaster, Rough, Stone, Wood};
use solid::{Draw, Kit, More, Stuff, Val};

const LIME: [&str; 7] = ["#d8c8a4", "#c9a466", "#c4ab9b", "#a9b097", "#dcd8cc", "#b98a68", "#b9b3a6"];
const STONE: [&str; 4] = ["#9a9184", "#a39a86", "#8d8a84", "#a89880"];
const LOGS: [&str; 3] = ["#8a6a48", "#76593d", "#93775a"];
const BRICK: [&str; 3] = ["#a4604a", "#955744", "#ad7458"];
const BEAMS: [&str; 5] = ["#5a4a3a", "#4b4239", "#66533f", "#544a3f", "#6b5b48"];
const PAINT: [&str; 9] = ["#5f7760", "#8a574a", "#56687c", "#96803f", "#6d5a6e", "#47696a", "#8d8570", "#7c4a3c", "#3f5a50"];
const BLOOM: [&str; 5] = ["#b8574f", "#d2a24c", "#b77f9a", "#d8cfc0", "#8b7bb0"];

/// Stone courses: row r, stone n runs between two uneven joints (the drawing and the standing stones share them).
pub(super) const COURSE: f64 = 0.25;
/// Length of a stone of a course.
pub(super) const STONE_LONG: f64 = 0.44;
/// Where stone n of row r begins and ends.
pub(super) fn stone_span(r: i64, n: i64) -> [f64; 2] {
    [0, 1].map(|i| {
        let s = (n + i) as f64;
        (s + (r & 1) as f64 * 0.5 + (hash(s * 7.3 + r as f64 * 13.1) - 0.5) * 0.55) * STONE_LONG
    })
}
fn courses(tones: [usize; 3], joint: usize) -> Tex {
    tex(move |u, w, q| {
        let r = (w / COURSE).floor() as i64;
        let mut n = (u / STONE_LONG - (r & 1) as f64 * 0.5).floor() as i64;
        let mut ab = stone_span(r, n);
        if u < ab[0] {
            n -= 1;
            ab = stone_span(r, n);
        } else if u >= ab[1] {
            n += 1;
            ab = stone_span(r, n);
        }
        let [a, b] = ab;
        let low = w - r as f64 * COURSE;
        let edge = (u - a).min(b - u).min(low).min(COURSE - low);
        let gap = 0.017 + 0.008 * noise(u * 11.0, w * 11.0);
        if edge < gap.max(q.px * 0.55) {
            q.m = joint;
            return;
        }
        let h = hash(n as f64 * 12.9 + r as f64 * 78.2);
        q.m = tones[((h * 3.0) as usize).min(2)];
        let lit = if low > COURSE - 0.065 {
            0.1
        } else if low < 0.075 {
            -0.1
        } else {
            0.0
        };
        q.l += lit + (noise(u * 9.0, w * 9.0) - 0.5) * 0.16 * t::seen_at(0.1, q.px);
    })
}
/// The leading of a pane: diamonds or squares, each pane a little its own.
fn came(diamond: bool, lead: usize) -> Tex {
    tex(move |u, w, q| {
        let s = if diamond { 0.15 } else { 0.17 };
        let a = if diamond { (u + w) / s } else { u / s };
        let b = if diamond { (u - w) / s } else { w / s };
        let (fa, fb) = ((a - round(a)).abs() * s, (b - round(b)).abs() * s);
        if fa.min(fb) < 0.008f64.max(q.px * 0.35) {
            q.m = lead;
        } else {
            q.l += (hash(a.floor() * 7.1 + b.floor() * 3.3) - 0.5) * 0.22;
        }
    })
}

/// The materials of one house.
#[derive(Clone, Copy, Debug)]
pub(super) struct Materials {
    pub beam: usize,
    pub beam2: usize,
    pub carve: usize,
    pub stone: usize,
    pub cut: usize,
    pub foot: usize,
    pub tones: [usize; 3],
    pub brick_show: usize,
    pub lime: usize,
    pub wall: usize,
    pub log: [usize; 3],
    pub ends: usize,
    pub inside: usize,
    pub boards: usize,
    pub ceil: usize,
    pub earth: usize,
    pub plank: [usize; 4],
    pub slabs: [usize; 3],
    pub under: usize,
    pub snow: usize,
    pub iron: usize,
    pub dark: usize,
    /// Whether the door and shutters are painted.
    pub painted: bool,
    pub door: [usize; 3],
    pub shutter: [usize; 2],
    pub frame: usize,
    /// A pane lit at night.
    pub lit: usize,
    pub unlit: usize,
    pub leaf: usize,
    pub bloom: usize,
}

fn wd(o: Wood) -> Tex {
    t::wood(o)
}
fn rough(size: f64, much: f64) -> Tex {
    t::rough(Rough { size, much, seed: 0.0 })
}

/// Makes the materials of a house, drawing its colours.
pub(super) fn materials(k: &mut Kit, d: &Val, p: &Plan, rnd: &mut Draw) -> Materials {
    let (rich, wear) = (p.rich, p.wear);
    let dirty = |c: [f64; 3]| {
        let to = [122.0, 110.0, 92.0];
        std::array::from_fn::<f64, 3, _>(|i| mix(c[i], to[i], wear * 0.28 * (1.0 - rich * 0.5)))
    };
    let walls = d.s("walls");
    let beam_c = dirty(rgb(rnd.of(&BEAMS)));
    let stone_c = rgb(rnd.of(&STONE));
    let beam = k.mat(beam_c, Stuff::Wood, wd(Wood::default()));
    let beam2 = k.mat(tone(beam_c, 1.05), Stuff::Wood, wd(Wood { seed: 3.0, ..Wood::default() }));
    let carve = k.mat(tone(beam_c, 1.55), Stuff::Wood, wd(Wood::default()));
    let stone = k.mat(dirty(stone_c), Stuff::Stone, t::stone(Stone { long: 0.46, high: 0.24, gap: 0.024, ragged: 0.6, uneven: 0.2, ..Stone::default() }));
    let cut = k.mat(tone(stone_c, 1.14), Stuff::Stone, rough(0.12, 0.12));
    let foot = k.mat(tone(stone_c, 0.82), Stuff::Stone, t::stone(Stone { long: 0.34, high: 0.2, gap: 0.026, ragged: 0.8, uneven: 0.22, ..Stone::default() }));
    // the stones of a wall in three tones, the joints deep and dark
    let tones = [0.84, 1.0, 1.15].map(|f| k.mat(dirty(tone(stone_c, f)), Stuff::Stone, rough(0.07, 0.14)));
    let joint = k.mat(dirty(tone(stone_c, 0.56)), Stuff::Stone, None);
    k.mesh.mats[stone].tex = Some(courses(tones, joint));
    let show = dirty(rgb(rnd.of(&BRICK)));
    let brick_show = k.mat(show, Stuff::Stone, t::stone(Stone { long: 0.25, high: 0.09, gap: 0.01, ragged: 0.15, uneven: 0.11, ..Stone::default() }));
    let clay = rgb(rnd.of(&BRICK));
    let mortar = k.mat(tone(clay, 1.16), Stuff::Stone, None);
    let lime_c = dirty(rgb(rnd.of(&LIME)));
    let spot = rnd.next() * 50.0;
    // old plaster falls off and shows the brick behind it
    let fallen = tex(move |u, w, q| {
        if wear > 0.45 && noise(u * 1.3 + spot, w * 1.7) + noise(u * 5.0 + spot, w * 5.0) * 0.22 > 1.2 - wear * 0.35 * (1.0 - rich * 0.6) {
            q.m = brick_show;
        }
    });
    let plain = t::both(vec![t::plaster(Plaster { stains: 0.5 + wear * 1.6, seed: spot }), fallen]);
    let lime = k.mat(lime_c, Stuff::Plaster, plain);
    let wall = match walls {
        "stone" => stone,
        "brick" => k.mat(dirty(clay), Stuff::Stone, t::stone(Stone { long: 0.27, high: 0.095, gap: 0.01, ragged: 0.12, uneven: 0.11, seed: spot, joint: Some(mortar) })),
        "log" => k.mat("#a2937a", Stuff::Plaster, t::rough(Rough { size: 0.05, ..Rough::default() })),
        _ => lime,
    };
    let log = [0, 1, 2].map(|i| {
        let c = dirty(tone(rgb(rnd.of(&LOGS)), 0.9 + f64::from(i) * 0.09));
        k.mat(c, Stuff::Wood, wd(Wood { grain: 1.5, seed: f64::from(i) * 5.0, ..Wood::default() }))
    });
    let ends = k.mat(
        "#b39268",
        Stuff::Wood,
        tex(|u, w, q| {
            q.l += (noise(u * 30.0, w * 30.0) - 0.5) * 0.2;
        }),
    );
    let bare = walls == "stone" && rich < 0.4;
    let inside_c = if walls == "log" {
        tone(rgb("#9a7a55"), 0.95 + rich * 0.15)
    } else if bare {
        tone(stone_c, 1.1)
    } else {
        tone(rgb("#cfc2a6"), 0.92 + rich * 0.12)
    };
    let inside_t = if walls == "log" {
        wd(Wood { board: 0.24, ..Wood::default() })
    } else if bare {
        t::stone(Stone::default())
    } else {
        t::plaster(Plaster { seed: 4.0, ..Plaster::default() })
    };
    let inside = k.mat(inside_c, if walls == "log" { Stuff::Wood } else { Stuff::Plaster }, inside_t);
    let boards = k.mat(dirty(rgb(if rich > 0.6 { "#8d6842" } else { "#8a7253" })), Stuff::Wood, wd(Wood { board: 0.22, long: 2.4, gap: 0.02, uneven: 0.17, ..Wood::default() }));
    let ceil = k.mat(tone(beam_c, 1.5), Stuff::Wood, wd(Wood { board: 0.18, ..Wood::default() }));
    let earth = k.mat("#7d6a52", Stuff::Earth, rough(0.18, 0.18));
    // the flags are made, though nothing wears them: the mock-up numbers them
    k.mat(tone(stone_c, 0.9), Stuff::Stone, t::stone(Stone { long: 0.55, high: 0.42, gap: 0.04, ragged: 0.7, uneven: 0.24, ..Stone::default() }));
    let mut i = 0.0;
    let plank = ["#8a7253", "#75603f", "#9b8262", "#826646"].map(|c| {
        let m = k.mat(dirty(tone(rgb(c), 0.9 + rich * 0.2)), Stuff::Wood, wd(Wood { grain: 1.4, seed: i * 11.0, ..Wood::default() }));
        i += 1.0;
        m
    });
    let slabs = [0.82, 0.96, 1.08].map(|f| k.mat(tone(stone_c, f), Stuff::Stone, rough(0.16, 0.18)));
    let under = k.mat("#3b3129", Stuff::Earth, None);
    let snow = k.mat("#bcc6d0", Stuff::Plaster, rough(0.35, 0.07));
    let iron = k.mat("#46423f", Stuff::Metal, None);
    let dark = k.mat("#3a302a", Stuff::Wood, None);
    let coat = *rnd.of(&PAINT);
    let painted = rich > 0.55 || rich > 0.25 && rnd.is(0.55);
    let door = [0, 1, 2].map(|i| {
        let c = dirty(tone(rgb(if painted { coat } else { "#7c5c3e" }), 0.92 + f64::from(i) * 0.08));
        k.mat(c, Stuff::Wood, wd(Wood { grain: if painted { 0.5 } else { 1.3 }, seed: f64::from(i) * 9.0, ..Wood::default() }))
    });
    let shut = if rich > 0.35 && rnd.is(0.75) { *rnd.of(&PAINT) } else { "#80664a" };
    let shutter = [0, 1].map(|i| k.mat(dirty(tone(rgb(shut), 0.95 + f64::from(i) * 0.1)), Stuff::Wood, wd(Wood { grain: 0.8, seed: f64::from(i) * 4.0, ..Wood::default() })));
    let frame = k.mat(if rich > 0.55 { dirty(rgb("#c9bda2")) } else { tone(beam_c, 1.15) }, Stuff::Wood, wd(Wood { grain: 0.6, ..Wood::default() }));
    // panes: the warm ones are lit at night, the others dark
    let lead = k.mat("#4f4c48", Stuff::Metal, None);
    let lattice = came(rich < 0.55, lead);
    let lit = k.mat_more("#b79256", Stuff::Glass, lattice.clone(), More { glow: 0.88, ..More::default() });
    let unlit = k.mat("#6d7674", Stuff::Glass, lattice);
    let leaf = k.mat("#657444", Stuff::Leaf, rough(0.04, 0.25));
    let bloom = k.mat(*rnd.of(&BLOOM), Stuff::Cloth, None);
    // a cloth of the house, made though nothing wears it
    let dyed = dirty(rgb(rnd.of(&["#a0503f", "#5d7287", "#99803f", "#6f7f55"])));
    k.mat(dyed, Stuff::Cloth, t::cloth(Cloth { stripe: 0.22, to: None, seed: 0.0 }));
    let m = Materials { beam, beam2, carve, stone, cut, foot, tones, brick_show, lime, wall, log, ends, inside, boards, ceil, earth, plank, slabs, under, snow, iron, dark, painted, door, shutter, frame, lit, unlit, leaf, bloom };
    if d.is("trade", "smith") {
        soot(k, &m, p);
    }
    m
}

/// The smithy's smoke has blackened what is round its door.
fn soot(k: &mut Kit, m: &Materials, p: &Plan) {
    let Some(hole) = p.holes(Side::Front, 0).iter().find(|h| h.what == "door") else {
        return;
    };
    let (cx, cy, cz) = ((hole.x0 + hole.x1) / 2.0, hole.y1 + 0.15, p.d / 2.0);
    let mut sooted = Vec::new();
    for i in [m.wall, m.lime, m.stone, m.cut, m.beam, m.beam2, m.log[0], m.log[1], m.log[2]] {
        if sooted.contains(&i) {
            continue;
        }
        sooted.push(i);
        let was = k.mesh.mats[i].tex.clone();
        k.mesh.mats[i].tex = Some(tex(move |u, w, q| {
            if let Some(was) = &was {
                was(u, w, q);
            }
            let near = 1.0 - ((q.x - cx) * 0.42).hypot((q.y - cy) * 0.55).hypot((q.z - cz) * 0.8);
            if near > 0.0 {
                q.l -= 0.42f64.min(near * (0.5 + 0.9 * noise(q.x * 2.5, q.y * 2.5)) * 0.8);
            }
        }));
    }
}
