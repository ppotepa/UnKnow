//! The house itself.
use super::dressing::{by_wall, climber};
use super::gable::gable;
use super::materials::{materials, Materials};
use super::openings::{door_at, window_at};
use super::parts::{clear, floor_boards, heap, in_frame, in_trimmer, slab, timber, timber_deep, trimmers, well_lining, Face, LINING};
use super::signs::{forge_yard, lantern, sign};
use super::walls::{framing, logs, quoins};
use super::door_parts;
use crate::kinds::{range, Kind, Group};
use crate::plan::{beam_runs, house_choices, house_plan, house_ranges, round_wells, Plan, Side, Well};
use crate::roofs::{roof_build, roof_chimney, roof_dormer, roof_shape, DormerMats};
use solid::math::{round, sign as signum, RAD};
use solid::mesh::{Lamp, When};
use solid::{BeamOpt, Draw, Hole, Kit, Turn, Val, WallMats};

fn make(k: &mut Kit, d: &Val, r: &mut Draw) {
    house_with(k, d, &house_plan(d), r);
}

pub(super) fn kind() -> Kind {
    let mut range_list = house_ranges();
    range_list.push(range("open", "Door open", 0.0, 0.0, 1.0, 0.05));
    Kind { name: "house", label: "House", group: Group::Houses, range: range_list, choose: house_choices(), make, parts: Some(door_parts) }
}

