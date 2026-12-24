//! One pose: what says it, and the mesh and places that the character engine gives for it.

use super::{drawing, Anchors, Shown, TALL};
use crate::figure::{self, Moment, STYLE};
use art::people::{Action, ACTIONS};
use procedural_characters::figure::actor::{Action as Act, Actor, Body, Passing};
use procedural_characters::figure::math::rx;
use procedural_characters::figure::pair::pair_up;
use procedural_characters::figure::person::Bond;
use procedural_characters::figure::pose::{Skeleton, R};
use procedural_characters::figure::scene::{Scene, Stuff};
use procedural_characters::figure::style::Style;
use procedural_characters::figure::{build_figure, tempo_of, travel, Seen};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Steps to a cycle of the legs or of what is done (the mock-up's `frames`).
const FRAMES: i64 = 8;
/// Cycles of what is done in place before the first comes again.
const ROUNDS: i64 = 4;
/// The share of the steps of every sheet that is made (the mock-up's scene).
const FINE: f64 = 0.8;

thread_local! {
    /// The style of those who walk: no two steps differ, so that one cycle makes all of a walk.
    static STRIDING: Style = {
        let mut style = STYLE.with(Clone::clone);
        style.vary = 0.0;
        style
    };
}

/// Where in its time an action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    /// Of one cycle of the legs.
    Stride(u8),
    /// Of the cycles of what is done in place.
    Loop(u8),
    /// The picture of what runs once.
    Once(u16),
}

/// An action at a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Doing {
    /// The place of the action in `ACTIONS`.
    action: u8,
    hauls: bool,
    step: Step,
}

/// Another with whom the person is.
struct Pair {
    who: Arc<figure::Known>,
    mark: u64,
    doing: Doing,
    bond: Bond,
    back: Bond,
    first: bool,
}

/// All that says a pose.
pub(super) struct Spec {
    who: Arc<figure::Known>,
    mark: u64,
    now: Doing,
    from: Option<(Doing, u8)>,
    pair: Option<Pair>,
    /// Metres along the way by which the ground of this pose is ahead of the ground passed.
    pub offset: f64,
}

/// The other of two by what says them: who, what they do, what each holds toward the other, and which is first.
type PairKey = (u64, Doing, [i16; 7], [i16; 7], bool);

/// A pose by what says it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Key {
    mark: u64,
    now: Doing,
    from: Option<(Doing, u8)>,
    pair: Option<PairKey>,
}

impl Key {
    pub fn mark(&self) -> u64 {
        self.mark
    }
}

/// A built pose. Places are in the measures of the mesh: heights of a grown person, round the feet.
pub(super) struct Pose {
    pub serial: u64,
    pub spec: Arc<Spec>,
    pub mesh: solid::Mesh,
    head: [f64; 3],
    chest: [f64; 3],
    hand: [f64; 3],
    top: f64,
    /// Where each foot treads, and whether it is on the ground.
    #[cfg_attr(not(test), allow(dead_code))]
    pub tread: [([f64; 3], bool); 2],
    /// Degrees the person is turned beside the way they are shown.
    pub turn: f64,
}

/// Whether `one` of two is the first: the one further west, so that both open toward the south.
pub(super) fn leads(one: &Shown, other: &Shown) -> bool {
    (one.at[0], one.id) < (other.at[0], other.id)
}

/// The action of the figure: a load before the chest replaces standing, walking and talking.
fn actor<'a>(who: &'a figure::Known, style: &'a Style, doing: Doing) -> Actor<'a> {
    let action = ACTIONS[usize::from(doing.action)];
    let mut one = who.actor(style, action);
    if doing.hauls {
        (one.action, one.talk) = (Act::Haul, false);
    }
    one
}

fn loaded(action: Action, hauls: bool) -> bool {
    hauls && matches!(action, Action::Idle | Action::Walk | Action::Talk | Action::Listen)
}

fn runs_once(action: Action) -> bool {
    matches!(action, Action::Attack | Action::Chop | Action::Hit | Action::Defend | Action::Death)
}

/// Seconds of one cycle.
fn period(who: &Actor) -> f64 {
    who.action.time() / tempo_of(who)
}

