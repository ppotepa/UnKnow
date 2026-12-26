//! The people of a moment as solids: each a mesh of the character engine's figure, taken into one `solid::World`
//! with the places of head, chest and hand (the mock-up's `folk.js`).
//!
//! A pose is a finite thing: a number of steps to a cycle of the legs, a number of beats to a cycle of what is done in
//! place (`grain`). It is built once, kept, and put wherever its person is; for one who looks it is built on a thread
//! apart (`worker`), and the next poses of who is alone before they are needed. For one who looks, every figure is
//! another picture on the beat of the figures and the same between two beats: pose, facing and place. One who walks is
//! held at the ground their pose has gone, so that a standing foot stays where it is. Feelings and style are those of
//! `figure`; only the small differences from step to step are left out of a walk, so that one cycle makes all of it.

mod drawing;
mod grain;
mod pose;
mod settle;
#[cfg(test)]
mod grain_tests;
#[cfg(test)]
mod pair_tests;
#[cfg(test)]
mod tests;
mod worker;

pub use grain::{Grain, GRAIN};
pub use procedural_characters::figure::person::Bond;

use crate::figure::{self, Stance};
use art::people;
use pose::{Key, Pose, Spec};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use worker::Worker;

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

/// Poses kept after the last call of a crowd.
static TALLY_KEPT: AtomicUsize = AtomicUsize::new(0);
/// Wishes sent to the worker in that call.
static TALLY_WAITING: AtomicUsize = AtomicUsize::new(0);
/// People shown in a pose that was not theirs in that call.
static TALLY_STALE: AtomicUsize = AtomicUsize::new(0);

/// What the crowd holds and owes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Poses kept.
    pub kept: usize,
    /// Wishes sent to the thread that builds.
    pub waiting: usize,
    /// People shown in a pose that is not theirs.
    pub stale: usize,
    /// Poses built since the program began.
    pub built: u64,
}

/// The counters of the last call of a crowd.
pub fn tally() -> Tally {
    Tally { kept: TALLY_KEPT.load(Relaxed), waiting: TALLY_WAITING.load(Relaxed), stale: TALLY_STALE.load(Relaxed), built: POSES.load(Relaxed) }
}

/// Metres to a height of the library: a grown person.
pub const TALL: f64 = 1.75;
/// How many poses a crowd keeps unless told otherwise.
const KEPT: usize = 600;

/// A person as the figure takes them, made once and kept by the caller while their look does not change.
pub struct Known {
    of: Arc<figure::Known>,
    mark: u64,
    /// They stand quite still (`Known::still`).
    still: bool,
}

impl Known {
    /// The person of the game `who`, with the seed of their details.
    pub fn new(who: &people::Person, seed: u64) -> Known {
        Known::built(who, seed, None)
    }

    /// The same, of a build of `builds`; with none, of the game's own.
    pub fn built(who: &people::Person, seed: u64, build: Option<usize>) -> Known {
        let of = figure::Known::new(who, seed, build);
        // The mesh and its drawings are made of these two alone: what of the person does not reach them orphans no pose.
        let mut hasher = DefaultHasher::new();
        (format!("{:?}", (&of.person, &of.feel, build)), seed).hash(&mut hasher);
        Known { of: Arc::new(of), mark: hasher.finish(), still: false }
    }

    /// The same as `new`, standing quite still: no glance aside, no shift of weight and no small habit, as a portrait
    /// wants them.
    pub(crate) fn still(who: &people::Person, seed: u64) -> Known {
        let known = Known::new(who, seed);
        // another mark: the poses of this one are not those of the same person who lives
        Known { mark: !known.mark, still: true, ..known }
    }

    /// How the pictures of what the person does follow each other.
    pub fn pace(&self, action: people::Action) -> figure::Pace {
        self.of.pace(action)
    }

    /// How many steps of the game it takes to go over from one action to another.
    pub fn passing(&self, was: people::Action, now: people::Action) -> u64 {
        self.of.passing(was, now)
    }
}

