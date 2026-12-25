//! What stands in a house, where one walks in it and where one looks at it from (`rooms.js` of `spikes/world-2d5`).
//!
//! Everything is worked out from the house's description alone, in the house's own metres. Footprints are measured on
//! the built solids, so that nothing is placed by a guessed size. A kind that is not there yet is left out of the room.
//!
//! The game asks only what an eye sees ([`Block`], [`Eye`], [`covered`], [`eye_of`], [`net_of`]); the furnisher is the
//! mock-up's, for the examples and tests, and is built with the feature `mockup`.
#[cfg(feature = "mockup")]
use crate::shapes::seed_or_one;
#[cfg(feature = "mockup")]
use crate::kinds::whole_of;
#[cfg(feature = "mockup")]
use crate::plan::{house_plan, Plan, PlanRoom, Side};
#[cfg(feature = "mockup")]
use solid::{Camera, Draw, Val, V3};
#[cfg(feature = "mockup")]
use std::collections::HashMap;
#[cfg(feature = "mockup")]
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

#[cfg(feature = "mockup")]
/// A map of settings: `opts! {long: 1.4, load: "tools"}`.
macro_rules! opts {
    ($($key:ident: $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut o = solid::Val::map();
        $(o.set(stringify!($key), $value);)*
        o
    }};
}

#[cfg(feature = "mockup")]
mod cameras;
#[cfg(feature = "mockup")]
mod decorate;
mod extent;
mod eye;
#[cfg(feature = "mockup")]
mod furnishing;
#[cfg(feature = "mockup")]
mod grid;
#[cfg(feature = "mockup")]
mod look;
#[cfg(feature = "mockup")]
mod people;
#[cfg(feature = "mockup")]
mod picking;
#[cfg(feature = "mockup")]
mod place;
#[cfg(feature = "mockup")]
mod rating;
#[cfg(feature = "mockup")]
mod trades;
#[cfg(feature = "mockup")]
mod walk;

pub use extent::Block;
pub use eye::{covered, eye_of, net_of, Eye, Net, TALL};

/// A place on the floor: x and z.
pub type Spot = [f64; 2];

#[cfg(feature = "mockup")]
/// A part of the floor that one camera looks at, in the house's own metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// From x0 to x1 and from z0 to z1.
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
}
#[cfg(feature = "mockup")]
impl Zone {
    /// Whether a place lies in it; the edges count.
    pub fn holds(&self, p: Spot) -> bool {
        p[0] >= self.x0 && p[0] <= self.x1 && p[1] >= self.z0 && p[1] <= self.z1
    }
    fn mid(&self) -> Spot {
        [(self.x0 + self.x1) / 2.0, (self.z0 + self.z1) / 2.0]
    }
}

#[cfg(feature = "mockup")]
/// A set camera of a room, in the metres of the house (y over the ground).
#[derive(Clone, Debug, PartialEq)]
pub struct RoomCamera {
    /// Its kind: `low`, `corner`, `over`, `wall`, `fire` or `high`, with a number from the second of a kind on.
    pub name: String,
    /// Where the eye is.
    pub eye: V3,
    /// What it looks at.
    pub at: V3,
    /// Degrees from the bottom of the picture to its top.
    pub fov: f64,
    /// Degrees the picture is tilted.
    pub roll: f64,
    /// The part of the floor whose walker it follows.
    pub zone: Zone,
}
#[cfg(feature = "mockup")]
impl RoomCamera {
    /// As the mock-up's scenes keep it.
    pub fn to_val(&self) -> Val {
        let z = self.zone;
        let zone = opts! {x0: z.x0, x1: z.x1, z0: z.z0, z1: z.z1};
        opts! {name: self.name.as_str(), eye: self.eye, at: self.at, fov: self.fov, roll: self.roll, zone: zone}
    }
    /// What a lens is made of.
    pub fn camera(&self) -> Camera {
        Camera { at: self.at, eye: Some(self.eye), fov: self.fov, roll: self.roll, ..Camera::default() }
    }
}

#[cfg(feature = "mockup")]
/// A window of the ground floor: its wall, from where to where along x or z, and its sill over the floor.
#[derive(Clone, Copy, Debug)]
struct Window {
    wall: Side,
    a: f64,
    b: f64,
    sill: f64,
}
#[cfg(feature = "mockup")]
/// Who stands in the room: where, turned how, doing what.
#[derive(Clone, Copy, Debug)]
struct Stand {
    at: Spot,
    turn: f64,
    action: &'static str,
}

#[cfg(feature = "mockup")]
/// A room while it is furnished, and what was found out about it since.
struct Room {
    d: Val,
    index: usize,
    plan: Plan,
    /// The inner faces of the walls.
    r: PlanRoom,
    windows: Vec<Window>,
    draw: Draw,
    things: Vec<Val>,
    boxes: Vec<Block>,
    /// How many things were made so far; it goes into their seeds.
    made: f64,
    /// Where nothing may stand: before the door and before the fire.
    keep: Vec<Block>,
    gate: Spot,
    /// What must stay within reach of the door.
    goals: Vec<Spot>,
    wide: f64,
    deep: f64,
    fire: Block,
    anvil: Option<Block>,
    counter: Option<Block>,
    counter_side: Option<Side>,
    bed: Option<Block>,
    stands: Vec<Stand>,
    zones: OnceLock<Vec<Zone>>,
    walk: OnceLock<Vec<Spot>>,
    cams: OnceLock<Vec<RoomCamera>>,
}

