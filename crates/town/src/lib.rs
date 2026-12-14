//! The social life of the town, with no window and no player needed: talk
//! between townspeople and the passing on of news, the board's entries, and
//! the loop of each person (decision 36 in FOUNDATION 19.1):
//!
//! ```text
//! perceive    a happening of the simulation, a telling, the board, a sighting
//! remember    know::Minds keeps the frame (exact, blurred, merged)
//! weigh       weigh::press: how the frame bears on each of five drives
//! intend      Will::choose: a closed set of intents, each one line
//! act         act.rs: errands, tellings, places avoided, notices posted
//! ```
//!
//! Both binaries drive a `Life` with the same calls: `happening` for each
//! happening the simulation drained, `tick` every frame or minute, and
//! `morning` once a day. Each returns `Report`s, which the game's journal
//! writes into the chronicle with their causes. This is a core crate: no
//! floats, no clock, no files, no hash maps; chance only through seeded draws.
#![forbid(unsafe_code)]

mod act;
pub mod approach;
mod board;
pub mod commitment;
pub mod conversation;
pub mod demo;
mod drive;
mod happen;
mod hunt;
pub mod household;
mod intent;
mod names;
mod report;
pub mod recall;
pub mod register;
mod request;
mod review;
mod talk;
pub mod shift;
mod state;
pub use state::domain_hash;
mod record;
pub use record::ChoiceRecord;
mod timeline;
pub use timeline::{advance, Timeline};
mod weigh;

#[cfg(test)]
mod tests;

pub use board::{hours, holders, hunt_place, incident_code, is_keeper, nearest_place, store_hours, Board, DayLog, Days, Note, Posted, Section, Source, DEFAULT_SIZE, MAX_SIZE};
pub use hunt::Hunt;
pub use request::{same_wish, Request, Terms};
pub use drive::{friends, pressure, Drive, Vector};
pub use happen::attack_frame;
pub use intent::{question, Choice, Intent, Kind, Rules, Weighing, Will, KINDS};
pub use names::SpeechNames;
pub use report::{Act, Answer, Cause, Report, What};
pub use talk::HIGH;
pub use weigh::{could_fill, nearness, press, threat, Scene};

use kernel::{draw, stream, GameTime, Hash64, PersonId, PlaceId};
use overmind::Society;
use sim::{Goal, GroupKind, Sim};
use world::{Activity, Frame, Thing};

/// Below this, a frame presses on no drive enough to be weighed at all.
const MIN_PRESS: u8 = 25;
/// The most intents a person keeps in hand at once.
const MOST_PLANS: usize = 4;
/// How long an intent is pursued before it is given up.
const PLAN_DAYS: u64 = 1;
/// Separates the draws of weighing from every other use of the talk stream.
const WEIGH: u64 = 0x5745_4947;

/// What the town works on: the simulation, the people's minds and goods, and the board.
pub struct Ctx<'a> {
    pub sim: &'a mut Sim,
    pub soc: &'a mut Society,
    pub board: &'a mut Board,
}

/// What one happening came to: the reports, and the frame told when two
/// people talked, for the game to voice.
#[derive(Clone, Debug, Default)]
pub struct Step {
    pub reports: Vec<Report>,
    pub told: Option<Frame>,
    /// The actual teller of `told`, if either participant had eligible news.
    pub speaker: Option<PersonId>,
}

/// An intent being carried out.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Plan {
    pub intent: Intent,
    /// The mark of the report of the intent, which what follows names as cause.
    pub mark: u32,
    /// When it is given up if not done.
    pub until: GameTime,
    /// Those already told, for a warning.
    pub told: Vec<PersonId>,
    /// The person or place now sought, once set out for.
    pub sought: Option<Goal>,
}

/// The social life of one town.
pub struct Life {
    seed: u64,
    /// The townsfolk: everyone with a body in the simulation.
    folk: usize,
    /// Each person's own vector.
    vectors: Vec<Vector>,
    /// Each person's intents in hand, the first being carried out.
    plans: Vec<Vec<Plan>>,
    /// Warnings on the board.
    posted: Vec<Posted>,
    /// Every request posted, oldest first.
    requests: Vec<request::Request>,
    /// Requests townspeople agreed to do, being carried out.
    hunts: Vec<hunt::Hunt>,
    /// Each intent to avoid a place carried out: who, where, until which day, and its mark.
    avoids: Vec<(PersonId, PlaceId, u32, u32)>,
    reasons: Vec<review::Reason>,
    /// What happened today and yesterday, for the board.
    pub days: Days,
    pub tales: recall::Tales,
    conversations: conversation::Conversations,
    /// The mark of the next report.
    marks: u32,
    /// A remembered story does not reroll unrelated work decisions.
    decision_marks: u32,
    /// When the people next look at their intents.
    next_tick: GameTime,
    /// The reports of the call under way.
    out: Vec<Report>,
    /// The mind that turns weighings into intents.
    will: Box<dyn Will>,
    record_choices: bool,
    records: Vec<String>,
}

