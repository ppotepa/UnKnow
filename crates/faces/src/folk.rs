//! The people of a moment as solids: each a mesh of the character engine's figure, taken into one `solid::World`
//! with the places of head, chest and hand (the mock-up's `folk.js`).
//!
//! A pose is a finite thing: eight steps to a cycle of the legs or of what is done. It is built once, kept, and put
//! wherever its person is. One who walks is held at the ground their pose has gone, so that a standing foot stays where
//! it is; the body follows in steps of an eighth of a cycle. Feelings and style are those of `figure`; only the small
//! differences from step to step are left out of a walk, so that eight steps make all of it.

mod drawing;
mod pose;
mod settle;
#[cfg(test)]
mod tests;

pub use procedural_characters::figure::person::Bond;

use crate::figure::{self, Stance};
use art::people;
use pose::{Key, Pose, Spec};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Metres to a height of the library: a grown person.
pub const TALL: f64 = 1.75;
/// How many poses a crowd keeps unless told otherwise.
const KEPT: usize = 600;

/// A person as the figure takes them, made once and kept by the caller while their look does not change.
pub struct Known {
    of: Arc<figure::Known>,
    mark: u64,
}

impl Known {
    /// The person of the game `who`, with the seed of their details.
    pub fn new(who: &people::Person, seed: u64) -> Known {
        let mut hasher = DefaultHasher::new();
        (format!("{who:?}"), seed).hash(&mut hasher);
        Known { of: Arc::new(figure::Known::new(who, seed)), mark: hasher.finish() }
    }
}

/// The one a person stands or walks with.
#[derive(Clone, Copy, Debug)]
pub struct With {
    /// Their `Shown::id`; they must name this person in turn.
    pub id: u32,
    /// What this person holds toward them.
    pub bond: Bond,
}

/// What of the room a person is on or at. Heights are metres over the floor under them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    /// On a seat: `Shown::at` is the floor under its middle, `turn` the way they face.
    Seat {
        /// The top of the seat.
        top: f64,
        /// The top of the table before them.
        table: Option<f64>,
        /// The right hand goes from the table to the mouth.
        eats: bool,
    },
    /// Asleep on a bed: `Shown::at` is the floor under the middle of the pillow, `turn` the way from head to feet.
    Bed {
        /// The top of what they lie on.
        top: f64,
        /// The top of the pillow, at least `top`.
        pillow: f64,
    },
    /// On their feet at a piece of furniture that stands in the world: the figure brings none of its own.
    Work,
}

/// One person to show.
pub struct Shown<'a> {
    /// Comes back as the `thing` of every part of their mesh.
    pub id: u32,
    /// Who they are.
    pub who: &'a Known,
    /// What they do. Its `turn` and `indoors` belong to flat pictures and are not read; `picture` is read only for a
    /// blow given or taken, a tree felled, a guard and a death, which run once.
    pub stance: Stance,
    /// Metres: x east, y up, z south (the feet).
    pub at: [f64; 3],
    /// Degrees, 0 facing south.
    pub turn: f64,
    /// Metres walked since the walk began.
    pub passed: f64,
    /// Seconds.
    pub clock: f64,
    /// They carry a load before the chest: it replaces standing, walking and talking.
    pub hauls: bool,
    /// The one they stand with. Two who name each other are placed about the middle of their two places
    /// and, unless they walk, turned to each other whatever `turn` says.
    pub with: Option<With>,
    /// What they sit or lie on, or work at. It does not count for one who walks.
    pub on: Option<On>,
}

/// Where the parts of a person are in the world, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchors {
    /// Their `Shown::id`.
    pub id: u32,
    /// The middle of the head.
    pub head: [f64; 3],
    /// The chest.
    pub chest: [f64; 3],
    /// The right hand, which holds tools.
    pub hand: [f64; 3],
    /// The height of the highest point of them.
    pub top: f64,
}

/// The people of one step.
pub struct Folk {
    /// Their meshes.
    pub world: Arc<solid::World>,
    /// One for each person, in the order given.
    pub anchors: Vec<Anchors>,
}

/// The kept poses.
pub struct Crowd {
    /// The most poses kept; the least recently used are dropped.
    pub kept: usize,
    poses: HashMap<Key, (Arc<Pose>, u64)>,
    last: HashMap<u32, Arc<Pose>>,
    tick: u64,
}

impl Default for Crowd {
    fn default() -> Crowd {
        Crowd::new()
    }
}