#[cfg(feature = "mockup")]
impl Room {
    fn new(d: Val, index: usize) -> Room {
        let plan = house_plan(&d);
        let r = plan.rooms[0].clone();
        let mut windows = Vec::new();
        for side in Side::ALL {
            for h in plan.holes(side, 0).iter().filter(|h| h.what == "window") {
                let (a, b) = if matches!(side, Side::Front | Side::Left) { (h.x0, h.x1) } else { (-h.x1, -h.x0) };
                windows.push(Window { wall: side, a, b, sill: h.y0 - r.y });
            }
        }
        let (dx, w) = (plan.door.x, plan.door.wide / 2.0 + 0.06);
        let seed = d.n("seed");
        let gate = [dx, r.z1 - 0.55];
        Room {
            draw: Draw::new(seed_or_one(seed) * 29.0 + 11.0),
            keep: vec![Block { x0: dx - w, x1: dx + w, z0: r.z1 - 1.0, z1: r.z1, ..Block::default() }],
            gate,
            goals: vec![gate],
            wide: r.x1 - r.x0,
            deep: r.z1 - r.z0,
            d,
            index,
            plan,
            r,
            windows,
            things: Vec::new(),
            boxes: Vec::new(),
            made: 0.0,
            fire: Block::default(),
            anvil: None,
            counter: None,
            counter_side: None,
            bed: None,
            stands: Vec::new(),
            zones: OnceLock::new(),
            walk: OnceLock::new(),
            cams: OnceLock::new(),
        }
    }
    fn mid(&self) -> Spot {
        [(self.r.x0 + self.r.x1) / 2.0, (self.r.z0 + self.r.z1) / 2.0]
    }
    fn area(&self) -> f64 {
        self.wide * self.deep
    }
    fn zones(&self) -> &[Zone] {
        self.zones.get_or_init(|| self.cut_zones())
    }
    fn walk(&self) -> &[Spot] {
        self.walk.get_or_init(|| self.round())
    }
    fn cams(&self) -> &[RoomCamera] {
        self.cams.get_or_init(|| self.set_cameras())
    }
}

#[cfg(feature = "mockup")]
/// How many rooms are kept.
const KEPT: usize = 30;

#[cfg(feature = "mockup")]
/// The furnished room of a house; the same description is furnished once.
fn room_of(house: &Val, index: usize) -> Arc<Room> {
    static MADE: OnceLock<Mutex<HashMap<String, Arc<Room>>>> = OnceLock::new();
    let made = MADE.get_or_init(Mutex::default);
    let mut d = whole_of(&opts! {kind: "house"}.with(house));
    for key in ["at", "turn", "kind", "inside"] {
        d.remove(key);
    }
    let key = format!("{index}{}", d.write());
    if let Some(m) = made.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return m.clone();
    }
    // furnished with the lock open: two threads may do the same work, and get the same room
    let room = Arc::new(furnishing::build(d, index));
    let mut made = made.lock().unwrap_or_else(PoisonError::into_inner);
    if made.len() > KEPT {
        made.clear();
    }
    made.entry(key).or_insert(room).clone()
}

#[cfg(feature = "mockup")]
/// The things that stand and hang in the ground floor of a house, each a description with `at`, `turn` and
/// `inside: index`; `index` is the number of the house in its scene.
pub fn furnish(house: &Val, index: usize) -> Vec<Val> {
    room_of(house, index).things.clone()
}
#[cfg(feature = "mockup")]
/// A round through the room of a house, from turn to turn and back to the first, in the house's own metres.
pub fn walk_in(house: &Val) -> Vec<Spot> {
    room_of(house, 0).walk().to_vec()
}
#[cfg(feature = "mockup")]
/// The set cameras of the room of a house: one for each part of its floor, first the one that is seen first.
pub fn room_cameras(house: &Val) -> Vec<RoomCamera> {
    room_of(house, 0).cams().to_vec()
}
#[cfg(feature = "mockup")]
/// One room to look at, as a scene: a house with its furniture, the people in it and its first camera. `more` holds
/// what differs from the usual house.
pub fn room_scene(more: &Val) -> Val {
    let house = opts! {kind: "house", at: [0.0, 0.0], seed: 3.0, wealth: 55.0, wide: 8.0, deep: 6.5}.with(more);
    look::scene(&house, &room_of(&house, 0))
}

#[cfg(all(test, feature = "mockup"))]
mod tests {
    use super::*;

    #[test]
    fn a_room_has_a_camera_for_each_part_and_a_round_within_its_walls() {
        let house = opts! {seed: 7.0, wide: 8.0, deep: 6.0, wealth: 60.0, trade: "home"};
        let (things, walk, cams) = (furnish(&house, 2), walk_in(&house), room_cameras(&house));
        assert!(things.iter().any(|t| t.is("kind", "bed")) && things.iter().any(|t| t.is("kind", "hearth")));
        assert!(things.iter().all(|t| t.n("inside") == 2.0));
        let room = &house_plan(&whole_of(&opts! {kind: "house"}.with(&house))).rooms[0];
        let floor = Zone { x0: room.x0, x1: room.x1, z0: room.z0, z1: room.z1 };
        assert!(walk.len() > 3 && walk.iter().all(|p| floor.holds(*p)));
        assert_eq!(cams.len(), 5);
        for (n, c) in cams.iter().enumerate() {
            assert!(floor.holds([c.eye[0], c.eye[2]]) && c.eye[1] < room.y + room.h);
            assert!(cams[..n].iter().all(|other| other.zone != c.zone && other.name != c.name));
        }
    }
}
