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
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Poses built (meshes made) since the program began.
static POSES: AtomicU64 = AtomicU64::new(0);
/// Figures made by the library, for a mesh or for its drawings.
static SCENES: AtomicU64 = AtomicU64::new(0);
/// Reads of the style file of the figures.
pub(crate) static STYLES: AtomicU64 = AtomicU64::new(0);

/// How much work the people have cost since the program began.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub poses: u64,
    pub scenes: u64,
    pub styles: u64,
}

/// The counts so far.
#[doc(hidden)]
pub fn counts() -> Counts {
    Counts { poses: POSES.load(Relaxed), scenes: SCENES.load(Relaxed), styles: STYLES.load(Relaxed) }
}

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
        let of = figure::Known::new(who, seed);
        // The mesh and its drawings are made of these two alone: what of the person does not reach them orphans no pose.
        let mut hasher = DefaultHasher::new();
        (format!("{:?}", (&of.person, &of.feel)), seed).hash(&mut hasher);
        Known { of: Arc::new(of), mark: hasher.finish() }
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

/// Who looks at a crowd: what may be spent on new poses for them, and who is far.
#[derive(Clone, Copy, Debug)]
pub struct Watch {
    /// The `Shown::id` of the player: always shown as they are now, and the others are served by their nearness to them.
    pub player: u32,
    /// Metres from the player beyond which a coarser mesh serves.
    pub far: f64,
    /// Once so much has gone into new poses in one call, the others keep the pose shown before.
    pub time: Duration,
}

/// What may be spent on new poses in one call.
enum Budget {
    Poses(usize),
    Time(Duration),
}

/// A person as they were shown last.
struct Stand {
    pose: Arc<Pose>,
    place: Place,
    /// Their mesh put in its place, kept once they have stood there for two calls.
    world: Option<Arc<solid::World>>,
}

/// The kept poses.
pub struct Crowd {
    /// The most poses kept; the least recently used are dropped.
    pub kept: usize,
    poses: HashMap<Key, (Arc<Pose>, u64)>,
    last: HashMap<u32, Stand>,
    /// The world of the last call, with who is in it in their order.
    whole: Option<(Vec<u32>, Arc<solid::World>)>,
    tick: u64,
}

impl Default for Crowd {
    fn default() -> Crowd {
        Crowd::new()
    }
}

/// Where the mesh of a person goes.
#[derive(Clone, Copy)]
struct Place {
    at: [f64; 3],
    turn: f64,
}

impl Crowd {
    /// A crowd with nothing built yet.
    pub fn new() -> Crowd {
        Crowd { kept: KEPT, poses: HashMap::new(), last: HashMap::new(), whole: None, tick: 0 }
    }

    /// The people of this step as one world. A pose is built once per person, stance and step of the pose; at most
    /// `budget` new ones are built in one call and the others are shown in their last pose. One who has no pose at all
    /// is built whatever the budget: nobody is ever missing.
    pub fn folk(&mut self, people: &[Shown], budget: usize) -> Folk {
        self.gather(people, None, Budget::Poses(budget))
    }

    /// The same for one who looks: a budget of time, the nearest served first, and the far ones coarser.
    pub fn folk_for(&mut self, people: &[Shown], watch: &Watch) -> Folk {
        self.gather(people, Some(watch), Budget::Time(watch.time))
    }

    fn gather(&mut self, people: &[Shown], watch: Option<&Watch>, budget: Budget) -> Folk {
        self.tick += 1;
        let ids: HashMap<u32, usize> = people.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        let eye = watch.and_then(|w| ids.get(&w.player)).map(|&i| people[i].at);
        let off: Vec<f64> = people.iter().map(|p| eye.map_or(0.0, |[x, _, z]| (p.at[0] - x).hypot(p.at[2] - z))).collect();
        let player = |i: usize| watch.is_some_and(|w| w.player == people[i].id);
        let mut order: Vec<usize> = (0..people.len()).collect();
        if watch.is_some() {
            order.sort_by(|&a, &b| player(b).cmp(&player(a)).then(off[a].total_cmp(&off[b])));
        }
        let mut posed: Vec<Option<(Arc<Pose>, f64)>> = people.iter().map(|_| None).collect();
        let (mut fresh, mut spent) = (0, Duration::ZERO);
        for i in order {
            let one = &people[i];
            let other = one.with.and_then(|w| ids.get(&w.id)).map(|&i| &people[i]);
            let other = other.filter(|o| o.id != one.id && o.with.is_some_and(|w| w.id == one.id));
            let mut spec = Spec::new(one, other);
            spec.coarse = watch.is_some_and(|w| off[i] > w.far);
            let key = spec.key();
            let mut offset = spec.offset;
            let found = match self.poses.get_mut(&key) {
                Some((pose, used)) => {
                    *used = self.tick;
                    Some(Arc::clone(pose))
                }
                None => {
                    let over = match budget {
                        Budget::Poses(most) => fresh >= most,
                        Budget::Time(most) => !player(i) && spent >= most,
                    };
                    let stale = if over { self.stale(one.id, one.who.mark) } else { None };
                    if stale.is_some() {
                        offset = 0.0;
                    }
                    stale
                }
            };
            let pose = found.unwrap_or_else(|| {
                fresh += 1;
                let began = Instant::now();
                let pose = Arc::new(pose::build(spec));
                spent += began.elapsed();
                self.poses.insert(key, (Arc::clone(&pose), self.tick));
                pose
            });
            posed[i] = Some((pose, offset));
        }
        let folk = self.put(people, &ids, posed);
        self.drop_old();
        folk
    }

