//! The context of one speech decision (lingua.md 7.4, packet 3S6): the numbered records a person
//! decides from, built by the engine at the decision and fingerprinted so that the order of the
//! records changes nothing. The types are those of `lingua::mcl::context`; this module fills them
//! from what `reply.rs` and `motive.rs` read today.
//!
//! The context is built and its fingerprint kept; the decision does not read it yet (3S7).
//!
//! **Order.** Records are laid out in the fixed order of kinds below. Inside a kind the best come
//! first, by an importance that is a pure function of the record, ties broken by the record's
//! canonical bytes, so the layout does not depend on the order the world was walked in.
//!
//! **The cap of 64.** Each kind has a cap of its own (`CAPS`); the sum of them is above 64 so that
//! a crowded scene must choose. When the kinds together hold more than 64, the worst record of
//! one kind is dropped at a time, the first kind with a record left in `DROP_ORDER` giving it up:
//! far people (`near`) first, then relations, memories, feelings, candidates, things, needs, open
//! offers and what was heard. The person, the facing, the place and the moment are never dropped.
//!
//! Integers only; no maps; no clock.

use kernel::{GameTime, PersonId};
use lingua::acts::Act as EAct;
use lingua::concepts::Concept as EConcept;
use lingua::marks::Det;
use lingua::speech_plan::{Analysis, Reading};
use lingua::say::{Np, Say};
use lingua::mcl::context::MAX_RECORDS;
use lingua::mcl::{legend, Concept, Context, Ent, Held, Message, Node, OpenKind, Record, Source};
use overmind::affect::Channel;
use overmind::Society;
use sim::Sim;
use world::things::Kind;
use world::{Evidence, PlaceKind};

use crate::commitment::{Fate, Spoken, SpokenKind};
use crate::handle::Stand;
use crate::living::Living;
use crate::motive::{Candidate, Motive};
use crate::project::{Projects, State};
use crate::speech::{Ground, Quote};

/// How near, in tiles, someone must stand to be a `near` record (as `motive::NEAR`).
const NEAR_TILES: i32 = 5;

/// Number of record kinds.
pub const KINDS: usize = 13;

/// The kinds by their place in the fixed order.
pub const NAMES: [&str; KINDS] =
    ["self", "facing", "near", "thing", "place", "heard", "memory", "relation", "open", "need", "feeling", "now", "candidate"];

const SELF: usize = 0;
const FACING: usize = 1;
const NEAR: usize = 2;
const THING: usize = 3;
const PLACE: usize = 4;
const HEARD: usize = 5;
const MEMORY: usize = 6;
const RELATION: usize = 7;
const OPEN: usize = 8;
const NEED: usize = 9;
const FEELING: usize = 10;
const NOW: usize = 11;
const CANDIDATE: usize = 12;

/// Most records of each kind before the global cap. Their sum is 65, above `MAX_RECORDS`.
pub const CAPS: [usize; KINDS] = [1, 1, 14, 6, 1, 3, 3, 12, 8, 6, 6, 1, 3];

/// The kinds that give up a record first, in order, when more than 64 remain.
pub const DROP_ORDER: [usize; 9] = [NEAR, RELATION, MEMORY, FEELING, CANDIDATE, THING, NEED, OPEN, HEARD];

/// The kind of a record, by its place in the fixed order.
pub fn kind_of(r: &Record) -> usize {
    match r {
        Record::SelfRec { .. } => SELF,
        Record::Facing { .. } => FACING,
        Record::Near { .. } => NEAR,
        Record::Thing { .. } => THING,
        Record::Place { .. } => PLACE,
        Record::Heard { .. } => HEARD,
        Record::Memory { .. } => MEMORY,
        Record::Relation { .. } => RELATION,
        Record::Open { .. } => OPEN,
        Record::Need { .. } => NEED,
        Record::Feeling { .. } => FEELING,
        Record::Now { .. } => NOW,
        Record::Candidate { .. } => CANDIDATE,
    }
}

/// A candidate's motive as the byte of its record.
pub fn motive_code(m: Motive) -> u8 {
    match m {
        Motive::Shortage(_) => 0,
        Motive::Hunger | Motive::Body => 1,
        Motive::HeardNeed => 2,
        Motive::Question => 3,
        Motive::Greeting => 4,
    }
}