/// Builds a house of the plan the caller gives: what its description says (materials, season, trade) and where the
/// plan says its walls, openings, roof and fire are.
pub fn house_with(k: &mut Kit, d: &Val, p: &Plan, rnd: &mut Draw) {
    let m = materials(k, d, p, rnd);
    let (rich, wear, wall) = (p.rich, p.wear, p.wall);
    let n = p.storeys.len();
    let walls = d.s("walls");
    let proud = match walls {
        "log" => 0.075,
        "timber" => 0.053,
        "stone" => 0.03,
        _ => 0.0,
    };
    let base = p.storeys[0].y;
    let many = Side::ALL.iter().flat_map(|&s| p.sides.of(s)).map(|s| s.holes.len()).sum::<usize>() > 22;
    let footed = walls != "stone";
    let wob = (0.012 + 0.07 * wear) * (1.0 - rich * 0.75);
    let sign_light = *rnd.of(&["#d8c9a2", "#cfb37a"]);
    let season = if p.season.is_empty() { "summer" } else { p.season.as_str() };
    let style = (rnd.next() * 5.0) as i64;
    let rail_at = rnd.within(0.36, 0.5);
    let ivy = if rnd.is(0.2 + wear * 0.2) { Some(*rnd.of(&[Side::Front, Side::Left, Side::Right, Side::Back])) } else { None };
    let hung = *rnd.of(&[Some("butt"), Some("herbs"), Some("rope"), Some("bucket"), None]);
    let hung_on = *rnd.of(&[Side::Left, Side::Right, Side::Front]);
    let base_face = Face {
        side: Side::Front,
        l: 0.0,
        y0: 0.0,
        y1: 0.0,
        holes: &[],
        m: &m,
        rich,
        wear,
        wob,
        walls,
        wall,
        proud,
        many,
        season,
        style,
        rail_at,
        trade: d.s("trade"),
        sign_light,
        storey_shut: walls != "brick" || rich < 0.75,
        ground: true,
        odd: false,
    };
    floors(k, p, &m, rnd, wob);
    if footed {
        footing(k, p, &m, rnd, proud);
    }
    // walls, storey by storey, side by side
    for (i, s) in p.storeys.iter().enumerate() {
        let o = p.out * i as f64;
        let last = i == n - 1;
        let y0 = if i != 0 {
            s.y
        } else if footed {
            base - 0.02
        } else {
            0.0
        };
        let y1 = if last { p.roof.foot } else { s.y + s.h };
        for side in Side::ALL {
            let front = matches!(side, Side::Front | Side::Back);
            let l = if front { p.w } else { p.d } + 2.0 * o;
            let dist = if front { p.d } else { p.w } / 2.0 + o;
            let c = Face { side, l, y0, y1, holes: p.holes(side, i), ground: i == 0, odd: !front, ..base_face };
            let tag = if i != 0 {
                "upper"
            } else if side == Side::Front {
                "front"
            } else {
                ""
            };
            k.tag(tag, |k| {
                in_frame(k, side, dist, |k| face_of(k, &c, rnd, p, i, ivy, hung, hung_on));
            });
            // the upper storey stands out on the ends of its floor beams
            if i != 0 {
                k.tag("upper", |k| in_frame(k, side, dist, |k| jetty(k, &c, rnd, p, s.y)));
            }
        }
    }
    // the roof, its gables, dormer and chimney
    let shape = roof_shape(p);
    let mut built = None;
    k.tag("roof", |k| {
        k.at([0.0, 0.0, 0.0], Turn::Y(shape.turn), |k| built = Some(roof_build(k, d, p, rnd)));
        let ends = if p.roof.ridge == 'x' { [Side::Left, Side::Right] } else { [Side::Front, Side::Back] };
        for side in ends {
            let front = matches!(side, Side::Front | Side::Back);
            let l = if front { p.w } else { p.d } + 2.0 * shape.o;
            let dist = if front { p.d } else { p.w } / 2.0 + shape.o;
            let c = Face { side, l, ..base_face };
            in_frame(k, side, dist, |k| gable(k, &c, rnd, &shape));
        }
        let Some(built) = &built else { return };
        if rich > 0.64 && d.n("pitch") >= 40.0 && !d.is("roof", "thatch") {
            let [cu, cv] = shape.local(p.chimney.x, p.chimney.z);
            let side = if p.roof.ridge == 'x' { 1.0 } else if cv > 0.0 { -1.0 } else { 1.0 };
            let same_side = signum(cv) == side;
            let u = if same_side || p.roof.ridge == 'x' { -signum(if cu != 0.0 { cu } else { 1.0 }) * shape.a * 0.3 } else { shape.a * 0.1 };
            // a long roof takes two
            if (d.n("pitch") * RAD).tan() * shape.h * 0.66 > 1.3 {
                let spots: Vec<f64> = if shape.a > 5.0 && !same_side { vec![u, -u] } else { vec![u] };
                for at in spots {
                    let wall_mat = if walls == "timber" || walls == "plaster" { m.lime } else { m.log[0] };
                    let mats = DormerMats { wall: wall_mat, wood: m.beam, glass: m.lit };
                    k.at([0.0, 0.0, 0.0], Turn::Y(shape.turn), |k| roof_dormer(k, built, at, side, mats, rnd));
                }
            }
        }
    });
    if let Some(built) = &built {
        roof_chimney(k, d, p, built, rnd);
    }
    // the fire's light, and what tells the trade
    let smith = d.is("trade", "smith");
    k.lamp(Lamp { p: [p.hearth.x, base + 0.95, -p.d / 2.0 + wall + 0.95], color: [1.3, 0.74, 0.36], reach: 6.0, strength: if smith { 1.2 } else { 0.85 }, when: When::Always });
    // the forge's red light falls out of the smith's open door
    if smith {
        k.lamp(Lamp { p: [p.door.x + 0.4, base + 1.3, p.d / 2.0 - 1.1], color: [1.35, 0.62, 0.26], reach: 4.5, strength: 1.1, when: When::Night });
    }
    let Some(door) = p.front_door() else { return };
    let c = base_face;
    k.tag("front", |k| {
        k.at([0.0, 0.0, p.d / 2.0], Turn::Y(0.0), |k| by_the_door(k, &c, rnd, p, door, base));
    });
}

fn by_the_door(k: &mut Kit, c: &Face, rnd: &mut Draw, p: &Plan, door: &crate::plan::PlanHole, base: f64) {
    let (trade, proud, m) = (c.trade, c.proud, c.m);
    if trade != "home" {
        let w = if trade == "tavern" { 0.5 } else { 0.4 };
        let right = door.x1 + w + 0.16 < p.w / 2.0;
        let x = if right { door.x1 + 0.16 + w } else { door.x0 - 0.16 - w };
        sign(k, c, rnd, x, base + 2.5 + if trade == "tavern" { 0.12 } else { 0.0 });
        if trade == "tavern" {
            lantern(k, c, if right { door.x0 - 0.3 } else { door.x1 + 0.3 }, door.y1 - 0.35);
        }
    }
    if !p.yard {
        return;
    }
    if trade == "smith" {
        forge_yard(k, c, rnd, door, p);
    } else if c.rich > 0.2 && rnd.is(0.5) && door.x0 - 0.9 > -p.w / 2.0 {
        // a bench by the door
        let (x, z) = (door.x0 - 0.62, proud + 0.34);
        slab(k, "bench", m.boards, x - 0.4, x + 0.4, 0.42, 0.48, z - 0.14, z + 0.14);
        if c.season == "winter" {
            heap(k, m.snow, x, 0.48, z, 0.36, 0.08, 0.13);
        }
        for a in [-0.32, 0.32] {
            slab(k, "bench leg", m.beam, x + a - 0.04, x + a + 0.04, 0.0, 0.43, z - 0.11, z + 0.11);
        }
    }
}