impl Life {
    /// The life of the town the simulation holds, with each person's vector
    /// drawn from their temperament and the seed. Sets each person's own
    /// people in memory: their household, and the two they like best.
    pub fn new(sim: &Sim, soc: &mut Society) -> Life {
        let world = sim.world();
        let folk = world.people.len();
        for i in 0..folk {
            let who = PersonId(i as u32);
            soc.minds.set_kin(who, kin(who, sim, soc));
        }
        soc.minds.watch_changes(true);
        let seed = world.params.seed;
        let vectors = world.people.iter().map(|p| Vector::of(&p.temperament, seed, p.id)).collect();
        Life { seed, folk, vectors, plans: vec![Vec::new(); folk], posted: Vec::new(), requests: Vec::new(), hunts: Vec::new(), avoids: Vec::new(), reasons: Vec::new(), days: Days::default(), tales: recall::Tales::new(world, sim.now()), conversations: conversation::Conversations::default(), marks: 0, decision_marks: 0, next_tick: sim.now().plus(GameTime::MINUTE), out: Vec::new(), will: Box::new(Rules), record_choices: false, records: Vec::new() }
    }

    /// Puts another mind behind the door of choosing.
    pub fn set_will(&mut self, will: Box<dyn Will>) {
        self.will = will;
    }

    /// Enables optional lossless decision records; disabled by default.
    pub fn record_choices(&mut self, enabled: bool) { self.record_choices = enabled; }

    /// Moves collected records to an output adapter. Recording does not
    /// affect world state or the domain digest.
    pub fn take_records(&mut self) -> Vec<String> { std::mem::take(&mut self.records) }

    /// A person's own vector.
    pub fn vector(&self, who: PersonId) -> Option<Vector> {
        self.vectors.get(who.index()).copied()
    }