/// The one a person stands or walks with.
#[derive(Clone, Copy, Debug)]
pub struct With {
    /// Their `Shown::id`; they must name this person in turn.
    pub id: u32,
    /// What this person holds toward them.
    pub bond: Bond,
    /// How far the two have turned to each other: 0 not yet, 1 altogether.
    pub share: f64,
    /// They look at this person through their own eyes (`Setting::meet`).
    pub met: bool,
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
    /// On their feet behind a counter of the world.
    Counter {
        /// Its top.
        top: f64,
    },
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
    /// The one they are with. Two who name each other and stand stay each at their own `at`, and turn from their `turn` to
    /// each other by `With::share`, with the gestures of what they hold toward one another. Two who walk are placed side
    /// by side about the middle of their two places and go the way the first of them does.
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

/// Who looks at a crowd: who is served first, who is far, and whether they wait.
#[derive(Clone, Copy, Debug)]
pub struct Watch {
    /// The `Shown::id` of the player: their poses are built first, then those of the others by their nearness.
    pub player: u32,
    /// Metres from the player beyond which a coarser mesh serves.
    pub far: f64,
    /// The call returns only when everybody is as they are now: for a run that must play the same on every machine.
    /// Otherwise who has no pose yet keeps the pose shown before, or stands in one kept, until theirs is built.
    pub complete: bool,
    /// The player looks through their own eyes: they are placed and turned to as ever, and nothing of them is in the
    /// world.
    pub own_eyes: bool,
}

/// A person as they were shown last.
struct Stand {
    pose: Arc<Pose>,
    place: Place,
    /// Their mesh put in its place, kept once they have stood there for two calls.
    world: Option<Arc<solid::World>>,
}

/// One person of a world to be made: their number, their mesh if it is kept in its place, their pose and its place.
type Part = (u32, Option<Arc<solid::World>>, Arc<Pose>, Place);

/// How far, in metres, somebody may be from where they are shown and still wait for the beat: farther is a jump, as
/// through a door, and shows at once.
const JUMP: f64 = 1.5;

/// A person as they were taken on a beat: all of them that can change.
#[derive(Clone, Copy)]
struct Held {
    beat: i64,
    mark: u64,
    stance: Stance,
    at: [f64; 3],
    turn: f64,
    passed: f64,
    clock: f64,
    hauls: bool,
    with: Option<With>,
    on: Option<On>,
}

/// The metres between two places.
fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

/// The kept poses.
pub struct Crowd {
    /// The most poses kept; the least recently used are dropped.
    pub kept: usize,
    /// How the time of the figures is told: their beat above all.
    pub grain: Grain,
    /// Everybody as they were taken on the beat, for one who looks.
    held: HashMap<u32, Held>,
    poses: HashMap<Key, (Arc<Pose>, u64)>,
    last: HashMap<u32, Stand>,
    /// Who was in the world of the last call, in their order.
    before: Vec<u32>,
    /// The world of the last call, kept only while nobody changes: one who changes it gets the only hold on a new
    /// world and need not copy it to add to it.
    whole: Option<Arc<solid::World>>,
    /// The corners, corner numbers, triangles and patches of the last world made, so that the next is made in one piece.
    room: [usize; 4],
    tick: u64,
    /// The thread that builds for one who looks, started when first needed.
    worker: Option<Worker>,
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
        Crowd { kept: KEPT, grain: GRAIN, held: HashMap::new(), poses: HashMap::new(), last: HashMap::new(), before: Vec::new(), whole: None, room: [0; 4], tick: 0, worker: None }
    }

    /// The people of this step as one world, everything built on this thread. A pose is built once per person, stance
    /// and step of the pose; at most `budget` new ones are built in one call and the others are shown in their last
    /// pose, or in a kept one of their look. One of whose look nothing is kept stands for a while in a pose of another:
    /// nobody is ever missing. Only a crowd that keeps no pose at all builds one whatever the budget.
    pub fn folk(&mut self, people: &[Shown], budget: usize) -> Folk {
        self.gather(people, None, Some(budget))
    }

    /// The same for one who looks: nothing is built on this thread, the player's poses are wanted first and then the
    /// nearest, and the far ones are coarser. A crowd that keeps no pose at all waits for the first one. Everybody is
    /// shown as they were on the last beat of the figures.
    pub fn folk_for(&mut self, people: &[Shown], watch: &Watch) -> Folk {
        let people = self.on_the_beat(people);
        self.gather(&people, Some(watch), None)
    }

    /// Makes the next call for one who looks take everybody as they are now, whatever the beat: for a picture that is
    /// asked for by itself.
    pub fn release(&mut self) {
        self.held.clear();
    }

