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
mod line;
pub mod attention;
pub mod profile;
pub mod episodes;
pub mod memory;
pub mod turns;
pub mod features;
pub mod approach;
mod board;
mod answer;
mod answers;
pub mod basis;
pub mod trace;
pub mod suggest;
pub mod norms;
pub mod canon_claims;
mod plausible;
mod slight;
mod appraise;
mod wrongdoing;
mod salvage;
pub mod sale_order;
mod claims;
pub mod chain;
pub mod orders;
pub mod commitment;
pub mod concepts;
#[cfg(test)]
mod concepts_graph_tests;
/// The town as the graph of the world's concepts asks it (`worldgraph::Town`), behind the switch `worldgraph`.
pub mod graph_view;
pub mod item_words;
pub mod intention;
pub mod interest;
pub mod context;
pub mod conversation;
pub mod council;
pub mod demo;
pub mod handle;
pub mod sight;
pub mod leader;
pub mod listening;
pub mod lore_seed;
pub mod ledger;
pub mod living;
pub mod purse;
pub mod treasury;
pub mod picture;
pub mod project;
pub mod reply;
pub mod said_record;
pub mod speech;
pub mod organic;
pub mod repertoire;
pub mod delivery;
pub mod overhear;
pub mod deceit;
pub mod presume;
pub mod admit;
pub mod motive;
pub mod scheduler;
pub mod floor;
pub mod snapshot;
pub mod culture;
pub mod variants;
pub mod idiolect;
mod infer;
#[cfg(test)]
mod og_tests;
mod bonds;
mod deeds;
mod drive;
mod happen;
#[allow(dead_code)] // nothing calls the normaliser until 3S8c
mod hear;
pub mod player_facts;
mod heal;
mod hunt;
mod methods;
pub mod household;
pub mod acts;
mod intent;
pub mod minds;
mod names;
mod report;
pub mod usage;
pub mod recall;
pub mod register;
mod request;
mod request_seed;
mod review;
mod talk;
pub mod shift;
pub mod interaction;
pub mod commerce;
pub mod opportunity;
mod opportunity_state;
mod state;
pub use state::domain_hash;
mod record;
pub use record::ChoiceRecord;
mod timeline;
mod marks;
mod life_chat;
pub use life_chat::Confirmed;
mod life_digest;
mod life_setup;
mod life_weigh;
pub use timeline::{advance, Timeline};
mod weigh;
pub mod wait;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;
#[cfg(test)] mod pin;
#[cfg(test)] mod pin_said;
#[cfg(test)] mod pin_heard;
#[cfg(test)] mod test_tongue;
#[cfg(test)] mod episodes_tests;
#[cfg(test)] mod turns_tests;
#[cfg(test)] mod rooms_tests;
#[cfg(test)] mod source_guards_tests;

pub use board::{hours, holders_claim, hunt_place, incident_code, is_keeper, nearest_place, public_hours, store_hours, Board, DayLog, Days, Note, Posted, Section, Source, DEFAULT_SIZE, MAX_SIZE};
pub use hunt::Hunt;
pub use request::{Request, Terms};
pub use commerce::TradeRecord;
pub use claims::{attack_claim, same_wish_claim};
pub use drive::{friends, needs_line, pressure, visitor_levels, Drive, Need, Needs, Vector};
pub use intent::{question, Choice, Intent, Kind, Rules, Weighing, Will, KINDS};
pub use names::SpeechNames;
pub use report::{Act, Answer, Cause, Report, What};
pub use talk::HIGH;
pub use weigh::{could_fill_claim, nearness_claim, press_claim, threat_claim, Scene};