/// Floors, ceilings and the beams that carry them, all of them open where the plan has a well.
fn floors(k: &mut Kit, p: &Plan, m: &Materials, rnd: &mut Draw, wob: f64) {
    let n = p.storeys.len();
    let rich = p.rich;
    for (i, s) in p.storeys.iter().enumerate() {
        let o = p.out * i as f64;
        let x = p.w / 2.0 + o - p.wall;
        let z = p.d / 2.0 + o - p.wall;
        let last = i == n - 1;
        let above = s.y + s.h;
        let wells = |storey: usize| -> Vec<Well> { p.wells.iter().filter(|w| w.storey == storey).map(|w| w.grown(LINING)).collect() };
        let (open, over) = (wells(i), wells(i + 1));
        k.tag(if i != 0 { "upper" } else { "" }, |k| {
            let earth = i == 0 && rich < 0.18;
            for [x0, x1, z0, z1] in round_wells([-x - 0.03, x + 0.03, -z - 0.03, z + 0.03], &open) {
                slab(k, "floor bed", if earth { m.earth } else { m.under }, x0, x1, if i != 0 { s.y - 0.2 } else { 0.0 }, if earth { s.y } else { s.y - 0.062 }, z0, z1);
            }
            if !earth {
                floor_boards(k, m, rnd, x, z, s.y, i == 0 && rich < 0.4, &open);
            }
            for w in &open {
                // from the ceiling of the storey below, or from the ground
                well_lining(k, m.beam, &w.grown(-LINING), if i != 0 { s.y - 0.225 } else { 0.0 }, s.y);
            }
        });
        k.tag(if last { "roof" } else { "upper" }, |k| {
            if last {
                slab(k, "ceiling", m.ceil, -x - 0.02, x + 0.02, above, above + 0.05, -z - 0.02, z + 0.02);
            } else if over.is_empty() {
                k.face("ceiling", m.ceil, &[[-x, above, -z], [x, above, -z], [x, above, z], [-x, above, z]], None);
            } else {
                for [x0, x1, z0, z1] in round_wells([-x, x, -z, z], &over) {
                    // measured from the corner of the room, so that the boards run on past the well
                    let uv = [[x0 + x, z0 + z], [x1 + x, z0 + z], [x1 + x, z1 + z], [x0 + x, z1 + z]];
                    k.face("ceiling", m.ceil, &[[x0, above, z0], [x1, above, z0], [x1, above, z1], [x0, above, z1]], Some(&uv));
                }
            }
            let joists = (round(x * 2.0 / 0.95) as i64).max(2);
            for q in 1..joists {
                let at = -x + q as f64 * 2.0 * x / joists as f64 + (rnd.next() - 0.5) * wob;
                if in_trimmer(at, &over) {
                    continue;
                }
                for [a, b] in beam_runs('z', [-z - 0.03, z + 0.03], [at - 0.055, at + 0.055], &over) {
                    k.beam("joist", m.beam, [at, above - 0.07, a], [at, above - 0.07, b], 0.11, 0.14, BeamOpt::default());
                }
            }
            trimmers(k, m.beam, above - 0.074, 0.14, [-x, x, -z, z], &over);
            for [a, b] in beam_runs('x', [-x - 0.03, x + 0.03], [0.045, 0.215], &over) {
                k.beam("summer beam", m.beam2, [a, above - 0.21, 0.13], [b, above - 0.21, 0.13], 0.17, 0.15, BeamOpt::default());
            }
        });
    }
}

