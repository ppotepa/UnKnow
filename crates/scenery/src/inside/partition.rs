//! An inner wall, of the same make as the walls of its house, with its doorways.
//!
//! It runs along x with its middle at the origin. `doors` in its description is a list of `{at, wide, high, hinge}`:
//! `at` along the wall from its middle, `wide` and `high` what is free between the posts and under the head, `hinge`
//! left or right for who looks from the front. The leaves are parts that live by themselves and open toward the back;
//! `open` is one number for all of them or a list with one for each.
use super::parts::{look_of, proud_stones, seed_of, Look};
use super::G;
use crate::houses::parts::{clear, slab, timber_deep, Face};
use crate::houses::walls::framing;
use crate::kinds::{plain_of, range, Choice, Kind};
use crate::plan::{PlanHole, Side};
use solid::math::{fixed, round};
use solid::{BoxOpt, Draw, Hole, Kit, TubeOpt, Val, WallMats};

/// How thick the lining of a doorway is.
const POST: f64 = 0.05;
/// The gap under a leaf: it swings over the threshold.
const UNDER: f64 = 0.022;

pub(super) fn kind() -> Kind {
    Kind {
        name: "partition",
        label: "Inner wall",
        group: G,
        range: vec![
            range("long", "Length", 4.0, 0.6, 10.0, 0.1),
            range("high", "Height", 2.6, 2.1, 3.4, 0.05),
            range("thick", "Thickness", 0.2, 0.14, 0.44, 0.01),
            range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0),
            range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0),
            range("open", "Doors open", 0.0, 0.0, 1.0, 0.05),
        ],
        choose: vec![Choice::new("walls", "Walls", &["timber", "plaster", "stone", "log", "brick"])],
        make: partition,
        parts: Some(door_leaves),
    }
}

/// One doorway: what is free of it.
#[derive(Clone, Copy)]
struct Doorway {
    x0: f64,
    x1: f64,
    high: f64,
    right: bool,
}
/// The doorways a description names, in its order, held within the wall.
fn doorways(d: &Val) -> Vec<Doorway> {
    let (long, high) = (d.n("long"), d.n("high"));
    let one = |w: &Val| {
        let wide = w.at("wide").num_or(0.9).min(long - 0.5).max(0.5);
        // beside a doorway there is room for its posts
        let side = ((long - wide) / 2.0 - 0.25).max(0.0);
        let x = w.n("at").min(side).max(-side);
        Doorway { x0: x - wide / 2.0, x1: x + wide / 2.0, high: w.at("high").num_or(1.96).min(high - 0.12).max(1.2), right: w.is("hinge", "right") }
    };
    d.at("doors").list().iter().map(one).collect()
}

/// How far what lies on the faces stands out from them.
fn proud_of(walls: &str) -> f64 {
    match walls {
        "timber" => 0.053,
        "log" => 0.0,
        _ => 0.03,
    }
}

/// The wall being built.
struct Wall<'a> {
    look: &'a Look,
    walls: &'a str,
    long: f64,
    high: f64,
    thick: f64,
    /// The doorways with their lining, as holes cut out of the wall.
    holes: Vec<Hole>,
}
impl Wall<'_> {
    /// The holes as the helpers of a house take them, seen from the front or from the back.
    fn seen(&self, back: bool) -> Vec<PlanHole> {
        let turned = |h: &Hole| if back { [-h.x1, -h.x0] } else { [h.x0, h.x1] };
        self.holes.iter().map(|h| (h, turned(h))).map(|(h, [x0, x1])| PlanHole { what: "door", kind: "door", x0, x1, y0: h.y0, y1: h.y1 }).collect()
    }
    /// Builds something on both faces, each in its own frame: z = 0 the face, +z away from the wall.
    fn faces(&self, k: &mut Kit, mut f: impl FnMut(&mut Kit, &[PlanHole])) {
        for back in [false, true] {
            let (z, turn) = if back { (-self.thick / 2.0, 180.0) } else { (self.thick / 2.0, 0.0) };
            let holes = self.seen(back);
            k.at([0.0, 0.0, z], turn, |k| f(k, &holes));
        }
    }
    /// The wall itself, `thick` through.
    fn core(&self, k: &mut Kit, mat: usize, edge: usize, thick: f64) {
        k.at([0.0, 0.0, thick / 2.0], 0.0, |k| {
            k.wall("wall", mat, -self.long / 2.0, self.long / 2.0, 0.0, self.high, thick, &self.holes, WallMats { back: None, edge: Some(edge), end: None });
        });
    }
    /// The stretches of the wall between its doorways.
    fn runs(&self, holes: &[PlanHole], y0: f64, y1: f64, pad: f64) -> Vec<[f64; 2]> {
        clear(-self.long / 2.0, self.long / 2.0, y0, y1, holes, pad)
    }
}