/// An action of a person at a moment, and how far the ground of its step is ahead of the ground passed.
fn doing(who: &figure::Known, shown: &Shown, moment: Moment) -> (Doing, f64) {
    let action = moment.action;
    let mut doing = Doing { action: action as u8, hauls: loaded(action, shown.hauls), step: Step::Once(moment.picture) };
    STYLE.with(|usual| {
        STRIDING.with(|striding| {
            if actor(who, usual, doing).action.moves() {
                let one = actor(who, striding, doing);
                let cycle = (travel(&one, 1.0) - travel(&one, 0.0)) * TALL;
                let eighth = cycle / FRAMES as f64;
                let n = (shown.passed / eighth).round();
                doing.step = Step::Stride((n as i64).rem_euclid(FRAMES) as u8);
                return (doing, n * eighth - shown.passed);
            }
            if !runs_once(action) {
                // people are out of step with each other
                let own = (f64::from(shown.id) * 0.618_034).fract();
                let time = shown.clock / period(&actor(who, usual, doing)) + own;
                let n = (time * FRAMES as f64 + 1e-6).floor() as i64;
                doing.step = Step::Loop(n.rem_euclid(FRAMES * ROUNDS) as u8);
            }
            (doing, 0.0)
        })
    })
}

fn rounded(b: Bond) -> [i16; 7] {
    [b.familiarity, b.liking, b.trust, b.respect, b.fear, b.hostility, b.resentment].map(|x| x.round() as i16)
}

impl Spec {
    /// What says the pose of `one`, who is with `other` if they name each other. Two together keep the time of the first.
    pub fn new(one: &Shown, other: Option<&Shown>) -> Spec {
        let lead = other.filter(|o| !leads(one, o)).unwrap_or(one);
        let timed = |of: &Shown, moment: Moment| {
            let shown = Shown { id: lead.id, passed: lead.passed, clock: lead.clock, who: of.who, stance: of.stance, at: of.at, turn: of.turn, hauls: of.hauls, with: of.with };
            doing(&of.who.of, &shown, moment)
        };
        let (now, offset) = timed(one, one.stance.now);
        let from = one.stance.from.map(|(was, share)| (timed(one, was).0, share));
        let pair = other.and_then(|o| {
            let (mine, theirs) = (one.with?, o.with?);
            let doing = timed(o, o.stance.now).0;
            Some(Pair { who: Arc::clone(&o.who.of), mark: o.who.mark, doing, bond: mine.bond, back: theirs.bond, first: leads(one, o) })
        });
        Spec { who: Arc::clone(&one.who.of), mark: one.who.mark, now, from, pair, offset }
    }

    pub fn key(&self) -> Key {
        let pair = self.pair.as_ref().map(|p| (p.mark, p.doing, rounded(p.bond), rounded(p.back), p.first));
        Key { mark: self.mark, now: self.now, from: self.from, pair }
    }

    pub fn mark(&self) -> u64 {
        self.mark
    }

    /// Whether the legs carry them along.
    pub fn strides(&self) -> bool {
        matches!(self.now.step, Step::Stride(_))
    }

    /// Runs `f` on the actor of this pose and the seconds that go with it.
    fn with_actor<R>(&self, f: impl FnOnce(&Actor, f64) -> R) -> R {
        STYLE.with(|usual| {
            STRIDING.with(|striding| {
                let (mut me, clock) = moment(&self.who, usual, striding, self.now);
                if let Some((was, share)) = self.from {
                    me.from = Some(Passing { was: Box::new(moment(&self.who, usual, striding, was).0), share: f64::from(share) / 16.0 });
                }
                if let Some(pair) = &self.pair {
                    let you = moment(&pair.who, usual, striding, pair.doing).0;
                    let [a, b] = if pair.first { pair_up(&me, &you, pair.bond, pair.back, clock) } else { pair_up(&you, &me, pair.back, pair.bond, clock) };
                    me = if pair.first { a } else { b };
                }
                f(&me, clock)
            })
        })
    }