/// The stone foot, stone by stone.
fn footing(k: &mut Kit, p: &Plan, m: &Materials, rnd: &mut Draw, proud: f64) {
    let base = p.storeys[0].y;
    for side in Side::ALL {
        let front = matches!(side, Side::Front | Side::Back);
        let l = if front { p.w } else { p.d };
        let dist = if front { p.d } else { p.w } / 2.0;
        let out = proud + 0.035;
        let half = if front { l / 2.0 + out } else { l / 2.0 - 0.12 };
        in_frame(k, side, dist, |k| {
            let door = if side == Side::Front { p.front_door() } else { None };
            slab(k, "footing", m.foot, -half, half, 0.0, base - 0.02, -0.12, out - if front { 0.0 } else { 0.008 });
            // stones of the foot, one by one
            let mut x = -l / 2.0;
            while x < l / 2.0 - 0.1 {
                let len = (l / 2.0 - x).min(0.24 + rnd.next() * 0.36);
                if door.is_none_or(|d| x + len < d.x0 - 0.15 || x > d.x1 + 0.15) {
                    let high = (base - 0.033).min(0.12 + rnd.next() * 0.14 + base * 0.3);
                    let mat = if rnd.is(0.6) { m.foot } else { m.stone };
                    let z1 = out + 0.012 + rnd.next() * 0.035;
                    slab(k, "foot stone", mat, x + 0.012, x + len - 0.012, 0.0, high, out - 0.06, z1);
                }
                x += len;
            }
        });
    }
}

/// One side of one storey: the wall, what is on its face, its openings and what grows or hangs there.
#[allow(clippy::too_many_arguments)]
fn face_of(k: &mut Kit, c: &Face, rnd: &mut Draw, p: &Plan, storey: usize, ivy: Option<Side>, hung: Option<&str>, hung_on: Side) {
    let (side, l, y0, y1, holes, m, walls, proud) = (c.side, c.l, c.y0, c.y1, c.holes, c.m, c.walls, c.proud);
    let front = matches!(side, Side::Front | Side::Back);
    let inner = if front { l / 2.0 } else { l / 2.0 - c.wall };
    let cut: Vec<Hole> = holes.iter().map(|h| Hole { x0: h.x0, x1: h.x1, y0: h.y0, y1: h.y1 }).collect();
    let mats = WallMats { back: Some(m.inside), edge: Some(if walls == "stone" { m.stone } else { m.inside }), end: Some(m.wall) };
    k.wall("wall", m.wall, -inner, inner, y0, y1, c.wall, &cut, mats);
    match walls {
        "timber" => framing(k, c, rnd),
        "log" => logs(k, c, rnd),
        "stone" => quoins(k, c, rnd),
        "plaster" => {
            for x in [-l / 2.0 + 0.06, l / 2.0 - 0.06] {
                timber_deep(k, "corner board", m.beam2, x, y0 + 0.009, x, y1 - 0.009, 0.12, 0.022 - if front { 0.0 } else { 0.01 }, 0.1);
            }
            timber(k, "wall plate", m.beam, -l / 2.0, y1 - 0.069, l / 2.0, y1 - 0.069, 0.12, 0.033);
        }
        _ => brickwork(k, c, front),
    }
    for h in holes {
        if h.what == "door" {
            door_at(k, c, rnd, h);
        } else {
            window_at(k, c, rnd, h);
        }
    }
    // a climber up one wall, something hung or stood by another; both keep to free wall
    let free = |a: f64, b: f64, lo: f64, hi: f64| a > -l / 2.0 + 0.12 && b < l / 2.0 - 0.12 && !holes.iter().any(|h| a < h.x1 + 0.1 && b > h.x0 - 0.1 && lo < h.y1 && hi > h.y0);
    let ground = storey == 0;
    if ground && ivy == Some(side) {
        if let Some(at) = [-l / 2.0 + 0.5, l / 2.0 - 0.5].into_iter().find(|&x| free(x - 0.3, x + 0.3, 0.0, 1.4)) {
            climber(k, c, rnd, at, y1.min(p.roof.foot) - 0.25);
        }
    }
    if let (true, Some(what)) = (ground && side == hung_on, hung.filter(|w| p.yard || *w != "butt")) {
        let far = if what == "butt" { 0.45 } else { 0.22 };
        let spots = [l / 2.0 - 0.55, -l / 2.0 + 0.55, l / 2.0 - 1.15, -l / 2.0 + 1.15];
        if let Some(at) = spots.into_iter().find(|&x| free(x - far, x + far, 0.3, 1.9) && !(ivy == Some(side) && x < -l / 2.0 + 1.3)) {
            by_wall(k, c, rnd, at, what);
        }
    }
    // old or poor walls are patched with boards
    if ground && c.wear > 0.5 && c.rich < 0.4 && walls != "stone" && side != Side::Front {
        let x = rnd.within(-l / 2.0 + 0.7, l / 2.0 - 1.0);
        let y = y0 + rnd.within(0.15, 0.5);
        if clear(x - 0.45, x + 0.45, y, y + 0.8, holes, 0.1).len() == 1 && !holes.iter().any(|h| x > h.x0 - 0.5 && x < h.x1 + 0.5 && y + 0.8 > h.y0) {
            for q in 0..4 {
                let lift = y + rnd.next() * 0.08;
                let turn = (rnd.next() - 0.5) * 12.0;
                k.at([x + f64::from(q) * 0.17, lift, proud + 0.02], Turn::Xyz([0.0, 0.0, turn]), |k| {
                    let mat = *rnd.of(&m.log);
                    let high = 0.62 + rnd.next() * 0.2;
                    slab(k, "patch", mat, -0.075, 0.075, 0.0, high, -0.015, 0.012);
                });
            }
        }
    }
}

