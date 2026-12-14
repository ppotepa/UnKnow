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
mod board;
mod drive;
mod happen;
mod intent;
mod names;
mod report;
mod talk;
mod weigh;

#[cfg(test)]
mod tests;

pub use board::{hours, holders, hunt_place, incident_code, is_keeper, nearest_place, store_hours, Board, DayLog, Days, Note, Posted, DEFAULT_SIZE, MAX_SIZE};
pub use drive::{friends, pressure, Drive, Vector};
pub use happen::attack_frame;
pub use intent::{question, Choice, Intent, Kind, Rules, Weighing, Will, KINDS};
pub use names::SpeechNames;
pub use report::{Act, Cause, Report, What};
pub use talk::HIGH;
pub use weigh::{could_fill, nearness, press, threat, Scene};

use kernel::{draw, stream, GameTime, Hash64, PersonId, PlaceId};
use overmind::Society;
use sim::{Goal, GroupKind, Sim};
use world::{Activity, Frame};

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
    /// Warnings and requests on the board.
    posted: Vec<Posted>,
    /// What happened today and yesterday, for the board.
    pub days: Days,
    /// The mark of the next report.
    marks: u32,
    /// When the people next look at their intents.
    next_tick: GameTime,
    /// The reports of the call under way.
    out: Vec<Report>,
    /// The mind that turns weighings into intents.
    will: Box<dyn Will>,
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
        let seed = world.params.seed;
        let vectors = world.people.iter().map(|p| Vector::of(&p.temperament, seed, p.id)).collect();
        Life { seed, folk, vectors, plans: vec![Vec::new(); folk], posted: Vec::new(), days: Days::default(), marks: 0, next_tick: sim.now(), out: Vec::new(), will: Box::new(Rules) }
    }

    /// Puts another mind behind the door of choosing.
    pub fn set_will(&mut self, will: Box<dyn Will>) {
        self.will = will;
    }

    /// A person's own vector.
    pub fn vector(&self, who: PersonId) -> Option<Vector> {
        self.vectors.get(who.index()).copied()
    }

    /// A person's intents in hand, the first being carried out.
    pub fn plans(&self, who: PersonId) -> &[Plan] {
        self.plans.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// The warnings and requests posted, oldest first.
    pub fn posted(&self) -> &[Posted] {
        &self.posted
    }

    /// The morning: the day's log turns over, memories wear, the farm hands
    /// see what the boar did, the board is written and some of the town reads it.
    pub fn morning(&mut self, cx: &mut Ctx) -> Vec<Report> {
        let now = cx.sim.now();
        self.days.roll(now.day());
        self.wear(cx);
        self.sightings(cx);
        self.write_board(cx);
        cx.board.day = now.day();
        self.readers(cx);
        self.take()
    }

    /// Sets how many entries the board holds and writes it again.
    pub fn resize_board(&mut self, size: usize, cx: &mut Ctx) -> Vec<Report> {
        cx.board.size = size.clamp(1, MAX_SIZE);
        let prices = std::mem::take(&mut self.days.prices);
        self.write_board(cx);
        if !prices.is_empty() {
            self.days.prices = prices;
        }
        self.take()
    }

    /// A hash of the town's own state: vectors, intents, posted entries.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        for v in &self.vectors {
            v.hash_into(&mut h);
        }
        for list in &self.plans {
            h.u32(list.len() as u32);
            for p in list {
                h.u8(p.intent.kind() as u8).u32(p.mark).u64(p.until.0).u32(p.told.len() as u32);
                intent_hash(&p.intent, &mut h);
            }
        }
        for p in &self.posted {
            p.claim.hash_into(&mut h);
            h.u32(p.author.0).u16(p.reward).u32(p.until).u32(p.mark);
        }
        h.u32(self.marks).u64(self.next_tick.0);
        h.finish()
    }

    // ---- the parts every step uses ----

    /// Adds a report and gives its mark.
    pub(crate) fn note(&mut self, place: Option<PlaceId>, what: What, because: [Cause; 2]) -> u32 {
        let mark = self.marks;
        self.marks += 1;
        self.out.push(Report { mark, place, what, because });
        mark
    }

    /// The reports of the call under way.
    pub(crate) fn take(&mut self) -> Vec<Report> {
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
    fn on_board(&self, board: &Board) -> Vec<Frame> {
        board.notes.iter().filter_map(|n| n.claim).chain(self.posted.iter().map(|p| p.claim)).collect()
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
            roll: draw(self.seed, stream::TALK, who.0 as u64, WEIGH, now.0 ^ (self.marks as u64) << 32),
        };
        let place = self.place_of(who, cx.sim);
        for c in self.will.choose(&w) {
            if self.plans[who.index()].iter().any(|p| p.intent == c.intent) {
                continue;
            }
            let mark = self.note(place, What::Intent { who, intent: c.intent, score: c.score, drive: c.drive }, [Cause::Source(who, f), Cause::None]);
            self.start(who, c.intent, mark, cx);
        }
    }

    /// Sets an intent going: a place is avoided at once; doing nothing is
    /// done; the rest wait in hand to be carried out.
    fn start(&mut self, who: PersonId, intent: Intent, mark: u32, cx: &mut Ctx) {
        match intent {
            Intent::Nothing => {}
            Intent::Avoid { place, until } => {
                cx.sim.avoid(who, place, until as u64);
                let at = self.place_of(who, cx.sim);
                self.note(at, What::Act(Act::Avoid { who, place, until }), [Cause::Mark(mark), Cause::None]);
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
        Intent::Offer { to, .. } => {
            h.u32(to.0);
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