/// Where the mesh of a person goes.
struct Place {
    at: [f64; 3],
    turn: f64,
}

impl Crowd {
    /// A crowd with nothing built yet.
    pub fn new() -> Crowd {
        Crowd { kept: KEPT, poses: HashMap::new(), last: HashMap::new(), tick: 0 }
    }

    /// The people of this step as one world. A pose is built once per person, stance and step of the pose; at most
    /// `budget` new ones are built in one call and the others are shown in their last pose. One who has no pose at all
    /// is built whatever the budget: nobody is ever missing.
    pub fn folk(&mut self, people: &[Shown], budget: usize) -> Folk {
        self.tick += 1;
        let ids: HashMap<u32, usize> = people.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        let mut world = solid::World::new();
        let mut anchors = Vec::with_capacity(people.len());
        let mut shown = HashMap::with_capacity(people.len());
        let mut fresh = 0;
        for one in people {
            let other = one.with.and_then(|w| ids.get(&w.id)).map(|&i| &people[i]);
            let other = other.filter(|o| o.id != one.id && o.with.is_some_and(|w| w.id == one.id));
            let spec = Spec::new(one, other);
            let key = spec.key();
            let mut offset = spec.offset;
            let found = match self.poses.get_mut(&key) {
                Some((pose, used)) => {
                    *used = self.tick;
                    Some(Arc::clone(pose))
                }
                None => {
                    let stale = if fresh < budget { None } else { self.stale(one.id, one.who.mark) };
                    if stale.is_some() {
                        offset = 0.0;
                    }
                    stale
                }
            };
            let pose = found.unwrap_or_else(|| {
                fresh += 1;
                let pose = Arc::new(pose::build(spec));
                self.poses.insert(key, (Arc::clone(&pose), self.tick));
                pose
            });
            let place = place(one, other, &pose, offset);
            take(&mut world, &pose, &place, one.id);
            anchors.push(pose.anchors(one.id, place.at, place.turn));
            shown.insert(one.id, pose);
        }
        self.last = shown;
        self.drop_old();
        Folk { world: Arc::new(world), anchors }
    }

    /// The last pose of a person, or any kept one of who they are.
    fn stale(&self, id: u32, mark: u64) -> Option<Arc<Pose>> {
        let last = self.last.get(&id).filter(|p| p.spec.mark() == mark);
        let kept = || self.poses.iter().filter(|(k, _)| k.mark() == mark).max_by_key(|(_, (p, used))| (*used, p.serial));
        last.cloned().or_else(|| kept().map(|(_, (p, _))| Arc::clone(p))).or_else(|| self.last.get(&id).cloned())
    }

    fn drop_old(&mut self) {
        if self.poses.len() <= self.kept {
            return;
        }
        let mut used: Vec<(u64, u64)> = self.poses.values().map(|(p, used)| (*used, p.serial)).collect();
        used.sort_unstable();
        let last = used[used.len() - self.kept - 1];
        self.poses.retain(|_, (p, used)| (*used, p.serial) > last);
    }
}

/// Where the mesh goes: the person's own place and turn, or for two together the middle of theirs.
fn place(one: &Shown, other: Option<&Shown>, pose: &Pose, offset: f64) -> Place {
    let (mut at, mut turn) = (one.at, one.turn);
    if let Some(other) = other {
        let (first, second) = if pose::leads(one, other) { (one, other) } else { (other, one) };
        let (dx, dz) = (second.at[0] - first.at[0], second.at[2] - first.at[2]);
        turn = if pose.spec.strides() { first.turn } else { (-dz).atan2(dx).to_degrees() };
        at = [(first.at[0] + second.at[0]) / 2.0, one.at[1], (first.at[2] + second.at[2]) / 2.0];
    }
    let (s, c) = turn.to_radians().sin_cos();
    at = [at[0] + s * offset, at[1], at[2] + c * offset];
    let turn = turn + pose.turn;
    if let Some(On::Bed { top, .. }) = one.on {
        // the head on the pillow, the whole body on the mattress
        let head = pose.head_on_floor();
        let [x, _, z] = Pose::put([head[0], 0.0, head[1]], [0.0; 3], turn);
        at = [at[0] - x, at[1] + top, at[2] - z];
    }
    Place { at, turn }
}

fn take(world: &mut solid::World, pose: &Pose, place: &Place, id: u32) {
    let take = solid::Take { at: place.at, turn: place.turn, scale: TALL, thing: id as i32, ..solid::Take::default() };
    world.take(&pose.mesh, &take);
}