    /// The people as they are shown: each as they were on the last beat, so that nothing of anybody changes between two
    /// beats, whatever they do. Who is new, has another look or has jumped is taken as they are.
    fn on_the_beat<'a>(&mut self, people: &[Shown<'a>]) -> Vec<Shown<'a>> {
        let grain = self.grain;
        let mut held = HashMap::with_capacity(people.len());
        let shown = people
            .iter()
            .map(|one| {
                let now = Held { beat: grain.beat(one.clock), mark: one.who.mark, stance: one.stance, at: one.at, turn: one.turn, passed: one.passed, clock: one.clock, hauls: one.hauls, with: one.with, on: one.on };
                let was = self.held.get(&one.id).filter(|was| was.beat == now.beat && was.mark == now.mark && apart(was.at, now.at) <= JUMP);
                let mut keep = was.copied().unwrap_or(now);
                if !grain.planted {
                    keep.at = now.at;
                }
                held.insert(one.id, keep);
                Shown { id: one.id, who: one.who, stance: keep.stance, at: keep.at, turn: keep.turn, passed: keep.passed, clock: keep.clock, hauls: keep.hauls, with: keep.with, on: keep.on }
            })
            .collect();
        self.held = held;
        shown
    }

    /// `budget`: the most poses built here; with none they are asked of the worker.
    fn gather(&mut self, people: &[Shown], watch: Option<&Watch>, budget: Option<usize>) -> Folk {
        self.tick += 1;
        let built = self.worker.as_ref().map(Worker::take);
        self.keep(built.into_iter().flatten());
        let ids: HashMap<u32, usize> = people.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        let eye = watch.and_then(|w| ids.get(&w.player)).map(|&i| people[i].at);
        let off: Vec<f64> = people.iter().map(|p| eye.map_or(0.0, |[x, _, z]| (p.at[0] - x).hypot(p.at[2] - z))).collect();
        let player = |i: usize| watch.is_some_and(|w| w.player == people[i].id);
        // who is not yet shown as themselves comes before those who only move on, or these would be served first
        let strange: Vec<bool> = people.iter().map(|p| self.last.get(&p.id).is_none_or(|s| s.pose.spec.mark() != p.who.mark)).collect();
        let mut order: Vec<usize> = (0..people.len()).collect();
        order.sort_by(|&a, &b| player(b).cmp(&player(a)).then(strange[b].cmp(&strange[a])).then(off[a].total_cmp(&off[b])));
        let mut posed: Vec<Option<(Arc<Pose>, f64)>> = people.iter().map(|_| None).collect();
        // who has no pose kept and is not built here, and what is wanted for them, in the order of the serving
        let (mut missing, mut wishes) = (Vec::new(), Vec::new());
        let mut fresh = 0;
        // the next poses of who is alone, asked for before they are needed; and how many are shown in a pose not theirs
        let grain = self.grain;
        let looks_ahead = budget.is_none() && watch.is_some_and(|w| !w.complete);
        let (mut ahead, mut stood_in) = (Vec::new(), 0);
        for i in order {
            let one = &people[i];
            let other = one.with.and_then(|w| ids.get(&w.id)).map(|&i| &people[i]);
            let other = other.filter(|o| o.id != one.id && o.with.is_some_and(|w| w.id == one.id));
            let mut spec = Spec::new(one, other, grain);
            spec.coarse = watch.is_some_and(|w| off[i] > w.far);
            let key = spec.key();
            let offset = spec.offset;
            if let Some((pose, used)) = self.poses.get_mut(&key) {
                *used = self.tick;
                posed[i] = Some((Arc::clone(pose), offset));
                if looks_ahead {
                    // of who walks a third of a cycle, which a run passes in a beat; of who stands, alone or with another, the next beat
                    let reach = if spec.strides() { u16::from(grain.stride / 3).max(1) } else { 1 };
                    ahead.extend((1..=reach).map_while(|by| spec.ahead(by)));
                }
                continue;
            }
            let Some(most) = budget else {
                let spec = Arc::new(spec);
                missing.push((i, key.clone(), Arc::clone(&spec)));
                wishes.push((key, spec));
                continue;
            };
            let stale = if fresh >= most { self.stale(one.id, one.who.mark).or_else(|| self.stand_in(&spec)) } else { None };
            posed[i] = Some(match stale {
                Some(pose) => {
                    stood_in += 1;
                    (pose, 0.0)
                }
                None => {
                    fresh += 1;
                    let pose = Arc::new(pose::build(spec));
                    self.poses.insert(key, (Arc::clone(&pose), self.tick));
                    (pose, offset)
                }
            });
        }
        // after all the wishes of who has no pose
        for spec in ahead {
            let key = spec.key();
            if !self.poses.contains_key(&key) {
                wishes.push((key, Arc::new(spec)));
            }
        }
        if !wishes.is_empty() {
            self.ask(&wishes, watch.is_some_and(|w| w.complete));
        }
        for (i, key, spec) in missing {
            let one = &people[i];
            posed[i] = match self.poses.get(&key) {
                Some((pose, _)) => Some((Arc::clone(pose), spec.offset)),
                None => {
                    stood_in += 1;
                    self.stale(one.id, one.who.mark).or_else(|| self.stand_in(&spec)).map(|pose| (pose, 0.0))
                }
            };
        }
        let folk = self.put(people, &ids, posed, watch.filter(|w| w.own_eyes).map(|w| w.player));
        self.drop_old();
        TALLY_KEPT.store(self.poses.len(), Relaxed);
        TALLY_WAITING.store(wishes.len(), Relaxed);
        TALLY_STALE.store(stood_in, Relaxed);
        folk
    }

    /// Asks the worker for poses; waits for all of them if `complete`, else only while there is none to stand in.
    fn ask(&mut self, wishes: &[(Key, Arc<Spec>)], complete: bool) {
        let worker = self.worker.take().unwrap_or_else(Worker::start);
        worker.ask(wishes);
        while if complete { wishes.iter().any(|(key, _)| !self.poses.contains_key(key)) } else { self.poses.is_empty() } {
            let built = worker.wait();
            if built.is_empty() {
                break;
            }
            self.keep(built.into_iter());
        }
        self.worker = Some(worker);
    }

    /// Keeps what the worker has built.
    fn keep(&mut self, built: impl Iterator<Item = (Key, Pose)>) {
        for (key, pose) in built {
            self.poses.insert(key, (Arc::new(pose), self.tick));
        }
    }

    /// Puts the poses in their places. Who has the pose and the place of the last call keeps their mesh as it was put,
    /// and when that is so for everybody the world is kept and serves until somebody changes. `unseen` has their place
    /// and no mesh in the world.
    fn put(&mut self, people: &[Shown], ids: &HashMap<u32, usize>, posed: Vec<Option<(Arc<Pose>, f64)>>, unseen: Option<u32>) -> Folk {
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
            if Some(one.id) != unseen {
                parts.push((one.id, stand.world.clone(), Arc::clone(&stand.pose), stand.place));
            }
            shown.insert(one.id, stand);
        }
        self.last = shown;
        let order: Vec<u32> = people.iter().map(|p| p.id).filter(|id| Some(*id) != unseen).collect();
        let still = same && self.before == order;
        self.before = order;
        if !still {
            self.whole = None;
        }
        let world = match &self.whole {
            Some(world) => Arc::clone(world),
            None => {
                let world = Arc::new(self.join(parts));
                if still {
                    self.whole = Some(Arc::clone(&world));
                }
                world
            }
        };
        Folk { world, anchors }
    }

    /// One world of the people in their order, with room for as much as the last one had and a quarter more: for who
    /// comes or changes, and for what is added to it afterwards.
    fn join(&mut self, parts: Vec<Part>) -> solid::World {
        let mut world = solid::World::new();
        let [v, i, t, patches] = self.room.map(|n| n + n / 4);
        world.v.reserve(v);
        world.i.reserve(i);
        world.tm.reserve(t);
        world.tp.reserve(t);
        world.patches.reserve(patches);
        for (id, kept, pose, place) in parts {
            match kept {
                Some(kept) => world.append_ref(&kept),
                None => take(&mut world, &pose, &place, id),
            };
        }
        self.room = [world.v.len(), world.i.len(), world.tm.len(), world.patches.len()];
        world
    }

    /// For one of whose look nothing is kept: the pose of another that fits them best, the last used of those.
    fn stand_in(&self, spec: &Spec) -> Option<Arc<Pose>> {
        self.poses.values().max_by_key(|(p, used)| (p.spec.suits(spec), *used, p.serial)).map(|(p, _)| Arc::clone(p))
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

/// Where the mesh goes. Whoever stands has their feet at their own place whatever pose is shown, and turns to the one
/// they are with as far as the two have come; two who walk together go side by side about the middle of their places.
fn place(one: &Shown, other: Option<&Shown>, pose: &Pose, offset: f64) -> Place {
    let company = other.filter(|_| pose.paired).map(|other| (other, if pose::leads(one, other) { [one, other] } else { [other, one] }));
    if let Some((_, [first, second])) = company.filter(|_| pose.spec.strides()) {
        let turn = first.turn;
        let (s, c) = turn.to_radians().sin_cos();
        let mid = |a: usize| (first.at[a] + second.at[a]) / 2.0;
        return Place { at: [mid(0) + s * offset, one.at[1], mid(2) + c * offset], turn: turn + pose.turn };
    }
    let (s, c) = one.turn.to_radians().sin_cos();
    let mut turn = one.turn;
    if let Some((other, [first, second])) = company {
        let axis = (first.at[2] - second.at[2]).atan2(second.at[0] - first.at[0]).to_degrees();
        // the short way round
        let far = (axis + pose.turn - turn + 180.0).rem_euclid(360.0) - 180.0;
        turn += far * pose::share_of(one, other);
    }
    let [x, _, z] = Pose::turned([pose.at[0], 0.0, pose.at[1]], turn);
    let mut at = [one.at[0] + s * offset - x, one.at[1], one.at[2] + c * offset - z];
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