use kernel::{GameTime, PersonId, PlaceId};
use overmind::Society;
use sim::{Goal, GroupKind, Sim};
use know::claim::Claim;
use world::Activity;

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
    pub told: Option<Claim>,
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
#[derive(Clone)]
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
    pub(crate) days: Days,
    pub tales: recall::Tales,
    conversations: conversation::Conversations,
    /// The marks of the reports and the count of decisions among them (`marks.rs`, the one owner of both).
    marks: marks::Marks,
    /// When the people next look at their intents.
    next_tick: GameTime,
    /// The reports of the call under way.
    out: Vec<Report>,
    /// The mind that turns weighings into intents.
    will: Box<dyn Will>,
    record_choices: bool,
    records: Vec<String>,
    /// A mind for each person, when set; the rules stay behind it.
    minds: Option<minds::Minds>,
    /// The physical and economic side: things, terrain, ledger (`--living on`).
    living: Option<living::Living>,
    /// The kept needs of tiredness and cold, when the living world is on (`drive::Needs`).
    needs: Option<drive::Needs>,
    /// Shared projects such as roads, when the living world is on.
    projects: project::Projects,
    /// Which decision each plan in hand came from: person, mark of the plan, decision.
    decisions: Vec<(PersonId, u32, u64)>,
    /// True when the affect model is on: appraisal, hourly recovery and its effects.
    affect: bool,
    /// When feelings next recover, on the hour.
    feel_next: GameTime,
    /// The next hour the wounded heal (`heal`).
    heal_next: GameTime,
    /// The person the player is talking to, held and waiting (`wait.rs`).
    wait: Option<wait::Wait>,
    /// The living chat: free lines said into space and the replies to them.
    chat: speech::Chat,
    /// Learned social expectations, when `--culture on` (`culture.rs`).
    culture: Option<culture::Culture>,
    /// Which speech system runs (`--speech`); `Old` changes nothing.
    speech_mode: organic::SpeechMode,
    /// The one picture of each resident per instant (`snapshot.rs`); a cache, never saved.
    snaps: snapshot::Snapshots,
    /// What the run uses: intents, acts and operations counted (`usage.rs`, packet 7S6). In no hash.
    usage: usage::Usage,
    /// Levels of cognitive detail, when set (`attention.rs`, packet 7S1); off by default.
    attention: Option<attention::Attention>,
    /// Belief about belief (5S9) used by the asking step; off by default (`profile`).
    nested: bool,
    /// No resident speaks of their own accord (`--no-talk`, experiment E-09); off by default.
    mute: bool,
    /// Whether organic resident lore has been seeded into `Minds` (`Organic.wide_memory`); in no hash.
    wide_seeded: bool,
    /// Whether the canon has been seeded into `Minds` (`Organic.canon`); in no hash.
    canon_seeded: bool,
    /// The plan of the news line each teller has in hand, with the message it was made of; a cache, in no hash.
    news_plans: motive::Wordings,
    /// Offers made in talk, and who took them (`opportunity_state.rs`); hashed once there is one.
    opps: opportunity_state::Opportunities,
    /// The last trades of each person, kept and hashed once there is one (`commerce.rs`).
    trades: commerce::Trades,
    /// Calm meetings, quarrels and making up of each pair.
    bonds: bonds::Bonds,
    /// Amends owed, who is ill, the day of the last good turn (`deeds.rs`).
    deeds: deeds::Deeds,
}

impl Life {
    /// The life of the town the simulation holds, with each person's vector
    /// drawn from their temperament and the seed. Sets each person's own
    /// people in memory: their household, and the two they like best.
    pub fn new(sim: &Sim, soc: &mut Society) -> Life {
        Self::with_chat(sim, soc, speech::Chat::new())
    }

    /// Builds the town with an application-selected adapter for migrated dialogue wording.
    pub fn with_language(sim: &Sim, soc: &mut Society, language: Box<dyn lingua::bridge::Tongue>) -> Life {
        Self::with_chat(sim, soc, speech::Chat::with_language(language))
    }

    fn with_chat(sim: &Sim, soc: &mut Society, chat: speech::Chat) -> Life {
        let world = sim.world();
        let folk = world.people.len();
        for i in 0..folk {
            let who = PersonId(i as u32);
            soc.minds.set_kin(who, kin(who, sim, soc));
        }
        soc.minds.watch_changes(true);
        let seed = world.params.seed;
        let vectors = world.people.iter().map(|p| Vector::of(&p.temperament, seed, p.id)).collect();
        Life { seed, folk, vectors, plans: vec![Vec::new(); folk], posted: Vec::new(), requests: Vec::new(), hunts: Vec::new(), avoids: Vec::new(), reasons: Vec::new(), days: Days::default(), tales: recall::Tales::new(world, sim.now()), conversations: conversation::Conversations::default(), marks: marks::Marks::default(), next_tick: sim.now().plus(GameTime::MINUTE), out: Vec::new(), will: Box::new(Rules), record_choices: false, records: Vec::new(), minds: None, living: None, needs: None, projects: project::Projects::new(), decisions: Vec::new(), affect: false, feel_next: GameTime(0), heal_next: sim.now().plus(GameTime::HOUR), wait: None, chat, culture: None, speech_mode: organic::SpeechMode::Old, snaps: snapshot::Snapshots::default(), usage: usage::Usage::default(), attention: None, nested: false, mute: false, wide_seeded: false, canon_seeded: false, news_plans: Default::default(), opps: opportunity_state::Opportunities::default(), trades: commerce::Trades::default(), bonds: bonds::Bonds::default(), deeds: deeds::Deeds::default() }
    }