/// What one decision is built from.
pub struct Input<'a> {
    pub me: PersonId,
    pub now: GameTime,
    pub sim: &'a Sim,
    pub soc: &'a Society,
    pub living: Option<&'a Living>,
    pub projects: &'a Projects,
    pub stands: &'a [Stand],
    /// The person spoken with, when there is one.
    pub facing: Option<PersonId>,
    /// What was just heard: the readings of the sentences, best first.
    pub heard: &'a [Reading],
    /// Prices quoted and not yet taken.
    pub quotes: &'a [Quote],
    /// Promises and loans said and admitted.
    pub spoken: &'a [Spoken],
    /// What `me` asked of whom for what, still unanswered today.
    pub asked: &'a [(PersonId, Kind, GameTime)],
    /// How wary `me` is of someone, 0 to 100.
    pub suspicion: &'a dyn Fn(PersonId) -> i32,
    /// Seconds since `me` last spoke, and seconds left of the rest between lines.
    pub silence: u64,
    pub cooldown: u64,
    /// The lines the rules propose.
    pub candidates: &'a [Candidate],
}

impl<'a> Input<'a> {
    /// The input of a reply: what the listener may look at, the line heard and the offers open.
    #[allow(clippy::too_many_arguments)]
    pub fn of_ground(g: &'a Ground, me: PersonId, now: GameTime, facing: Option<PersonId>, heard: &'a [Reading], quotes: &'a [Quote], suspicion: &'a dyn Fn(PersonId) -> i32) -> Input<'a> {
        Input {
            me,
            now,
            sim: g.sim,
            soc: g.soc,
            living: g.living,
            projects: g.projects,
            stands: &g.stands,
            facing,
            heard,
            quotes,
            spoken: &[],
            asked: &[],
            suspicion,
            silence: 0,
            cooldown: 0,
            candidates: &[],
        }
    }
}

/// The readings a reply answers: the sentences of the line, or its best reading.
pub fn readings_of(a: &Analysis) -> &[Reading] {
    if a.sentences.is_empty() {
        &a.readings[..a.readings.len().min(1)]
    } else {
        &a.sentences
    }
}

pub(crate) struct Scored {
    importance: i64,
    bytes: Vec<u8>,
    rec: Record,
}

/// What a reading means, in the language of the process (no chat is in reach where a context is built).
fn reading_to_mcl(r: &Reading) -> (Message, lingua::speech_plan::Lost) {
    crate::speech::default_tongue().heard(r)
}

fn cn(name: &str) -> Concept {
    legend::concept(name).unwrap_or(Concept(0))
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Table => "Table",
        Kind::Shelf => "Shelf",
        Kind::Counter => "Counter",
        Kind::Barrel => "Barrel",
        Kind::Chest => "Chest",
        Kind::Basket => "Basket",
        Kind::Bowl => "Bowl",
        Kind::Cup => "Cup",
        Kind::Loaf => "Bread",
        Kind::Stew => "Meal",
        Kind::Grain => "Wheat",
        Kind::Flour => "Flour",
        Kind::Seed => "Seed",
        Kind::Wood => "Wood",
        Kind::Plank => "Plank",
        Kind::Axe => "Axe",
        Kind::Saw => "Saw",
        Kind::Hammer => "Hammer",
        Kind::Spade => "Spade",
        Kind::Notebook => "Notebook",
        Kind::Key => "Key",
        Kind::Lamp => "Lamp",
    }
}

pub(crate) const ALL_KINDS: [Kind; 22] = [
    Kind::Table, Kind::Shelf, Kind::Counter, Kind::Barrel, Kind::Chest, Kind::Basket, Kind::Bowl, Kind::Cup, Kind::Loaf, Kind::Stew,
    Kind::Grain, Kind::Flour, Kind::Seed, Kind::Wood, Kind::Plank, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Spade, Kind::Notebook,
    Kind::Key, Kind::Lamp,
];

fn pct(u: kernel::Unit) -> i64 {
    i64::from(u.0) * 100 / 65_535
}

fn pts(f: kernel::Fx) -> i8 {
    (i64::from(f.0) * 100 / 65_536).clamp(-100, 100) as i8
}

