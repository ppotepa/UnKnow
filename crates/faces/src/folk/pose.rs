//! One pose: what says it, and the mesh and places that the character engine gives for it.

use super::grain::{Grain, SERVED};
use super::settle::Settle;
use super::{drawing, Anchors, On, Shown, TALL};
use crate::figure::{self, Moment};
use art::people::{Action, ACTIONS};
use procedural_characters::figure::actor::{Action as Act, Actor, Body, Passing};
use procedural_characters::figure::math::{app, rx, ry};
use procedural_characters::figure::pair::{at_ease, pair_at_met, pair_up};
use procedural_characters::figure::person::Bond;
use procedural_characters::figure::pose::{Skeleton, R};
use procedural_characters::figure::scene::{Scene, Stuff};
use procedural_characters::figure::sit::Seat;
use procedural_characters::figure::style::Style;
use procedural_characters::figure::{build_figure, tempo_of, travel, Seen};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// The share of the steps of every sheet that is made (the mock-up's scene).
const FINE: f64 = 0.8;
/// The same for one who is far.
const FAR_FINE: f64 = 0.5;
/// The same when only the drawings are wanted: they are the same at any fineness under 1, and the mesh costs little.
const DRAWN_FINE: f64 = 0.1;

/// Friends who stand nearer to each other than this, in centimetres, may touch: both are at one moment, so that hands
/// meet.
const TOUCH: u16 = 110;
/// The shares of turning to each other that are told apart: the head goes no farther than some centimetres at once.
const TURNS: u8 = 6;

/// Where in its time an action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    /// Step `n` of one cycle of the legs, which has `of` of them.
    Stride { n: u16, of: u16 },
    /// Beat `n` of what is done in place: `of` beats to a cycle, and `rounds` cycles before the first comes again.
    Loop { n: u16, of: u16, rounds: u8 },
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
pub(super) struct Pair {
    who: Arc<figure::Known>,
    mark: u64,
    doing: Doing,
    bond: Bond,
    back: Bond,
    first: bool,
    /// Centimetres between them; nothing for two who walk together.
    gap: u16,
    /// They are at one moment, that of the first.
    pub one_time: bool,
    /// How far they have turned to each other: the middle of one of `TURNS` parts, in halves of a part, or all of them.
    pub share: u8,
    /// `With::met` of this person and of the other; neither for two who walk.
    met: [bool; 2],
}

/// All that says a pose.
pub(super) struct Spec {
    who: Arc<figure::Known>,
    mark: u64,
    /// The figure takes no freedom of its own (`Known::still`). The `mark` says so in the key.
    still: bool,
    now: Doing,
    from: Option<(Doing, u8)>,
    pub pair: Option<Pair>,
    on: Option<On>,
    /// Metres along the way by which the ground of this pose is ahead of the ground passed.
    pub offset: f64,
    /// Far from who looks: a coarser mesh.
    pub coarse: bool,
}

/// The other of two by what says them: who, what they do, what each holds toward the other, which is first, the gap
/// between them, how far they have turned to each other and who of the two is met.
type PairKey = (u64, Doing, [i16; 7], [i16; 7], bool, u16, u8, [bool; 2]);

/// A pose by what says it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Key {
    mark: u64,
    now: Doing,
    from: Option<(Doing, u8)>,
    pair: Option<PairKey>,
    on: Option<[i32; 4]>,
    coarse: bool,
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
    /// Where in the mesh the person stands, in metres: a pair has them beside its middle.
    pub at: [f64; 2],
    /// The pose is one of two who are together.
    pub paired: bool,
}

/// Whether `one` of two is the first: the one further west, so that both open toward the south.
pub(super) fn leads(one: &Shown, other: &Shown) -> bool {
    (one.at[0], one.id) < (other.at[0], other.id)
}

/// How far two who name each other have turned to each other: the one who is less far says it.
pub(super) fn share_of(one: &Shown, other: &Shown) -> f64 {
    let share = |of: &Shown| of.with.map_or(0.0, |w| w.share);
    share(one).min(share(other)).clamp(0.0, 1.0)
}