    /// A person's intents in hand, the first being carried out.
    pub fn plans(&self, who: PersonId) -> &[Plan] {
        self.plans.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// The warnings posted, oldest first.
    pub fn posted(&self) -> &[Posted] {
        &self.posted
    }

    /// The hunts townspeople are carrying out for requests they took up.
    pub fn hunting(&self) -> &[hunt::Hunt] {
        &self.hunts
    }

    /// The morning: the day's log turns over, memories wear, the farm hands
    /// see what the boar did, the board is written and some of the town reads it.
    pub fn morning(&mut self, cx: &mut Ctx) -> Vec<Report> {
        let now = cx.sim.now();
        self.days.roll(now.day());
        self.wear(cx);
        self.review(cx);
        self.sightings(cx);
        self.settle_inner(cx);
        self.find_out(cx);
        self.write_board(cx);
        cx.board.day = now.day();
        self.readers(cx);
        self.review(cx);
        self.take()
    }

    /// Sets how many entries of each section the board shows.
    pub fn resize_board(&mut self, size: usize, cx: &mut Ctx) -> Vec<Report> {
        cx.board.size = size.clamp(1, MAX_SIZE);
        self.take()
    }

    /// A hash of the town's own state: vectors, intents, posted entries.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u32(1).u64(self.seed).u64(self.folk as u64).u64(self.vectors.len() as u64);
        if self.conversations.enabled {
            self.conversations.hash_into(&mut h);
        }
        let policy = self.will.version().unwrap_or("unversioned");
        h.u64(policy.len() as u64).bytes(policy.as_bytes());
        for v in &self.vectors {
            v.hash_into(&mut h);
        }
        h.u64(self.plans.len() as u64);
        for list in &self.plans {
            h.u32(list.len() as u32);
            for p in list {
                h.u8(p.intent.kind() as u8).u32(p.mark).u64(p.until.0).u32(p.told.len() as u32);
                intent_hash(&p.intent, &mut h);
                for recipient in &p.told { h.u32(recipient.0); }
                match p.sought {
                    None => { h.u8(0); }
                    Some(Goal::Person(who)) => { h.u8(1).u32(who.0); }
                    Some(Goal::Place(place)) => { h.u8(2).u32(place.0); }
                }
            }
        }
        h.u64(self.posted.len() as u64);
        for p in &self.posted {
            p.claim.hash_into(&mut h);
            h.u32(p.author.0).u32(p.until).u32(p.mark);
        }
        h.u64(self.requests.len() as u64);
        for r in &self.requests {
            r.want.hash_into(&mut h);
            h.u32(r.id).u32(r.author.0).u32(r.mark).u32(r.done.unwrap_or(u32::MAX)).u8(r.lapsed as u8).u8(r.false_claim as u8);
            h.u32(r.day).u8(r.done.is_some() as u8).u8(r.gone.is_some() as u8).u32(r.gone.unwrap_or(0));
            match r.by {
                None => { h.u8(0); }
                Some((who, claim)) => { h.u8(1).u32(who.0); claim.hash_into(&mut h); }
            }
            h.u64(r.backers.len() as u64);
            for b in &r.backers {
                h.u32(b.0 .0).u16(b.1);
            }
            h.u64(r.terms.len() as u64);
            for t in &r.terms {
                h.u32(t.taker.0).u32(t.with.0).u16(t.reward).u32(t.mark).u8(t.answer as u8);
                h.u32(t.day);
            }
        }
        h.u64(self.hunts.len() as u64);
        for k in &self.hunts {
            h.u32(k.who.0).u32(k.request).u64(k.next.0).u64(k.until.0);
            h.u32(k.with.0).u32(k.mark).u8(k.out as u8);
        }
        self.tales.hash_into(&mut h);
        self.hash_reasons(&mut h);
        h.u64(self.avoids.len() as u64);
        for &(who, place, until, mark) in &self.avoids { h.u32(who.0).u32(place.0).u32(until).u32(mark); }
        for day in [&self.days.today, &self.days.yesterday] {
            h.u64(day.day).u64(day.incidents.len() as u64);
            for &(kind, place) in &day.incidents { h.u8(kind).u32(place.0); }
            h.u64(day.quarrels.len() as u64);
            for &(a, b) in &day.quarrels { h.u32(a.0).u32(b.0); }
        }
        h.u64(self.days.prices.len() as u64);
        for &(item, price) in &self.days.prices { h.u8(item as u8).u32(price); }
        h.u32(self.marks).u32(self.decision_marks).u64(self.next_tick.0);
        h.finish()
    }

    // ---- the parts every step uses ----

    /// Adds a report and gives its mark.
    pub(crate) fn note(&mut self, place: Option<PlaceId>, what: What, because: [Cause; 2]) -> u32 {
        let mark = self.marks;
        self.marks += 1;
        if !matches!(what, What::Tale { .. } | What::Group(_) | What::GroupTold { .. } | What::Act(Act::Review { .. })) { self.decision_marks += 1; }
        self.out.push(Report { mark, place, what, because });
        mark
    }

    /// The reports of the call under way.
    pub fn take(&mut self) -> Vec<Report> {
        std::mem::take(&mut self.out)
    }

    /// Where a person is, for the place of a report: the building they are
    /// in, or the place whose door is nearest.
    pub(crate) fn place_of(&self, who: PersonId, sim: &Sim) -> Option<PlaceId> {
        let b = sim.bodies().get(who.index())?;
        let at = world::Pos::new(b.x.div_euclid(256), b.y.div_euclid(256));
        b.inside.or_else(|| Some(nearest_place(sim.world(), at, None)))
    }

    /// The frames now on the board, for not posting the same twice.
    /// Each open request counts once for every backer, in their name, so a
    /// backer does not back it twice and another who wishes the same does.
    fn on_board(&self, board: &Board) -> Vec<Frame> {
        let wishes = self.requests.iter().filter(|r| r.open()).flat_map(|r| r.backers.iter().map(move |b| r.want.mode(world::Mode::Wants(world::Ref::Person(b.0)))));
        board.notes.iter().filter_map(|n| n.claim).chain(self.posted.iter().map(|p| p.claim)).chain(wishes).collect()
    }

