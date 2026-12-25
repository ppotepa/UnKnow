//! The plan of a house (`plan.js` of `spikes/world-2d5`): the one source for its outside and its inside.
//!
//! Origin: the middle of the house on the ground. The front, with the door, looks toward +z. Metres. The ridge runs
//! along x unless the gable is at the front. Walls, roof and windows (`houses`), rooms and furniture all read this, so
//! that a window seen from the street is the window over the bench.
use crate::shapes::seed_or_one;
use crate::shapes::SEASON;
use crate::kinds::{range, Choice, Range};
use solid::math::{hash, round, RAD, V3};
use solid::{Draw, Val};

/// The numbers a house has, as the mock-up names them.
pub fn house_ranges() -> Vec<Range> {
    vec![
        range("wide", "Width", 8.0, 5.0, 14.0, 0.5),
        range("deep", "Depth", 5.5, 4.5, 10.0, 0.5),
        range("storeys", "Storeys", 1.0, 1.0, 3.0, 1.0),
        range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0),
        range("age", "Age and wear", 35.0, 0.0, 100.0, 1.0),
        range("pitch", "Slope of the roof", 42.0, 25.0, 60.0, 1.0),
    ]
}
/// The choices a house has, as the mock-up names them.
pub fn house_choices() -> Vec<Choice> {
    vec![
        Choice::new("walls", "Walls", &["timber", "plaster", "stone", "log", "brick"]),
        Choice::new("roof", "Roof", &["tiles", "thatch", "shingles", "slate"]),
        Choice::new("gable", "Gable", &["side", "front"]),
        Choice::new("season", "Season", &SEASON),
        Choice::new("trade", "Who lives there", &["home", "smith", "baker", "tailor", "tavern", "store"]),
    ]
}

/// A side of a house, in the mock-up's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// With the door, toward +z.
    Front,
    /// Toward -z.
    Back,
    /// Toward -x.
    Left,
    /// Toward +x.
    Right,
}
impl Side {
    /// All four in the order the mock-up walks them.
    pub const ALL: [Side; 4] = [Side::Front, Side::Back, Side::Left, Side::Right];
    /// The name the mock-up gives it.
    pub fn name(self) -> &'static str {
        match self {
            Side::Front => "front",
            Side::Back => "back",
            Side::Left => "left",
            Side::Right => "right",
        }
    }
    /// The turn in degrees of who looks at it from outside.
    pub fn turn(self) -> f64 {
        match self {
            Side::Front => 0.0,
            Side::Back => 180.0,
            Side::Left => -90.0,
            Side::Right => 90.0,
        }
    }
}