/// The same as a pose has it (`Pair::share`).
fn turned(share: f64) -> u8 {
    if share < 1.0 { (share * f64::from(TURNS)) as u8 * 2 + 1 } else { 2 * TURNS }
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
fn doing(who: &figure::Known, shown: &Shown, moment: Moment, grain: Grain) -> (Doing, f64) {
    let action = moment.action;
    let mut doing = Doing { action: action as u8, hauls: loaded(action, shown.hauls), step: Step::Once(moment.picture) };
    let usual = &who.build.usual;
    if actor(who, usual, doing).action.moves() {
        let one = actor(who, &who.build.striding, doing);
        let cycle = (travel(&one, 1.0) - travel(&one, 0.0)) * TALL;
        let of = u16::from(grain.stride.max(1));
        let step = cycle / f64::from(of);
        let n = (shown.passed / step).round();
        doing.step = Step::Stride { n: (n as i64).rem_euclid(i64::from(of)) as u16, of };
        return (doing, n * step - shown.passed);
    }
    if !runs_once(action) {
        // a cycle is a whole number of beats: every beat is another pose, and none stays for two
        let beats = period(&actor(who, usual, doing)) * f64::from(grain.fps.max(1));
        let of = (beats.round() as i64).clamp(2, 512);
        let rounds = rounds_of(action, grain);
        // people are out of step with each other
        let own = ((f64::from(shown.id) * 0.618_034).fract() * of as f64) as i64;
        let n = (grain.beat(shown.clock) + own).rem_euclid(of * i64::from(rounds));
        doing.step = Step::Loop { n: n as u16, of: of as u16, rounds };
    }
    (doing, 0.0)
}

/// The cycles of what is done in place before the first comes again: work goes round one.
fn rounds_of(action: Action, grain: Grain) -> u8 {
    let rounds = match action {
        Action::Hammer | Action::Dig | Action::Tend | Action::Saw | Action::Sew => 1,
        Action::Serve => SERVED,
        _ => grain.rounds,
    };
    rounds.clamp(1, 64)
}

fn rounded(b: Bond) -> [i16; 7] {
    [b.familiarity, b.liking, b.trust, b.respect, b.fear, b.hostility, b.resentment].map(|x| x.round() as i16)
}

impl Spec {
    /// What says the pose of `one`, who is with `other` if they name each other. Two who walk together keep the time of
    /// the first, and so do two who may touch; others who stand keep their own. `grain` says how finely time is told.
    pub fn new(one: &Shown, other: Option<&Shown>, grain: Grain) -> Spec {
        let own = |of: &Shown| doing(&of.who.of, of, of.stance.now, grain).0;
        let company = |of: &Shown| {
            let action = actor(&of.who.of, &of.who.of.build.usual, own(of)).action;
            (!action.busy() && !action.lies() && of.on.is_none()).then_some(action.moves())
        };
        let other = other.filter(|o| share_of(one, o) > 0.0 && company(one).is_some() && company(one) == company(o));
        let strides = other.is_some() && company(one) == Some(true);
        let gap = other.map_or(0, |o| ((one.at[0] - o.at[0]).hypot(one.at[2] - o.at[2]) * 100.0).round() as u16);
        let bonds = other.and_then(|o| Some((one.with?.bond, o.with?.bond)));
        let one_time = strides || gap < TOUCH && bonds.is_some_and(|(mine, theirs)| at_ease(mine, theirs) > 0.0);
        let lead = other.filter(|o| one_time && !leads(one, o)).unwrap_or(one);
        let timed = |of: &Shown, moment: Moment| {
            let shown = Shown { id: lead.id, passed: lead.passed, clock: lead.clock, who: of.who, stance: of.stance, at: of.at, turn: of.turn, hauls: of.hauls, with: of.with, on: of.on };
            doing(&of.who.of, &shown, moment, grain)
        };
        let (mut now, offset) = timed(one, one.stance.now);
        // what one sits or lies on holds them: no passing from what they did before
        let on = one.on.filter(|_| !matches!(now.step, Step::Stride { .. }));
        let from = one.stance.from.filter(|_| on.is_none_or(|on| matches!(on, On::Work | On::Counter { .. }))).map(|(was, share)| (timed(one, was).0, share.min(15)));
        let pair = other.and_then(|o| {
            let (bond, back) = bonds?;
            let mut doing = timed(o, o.stance.now).0;
            // the other is at the same step as this one: a step of their own would make a pose of every two steps
            if matches!((now.step, doing.step), (Step::Loop { .. }, Step::Loop { .. })) {
                if lead.id == one.id { doing.step = now.step } else { now.step = doing.step }
            }
            let (gap, share) = if strides { (0, 2 * TURNS) } else { (gap, turned(share_of(one, o))) };
            // two who walk go one way whoever looks
            let met = [one, o].map(|of| !strides && of.with.is_some_and(|w| w.met));
            Some(Pair { who: Arc::clone(&o.who.of), mark: o.who.mark, doing, bond, back, first: leads(one, o), gap, one_time, share, met })
        });
        Spec { who: Arc::clone(&one.who.of), mark: one.who.mark, still: one.who.still, now, from, pair, on, offset, coarse: false }
    }

    pub fn key(&self) -> Key {
        let pair = self.pair.as_ref().map(|p| (p.mark, p.doing, rounded(p.bond), rounded(p.back), p.first, p.gap, p.share, p.met));
        let mm = |x: f64| (x * 1000.0).round() as i32;
        let on = self.on.map(|on| match on {
            On::Seat { top, table, eats } => [1 + i32::from(eats), mm(top), table.map_or(0, mm), 0],
            On::Bed { top, pillow } => [3, mm(top), mm(pillow), 0],
            On::Work => [4, 0, 0, 0],
            On::Counter { top } => [5, mm(top), 0, 0],
        });
        Key { mark: self.mark, now: self.now, from: self.from, pair, on, coarse: self.coarse }
    }

    pub fn mark(&self) -> u64 {
        self.mark
    }

    /// The same person `by` steps further: steps of the legs of one who walks, beats of one who does something in place.
    /// Only for one who passes from nothing, and who is alone or stands turned to another at one step with them.
    pub fn ahead(&self, by: u16) -> Option<Spec> {
        if self.from.is_some() {
            return None;
        }
        let step = match self.now.step {
            Step::Stride { n, of } => Step::Stride { n: (n + by) % of, of },
            Step::Loop { n, of, rounds } => Step::Loop { n: (n + by) % (of * u16::from(rounds)), of, rounds },
            Step::Once(_) => return None,
        };
        let pair = match &self.pair {
            None => None,
            Some(p) if !self.strides() && p.share == 2 * TURNS && p.doing.step == self.now.step => {
                Some(Pair { who: Arc::clone(&p.who), mark: p.mark, doing: Doing { step, ..p.doing }, bond: p.bond, back: p.back, first: p.first, gap: p.gap, one_time: p.one_time, share: p.share, met: p.met })
            }
            Some(_) => return None,
        };
        let now = Doing { step, ..self.now };
        Some(Spec { who: Arc::clone(&self.who), mark: self.mark, still: self.still, now, from: None, pair, on: self.on, offset: self.offset, coarse: self.coarse })
    }

    /// The poses before this one comes again: the steps of a cycle of the legs, or the beats of all the rounds of what is
    /// done in place.
    #[cfg(test)]
    pub fn steps(&self) -> Option<u16> {
        match self.now.step {
            Step::Stride { of, .. } => Some(of),
            Step::Loop { of, rounds, .. } => Some(of * u16::from(rounds)),
            Step::Once(_) => None,
        }
    }

    /// How well this pose does for one who should be in `other`: on the same furniture first, then simply standing.
    pub fn suits(&self, other: &Spec) -> (bool, bool) {
        (self.on == other.on, self.now.action == Action::Idle as u8 && self.from.is_none() && self.pair.is_none())
    }

    /// Whether the legs carry them along.
    pub fn strides(&self) -> bool {
        matches!(self.now.step, Step::Stride { .. })
    }

    /// Runs `f` on the actor of this pose and the seconds that go with it.
    fn with_actor<R>(&self, f: impl FnOnce(&Actor, f64) -> R) -> R {
        let (mut me, mut clock) = moment(&self.who, self.now, self.still);
        let mut was = self.from.map(|(was, share)| (moment(&self.who, was, self.still).0, f64::from(share) / 16.0));
        if let Some(pair) = &self.pair {
            let (you, theirs) = moment(&pair.who, pair.doing, false);
            let [a, b] = if pair.first { [&me, &you] } else { [&you, &me] };
            let [bond, back] = if pair.first { [pair.bond, pair.back] } else { [pair.back, pair.bond] };
            let [mine, theirs_met] = pair.met;
            let met = if pair.first { [mine, theirs_met] } else { [theirs_met, mine] };
            let two = if self.strides() { Some(pair_up(a, b, bond, back, clock)) } else { pair_at_met(a, b, bond, back, f64::from(pair.gap) / 100.0 / TALL, met) };
            if let Some([a, b]) = two {
                if !self.strides() && pair.one_time && !pair.first {
                    clock = theirs;
                }
                let paired = if pair.first { a } else { b };
                was = match was {
                    // from one thing to another in the same company
                    Some((mut was, share)) => {
                        (was.at, was.turn) = (paired.at, paired.turn);
                        if !was.action.moves() && !was.action.busy() {
                            was.partner.clone_from(&paired.partner);
                        }
                        Some((was, share))
                    }
                    // from standing alone, in the same place, to standing with the other
                    None if pair.share < 2 * TURNS => Some((Actor { partner: None, ..paired.clone() }, f64::from(pair.share) / f64::from(2 * TURNS))),
                    None => None,
                };
                me = paired;
            }
        }
        me.from = was.map(|(was, share)| Passing { was: Box::new(was), share });
        if let Some(on) = self.on {
            // the furniture is the room's
            me.place = false;
            if let On::Seat { top, table, eats } = on {
                me.seat = Some(Seat { top: top / TALL, table: table.map(|t| t / TALL), eats });
            }
            if let On::Counter { top } = on {
                me.counter = Some(top / TALL);
            }
        }
        f(&me, clock)
    }

    /// The scene of the library for this pose, its marks, and the actor it was made of.
    pub fn scene(&self) -> (Scene, Parts) {
        self.sheets(if self.coarse { FAR_FINE } else { FINE })
    }

    /// The materials of the scene with what is drawn on them, in the order of `scene`, on a mesh that costs little.
    pub fn drawn(&self) -> Scene {
        self.sheets(DRAWN_FINE).0
    }

    /// The scene at a share of the steps of every sheet.
    fn sheets(&self, fine: f64) -> (Scene, Parts) {
        super::SCENES.fetch_add(1, Ordering::Relaxed);
        self.with_actor(|who, clock| {
            let mut scene = Scene::new(fine);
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
            // the mesh is turned as the figure is, and so is its place in it
            let at = who.at.map_or([0.0; 2], |[x, z]| { let [x, _, z] = app(&ry(-who.turn), [x, 0.0, z]); [x * TALL, z * TALL] });
            let parts = Parts { at, paired: who.partner.is_some(), head: marks.head, chest: put(skeleton.j.chest), hand: put(skeleton.j.hand[R]), tread, turn: who.turn.to_degrees() };
            (scene, parts)
        })
    }
}

/// The person at a step, and the seconds that go with it.
fn moment(who: &figure::Known, doing: Doing, still: bool) -> (Actor<'_>, f64) {
    let time = match doing.step {
        Step::Once(picture) => {
            let (mut one, clock) = who.at(&who.build.usual, Moment { action: ACTIONS[usize::from(doing.action)], picture });
            if doing.hauls {
                (one.action, one.talk) = (Act::Haul, false);
            }
            return (one, clock);
        }
        Step::Stride { n, of } | Step::Loop { n, of, .. } => f64::from(n) / f64::from(of),
    };
    // the style of the stride is the usual one without its freedoms, which one who stands still has none of either
    let style = if still || matches!(doing.step, Step::Stride { .. }) { &who.build.striding } else { &who.build.usual };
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
    at: [f64; 2],
    paired: bool,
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

#[cfg(test)]
thread_local! {
    /// Poses made on this thread.
    pub(super) static MADE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Builds a pose on the thread that will paint it, which keeps its drawings.
pub(super) fn build(spec: Spec) -> Pose {
    let (pose, scene) = make(Arc::new(spec));
    drawing::keep(pose.serial, scene);
    pose
}

/// Builds a pose: the library's figure, its sheets as a mesh of the world; and the scene it was made of, whose
/// drawings stay with the thread.
pub(super) fn make(spec: Arc<Spec>) -> (Pose, Scene) {
    static SERIAL: AtomicU64 = AtomicU64::new(1);
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    super::POSES.fetch_add(1, Ordering::Relaxed);
    #[cfg(test)]
    MADE.with(|made| made.set(made.get() + 1));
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
    let Parts { mut head, mut chest, mut hand, tread, turn, at, paired } = parts;
    if let Some(On::Bed { top: bed, pillow }) = spec.on {
        let places = mesh.v.as_chunks::<8>().0.iter().map(|q| [f64::from(q[0]), f64::from(q[1]), f64::from(q[2])]);
        let settle = Settle::new(places, head[2], (pillow - bed).max(0.0) / TALL);
        top = 0.0;
        for q in mesh.v.as_chunks_mut::<8>().0 {
            let p = settle.put([f64::from(q[0]), f64::from(q[1]), f64::from(q[2])]);
            q[1] = p[1] as f32;
            top = top.max(q[1]);
        }
        [head, chest, hand] = [head, chest, hand].map(|p| settle.put(p));
    }
    (Pose { serial, spec, mesh, head, chest, hand, top: f64::from(top), tread, turn, at, paired }, scene)
}

impl Pose {
    /// Where the middle of the head is over the floor plan, beside the middle of the feet.
    pub fn head_on_floor(&self) -> [f64; 2] {
        [self.head[0], self.head[2]]
    }

    /// A place of the mesh in the world, when it stands at `at` turned by `turn` degrees.
    pub fn put(p: [f64; 3], at: [f64; 3], turn: f64) -> [f64; 3] {
        let p = Pose::turned(p.map(|x| x * TALL), turn);
        std::array::from_fn(|i| p[i] + at[i])
    }

    /// A place turned by `turn` degrees about the upright line through the middle.
    pub fn turned(p: [f64; 3], turn: f64) -> [f64; 3] {
        let (s, c) = turn.to_radians().sin_cos();
        [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s]
    }

    pub fn anchors(&self, id: u32, at: [f64; 3], turn: f64) -> Anchors {
        let [head, chest, hand] = [self.head, self.chest, self.hand].map(|p| Pose::put(p, at, turn));
        Anchors { id, head, chest, hand, top: self.top * TALL + at[1] }
    }
}
