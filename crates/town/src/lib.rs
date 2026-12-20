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
pub mod norms;
pub mod canon_claims;
mod plausible;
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
mod drive;
mod happen;
#[allow(dead_code)] // nothing calls the normaliser until 3S8c
mod hear;
pub mod player_facts;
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
mod review;
mod talk;
pub mod shift;
mod state;
pub use state::{domain_hash, headless_2_domain_hash};
mod record;
pub use record::ChoiceRecord;
mod timeline;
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
#[cfg(test)] mod episodes_tests;
#[cfg(test)] mod turns_tests;
#[cfg(test)] mod source_guards_tests;

pub use board::{hours, holders_claim, hunt_place, incident_code, is_keeper, nearest_place, public_hours, store_hours, Board, DayLog, Days, Note, Posted, Section, Source, DEFAULT_SIZE, MAX_SIZE};
pub use hunt::Hunt;
pub use request::{Request, Terms};
pub use claims::{attack_claim, same_wish_claim};
pub use drive::{friends, needs_line, pressure, visitor_levels, Drive, Need, Needs, Vector};
pub use intent::{question, Choice, Intent, Kind, Rules, Weighing, Will, KINDS};
pub use names::SpeechNames;
pub use report::{Act, Answer, Cause, Report, What};
pub use talk::HIGH;
pub use weigh::{could_fill_claim, nearness_claim, press_claim, threat_claim, Scene};

use kernel::{draw, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use overmind::Society;
use sim::{Goal, GroupKind, Sim};
use know::claim::Claim;
use world::{Activity, Stuff};

/// Percent intensity of the insult in the mildest quarrel (two calm people): a third of the strongest.
const QUARREL_MILD: u8 = 20;
/// Percent intensity of the insult in the strongest quarrel (two people at the top of irritability),
/// about that of an insult in the other social events (60 to 80).
const QUARREL_STRONG: u8 = 60;
/// Hostility (percent) toward the other from which a quarrel adds less.
const QUARREL_DAMPED_FROM: u8 = 50;
/// Percent of the insult a quarrel keeps when the one who feels it already holds `QUARREL_DAMPED_FROM`.
const QUARREL_DAMPED: u8 = 25;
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
}

impl Life {
    /// The life of the town the simulation holds, with each person's vector
    /// drawn from their temperament and the seed. Sets each person's own
    /// people in memory: their household, and the two they like best.
    pub fn new(sim: &Sim, soc: &mut Society) -> Life {
        Self::with_chat(sim, soc, speech::Chat::new())
    }