fn push(out: &mut [Vec<Scored>; KINDS], importance: i64, rec: Record) {
    let bytes = rec.to_bytes();
    out[kind_of(&rec)].push(Scored { importance, bytes, rec });
}

/// A message that says nothing: the line of a silent candidate.
fn silent_message() -> Message {
    Message {
        act: lingua::mcl::Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: lingua::mcl::Certainty::DontKnow,
        source: Source::None,
        nodes: vec![Node::En(Ent::Unknown)],
        names: Vec::new(),
    }
}

fn say(s: Say) -> Message {
    s.message()
}

fn thing_arg(k: Kind, id: Option<u32>) -> Option<Np> {
    Some(Np::Det(crate::reply::concept_of(k)?, Det::The, id))
}

fn person_ent(p: PersonId) -> Ent {
    Ent::Person(p.0)
}

fn minute_of_day(now: GameTime) -> u16 {
    (now.second_of_day() / GameTime::MINUTE) as u16
}

/// The records of one decision, in the fixed order of kinds, at most 64, with the drop rule above.
/// The records of one decision.
pub fn build(i: &Input) -> Context {
    build_with(i).0
}

fn build_with(i: &Input) -> (Context, u64) {
    let mut by: [Vec<Scored>; KINDS] = std::array::from_fn(|_| Vec::new());
    let world = i.sim.world();
    let me = i.me;
    let stand = i.stands.iter().find(|s| s.who == me);
    let here = stand.and_then(|s| s.place);

    // self
    let person = world.people.get(me.index());
    let t = person.map(|p| p.temperament);
    let traits = t.map_or([0; 5], |t| [t.openness, t.discipline, t.sociability, t.warmth, t.neuroticism].map(|u| pct(u) as u8));
    let trade = person.and_then(|p| {
        let mut s = p.trade.clone();
        if let Some(c) = s.get_mut(..1) {
            c.make_ascii_uppercase();
        }
        legend::concept(&s)
    });
    let mut holds: Vec<Held> = Vec::new();
    if let Some(l) = i.living {
        for id in l.things.held_by(me) {
            if let Some(t) = l.things.get(id) {
                holds.push(Held { thing: id.0, kind: cn(kind_name(t.kind)), amount: u32::from(t.qty) });
            }
        }
    }
    holds.sort();
    holds.truncate(16);
    push(&mut by, 0, Record::SelfRec { person: me.0, trade, place: here.map_or(u32::MAX, |p| p.0), holds, traits });

    // facing
    let asleep = |p: PersonId| p.index() < i.sim.bodies().len() && crate::asleep(i.sim, p);
    if let Some(f) = i.facing.filter(|&f| f != me) {
        let fam = i.soc.minds.relation(me, f).familiarity;
        push(&mut by, 0, Record::Facing { who: person_ent(f), familiarity: fam });
    }

    // near: within hearing, awake, not the one faced
    let mut near: Vec<(i32, PersonId)> = Vec::new();
    if let Some(s) = stand {
        for o in i.stands.iter().filter(|o| o.who != me && Some(o.who) != i.facing) {
            let d = (o.tile.x - s.tile.x).abs().max((o.tile.y - s.tile.y).abs());
            if d <= NEAR_TILES && !asleep(o.who) {
                near.push((d, o.who));
            }
        }
    }
    for &(d, o) in &near {
        let busy = o.index() < i.sim.bodies().len() && (i.sim.errand(o).is_some() || i.sim.bodies()[o.index()].activity == world::Activity::Errand);
        push(&mut by, -i64::from(d), Record::Near { who: person_ent(o), busy, distance: d as u8 });
    }

    // thing: what a quote is for, and what the plans of the candidates rest on
    if let Some(l) = i.living {
        for q in i.quotes.iter().filter(|q| q.me == me) {
            if l.things.get(q.thing).is_some() {
                let holder = l.things.root(q.thing);
                let holder = match holder {
                    world::things::At::Held(p) => Some(person_ent(p)),
                    world::things::At::Room(p, _) => Some(Ent::Place(p.0)),
                    _ => None,
                };
                push(&mut by, 100, Record::Thing { thing: Ent::Thing(q.thing.0), amount: u32::from(q.qty), holder, price: Some(q.coins) });
            }
        }
    }
    for c in i.candidates {
        let Some(key) = c.evidence else { continue };
        let Some(kind) = ALL_KINDS.get(key.kind as usize).copied() else { continue };
        let amount = i.soc.minds.state(me, key, i.now).and_then(|v| v.value).unwrap_or(0).max(0) as u32;
        let (holder, imp) = if key.subject & 0x8000_0000 != 0 { (Ent::Place(key.subject & 0x7fff_ffff), 20) } else { (Ent::Person(key.subject), 30) };
        push(&mut by, imp, Record::Thing { thing: Ent::Desc { concept: cn(kind_name(kind)), count: None, qualities: Vec::new(), of: None, given: false }, amount, holder: Some(holder), price: None });
    }

    // place
    if let Some(p) = here {
        if let Some(pl) = world.places.get(p.index()) {
            let kind = Some(cn(match pl.kind {
                PlaceKind::Home => "Home",
                PlaceKind::Farm => "Farm",
                PlaceKind::Workshop => "Workshop",
                PlaceKind::Store => "Shop",
                PlaceKind::Tavern => "Inn",
                PlaceKind::Shrine => "Shrine",
                PlaceKind::Square => "Square",
                PlaceKind::Well => "Well",
            }));
            let keeper = world.people.iter().find(|q| q.work == p && q.id != me).map(|q| person_ent(q.id));
            let open = match &keeper {
                Some(Ent::Person(k)) => i.stands.iter().any(|s| s.who.0 == *k && s.place == Some(p)),
                _ => true,
            };
            push(&mut by, 0, Record::Place { place: Ent::Place(p.0), kind, keeper, open });
        }
    }

    // heard
    for (n, r) in i.heard.iter().take(CAPS[HEARD]).enumerate() {
        let (message, _) = reading_to_mcl(r);
        let from = i.facing.map_or(Ent::Unknown, person_ent);
        push(&mut by, -(n as i64), Record::Heard { from, message, clarity: r.confidence, addressed: true });
    }

    // memory: what is held most surely, newest first
    let mut held: Vec<&know::Held> = i.soc.minds.held_of(me).iter().collect();
    let order = |a: &&know::Held, b: &&know::Held| b.confidence.cmp(&a.confidence).then(b.acquired.cmp(&a.acquired)).then(a.claim.cmp(&b.claim));
    if held.len() > CAPS[MEMORY] {
        held.select_nth_unstable_by(CAPS[MEMORY], order);
        held.truncate(CAPS[MEMORY]);
    }
    for b in held {
        let source = match b.evidence {
            Evidence::Own => Source::Did,
            Evidence::Witnessed => Source::Saw,
            Evidence::Told => b.teller.map_or(Source::Told(Ent::Unknown), |t| Source::Told(person_ent(t))),
            Evidence::Hearsay | Evidence::Opinion => Source::Rumour,
        };
        let sureness = pct(b.confidence) as u8;
        let day = b.acquired.day().min(i16::MAX as u64) as i16;
        push(&mut by, i64::from(sureness) * 100_000 + i64::from(day), Record::Memory { proposition: b.claim.message().clone(), source, sureness, day });
    }

    // relation: to the one faced and to the nearest
    let mut others: Vec<(i64, PersonId)> = Vec::new();
    if let Some(f) = i.facing.filter(|&f| f != me) {
        others.push((1000, f));
    }
    for &(d, o) in &near {
        others.push((100 - i64::from(d), o));
    }
    for (imp, o) in others {
        let Some(r) = i.soc.relation_view(me, o) else { continue };
        let susp = (i.suspicion)(o).clamp(0, 100) as i8;
        push(
            &mut by,
            imp * 1000 + pct(r.familiarity),
            Record::Relation {
                to: person_ent(o),
                liking: pts(r.liking),
                trust: pts(r.trust),
                familiarity: pct(r.familiarity) as i8,
                respect: pts(r.respect),
                resentment: pct(r.resentment) as i8,
                obligation: pts(r.obligation),
                reliability: pts(r.reliability),
                suspicion: susp,
            },
        );
    }

    // open: offers quoted, requests made, promises and loans said, pledges to a project
    if let Some(l) = i.living {
        for q in i.quotes.iter().filter(|q| q.me == me) {
            let Some(t) = l.things.get(q.thing) else { continue };
            let Some(arg) = thing_arg(t.kind, Some(q.thing.0)) else { continue };
            let c = Say::new(EAct::Offer, EConcept::Cost).thing(arg).qty(u32::from(q.qty)).coins(q.coins);
            push(&mut by, 50, Record::Open { kind: OpenKind::Offer, proposition: say(c), from: person_ent(me), to: person_ent(q.asker), since: i.now.day().min(i16::MAX as u64) as i16 });
        }
    }
    for &(to, kind, at) in i.asked {
        let Some(arg) = thing_arg(kind, None) else { continue };
        let c = Say::new(EAct::Request, EConcept::Need).agent(Np::Speaker).thing(arg);
        push(&mut by, 40, Record::Open { kind: OpenKind::Request, proposition: say(c), from: person_ent(me), to: person_ent(to), since: at.day().min(i16::MAX as u64) as i16 });
    }
    for s in i.spoken.iter().filter(|s| s.fate == Fate::Open && (s.promiser == me || s.promisee == me)) {
        let (kind, arg) = match s.kind {
            SpokenKind::Promise(k) => (OpenKind::Promise, k.and_then(|k| thing_arg(k, None))),
            SpokenKind::Loan(id) => (OpenKind::Loan, i.living.and_then(|l| l.things.get(id)).and_then(|t| thing_arg(t.kind, Some(id.0)))),
        };
        let mut c = Say::new(EAct::Promise, if kind == OpenKind::Loan { EConcept::Borrow } else { EConcept::Give }).agent(Np::Speaker);
        if let Some(a) = arg {
            c = c.thing(a);
        }
        push(
            &mut by,
            60,
            Record::Open { kind, proposition: say(c), from: person_ent(s.promiser), to: person_ent(s.promisee), since: s.made_at.day().min(i16::MAX as u64) as i16 },
        );
    }
    for p in i.projects.list() {
        if matches!(p.state, State::Done | State::Abandoned(_)) {
            continue;
        }
        if let Some(pl) = p.pledges.iter().find(|pl| pl.who == me) {
            let c = Say::new(EAct::Promise, EConcept::Build).agent(Np::Speaker);
            push(&mut by, 30, Record::Open { kind: OpenKind::Pledge, proposition: say(c), from: person_ent(me), to: person_ent(p.proposer), since: pl.until_day.min(i16::MAX as u32) as i16 });
        }
    }

    // need: the five drives, the food drive carrying the person's own hunger
    let mut press = crate::drive::pressure(me, i.sim, i.soc);
    if let Some(l) = i.living {
        press[1] = crate::drive::felt_food(press[1], l.hunger(me));
    }
    for (n, p) in ["Safety", "Hunger", "Belonging", "Regard", "Curiosity"].iter().zip(press) {
        if p > 0 {
            push(&mut by, i64::from(p), Record::Need { need: cn(n), pressure: p });
        }
    }

    // feeling: the channels that stir, with the person's tension
    if let Some(a) = i.soc.affect_of(me, i.sim.tension(me)) {
        use Channel::*;
        let all = [Joy, Relief, Hope, Gratitude, Pride, Fear, Anxiety, Suspicion, Surprise, Sadness, Frustration, Anger, Shame, Guilt, Interest, Boredom];
        const WORDS: [&str; 16] = [
            "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness", "Frustration", "Anger", "Shame", "Guilt",
            "Interest", "Boredom",
        ];
        for (c, w) in all.into_iter().zip(WORDS) {
            let s = a.percent(c);
            if s >= 15 {
                push(&mut by, i64::from(s), Record::Feeling { feeling: cn(w), strength: s });
            }
        }
    }

    // now
    let silence = (i.silence / GameTime::MINUTE).min(u64::from(u16::MAX)) as u16;
    let cooldown = (i.cooldown / GameTime::MINUTE).min(u64::from(u16::MAX)) as u16;
    push(&mut by, 0, Record::Now { minute: minute_of_day(i.now), day: i.now.day() as u32, season: i.now.season() as u8, silence, cooldown });

    // candidate: the lines the rules propose, the most pressing first
    let mut cands: Vec<(i64, &Candidate)> = i.candidates.iter().map(|c| (i64::from(c.urgency) * i64::from(c.relevance) - i64::from(c.expected_cost) * 100, c)).collect();
    cands.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    cands.truncate(CAPS[CANDIDATE]);
    for (imp, c) in cands {
        let message = match &c.plan {
            Some(p) => reading_to_mcl(&Reading { utt: p.utt.clone(), confidence: 100, certainty: p.certainty }).0,
            None => silent_message(),
        };
        let motive = motive_code(c.motive);
        push(&mut by, imp, Record::Candidate { motive, urgency: c.urgency, relevance: c.relevance, cost: c.expected_cost, message });
    }

    fit_with(by)
}