    /// Puts the poses in their places. Who has the pose and the place of the last call keeps their mesh as it was put,
    /// and when that is so for everybody the last world serves again.
    fn put(&mut self, people: &[Shown], ids: &HashMap<u32, usize>, posed: Vec<Option<(Arc<Pose>, f64)>>) -> Folk {
        let mut anchors = Vec::with_capacity(people.len());
        let mut shown = HashMap::with_capacity(people.len());
        // for each the kept mesh, or the pose and place to take in
        let mut parts = Vec::with_capacity(people.len());
        let mut same = true;
        for (one, (pose, offset)) in people.iter().zip(posed.into_iter().flatten()) {
            let other = one.with.and_then(|w| ids.get(&w.id)).map(|&i| &people[i]);
            let other = other.filter(|o| o.id != one.id && o.with.is_some_and(|w| w.id == one.id));
            let place = place(one, other, &pose, offset);
            anchors.push(pose.anchors(one.id, place.at, place.turn));
            let stand = match self.last.remove(&one.id).filter(|s| s.pose.serial == pose.serial && s.place.holds(&place)) {
                Some(mut stand) => {
                    stand.world.get_or_insert_with(|| {
                        let mut world = solid::World::new();
                        take(&mut world, &stand.pose, &stand.place, one.id);
                        Arc::new(world)
                    });
                    stand
                }
                None => {
                    same = false;
                    Stand { pose, place, world: None }
                }
            };
            parts.push((one.id, stand.world.clone(), Arc::clone(&stand.pose), stand.place));
            shown.insert(one.id, stand);
        }
        self.last = shown;
        let order: Vec<u32> = people.iter().map(|p| p.id).collect();
        let world = match &self.whole {
            Some((before, world)) if same && *before == order => Arc::clone(world),
            _ => {
                let mut world = solid::World::new();
                for (id, kept, pose, place) in parts {
                    match kept {
                        Some(kept) => world.append((*kept).clone()),
                        None => take(&mut world, &pose, &place, id),
                    };
                }
                Arc::new(world)
            }
        };
        self.whole = Some((order, Arc::clone(&world)));
        Folk { world, anchors }
    }

    /// The last pose of a person, or any kept one of who they are.
    fn stale(&self, id: u32, mark: u64) -> Option<Arc<Pose>> {
        let last = self.last.get(&id).map(|s| &s.pose);
        let own = last.filter(|p| p.spec.mark() == mark);
        let kept = || self.poses.iter().filter(|(k, _)| k.mark() == mark).max_by_key(|(_, (p, used))| (*used, p.serial));
        own.cloned().or_else(|| kept().map(|(_, (p, _))| Arc::clone(p))).or_else(|| last.cloned())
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

impl Place {
    /// Whether a mesh put at `self` is as good at `other`: a tenth of a millimetre and less than is seen of a turn.
    fn holds(&self, other: &Place) -> bool {
        self.at.iter().zip(other.at).all(|(a, b)| (a - b).abs() < 1e-4) && (self.turn - other.turn).abs() < 0.01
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

fn take<'a>(world: &'a mut solid::World, pose: &Pose, place: &Place, id: u32) -> &'a mut solid::World {
    let take = solid::Take { at: place.at, turn: place.turn, scale: TALL, thing: id as i32, ..solid::Take::default() };
    world.take(&pose.mesh, &take)
}