    /// Puts another mind behind the door of choosing.
    pub fn set_will(&mut self, will: Box<dyn Will>) {
        self.will = will;
    }

    /// Turns the living world on: real things, mutable terrain and a ledger,
    /// seeded from the world the simulation holds. Off by default.
    pub fn set_living(&mut self, sim: &Sim) {
        self.living = Some(living::Living::seed(sim.world(), self.seed));
        self.needs = Some(drive::Needs::new(self.folk, sim.now()));
    }

    /// Removes resources at day 0 for a paired control; call it right after `set_living`.
    pub fn set_without(&mut self, list: &[living::Without]) {
        if let Some(l) = self.living.as_mut() {
            for &w in list {
                l.without(w);
            }
        }
    }

    /// Enables optional lossless decision records; disabled by default.
    pub fn record_choices(&mut self, enabled: bool) { self.record_choices = enabled; }

    /// Enables the records of the lines said (3S9): the context's fingerprint and the answer of
    /// each reply and each self-started line; disabled by default.
    pub fn record_said(&mut self, enabled: bool) { self.chat.set_keep_said(enabled); }

    /// Moves the collected rows of lines said (`TOWN-SAID-1`) to an output adapter.
    pub fn take_said_records(&mut self) -> Vec<String> { self.chat.take_said_rows() }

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
        self.one_purse(cx.soc);
        let reports = self.morning_inner(cx);
        self.one_purse(cx.soc);
        reports
    }

    fn morning_inner(&mut self, cx: &mut Ctx) -> Vec<Report> {
        if self.chat.organic().wide_memory && !self.wide_seeded {
            lore_seed::seed_residents(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.wide_seeded = true;
        }
        if self.chat.organic().canon && !self.canon_seeded {
            lore_seed::seed_canon(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.canon_seeded = true;
        }
        let now = cx.sim.now();
        self.opportunities_day(cx);
        self.bonds_of_day(cx);
        self.mishaps(cx);
        self.days.roll(now.day());
        let mut pev = Vec::new();
        if let Some(l) = self.living.as_mut() {
            let ate_from = l.ledger.entries().len();
            l.day(cx.sim.world(), now.day() as u32, self.seed);
            if let Some(m) = self.minds.as_mut() {
                minds::credit_meals(m, &l.ledger.entries()[ate_from..], ate_from, now.day() as u32);
            }
            let world = cx.sim.world();
            self.chat.remember_work(&l.ledger.entries()[ate_from..], now, world);
            let people: Vec<PersonId> = world.people.iter().map(|p| p.id).collect();
            let entry = |id: PlaceId| world.places.get(id.index()).map(|p| p.entry);
            let walked: Vec<(PersonId, world::Pos, world::Pos)> = world.people.iter().filter(|p| p.home != p.work).filter_map(|p| Some((p.id, entry(p.home)?, entry(p.work)?))).collect();
            let mut ties = Vec::new();
            for &a in &people {
                for &b in &people {
                    let liking = cx.soc.minds.relation(a, b).liking;
                    if a != b && liking != 0 {
                        ties.push((a, b, liking));
                    }
                }
            }
            self.projects.set_ties(ties);
            pev = self.projects.day(world, l, &people, &walked, now.day() as u32, self.seed);
            if l.take_terrain_change() {
                cx.sim.set_terrain(&l.terrain);
            }
        }
        self.culture_known(cx);
        if let Some(c) = self.culture.as_mut() {
            c.feed_projects(&pev, &self.projects, now.day() as u32);
            c.day(now.day() as u32);
            self.projects.set_norms(c.view());
        }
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

    // ---- the parts every step uses ----

    /// Adds a report and gives its mark.
    pub(crate) fn note(&mut self, place: Option<PlaceId>, what: What, because: [Cause; 2]) -> u32 {
        let mark = self.marks.take(&what);
        if let Some(c) = self.culture.as_mut() {
            c.feed_report(&what, self.days.today.day as u32);
        }
        self.usage.count(&what);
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
        let at = world::built::tile_of(b.x, b.y);
        b.inside().or_else(|| Some(nearest_place(sim.world(), at, None)))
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