/// Sorts each kind best first, applies the caps of the kinds and then the cap of 64 by the drop
/// rule, and lays the records out in the fixed order of kinds.
#[cfg(test)]
pub(crate) fn fit(by: [Vec<Scored>; KINDS]) -> Context {
    fit_with(by).0
}

/// `fit`, and the fingerprint of what it kept, from the bytes already made (equal to `Context::fingerprint`).
fn fit_with(mut by: [Vec<Scored>; KINDS]) -> (Context, u64) {
    for (k, v) in by.iter_mut().enumerate() {
        v.sort_by(|a, b| b.importance.cmp(&a.importance).then_with(|| a.bytes.cmp(&b.bytes)));
        v.truncate(CAPS[k]);
    }
    let mut total: usize = by.iter().map(Vec::len).sum();
    while total > MAX_RECORDS {
        match DROP_ORDER.iter().find(|&&k| !by[k].is_empty()) {
            Some(&k) => {
                by[k].pop();
                total -= 1;
            }
            None => break,
        }
    }
    let mut ctx = Context::default();
    let mut all: Vec<Vec<u8>> = Vec::with_capacity(total);
    for v in by {
        for s in v {
            all.push(s.bytes);
            ctx.push(s.rec);
        }
    }
    all.sort();
    let mut h = kernel::Hash64::new();
    h.u8(all.len() as u8);
    for b in &all {
        h.u32(b.len() as u32).bytes(b);
    }
    let print = h.finish();
    #[cfg(test)]
    {
        assert_eq!(print, ctx.fingerprint());
        seen(&ctx);
    }
    (ctx, print)
}