/// A door or a window of one side; x runs from left to right for who looks at the side from outside, y is over the
/// ground.
#[derive(Clone, Copy, Debug)]
pub struct PlanHole {
    /// `door` or `window`.
    pub what: &'static str,
    /// `door`, `wide`, `window` or `shop`.
    pub kind: &'static str,
    /// Left edge.
    pub x0: f64,
    /// Right edge.
    pub x1: f64,
    /// Foot.
    pub y0: f64,
    /// Head.
    pub y1: f64,
}
/// One storey: its floor and the height to its ceiling.
#[derive(Clone, Copy, Debug)]
pub struct Storey {
    /// The floor over the ground.
    pub y: f64,
    /// Floor to ceiling.
    pub h: f64,
}
/// One storey of one side, with its openings.
#[derive(Clone, Debug)]
pub struct SideStorey {
    /// Which storey, 0 at the ground.
    pub storey: usize,
    /// Its doors and windows from left to right.
    pub holes: Vec<PlanHole>,
}
/// The four sides, each a list of storeys from the ground up.
#[derive(Clone, Debug, Default)]
pub struct Sides {
    /// With the door.
    pub front: Vec<SideStorey>,
    /// Toward -z.
    pub back: Vec<SideStorey>,
    /// Toward -x.
    pub left: Vec<SideStorey>,
    /// Toward +x.
    pub right: Vec<SideStorey>,
}
impl Sides {
    /// The storeys of a side.
    pub fn of(&self, side: Side) -> &[SideStorey] {
        match side {
            Side::Front => &self.front,
            Side::Back => &self.back,
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }
    /// The storeys of a side, to change.
    pub fn of_mut(&mut self, side: Side) -> &mut Vec<SideStorey> {
        match side {
            Side::Front => &mut self.front,
            Side::Back => &mut self.back,
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }
}
/// The roof of a plan.
#[derive(Clone, Copy, Debug)]
pub struct RoofPlan {
    /// The axis the ridge runs along: `x` or `z`.
    pub ridge: char,
    /// Degrees.
    pub pitch: f64,
    /// How far it hangs over.
    pub eaves: f64,
    /// Height of the top of the walls.
    pub foot: f64,
    /// Height of the ridge.
    pub top: f64,
}
/// Where the chimney stands.
#[derive(Clone, Copy, Debug)]
pub struct Chimney {
    /// Middle along x.
    pub x: f64,
    /// Middle along z.
    pub z: f64,
    /// Width of its stack; 0: the house has none.
    pub wide: f64,
    /// Its hood and shaft stand in the rooms, at the back wall. A plan whose rooms build their own fires, at any wall,
    /// says false: then only the stack over the roof is built.
    pub inside: bool,
}
/// Where the fire is.
#[derive(Clone, Copy, Debug)]
pub struct Hearth {
    /// Middle along x.
    pub x: f64,
    /// The wall it stands against.
    pub z: f64,
    /// Degrees.
    pub turn: f64,
}
/// Where the house is entered.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// Middle of the door along x.
    pub x: f64,
    /// The front of the house.
    pub z: f64,
    /// Width of the doorway.
    pub wide: f64,
    /// Height of the doorway.
    pub high: f64,
}
/// The room of one storey.
#[derive(Clone, Debug)]
pub struct PlanRoom {
    /// Which storey, 0 at the ground.
    pub storey: usize,
    /// The floor over the ground.
    pub y: f64,
    /// Floor to ceiling.
    pub h: f64,
    /// Inner face of the left wall.
    pub x0: f64,
    /// Inner face of the right wall.
    pub x1: f64,
    /// Inner face of the back wall.
    pub z0: f64,
    /// Inner face of the front wall.
    pub z1: f64,
    /// `bedroom`, `room` or the trade.
    pub r#use: String,
}
/// A box left open in the floor of a storey and in the ceiling under it, for stairs or a hatch. In the house's metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Well {
    /// Whose floor it is in: 0 opens down to a cellar.
    pub storey: usize,
    /// Left edge.
    pub x0: f64,
    /// Right edge.
    pub x1: f64,
    /// Edge toward the back.
    pub z0: f64,
    /// Edge toward the front.
    pub z1: f64,
}
impl Well {
    /// The same well wider by `by` on every side.
    pub fn grown(&self, by: f64) -> Well {
        Well { x0: self.x0 - by, x1: self.x1 + by, z0: self.z0 - by, z1: self.z1 + by, ..*self }
    }
}
/// What is left of a box of floor `[x0, x1, z0, z1]` when the wells are cut out of it: the box itself where none
/// meets it.
pub fn round_wells(floor: [f64; 4], wells: &[Well]) -> Vec<[f64; 4]> {
    let mut left = vec![floor];
    for w in wells {
        left = left
            .into_iter()
            .flat_map(|[x0, x1, z0, z1]| {
                let (a, b, c, d) = (w.x0.max(x0), w.x1.min(x1), w.z0.max(z0), w.z1.min(z1));
                if b - a < 1e-6 || d - c < 1e-6 {
                    return vec![[x0, x1, z0, z1]];
                }
                let round = [[x0, x1, z0, c], [x0, a, c, d], [b, x1, c, d], [x0, x1, d, z1]];
                round.into_iter().filter(|q| q[1] - q[0] > 1e-3 && q[3] - q[2] > 1e-3).collect()
            })
            .collect();
    }
    left
}
/// The runs of a beam from `from` to `to` that no well cuts. It lies along `x` or `z` and takes `across` the other way.
pub fn beam_runs(along: char, [from, to]: [f64; 2], across: [f64; 2], wells: &[Well]) -> Vec<[f64; 2]> {
    let mut runs = vec![[from, to]];
    for w in wells {
        let ([a, b], [c, d]) = if along == 'x' { ([w.x0, w.x1], [w.z0, w.z1]) } else { ([w.z0, w.z1], [w.x0, w.x1]) };
        if across[1] < c + 1e-6 || across[0] > d - 1e-6 {
            continue;
        }
        runs = runs.into_iter().flat_map(|[p, q]| if q <= a || p >= b { vec![[p, q]] } else { vec![[p, a], [b, q]] }).filter(|[p, q]| q - p > 0.05).collect();
    }
    runs
}
/// The plan of a house.
#[derive(Clone, Debug)]
pub struct Plan {
    /// Outside width.
    pub w: f64,
    /// Outside depth.
    pub d: f64,
    /// Thickness of the walls.
    pub wall: f64,
    /// How far each storey stands out over the one below.
    pub out: f64,
    /// The storeys from the ground up.
    pub storeys: Vec<Storey>,
    /// The openings of each side.
    pub sides: Sides,
    /// Wealth, 0 to 1.
    pub rich: f64,
    /// The season the house is seen in.
    pub season: String,
    /// Age and wear, 0 to 1.
    pub wear: f64,
    /// The roof.
    pub roof: RoofPlan,
    /// The chimney.
    pub chimney: Chimney,
    /// The fire.
    pub hearth: Hearth,
    /// The door.
    pub door: Entry,
    /// One room for each storey.
    pub rooms: Vec<PlanRoom>,
    /// The boxes its floors leave open; none in a plan made from a description.
    pub wells: Vec<Well>,
    /// Whether things may stand on the ground before its walls: a bench, a water butt, a smith's coal.
    pub yard: bool,
}
impl Plan {
    /// The holes of a side in a storey.
    pub fn holes(&self, side: Side, storey: usize) -> &[PlanHole] {
        self.sides.of(side).get(storey).map_or(&[], |s| &s.holes)
    }
    /// The doorway of the front at the ground.
    pub fn front_door(&self) -> Option<&PlanHole> {
        self.holes(Side::Front, 0).iter().find(|h| h.what == "door")
    }
}