    /// Builds the town with an application-selected adapter for migrated dialogue wording.
    pub fn with_language(sim: &Sim, soc: &mut Society, language: Box<dyn lingua::plan::LanguagePort>) -> Life {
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
        Life { seed, folk, vectors, plans: vec![Vec::new(); folk], posted: Vec::new(), requests: Vec::new(), hunts: Vec::new(), avoids: Vec::new(), reasons: Vec::new(), days: Days::default(), tales: recall::Tales::new(world, sim.now()), conversations: conversation::Conversations::default(), marks: 0, decision_marks: 0, next_tick: sim.now().plus(GameTime::MINUTE), out: Vec::new(), will: Box::new(Rules), record_choices: false, records: Vec::new(), minds: None, living: None, needs: None, projects: project::Projects::new(), decisions: Vec::new(), affect: false, feel_next: GameTime(0), wait: None, chat, culture: None, speech_mode: organic::SpeechMode::Old, snaps: snapshot::Snapshots::default(), usage: usage::Usage::default(), attention: None, nested: false, mute: false, wide_seeded: false, canon_seeded: false }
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

    /// Turns the learned expectations on: each person's start from temperament and a
    /// draw, the localities from the home doors. Off by default; call it once, at the start of a run.
    pub fn set_culture(&mut self, sim: &Sim) {
        let world = sim.world();
        let c = culture::Culture::new(world, &world::terrain::Terrain::new(world.map.clone()), self.seed);
        self.projects.set_norms(c.view());
        self.culture = Some(c);
    }

    /// Renews, each morning, who knows whom, for the culture's idea of a stranger.
    fn culture_known(&mut self, cx: &Ctx) {
        let Some(c) = self.culture.as_mut() else { return };
        let n = self.folk as u32;
        let mut pairs = Vec::new();
        for a in 0..n {
            for b in 0..n {
                if a != b && cx.soc.minds.relation(PersonId(a), PersonId(b)).familiarity >= culture::KNOWN {
                    pairs.push((a, b));
                }
            }
        }
        c.set_known(pairs);
    }

    /// A heated talk is a quarrel: each of the two feels an insult by the other, as strong as
    /// the two are irritable (`QUARREL_MILD` to `QUARREL_STRONG`), and less when each already
    /// holds hostility toward the other (`QUARREL_DAMPED`), so that hostility, which makes answers
    /// curt, cannot feed itself to a runaway. Bystanders feel nothing. Does nothing while the
    /// affect model is off.
    pub(crate) fn feel_quarrel(&mut self, a: PersonId, b: PersonId, cx: &mut Ctx) {
        if !self.affect || !cx.soc.affect_on() || a == b || a.index() >= self.folk || b.index() >= self.folk {
            return;
        }
        cx.soc.set_clock(cx.sim.now());
        let heat = u32::from(cx.sim.tension(a).irritability.0) + u32::from(cx.sim.tension(b).irritability.0);
        let span = u32::from(QUARREL_STRONG - QUARREL_MILD);
        let strong = u32::from(QUARREL_MILD) + span * heat / (2 * u32::from(u16::MAX));
        for (who, by) in [(a, b), (b, a)] {
            let holds = cx.soc.relation_view(who, by).is_some_and(|r| r.hostility >= Unit::from_percent(QUARREL_DAMPED_FROM));
            let percent = if holds { strong * u32::from(QUARREL_DAMPED) / 100 } else { strong };
            // The tension the insult would add is left out: the quarrel already raised irritability in
            // `sim`, and counting it twice makes quarrels breed quarrels.
            let before = cx.sim.tension(who);
            cx.soc.feel_social(who, overmind::affect::Social::Insult, Some(by), Unit::from_percent(percent as u8), before);
        }
    }

    /// Two residents spoke (a quarrel when `heated`): both live it, when the culture is on.
    pub(crate) fn culture_talk(&mut self, a: PersonId, b: PersonId, heated: bool, day: u32) {
        if let Some(c) = self.culture.as_mut() {
            c.feed_talk(a, b, heated, day);
        }
    }

    /// The expectations, when on.
    /// Chooses the speech system (`--speech old|organic`); call it right after the town starts.
    pub fn set_speech_mode(&mut self, mode: organic::SpeechMode) {
        self.speech_mode = mode;
        // Tastes and appraisal of gifts take part only in organic speech.
        self.chat.set_tastes(if mode == organic::SpeechMode::Organic { overmind::Tastes::on(self.seed) } else { overmind::Tastes::off() });
        // Every resident comes from the one settlement; travellers get their own origin on arrival.
        self.chat.set_variants(if mode == organic::SpeechMode::Organic { variants::Variants::new(self.seed, &vec![0; self.folk]) } else { variants::Variants::off() });
    }

    /// The speech system that runs.
    pub fn speech_mode(&self) -> organic::SpeechMode {
        self.speech_mode
    }

    pub fn culture(&self) -> Option<&culture::Culture> {
        self.culture.as_ref()
    }

    /// The expectations, for setting up a counterfactual.
    pub fn culture_mut(&mut self) -> Option<&mut culture::Culture> {
        self.culture.as_mut()
    }

    /// The shared projects, such as roads.
    pub fn projects(&self) -> &project::Projects {
        &self.projects
    }

    /// The minds of the residents, when on (research views and saves).
    pub fn minds(&self) -> Option<&minds::Minds> {
        self.minds.as_ref()
    }

    /// The minds to change, for the trainer's tap and the wide read (packet 7S4).
    pub fn minds_mut(&mut self) -> Option<&mut minds::Minds> {
        self.minds.as_mut()
    }

    /// The living world, when on.
    pub fn living(&self) -> Option<&living::Living> {
        self.living.as_ref()
    }

    /// The living world to change, for a driver that acts as a person (the scripted player of
    /// `app-headless`): what it does goes through the ledger's and the handle's own operations.
    pub fn living_mut(&mut self) -> Option<&mut living::Living> {
        self.living.as_mut()
    }

    /// Turns the affect model on or off for this town and its society (packet E1, see
    /// `overmind::affect`). Off, nothing is appraised, recovered or changed in what people do,
    /// and every digest is as it was. Call it once, at the start of a run.
    pub fn set_affect(&mut self, on: bool, soc: &mut Society) {
        self.affect = on;
        if on {
            soc.enable_affect();
            let now = self.next_tick.0 / GameTime::HOUR * GameTime::HOUR;
            self.feel_next = GameTime(now + GameTime::HOUR);
            if let Some(m) = self.minds.as_mut() {
                m.enable_affect(self.seed, self.folk);
            }
        }
    }

    /// True when the affect model is on.
    pub fn affect_on(&self) -> bool {
        self.affect
    }

    /// Once per game hour, every person whose feelings are not at rest recovers an hour. Tension
    /// recovers in `sim` by itself, so only `Feelings` move here.
    pub(crate) fn feel_hour(&mut self, cx: &mut Ctx) {
        if let Some(n) = self.needs.as_mut() {
            n.step(cx.sim);
        }
        self.chat_tick(cx);
        if self.speech_mode == organic::SpeechMode::Organic {
            self.motive_tick(cx);
        }
        let now = cx.sim.now();
        // Every social event felt from here until the next hour is dated by this clock.
        cx.soc.set_clock(now);
        if !self.affect || now < self.feel_next {
            return;
        }
        let hours = 1 + now.since(self.feel_next) / GameTime::HOUR;
        self.feel_next = self.feel_next.plus(hours * GameTime::HOUR);
        for i in 0..self.folk as u32 {
            if cx.soc.stirred(PersonId(i)) {
                cx.soc.recover_feelings(PersonId(i), (hours * 60) as u32);
            }
        }
    }

    /// Everyone who has a body: the townsfolk, then the visitors.
    fn chat_stands(&self, sim: &Sim) -> Vec<handle::Stand> {
        let mut v = speech::resident_stands(sim);
        for p in self.chat.overheard.placed() {
            if let Some(s) = v.get_mut(p.who.index()) {
                *s = *p;
            }
        }
        v.extend_from_slice(self.chat.visitors());
        v
    }

    /// Sets where some residents stand, over their bodies (the dialogue lab's bystanders; empty to end it).
    pub fn place_residents(&mut self, stands: Vec<handle::Stand>) {
        self.chat.overheard.place(stands);
    }

    /// What residents overheard, the last of it (packet OA).
    pub fn overheard(&self) -> &[overhear::Entry] {
        self.chat.overheard.entries()
    }

    /// Someone says a line of free English into space. It is delivered to each
    /// listener by distance, rooms and attention; replies come later, from `tick`.
    pub fn say(&mut self, u: speech::Utter, cx: &mut Ctx) -> Vec<speech::Delivery> {
        self.one_purse(cx.soc);
        let out = self.say_inner(u, cx);
        self.one_purse(cx.soc);
        out
    }

    fn say_inner(&mut self, u: speech::Utter, cx: &mut Ctx) -> Vec<speech::Delivery> {
        if self.chat.organic().wide_memory && !self.wide_seeded {
            lore_seed::seed_residents(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.wide_seeded = true;
        }
        if self.chat.organic().canon && !self.canon_seeded {
            lore_seed::seed_canon(&mut cx.soc.minds, cx.sim.world(), cx.sim.now());
            self.canon_seeded = true;
        }
        let now = cx.sim.now();
        let g = speech::Ground { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: self.chat_stands(cx.sim), quote: None, requests: &self.requests };
        self.chat.set_mode(self.speech_mode);
        let out = self.chat.say_with(u, now, &g, self.minds.as_mut());
        // What the listeners took in from a line of the player is kept by their memory (lingua.md 13.7).
        for (who, heard) in self.chat.take_heard() {
            hear::take_in_heard(&mut cx.soc.minds, who, heard, now);
        }
        for (who, teller) in self.chat.take_withdrawn() {
            cx.soc.minds.withdraw_last(who, teller, now);
        }
        for (who, held) in self.chat.overheard.take_waiting() {
            cx.soc.minds.hear_held(who, held, now);
        }
        out
    }

    /// Sets who stands among the townsfolk without being one of them (the
    /// player, a scripted visitor), each new one with coins to spend when the
    /// living world is on.
    pub fn set_visitors(&mut self, visitors: Vec<handle::Stand>, coins: u32) {
        if let Some(l) = self.living.as_mut() {
            for v in &visitors {
                if !self.chat.visitors().iter().any(|o| o.who == v.who) {
                    let a = ledger::Account::Person(v.who);
                    if !l.adopted {
                        l.ledger.open(a, coins);
                    } else if l.ledger.coins(a) < coins {
                        // One purse: a visitor already in the ledger is topped up, not given a second purse.
                        l.ledger.mint(a, coins - l.ledger.coins(a), purse::WHY_VISITOR);
                    }
                }
            }
        }
        self.chat.set_visitors(visitors);
    }

    /// The dialogue lab: keeps what the reader got for each line (`dialogs`), or stops; in no hash.
    pub fn set_lab(&mut self, on: bool) {
        self.chat.set_lab(on);
    }

    /// The reads kept since the last call; drained.
    pub fn take_lab(&mut self) -> Vec<speech::ReadTrace> {
        self.chat.take_lab()
    }

    /// The chosen operations since the last call, including suppressed ones.
    pub fn take_deed_trace(&mut self) -> Vec<speech::DeedTrace> {
        self.chat.take_deed_trace()
    }

    /// Configure answer families for the dialogue lab and collect their planning outcomes.
    pub fn set_family_modes(&mut self, modes: speech::FamilyModes) {
        self.chat.set_family_modes(modes);
    }

    /// Drain the lab's answer-family planning evidence.
    pub fn take_family_trace(&mut self) -> Vec<speech::FamilyTrace> {
        self.chat.take_family_trace()
    }

    /// The stages the pipeline made of the last reply (`trace.rs`); drained, and only with the lab and the family trace on.
    pub fn take_trace(&mut self) -> Option<trace::Trace> {
        self.chat.take_trace()
    }

    /// Shows the residents' talk the leader's tasks as they stand; call it when they change.
    pub fn show_tasks(&mut self, chain: &chain::Chain) {
        self.chat.show_chain(chain);
    }

    /// The chat, for reading what it counts.
    pub fn chat(&self) -> &speech::Chat {
        &self.chat
    }

    /// Tells the speech whose names the player has learnt: a resident names no one else.
    pub fn set_known_names(&mut self, who: Vec<u32>) {
        self.chat.set_known_names(who);
    }

    /// A fresh id for a line someone is about to say.
    pub fn next_line_id(&mut self) -> u64 {
        self.chat.fresh_id()
    }

    /// The cuts of meat a resident accepted in talk since the last call: (giver, taker). The orders stay `Queued`;
    /// the game takes them with `take_meat_orders` and settles each with `settle_meat_gift`.
    pub fn take_meat_gifts(&mut self) -> Vec<(PersonId, PersonId)> {
        self.chat.take_meat()
    }

    /// Replies spoken since the last call, with who heard them.
    pub fn take_speech(&mut self) -> Vec<(speech::Spoken, Vec<speech::Delivery>)> {
        self.chat.take_outbox()
    }

    /// Packet OG: lies the asker has now seen through cost the liar trust, as the player's lies do (`know`'s `found_out`).
    fn find_out_lies(&mut self, cx: &mut Ctx) {
        if self.chat.lies().iter().all(|l| l.found.is_some()) {
            return;
        }
        let now = cx.sim.now();
        let stands = self.chat_stands(cx.sim);
        let found = {
            let g = speech::Ground { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands, quote: None, requests: &self.requests };
            deceit::find_out(self.chat.lies_mut(), &g, now)
        };
        for (asker, liar) in found {
            cx.soc.minds.adjust(asker, liar, 0, deceit::FOUND_LIKING, deceit::FOUND_TRUST);
            if self.chat.organic().canon {
                cx.soc.minds.discredit(asker, liar, 500, now);
            }
        }
    }

    /// The lies residents have told (packet OG), oldest first; empty with `deceit` off.
    pub fn lies(&self) -> &[deceit::Lied] {
        self.chat.lies()
    }

    /// A resident who said it should go (work, home, the inn) lets the talk go and walks there,
    /// unless it avoids that place: then it stays on its routine and the talk still ends.
    pub(crate) fn go_back(&mut self, who: PersonId, why: lingua::english::lead::Leaving, cx: &mut Ctx) {
        let Some(place) = turns::destination(cx.sim.world(), who, why) else { return };
        if self.wait.is_some_and(|w| w.who == who) {
            self.end_talk(cx);
        }
        if !cx.sim.avoids(who, place) {
            cx.sim.send(who, Goal::Place(place), cx.sim.now().plus(turns::ERRAND_FOR));
        }
    }

    /// Lets the replies whose time has come be spoken, and the days' promises settled.
    fn chat_tick(&mut self, cx: &mut Ctx) {
        if self.chat.organic().deceit {
            self.find_out_lies(cx);
        }
        let now = cx.sim.now();
        // Bonds a reply moved are written at once, spoken or not.
        for (from, to, familiarity, liking, trust) in self.chat.take_bonds() {
            cx.soc.minds.adjust(from, to, familiarity, liking, trust);
        }
        if !self.chat.used() || !self.chat.due(now) {
            return;
        }
        let stands = self.chat_stands(cx.sim);
        let before = self.chat.counters();
        let mut gm = speech::GroundMut { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_mut(), projects: &self.projects, requests: &self.requests, stands, minds: self.minds.as_mut() };
        let spoken = self.chat.tick(now, &mut gm);
        // Packet OP: a resident who said "I should get back to work." goes there (the talk lets it go).
        for (who, why) in self.chat.take_gone() {
            self.go_back(who, why, cx);
        }
        // Terms of a request said in talk are written as the menu writes them, with the answer that was said.
        // Each order was left `Queued` by the talk; what became of it is reported to the receipt (Applied or Rejected).
        for (order, taker, with, deed) in self.chat.take_taken_up() {
            let done = match deed {
                reply::Deed::TakeUp { id, ask, answer, reward } => {
                    let written = self.record_terms(taker, with, id, ask, answer, reward, Cause::None, cx);
                    if written {
                        self.bind_terms(taker, with, id, cx);
                    }
                    written
                }
                reply::Deed::Accept { id } => {
                    let accepted = self.accept_from(taker, Some(with), id, Cause::None, cx);
                    if accepted {
                        self.bind_terms(taker, with, id, cx);
                    }
                    accepted
                }
                _ => false,
            };
            self.chat.settle_terms(order, done);
        }
        for (who, held) in self.chat.overheard.take_waiting() {
            cx.soc.minds.hear_held(who, held, now);
        }
        if let Some(c) = self.culture.as_mut() {
            let soc = &*cx.soc;
            c.feed_chat(&spoken.iter().map(|s| s.0.clone()).collect::<Vec<_>>(), before, self.chat.counters(), now.day() as u32, &|a, b| soc.minds.relation(a, b).familiarity >= culture::KNOWN);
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

    /// A hash of the town's own state: vectors, intents, posted entries.
    pub fn hash(&self) -> u64 {
        self.hash_with_vocab(false)
    }

    fn hash_with_vocab(&self, before_steal: bool) -> u64 {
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
            match &r.by {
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
        if let Some(m) = &self.minds {
            m.hash_into(&mut h);
        }
        if self.affect {
            h.u8(0xAF).u64(self.feel_next.0);
        }
        if let Some(l) = &self.living {
            h.u8(0x11);
            l.digest(&mut h);
            self.projects.digest(&mut h);
            if let Some(n) = &self.needs {
                n.hash_into(&mut h);
            }
        }
        if let Some(c) = &self.culture {
            c.hash_into(&mut h);
        }
        if let Some(a) = &self.attention {
            a.hash_into(&mut h);
        }
        self.hash_wait(&mut h);
        if self.speech_mode == organic::SpeechMode::Organic {
            h.u8(0x0A);
            self.chat.tastes().hash_into(&mut h);
            self.chat.motives().hash_suspicion(&mut h);
            self.chat.variants().hash_into(&mut h);
        }
        if self.chat.used() {
            h.u8(0xC4);
            self.chat.hash_with_vocab(&mut h, before_steal);
        }
        h.finish()
    }

    // ---- the parts every step uses ----

    /// Adds a report and gives its mark.
    pub(crate) fn note(&mut self, place: Option<PlaceId>, what: What, because: [Cause; 2]) -> u32 {
        let mark = self.marks;
        self.marks += 1;
        if !matches!(what, What::Tale { .. } | What::Group(_) | What::GroupTold { .. } | What::Act(Act::Review { .. })) { self.decision_marks += 1; }
        if let Some(c) = self.culture.as_mut() {
            c.feed_report(&what, self.days.today.day as u32);
        }
        self.usage.count(&what);
        self.out.push(Report { mark, place, what, because });
        mark
    }

    /// What the run has used so far (packet 7S6). In no hash.
    pub fn usage(&self) -> &usage::Usage {
        &self.usage
    }

    /// Turns the levels of cognitive detail on around `focus` (the player's tile), or off with
    /// `None`. Off by default; on, far residents take their once-a-minute turn less often.
    pub fn set_attention(&mut self, focus: Option<world::Pos>, cfg: attention::Config) {
        self.attention = focus.map(|f| attention::Attention::new(f, cfg, self.folk));
    }

    /// A person leaves the town (`--remove-person`, E-08): their work, meals and own talk stop. The
    /// living world must be on (it holds the work); with it off nothing happens.
    pub fn remove_person(&mut self, who: kernel::PersonId) {
        if let Some(l) = self.living.as_mut() {
            l.remove_person(who);
        }
    }

    /// A resident returns with the same hunger and possessions they left with.
    pub fn return_person(&mut self, who: kernel::PersonId) {
        if let Some(l) = self.living.as_mut() {
            l.return_person(who);
        }
    }

    /// Turns residents' own talk off (`--no-talk`, E-09): the motive pass says nothing, so nothing is
    /// asked, offered or told by choice; replies to a player and the old talk paths are not touched.
    pub fn set_mute(&mut self, on: bool) {
        self.mute = on;
    }

    /// Turns belief about belief on (`--nested on`, 5S9): chains are noted from tellings and the asking step uses them.
    pub fn set_nested(&mut self, on: bool) {
        self.nested = on;
    }

    /// Sets the switches of organic talk (`--organic LIST`, `features.rs`); all off by default. An option, in no hash.
    pub fn set_organic(&mut self, o: features::Organic) {
        self.chat.set_organic(o);
    }

    /// The switches of organic talk now set (the chat holds them).
    pub fn organic(&self) -> features::Organic {
        self.chat.organic()
    }

    /// Moves the focus of the levels to where the player now stands; nothing when they are off.
    pub fn move_focus(&mut self, to: world::Pos) {
        if let Some(a) = self.attention.as_mut() {
            a.set_focus(to);
        }
    }

    /// The levels, when on (their counts and the longest span between turns).
    pub fn attention(&self) -> Option<&attention::Attention> {
        self.attention.as_ref()
    }

    /// The kept needs of tiredness and cold, when the living world is on (read by the person's reward, 7S2).
    pub fn kept_needs(&self) -> Option<&drive::Needs> {
        self.needs.as_ref()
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
    fn on_board(&self, board: &Board) -> Vec<Claim> {
        let wishes = self.requests.iter().filter(|r| r.open()).flat_map(|r| r.backers.iter().map(move |b| claims::wish_of(r, b.0)));
        board.notes.iter().filter_map(|n| n.claim.clone()).chain(self.posted.iter().map(|p| p.claim.clone())).chain(wishes).collect()
    }

    /// The context of a weighing: what `who` can look at now, with nobody spoken to and nothing heard.
    fn weigh_context(&self, who: PersonId, now: GameTime, cx: &Ctx) -> lingua::mcl::Context {
        let stands = self.chat_stands(cx.sim);
        let m = self.chat.motives();
        let asked = m.asks_by(who, now);
        let suspicion = |o: PersonId| m.suspicion(who, o, now);
        context::build(&context::Input { me: who, now, sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: &stands, facing: None, heard: &[], quotes: &[], spoken: m.spoken().all(), asked: &asked, suspicion: &suspicion, silence: 0, cooldown: 0, candidates: &[] })
    }

    /// A person weighs a frame they newly hold: how it bears on each drive,
    /// which intents fit, and which they take up. Each intent is reported,
    /// caused by the event that gave them the frame, and set going.
    /// The claim the weighing, the cause and the record carry is the one weighed.
    pub(crate) fn weigh(&mut self, who: PersonId, c: &Claim, cx: &mut Ctx) {
        let f = c.gist();
        if who.index() >= self.folk {
            return;
        }
        let neuro = (u32::from(cx.sim.world().person(who).temperament.neuroticism.0) * 100 / 65535) as u8;
        let press = weigh::read_worse(weigh::press_claim(who, c, cx.sim, cx.soc), neuro, c);
        if press.iter().copied().max().unwrap_or(0) < MIN_PRESS {
            return;
        }
        // A mind other than the rules reads the picture every decider shares; the rule arm the world itself.
        let snap = self.shared_picture(who).then(|| {
            // Learning something is what a weighing is for: the picture is taken anew from here on.
            self.forget_picture(who);
            self.snap(who, snapshot::Reader::Will, cx)
        });
        if self.affect {
            let feel = match snap {
                Some(s) => s.affect,
                None => cx.soc.affect_of(who, cx.sim.tension(who)),
            };
            if let (Some(m), Some(a)) = (self.minds.as_mut(), feel) {
                m.set_feel(who, minds::feel_features(&a));
            }
        }
        let now = cx.sim.now();
        let posted = self.on_board(cx.board);
        let scene = Scene { sim: cx.sim, soc: cx.soc, office: cx.soc.office().filter(|p| p.index() < self.folk), posted: &posted };
        let options = scene.options_claim(who, c, now.day() as u32);
        let mut weighed = (snap.map_or_else(|| pressure(who, cx.sim, cx.soc), |s| s.pressure), self.vectors[who.index()]);
        if let (Some(n), Some(l)) = (self.needs.as_ref(), self.living.as_ref()) {
            n.press(who, &mut weighed.0, &mut weighed.1, l.hunger(who), l.ledger.coins(ledger::Account::Person(who)));
        }
        let w = Weighing {
            who,
            claim: c.clone(),
            press,
            pressure: weighed.0,
            vector: weigh::nervous(weigh::shaped(weighed.1, &cx.sim.world().person(who).character, c), neuro, c),
            options,
            own: world::About::involves(f, who) || cx.soc.minds.kin_of(who).iter().any(|&k| world::About::involves(f, k)),
            roll: draw(self.seed, stream::TALK, who.0 as u64, WEIGH, now.0 ^ (self.decision_marks as u64) << 32),
        };
        let place = self.place_of(who, cx.sim);
        // A net that reads the whole vector is given the context of the decision (packet 5S2).
        let ctx = self.minds.as_ref().is_some_and(|m| m.reads_vector()).then(|| self.weigh_context(who, now, cx));
        let (choices, decision) = match self.minds.as_mut() {
            Some(m) => m.weigh_in(&w, self.will.as_mut(), now.day() as u32, ctx.as_ref()),
            None => (self.will.choose(&w), None),
        };
        if self.record_choices {
            let policy = match &self.minds {
                Some(m) if m.net_decides() => m.version().replace('/', "-"),
                _ => self.will.version().unwrap_or("unversioned").to_string(),
            };
            self.records.push(ChoiceRecord { policy, weighing: w.clone(), choices: choices.clone() }.encode());
        }
        for (n, choice) in choices.into_iter().enumerate() {
            if self.plans[who.index()].iter().any(|p| p.intent == choice.intent) {
                continue;
            }
            let mark = self.note(place, What::Intent { who, intent: choice.intent.clone(), score: choice.score, drive: choice.drive }, [Cause::Source(who, Box::new(c.clone())), Cause::None]);
            self.start(who, choice.intent.clone(), mark, c, cx);
            if let (0, Some(d)) = (n, decision) {
                match choice.intent {
                    Intent::Avoid { .. } => self.credit_now(who, d, now.day() as u32),
                    Intent::Nothing => {}
                    _ => self.tag_decision(who, mark, d),
                }
            }
        }
    }

    /// Sets an intent going: a place is avoided at once; doing nothing is
    /// done; the rest wait in hand to be carried out.
    fn start(&mut self, who: PersonId, intent: Intent, mark: u32, reason: &know::claim::Claim, cx: &mut Ctx) {
        match intent {
            Intent::Nothing => {}
            Intent::Avoid { place, until } => {
                self.stay_away_claim(who, place, until, mark, reason, cx);
            }
            Intent::Offer { to, thing: Stuff::Help | Stuff::Work } if self.plans[who.index()].len() < MOST_PLANS => {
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
    match i {
        Intent::Tell { to, claim } | Intent::Ask { of: to, claim } => {
            h.u32(to.0);
            claim.hash_into(h);
        }
        Intent::Warn { claim } | Intent::Post { claim } => claim.hash_into(h),
        Intent::Avoid { place, until } => {
            h.u32(place.0).u32(*until);
        }
        Intent::Request { want, reward } => {
            want.hash_into(h);
            h.u16(*reward);
        }
        Intent::Offer { to, thing } => {
            h.u32(to.0);
            claims::gives(*thing).hash_into(h);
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