fn partition(k: &mut Kit, d: &Val, r: &mut Draw) {
    let look = look_of(k, d);
    let doors = doorways(d);
    let holes = doors.iter().map(|w| Hole { x0: w.x0 - POST, x1: w.x1 + POST, y0: 0.0, y1: w.high + POST }).collect();
    let w = Wall { look: &look, walls: d.s("walls"), long: d.n("long"), high: d.n("high"), thick: d.n("thick"), holes };
    match w.walls {
        "timber" => timbered(k, &w, r),
        "stone" => stone(k, &w, r),
        "log" => logs(k, &w, r),
        "brick" => brick(k, &w, r),
        _ => plastered(k, &w, r),
    }
    for door in &doors {
        frame(k, &w, door);
    }
}

/// A timber frame seen on both faces, plaster between.
fn timbered(k: &mut Kit, w: &Wall, r: &mut Draw) {
    let (look, m) = (w.look, &w.look.m);
    w.core(k, m.inside, m.inside, w.thick);
    w.faces(k, |k, holes| {
        let c = Face {
            side: Side::Front,
            l: w.long,
            y0: 0.0,
            y1: w.high,
            holes,
            m,
            rich: look.rich,
            wear: look.wear,
            // under a roof timbers stay straight, and none may pass the floor or the ceiling
            wob: 0.004 + 0.014 * look.wear,
            walls: w.walls,
            wall: w.thick,
            proud: 0.053,
            many: false,
            season: "summer",
            style: look.style,
            rail_at: look.rail_at,
            trade: "home",
            sign_light: "#d8c9a2",
            storey_shut: false,
            ground: false,
            odd: false,
        };
        framing(k, &c, r);
    });
}

/// Plaster as on the inner side of the house's walls, boarded up to the hip, a rail over the boards and a plate above.
fn plastered(k: &mut Kit, w: &Wall, r: &mut Draw) {
    let (look, m) = (w.look, &w.look.m);
    w.core(k, m.inside, m.inside, w.thick);
    let up = 0.42 + 0.5 * look.rich;
    // a little within the ends of the wall, so that no two faces lie in one plane
    let end = w.long / 2.0 - 0.004;
    let shade = if look.rich > 0.55 { [m.frame; 3] } else { [m.plank[0], m.plank[1], m.plank[3]] };
    w.faces(k, |k, holes| {
        for [a, b] in w.runs(holes, 0.0, up, 0.085) {
            let mut x = a;
            while x < b - 0.03 {
                let mut wide = r.within(0.13, 0.22);
                if b - x - wide < 0.08 {
                    wide = b - x;
                }
                let mat = *r.of(&shade);
                let z = 0.014 + r.next() * 0.005;
                let shift = r.next() * 9.0;
                k.block("wainscot", mat, [x + wide / 2.0, 0.0, z / 2.0 - 0.01], [wide - 0.005, up - r.next() * 0.006, z + 0.02], BoxOpt { shift, ..BoxOpt::default() });
                x += wide;
            }
            slab(k, "skirting", m.beam, a, b, 0.0, 0.1, -0.01, 0.026);
            slab(k, "chair rail", m.beam, a, b, up - 0.012, up + 0.04, -0.01, 0.03);
        }
        slab(k, "wall plate", m.beam, -end, end, w.high - 0.13, w.high - 0.004, -0.02, 0.028);
        for x in [0.055 - end, end - 0.055] {
            slab(k, "end post", m.beam2, x - 0.055, x + 0.055, 0.0, w.high - 0.1, -0.02, 0.024);
        }
    });
}

/// Stone in the courses of the house's own walls, some stones standing out.
fn stone(k: &mut Kit, w: &Wall, r: &mut Draw) {
    let m = &w.look.m;
    w.core(k, m.stone, m.cut, w.thick);
    w.faces(k, |k, holes| {
        let holes: Vec<Hole> = holes.iter().map(|h| Hole { x0: h.x0, x1: h.x1, y0: h.y0, y1: h.y1 }).collect();
        proud_stones(k, r, &m.tones, [-w.long / 2.0, w.long / 2.0, 0.0, w.high], &holes, 0.24);
    });
}

/// Brick with a foot of bricks set on end and a band along the top.
fn brick(k: &mut Kit, w: &Wall, r: &mut Draw) {
    let m = &w.look.m;
    w.core(k, m.wall, m.brick_show, w.thick);
    let end = w.long / 2.0 - 0.004;
    w.faces(k, |k, holes| {
        for [a, b] in w.runs(holes, 0.0, 0.3, 0.085) {
            let n = round((b - a) / 0.13).max(1.0);
            let wide = (b - a) / n;
            for i in 0..n as usize {
                let x = a + (i as f64 + 0.5) * wide;
                let (high, z) = (0.24 - r.next() * 0.008, 0.02 + r.next() * 0.008);
                k.block("foot brick", m.brick_show, [x, 0.0, z / 2.0 - 0.01], [wide - 0.01, high, z + 0.02], BoxOpt::default());
            }
        }
        slab(k, "course", m.brick_show, -end, end, w.high - 0.18, w.high - 0.1, -0.02, 0.018);
        slab(k, "course", m.brick_show, -end, end, w.high - 0.1, w.high - 0.004, -0.02, 0.034);
    });
}