    /// A person weighs a frame they newly hold: how it bears on each drive,
    /// which intents fit, and which they take up. Each intent is reported,
    /// caused by the event that gave them the frame, and set going.
    pub(crate) fn weigh(&mut self, who: PersonId, f: Frame, cx: &mut Ctx) {
        if who.index() >= self.folk {
            return;
        }
        let press = press(who, &f, cx.sim, cx.soc);
        if press.iter().copied().max().unwrap_or(0) < MIN_PRESS {
            return;
        }
        let now = cx.sim.now();
        let posted = self.on_board(cx.board);
        let scene = Scene { sim: cx.sim, soc: cx.soc, office: cx.soc.office().filter(|p| p.index() < self.folk), posted: &posted };
        let options = scene.options(who, &f, now.day() as u32);
        let w = Weighing {
            who,
            frame: f,
            press,
            pressure: pressure(who, cx.sim, cx.soc),
            vector: self.vectors[who.index()],
            options,
            own: cx.soc.minds.concerns(who, &f),
            roll: draw(self.seed, stream::TALK, who.0 as u64, WEIGH, now.0 ^ (self.decision_marks as u64) << 32),
        };
        let place = self.place_of(who, cx.sim);
        let choices = self.will.choose(&w);
        if self.record_choices {
            self.records.push(ChoiceRecord { policy: self.will.version().unwrap_or("unversioned").to_string(), weighing: w.clone(), choices: choices.clone() }.encode());
        }
        for c in choices {
            if self.plans[who.index()].iter().any(|p| p.intent == c.intent) {
                continue;
            }
            let mark = self.note(place, What::Intent { who, intent: c.intent, score: c.score, drive: c.drive }, [Cause::Source(who, f), Cause::None]);
            self.start(who, c.intent, mark, f, cx);
        }
    }

    /// Sets an intent going: a place is avoided at once; doing nothing is
    /// done; the rest wait in hand to be carried out.
    fn start(&mut self, who: PersonId, intent: Intent, mark: u32, reason: Frame, cx: &mut Ctx) {
        match intent {
            Intent::Nothing => {}
            Intent::Avoid { place, until } => {
                self.stay_away(who, place, until, mark, reason, cx);
            }
            Intent::Offer { to, thing: Thing::Help | Thing::Work } if self.plans[who.index()].len() < MOST_PLANS => {
                let until = cx.sim.now().plus(PLAN_DAYS * GameTime::DAY);
                self.plans[who.index()].push(Plan { intent, mark, until, told: Vec::new(), sought: None });
                let d = self.help_draft(who, to, mark, cx.sim.world());
                self.put_up(d, cx);
            }
            _ => {
                let list = &mut self.plans[who.index()];
                if list.len() < MOST_PLANS {
                    let until = cx.sim.now().plus(PLAN_DAYS * GameTime::DAY);
                    list.push(Plan { intent, mark, until, told: Vec::new(), sought: None });
                }
            }
        }
    }
}

/// Feeds the fields of an intent into a hash.
fn intent_hash(i: &Intent, h: &mut Hash64) {
    match *i {
        Intent::Tell { to, claim } | Intent::Ask { of: to, claim } => {
            h.u32(to.0);
            claim.hash_into(h);
        }
        Intent::Warn { claim } | Intent::Post { claim } => claim.hash_into(h),
        Intent::Avoid { place, until } => {
            h.u32(place.0).u32(until);
        }
        Intent::Request { want, reward } => {
            want.hash_into(h);
            h.u16(reward);
        }
        Intent::Offer { to, thing } => {
            h.u32(to.0);
            Frame::new(world::Verb::Give).thing(thing).hash_into(h);
        }
        Intent::Nothing => {}
    }
}

/// A person's own people: those who share their home, and the two others
/// they like best (liking at least 20), by id.
pub fn kin(who: PersonId, sim: &Sim, soc: &Society) -> Vec<PersonId> {
    let mut out: Vec<PersonId> = sim
        .groups()
        .iter()
        .filter(|g| g.kind == GroupKind::Household && g.members.contains(&who))
        .flat_map(|g| g.members.iter().copied())
        .filter(|&p| p != who)
        .collect();
    let mut liked: Vec<(i8, PersonId)> = (0..sim.bodies().len() as u32)
        .map(PersonId)
        .filter(|&p| p != who && !out.contains(&p))
        .map(|p| (soc.minds.relation(who, p).liking, p))
        .filter(|&(l, _)| l >= 20)
        .collect();
    liked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    out.extend(liked.into_iter().take(2).map(|(_, p)| p));
    out.sort();
    out
}

/// True when a person is asleep.
pub(crate) fn asleep(sim: &Sim, who: PersonId) -> bool {
    sim.bodies()[who.index()].activity == Activity::Sleep
}