/// The plan of a house from its description.
pub fn house_plan(d: &Val) -> Plan {
    let seed = d.n("seed");
    let mut r = Draw::new(seed_or_one(seed) * 7.0 + 3.0);
    let (w, dp, rich) = (d.n("wide"), d.n("deep"), d.n("wealth") / 100.0);
    let (walls, trade) = (d.s("walls"), d.s("trade"));
    let wall = match walls {
        "stone" => 0.42,
        "brick" => 0.32,
        "log" => 0.26,
        _ => 0.24,
    };
    let n = round(d.n("storeys")) as usize;
    let mut storeys = Vec::new();
    let mut y = 0.18 + 0.3 * rich * if walls == "stone" { 1.0 } else { 0.6 };
    for i in 0..n {
        let h = if i != 0 { 2.4 } else { 2.65 } + 0.35 * rich;
        storeys.push(Storey { y, h });
        y += h + 0.22;
    }
    let foot = y - 0.05;
    let ridge_x = !d.is("gable", "front");
    let across = if ridge_x { dp } else { w };
    let out = if n > 1 && (walls == "timber" || walls == "plaster") { 0.28 } else { 0.0 };
    let mut sides = Sides::default();
    // windows stand one over another; the door takes the place of one of them
    let (door_w, door_h) = (if trade == "smith" { 1.9 } else { 1.02 }, 2.02);
    let (win_w, win_h) = (0.72 + 0.2 * rich, 0.78 + 0.3 * rich);
    for s in Side::ALL {
        let front = s == Side::Front;
        let long = if matches!(s, Side::Front | Side::Back) { w } else { dp };
        let m = (((long - 1.1) / if front { 1.75 } else { 2.4 }).floor()).max(1.0) as usize;
        let slots: Vec<f64> = (0..m).map(|i| (i as f64 + 0.5) * (long - 0.9) / m as f64 - (long - 0.9) / 2.0).collect();
        let at: i64 = if !front {
            -1
        } else if trade == "tavern" || trade == "store" {
            (m >> 1) as i64
        } else {
            (r.next() * m as f64) as i64
        };
        for (i, t) in storeys.iter().enumerate() {
            let mut holes = Vec::new();
            for (k, &x) in slots.iter().enumerate() {
                let k = k as i64;
                if front && i == 0 && k == at {
                    let kind = if trade == "smith" { "wide" } else { "door" };
                    holes.push(PlanHole { what: "door", kind, x0: x - door_w / 2.0, x1: x + door_w / 2.0, y0: t.y, y1: t.y + door_h });
                    continue;
                }
                let keep = match s {
                    Side::Front => 1.0,
                    Side::Back => 0.35 + 0.4 * rich,
                    _ => 0.3 + 0.5 * rich,
                };
                if hash(seed * 3.7 + k as f64 * 5.1 + i as f64 * 11.3 + s.name().len() as f64 * 17.0) > keep {
                    continue;
                }
                let shop = front && i == 0 && (trade == "store" || trade == "baker") && (k - at).abs() == 1;
                let (wide, high) = if shop { (1.35, 1.05) } else { (win_w, win_h) };
                if at >= 0 && i == 0 && (x - slots[at as usize]).abs() < (door_w + wide) / 2.0 + 0.18 {
                    continue;
                }
                let sill = if shop { 0.85 } else { 0.95 };
                let kind = if shop { "shop" } else { "window" };
                holes.push(PlanHole { what: "window", kind, x0: x - wide / 2.0, x1: x + wide / 2.0, y0: t.y + sill, y1: t.y + sill + high });
            }
            sides.of_mut(s).push(SideStorey { storey: i, holes });
        }
    }
    // the front at the ground always has its door
    let (door_x0, door_x1) = sides.front.iter().take(1).flat_map(|s| &s.holes).find(|h| h.what == "door").map_or((0.0, 0.0), |h| (h.x0, h.x1));
    let dx = (door_x0 + door_x1) / 2.0;
    let cx = if dx > 0.0 { -1.0 } else { 1.0 } * (w / 2.0 - wall - 0.75);
    let pitch = d.n("pitch");
    let rise = (pitch * RAD).tan() * (across / 2.0 + out * (n as f64 - 1.0));
    let rooms = storeys
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let used = if i != 0 { "bedroom" } else if trade == "home" { "room" } else { trade };
            PlanRoom { storey: i, y: t.y, h: t.h, x0: -w / 2.0 + wall, x1: w / 2.0 - wall, z0: -dp / 2.0 + wall, z1: dp / 2.0 - wall, r#use: used.to_string() }
        })
        .collect();
    Plan {
        w,
        d: dp,
        wall,
        out,
        storeys,
        sides,
        rich,
        season: d.s("season").to_string(),
        wear: d.n("age") / 100.0,
        roof: RoofPlan { ridge: if ridge_x { 'x' } else { 'z' }, pitch, eaves: 0.28 + 0.1 * rich, foot, top: foot + rise },
        chimney: Chimney { x: cx, z: -dp / 2.0 + wall + 0.45, wide: 0.72 + 0.15 * rich, inside: true },
        hearth: Hearth { x: cx, z: -dp / 2.0 + wall, turn: 0.0 },
        door: Entry { x: dx, z: dp / 2.0, wide: door_w, high: door_h },
        rooms,
        wells: Vec::new(),
        yard: true,
    }
}

/// The place of a hole of a side in the house's own metres: the middle of its foot on the outer face, and the turn
/// (degrees) of who looks out of it.
pub fn hole_at(plan: &Plan, side: Side, h: &PlanHole, storey: usize) -> (V3, f64) {
    let o = plan.out * storey as f64;
    let x = (h.x0 + h.x1) / 2.0;
    let p = match side {
        Side::Front => [x, h.y0, plan.d / 2.0 + o],
        Side::Back => [-x, h.y0, -plan.d / 2.0 - o],
        Side::Right => [plan.w / 2.0 + o, h.y0, -x],
        Side::Left => [-plan.w / 2.0 - o, h.y0, x],
    };
    (p, side.turn())
}