/// Brick: pilasters at the corners and a dentil row under the eaves.
fn brickwork(k: &mut Kit, c: &Face, front: bool) {
    let (l, y0, y1, m) = (c.l, c.y0, c.y1, c.m);
    for a in [-1.0, 1.0] {
        let out = if front { 0.044 } else { 0.012 };
        let x0 = if a < 0.0 { -l / 2.0 - out } else { l / 2.0 - 0.3 };
        let x1 = if a < 0.0 { -l / 2.0 + 0.3 } else { l / 2.0 + out };
        slab(k, "pilaster", m.brick_show, x0, x1, y0, y1 - 0.17, -0.1, if front { 0.03 } else { 0.022 });
    }
    slab(k, "course", m.brick_show, -l / 2.0, l / 2.0, y1 - 0.08, y1 - 0.01, -0.08, if front { 0.055 } else { 0.048 });
    let mut x = -l / 2.0 + 0.05;
    while x < l / 2.0 - 0.11 {
        let brick = m.brick_show;
        k.face("dentil", brick, &[[x, y1 - 0.17, 0.045], [x + 0.1, y1 - 0.17, 0.045], [x + 0.1, y1 - 0.08, 0.045], [x, y1 - 0.08, 0.045]], None);
        k.face("dentil", brick, &[[x, y1 - 0.17, 0.0], [x + 0.1, y1 - 0.17, 0.0], [x + 0.1, y1 - 0.17, 0.045], [x, y1 - 0.17, 0.045]], None);
        for e in [x, x + 0.1] {
            k.face("dentil", brick, &[[e, y1 - 0.17, 0.0], [e, y1 - 0.17, 0.045], [e, y1 - 0.08, 0.045], [e, y1 - 0.08, 0.0]], None);
        }
        x += 0.2;
    }
}

/// The beams under an upper storey.
fn jetty(k: &mut Kit, c: &Face, rnd: &mut Draw, p: &Plan, floor: f64) {
    let (side, l, m, proud, rich, wob) = (c.side, c.l, c.m, c.proud, c.rich, c.wob);
    let front = matches!(side, Side::Front | Side::Back);
    let half = if front { l / 2.0 + 0.02 } else { l / 2.0 - c.wall + 0.002 };
    let z = proud + if front { 0.012 } else { 0.02 };
    timber_deep(k, "bressummer", m.beam, -half, floor - 0.102, half, floor - 0.102, 0.22, z, c.wall + z + 0.008);
    if p.out == 0.0 {
        return;
    }
    let out = p.out;
    let count = (round((l - out * 2.0) / 0.72) as i64).max(2);
    for q in 0..=count {
        let x = -l / 2.0 + out + 0.1 + q as f64 * (l - 2.0 * out - 0.2) / count as f64 + (rnd.next() - 0.5) * wob;
        let y = floor - 0.3;
        let plain = BeamOpt::default();
        k.beam("beam end", m.beam2, [x, y, -out - 0.08], [x, y, proud - 0.01], 0.13, 0.16, plain);
        if rich > 0.6 && (q & 1) == 0 {
            k.beam("carving", m.carve, [x, y - 0.02, proud - 0.03], [x, y - 0.02, proud + 0.04], 0.09, 0.09, plain);
            k.beam("knee", m.beam, [x, y - 0.5, -out + 0.01], [x, y - 0.08, -0.07], 0.1, 0.11, plain);
        } else if q == 0 || q == count {
            k.beam("knee", m.beam, [x, y - 0.45, -out + 0.01], [x, y - 0.07, -0.06], 0.11, 0.12, plain);
        }
    }
}