/// Logs one on the other, seen on both faces, clay between them.
fn logs(k: &mut Kit, w: &Wall, r: &mut Draw) {
    let m = &w.look.m;
    let n = round(w.high / w.thick).max(4.0);
    let step = w.high / n;
    let half = step / 2.0;
    // where the logs are thinner than the wall the clay fills it
    w.core(k, m.wall, m.wall, (w.thick - 0.07).min(step * 0.62).max(0.05));
    let front = w.seen(false);
    for i in 0..n as usize {
        let y = (i as f64 + 0.5) * step;
        let mat = *r.of(&m.log);
        let rad = half * r.within(0.95, 1.0);
        for [a, b] in w.runs(&front, y - half, y + half, 0.0) {
            let mid = (a + b) / 2.0 + r.within(-0.1, 0.1) * (b - a);
            let bend = r.within(-1.0, 1.0) * 0.006;
            let pts = [[a, y, 0.0], [mid, y, bend], [b, y, 0.0]];
            k.tube("log", mat, &pts, &[rad * 0.99, rad, rad * r.within(0.94, 0.99)], TubeOpt { sides: 10, cap: true });
        }
    }
}

/// The frame of a doorway: a lining through the wall, boards on its edges, a lintel in masonry, and the threshold.
fn frame(k: &mut Kit, w: &Wall, door: &Doorway) {
    let m = &w.look.m;
    let (x0, x1, h) = (door.x0, door.x1, door.high);
    let masonry = matches!(w.walls, "stone" | "brick");
    let mat = if masonry { m.beam2 } else { m.beam };
    let deep = w.thick / 2.0 + proud_of(w.walls) + 0.012;
    for [a, b] in [[x0 - POST, x0], [x1, x1 + POST]] {
        slab(k, "door post", mat, a, b, 0.0, h, -deep, deep);
    }
    slab(k, "door head", mat, x0 - POST, x1 + POST, h, h + POST, -deep, deep);
    let top = w.high - 0.004;
    if w.walls != "timber" {
        for (z, s) in [(w.thick / 2.0, 1.0), (-w.thick / 2.0, -1.0)] {
            let [z0, z1] = if s > 0.0 { [z - 0.02, z + 0.022] } else { [z - 0.022, z + 0.02] };
            let out = POST + 0.085;
            slab(k, "casing", mat, x0 - out, x0 - POST + 0.004, 0.0, h + POST, z0, z1);
            slab(k, "casing", mat, x1 + POST - 0.004, x1 + out, 0.0, h + POST, z0, z1);
            if !masonry && h + POST + 0.02 < top {
                slab(k, "casing", mat, x0 - out - 0.03, x1 + out + 0.03, h + POST - 0.004, (h + POST + 0.1).min(top), z0, z1 + if s > 0.0 { 0.008 } else { 0.0 });
            }
        }
    }
    if masonry && h + POST + 0.03 < top {
        let y = h + POST;
        let lintel = if w.walls == "stone" { m.cut } else { m.beam };
        slab(k, "lintel", lintel, x0 - 0.24, x1 + 0.24, y, (y + 0.17).min(top), -w.thick / 2.0 - 0.024, w.thick / 2.0 + 0.024);
    }
    for s in [-1.0, 1.0] {
        // pegs that hold the head on the posts
        for x in [x0 - POST / 2.0, x1 + POST / 2.0] {
            timber_deep(k, "peg", m.carve, x - 0.009, h - 0.06, x + 0.009, h - 0.06, 0.018, s * deep + 0.008, 0.016);
        }
    }
    slab(k, "threshold", if masonry { m.cut } else { m.beam2 }, x0, x1, 0.0, 0.018, -deep - 0.02, deep + 0.02);
}

/// The leaves of the doorways, one each: `door 1`, `door 2` and so on in the order of `doors`.
fn door_leaves(t: &Val) -> Vec<Val> {
    let d = plain_of("partition").with(t);
    let doors = doorways(&d);
    if doors.is_empty() {
        return Vec::new();
    }
    let mut k = Kit::new();
    let look = look_of(&mut k, &d);
    let coats = Val::List(look.m.door.iter().map(|&i| Val::from(k.mesh.mats[i].c.map(round))).collect());
    let deep = d.n("thick") / 2.0 + proud_of(d.s("walls"));
    let leaf = |(n, w): (usize, &Doorway)| {
        let open = match d.at("open") {
            Val::List(each) => each.get(n).map_or(0.0, |o| o.num_or(0.0)),
            all => all.num_or(0.0),
        };
        let mut v = Val::map();
        v.set("kind", "door").set("name", format!("door {}", n + 1)).set("at", [if w.right { w.x1 - 0.008 } else { w.x0 + 0.008 }, UNDER, -deep]).set("turn", 0.0);
        v.set("seed", seed_of(&d) * 13.0 + n as f64 + 3.0).set("wide", fixed(w.x1 - w.x0 - 0.016, 3)).set("high", fixed(w.high - UNDER - 0.012, 3));
        v.set("hinge", if w.right { "right" } else { "left" }).set("style", "inner").set("open", open);
        v.set("coats", coats.clone()).set("grain", if look.m.painted { 0.5 } else { 1.3 }).set("wear", look.wear).set("rich", look.rich);
        v
    };
    doors.iter().enumerate().map(leaf).collect()
}