#[cfg(test)]
thread_local! {
    pub(crate) static REVERSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static COUNTS: std::cell::RefCell<[u32; KINDS]> = const { std::cell::RefCell::new([0; KINDS]) };
    pub(crate) static PRINTS: std::cell::RefCell<Vec<Context>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn seen(ctx: &Context) {
    COUNTS.with(|c| {
        let mut c = c.borrow_mut();
        for r in &ctx.records {
            c[kind_of(r)] += 1;
        }
    });
    PRINTS.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() < 400 && (p.len() < 40 || ctx.records.len() > 40) {
            p.push(ctx.clone());
        }
    });
}

/// The fingerprint a decision keeps: that of the context built from `i`. In a test the records
/// may be turned about first.
pub fn decide(i: &Input) -> u64 {
    #[cfg(test)]
    if REVERSE.with(std::cell::Cell::get) {
        let mut c = build(i);
        c.records.reverse();
        return c.fingerprint();
    }
    build_with(i).1
}

/// Whom to ask about `key` (5S9): the one I believe knows it; else the one I
/// believe believes someone knows it, and who that someone is (a referral).
/// How far I follow such a chain is what attention allows (`know::nested::depth_limit`);
/// past it the chain does not enter the decision. `None` when nothing is held.
/// Not yet wired into the town's decisions, so no state hash moves.
pub fn ask_whom(minds: &know::Minds, me: PersonId, candidates: &[PersonId], key: know::state::StateKey, limit: usize) -> Option<(PersonId, Option<PersonId>)> {
    if let Some(&c) = candidates.iter().find(|&&c| minds.believes_knows(me, c, key).is_some()) {
        return Some((c, None));
    }
    for &c in candidates {
        if let Some(&r) = minds.believed_referrals(me, c, key, limit).first() {
            return Some((c, Some(r)));
        }
    }
    None
}

#[cfg(test)]
mod tests;