    /// The scene of the library for this pose, its marks, and the actor it was made of.
    pub fn scene(&self) -> (Scene, Parts) {
        self.with_actor(|who, clock| {
            let mut scene = Scene::new(FINE);
            let marks = build_figure(&mut scene, who, clock, &Seen::default());
            // the skeleton as the scene was built of it: laid down if the body lies
            let shown = who.from.as_ref().filter(|f| f.share < 0.5).map_or(who, |f| &f.was);
            let pose = who.pose(clock);
            let view = if pose.down() > 0.0 { pose.lay() } else { rx(0.0) };
            let skeleton = Skeleton::new(&Body::new(shown.person, shown.style), &pose, &view);
            let size = shown.person.size();
            // the marks are placed as the vertices are: what the head was moved by holds for every joint
            let put = |p: [f64; 3]| std::array::from_fn(|i| marks.head[i] + (p[i] - skeleton.j.head[i]) * size);
            let tread = std::array::from_fn(|n| (put(skeleton.tread[n]), skeleton.tread[n][1] < 1e-5));
            let parts = Parts { head: marks.head, chest: put(skeleton.j.chest), hand: put(skeleton.j.hand[R]), tread, turn: who.turn.to_degrees() };
            (scene, parts)
        })
    }
}

/// The person at a step, and the seconds that go with it.
fn moment<'a>(who: &'a figure::Known, usual: &'a Style, striding: &'a Style, doing: Doing) -> (Actor<'a>, f64) {
    let time = match doing.step {
        Step::Once(picture) => {
            let (mut one, clock) = who.at(usual, Moment { action: ACTIONS[usize::from(doing.action)], picture });
            if doing.hauls {
                (one.action, one.talk) = (Act::Haul, false);
            }
            return (one, clock);
        }
        Step::Stride(n) | Step::Loop(n) => f64::from(n) / FRAMES as f64,
    };
    let style = if matches!(doing.step, Step::Stride(_)) { striding } else { usual };
    let mut one = actor(who, style, doing);
    (one.cycle, one.phase) = (time.floor(), time - time.floor());
    let clock = time * period(&one);
    (one, clock)
}

/// Places of a figure beside its mesh.
pub(super) struct Parts {
    head: [f64; 3],
    chest: [f64; 3],
    hand: [f64; 3],
    tread: [([f64; 3], bool); 2],
    turn: f64,
}

fn stuff(of: Stuff) -> solid::Stuff {
    match of {
        Stuff::Cloth => solid::Stuff::Cloth,
        Stuff::Skin => solid::Stuff::Skin,
        Stuff::Hair => solid::Stuff::Hair,
        Stuff::Leather => solid::Stuff::Leather,
        Stuff::Metal => solid::Stuff::Metal,
    }
}

/// Builds a pose: the library's figure, its sheets as a mesh of the world.
pub(super) fn build(spec: Spec) -> Pose {
    static SERIAL: AtomicU64 = AtomicU64::new(1);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    let spec = Arc::new(spec);
    let (scene, parts) = spec.scene();
    let mut mesh = solid::Mesh::default();
    mesh.v.reserve(scene.vertices.len() * 8);
    let mut top = 0.0_f32;
    for v in &scene.vertices {
        mesh.v.extend(v.at);
        mesh.v.extend(v.slope);
        mesh.v.extend(v.on);
        top = top.max(v.at[1]);
    }
    for t in &scene.triangles {
        mesh.i.extend(t.of);
        mesh.tm.push(t.mat);
        mesh.tp.push(t.part);
    }
    for (m, material) in scene.materials.iter().enumerate() {
        let tex = material.drawing.is_some().then(|| drawing::tex(serial, Arc::clone(&spec), m));
        mesh.mats.push(solid::Material {
            c: material.color,
            kind: stuff(material.stuff),
            tex,
            weight: f64::from(material.weight),
            glow: 0.0,
            always: false,
            through: false,
            base: 0,
        });
    }
    mesh.parts = scene.parts.clone();
    mesh.tag_of = scene.parts.clone();
    drawing::keep(serial, scene);
    let Parts { head, chest, hand, tread, turn } = parts;
    Pose { serial, spec, mesh, head, chest, hand, top: f64::from(top), tread, turn }
}

impl Pose {
    /// A place of the mesh in the world, when it stands at `at` turned by `turn` degrees.
    pub fn put(p: [f64; 3], at: [f64; 3], turn: f64) -> [f64; 3] {
        let (s, c) = turn.to_radians().sin_cos();
        let p = p.map(|x| x * TALL);
        [p[0] * c + p[2] * s + at[0], p[1] + at[1], p[2] * c - p[0] * s + at[2]]
    }

    pub fn anchors(&self, id: u32, at: [f64; 3], turn: f64) -> Anchors {
        let [head, chest, hand] = [self.head, self.chest, self.hand].map(|p| Pose::put(p, at, turn));
        Anchors { id, head, chest, hand, top: self.top * TALL + at[1] }
    }
}
