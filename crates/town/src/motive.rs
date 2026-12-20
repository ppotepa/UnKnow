//! Motivated speech (wave O03, packet M1; docs/overmind.md).
//!
//! In `--speech organic` a resident speaks because it has a reason. Each minute every resident
//! who is awake looks at what it knows and needs and builds the legal things it could say or do
//! now (`Candidate`); silence (`Wait`) is always one of them. One rule score ranks them
//! (`score`, to be swapped for heads by M2); the best that the resident may say is worded by the
//! English realizer, every fact it asserts must pass `admit::admit`, and the line goes out through
//! `Life::say` with its motive recorded on the emission.
//!
//! Motives come from state only the resident has: what it believes of its workplace's stock
//! (`know::state`, learnt by being there) against what its work plans to use, its own hunger, a
//! request it heard from someone it likes while it holds the thing, and the people it knows who
//! stand near. A shortage it believes in motivates a request; a stocked shelf does not.
//!
//! Kinds that are not generated yet (`AskMissing`, `Suggest`, `Negotiate`, `Withhold`, `Leave`,
//! `Help`, `Decline`) are named so that M2 can fill them. `Answer` is carried out by the chat's
//! reply path, whose lines are tagged `Motive::Question`.
//!
//! Fixed point only; no clock, no hash maps; chance only through `kernel::draw`.

use crate::item_words::ThingWords;
use std::collections::BTreeMap;

use kernel::{draw, draw_below, stream, Fx, GameTime, PersonId, PlaceId};
use mind::heads::{at, Feats, HEADS};
use know::other::{Claim as OtherClaim, TrustDomain};
use know::state::{Stability, StateKey};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Daypart, Det, Engine, LanguageContext, LanguageEngine, Quality, SpeechPlan, Time, PHRASES};
use world::things::Kind as Stuff;
use world::{Activity, Evidence, PlaceKind};

use crate::admit::{self, Admission, Claim, Holder, Intent, SpeakerView};
use crate::handle::Stand;
use crate::ledger::{Entry, Recipe};
use crate::living::{cook_of, Living};
use crate::organic::{PerceivedAddress, PerceivedSpeaker, SpeechTarget};
use crate::scheduler::{Facts, Scheduler, Verdict};
use crate::snapshot::{Reader, Snapshot};
use crate::speech::{Ground, Utter, Volume};
use crate::{asleep, Ctx, Life};

/// Game seconds between two looks of the residents.
const LOOK: u64 = GameTime::MINUTE;
/// At most one line per resident in this many game seconds (answers are not counted).
pub const RATE: u64 = 10 * GameTime::MINUTE;
/// How near, in tiles, someone must stand to hear a said line.
const NEAR: i32 = 5;
/// How long a heard need stays worth answering.
const HEARD_FOR: u64 = 10 * GameTime::MINUTE;
/// The hunger from which a resident asks for food (as `living::HUNGRY`).
const HUNGRY: u8 = crate::drive::HUNGRY;
/// What a loaf asked of a customer costs in coins at most (the price of two).
const MEAL_PRICE: u32 = 3;
/// Customers (packet M7): the hours a visit to the inn may begin, how long it lasts, the tag in
/// the seconds of its deadline, and the odds (one in this many per hour of work) that a hungry
/// resident goes.
const VISIT_FROM: u32 = 9;
const VISIT_TO: u32 = 17;
const VISIT_FOR: u64 = 90 * GameTime::MINUTE;
/// A visit ends this long after the customer asked, and a new one begins only this long after the last ask.
const VISIT_AFTER: u64 = 6 * GameTime::MINUTE;
const VISIT_GAP: u64 = 2 * GameTime::HOUR;
const VISIT_TAG: u64 = 7;
const VISIT_ODDS: u32 = 12;
/// Subjects of place-held stock carry this bit, so that a person and a place never share a key.
const PLACE_BIT: u32 = 0x8000_0000;
/// Salt of the tie draws.
const SALT: u64 = 0x4D4F_5456;
/// The hour of the morning at which a shortage is felt for the day (packet 2S8).
const FEEL_HOUR: u32 = 7;
/// Game seconds a cook is away to the farms or the shop for a good its work lacks.
const TRADE_FOR: u64 = 2 * GameTime::HOUR;
/// Odds (one in) each hour that a hungry resident with coins walks to the inn, in place of one in `VISIT_ODDS` (2S8).
const HUNGRY_ODDS: u32 = 4;
/// Most ledger entries read for the days' expected use.
const RECENT: usize = 256;
/// Fairness ageing: one point per this many silent seconds, at most `AGE_MAX` points.
const AGE_STEP: u64 = 10 * GameTime::MINUTE;
const AGE_MAX: i32 = 5;
/// How many more people a need may be put to, with the heads on.
const VARIANTS: usize = 2;
/// Entries kept in the bounded lists of `Motives`.
const KEEP: usize = 256;

/// The reason behind a line, kept on its emission.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motive {
    /// A believed shortage of a thing the resident's work plans to use.
    Shortage(Stuff),
    /// An empty stomach.
    Hunger,
    /// A need of the body other than hunger: tiredness, cold (`drive::Needs`).
    Body,
    /// A need heard from someone the resident likes, and a thing in hand.
    HeardNeed,
    /// A question or line heard and understood: the reply path.
    Question,
    /// A person known, near, not yet greeted today.
    Greeting,
}

impl Motive {
    /// The word of the motive in traces.
    pub fn word(self) -> &'static str {
        match self {
            Motive::Shortage(_) => "shortage",
            Motive::Hunger => "hunger",
            Motive::Body => "body",
            Motive::HeardNeed => "heard_need",
            Motive::Question => "question",
            Motive::Greeting => "greeting",
        }
    }

    /// The word with what it is about, for a line of trace.
    pub fn label(self) -> String {
        match self {
            Motive::Shortage(k) => format!("shortage:{}", k.name()),
            m => m.word().to_string(),
        }
    }

    fn slot(self) -> u8 {
        match self {
            Motive::Shortage(_) => 0,
            Motive::Hunger => 1,
            Motive::HeardNeed => 2,
            Motive::Question => 3,
            Motive::Greeting => 4,
            Motive::Body => 5,
        }
    }

    /// Game seconds before the same resident may speak from the same motive again.
    fn cooldown(self) -> u64 {
        match self {
            Motive::Shortage(_) => GameTime::HOUR,
            Motive::Hunger => 2 * GameTime::HOUR,
            Motive::HeardNeed => 30 * GameTime::MINUTE,
            Motive::Question => 0,
            Motive::Greeting => GameTime::DAY,
            Motive::Body => 3 * GameTime::HOUR,
        }
    }
}

/// What a candidate does (contract section 6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CandKind {
    Answer,
    AskMissing,
    Volunteer,
    ExpressNeed,
    Suggest,
    Negotiate,
    Withhold,
    Greet,
    Wait,
    KeepWorking,
    Leave,
    Help,
    Decline,
    /// A need voiced to the air, to nobody in particular (packet M4).
    Mutter,
    /// News told to a person, or something heard passed on (packet M4).
    Tell,
    /// A remark on the day, the work, or how a request ended (packet M4).
    Remark,
    /// Thanks after a sale (packet M4).
    Thank,
    /// "Are you looking for me?": a person in a group takes a greeting said to the air as maybe
    /// theirs (packet U10). Said through the pending reply of the chat, never chosen by the scheduler.
    LookingForMe,
}

impl CandKind {
    /// True for the kinds that end a turn in silence.
    pub fn silent(self) -> bool {
        matches!(self, CandKind::Wait | CandKind::KeepWorking | CandKind::Withhold)
    }
}

/// One legal thing a resident could say or do now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    pub id: u16,
    pub kind: CandKind,
    pub target: SpeechTarget,
    pub motive: Motive,
    /// The belief the candidate rests on, if any.
    pub evidence: Option<StateKey>,
    /// What it costs the speaker to say, 0 to 100.
    pub expected_cost: u8,
    /// How much it presses, 0 to 100.
    pub urgency: u8,
    /// How well it fits the people and the moment, 0 to 100.
    pub relevance: u8,
    /// What would be said; none for silence.
    pub plan: Option<SpeechPlan>,
    /// The state the line asserts, as an MCL message (`know::state::to_message`); none for a line
    /// that asserts no state. Admission reads the claim from it ([`Candidate::claim`]).
    pub intent: Intent,
    /// For a variant of another candidate that differs only in its listener: that candidate's id.
    pub alt_of: Option<u16>,
}

impl Candidate {
    /// The state the line asserts, read from the plan's own message (3S5): `evidence` names the state
    /// spoken of, the words its value.
    pub fn claim(&self) -> Option<Claim> {
        let claim = admit::claim_of_plan(self.plan.as_ref(), self.evidence);
        #[cfg(test)]
        MADE.with(|m| m.borrow_mut().push((claim, self.plan.as_ref().and_then(|p| p.utt.content.as_ref()?.frame.as_ref()?.message.as_deref().cloned()))));
        claim
    }
}

/// What a resident's mutter that it needs a thing is about: the stock of the work place's shelves,
/// not the speaker's own need. "I need wheat" says nothing of the place, but the resident's belief
/// that makes it say so is the shelf's, so the line's `evidence` is the work place's key and the
/// claim read from its words is the shortage there with no value (3S5, docs/lingua.md 13.4).
fn shortage_claim(key: StateKey, own: i32) -> Claim {
    Claim { key, value: Some(own) }
}

#[cfg(test)]
thread_local! {
    static MADE: std::cell::RefCell<Vec<(Option<Claim>, Option<lingua::mcl::Message>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the score reads besides the candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScoreState {
    /// Seconds since the resident last spoke.
    pub silent_for: u64,
    /// Seconds since the resident last spoke from this candidate's motive.
    pub since_motive: Option<u64>,
    /// The resident is at its work: idle chatter loses to it.
    pub working: bool,
    /// How many times the resident has already said this content lately (packet M5).
    pub repeats: u8,
    /// Saying it again would only repeat it: the same fact to the same listener today, or the same
    /// remark twice in a day.
    pub blocked: bool,
}

/// The rule score of a candidate: urgency times relevance, less the cost, less a block while its
/// motive is cooling down, plus a bounded credit for a long silence. Silence scores zero, and
/// keeping at work a little above it. M2 replaces this one function.
pub fn score(c: &Candidate, s: &ScoreState) -> Fx {
    match c.kind {
        CandKind::Wait => return Fx::ZERO,
        CandKind::KeepWorking => return Fx::from_int(if s.working { 8 } else { 0 }),
        _ => {}
    }
    let base = i32::from(c.urgency) * i32::from(c.relevance) / 100 - i32::from(c.expected_cost);
    let cooling = s.blocked || s.since_motive.is_some_and(|since| since < cooldown_of(c));
    let age = ((s.silent_for / AGE_STEP) as i32).min(AGE_MAX);
    Fx::from_int(if cooling { base - 100 } else { base + age })
}

/// What the motives have counted, for the metrics. In no hash.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    /// Lines of residents emitted, with and without a motive.
    pub lines: u32,
    pub motived: u32,
    /// By `Motive::slot`.
    pub by_motive: [u32; 6],
    /// Silence chosen with nothing worth saying.
    pub silent: u32,
    /// A candidate worth saying was held back because the resident was busy.
    pub deferred: u32,
    /// A candidate whose assertion admission refused.
    pub refused: u32,
    /// Lines of the residents by what they are: greeting, request, offer, mutter, news, hearsay, ask after,
    /// remark, thanks or complaint (`Class`).
    pub by_class: [u32; 9],
    /// A person-day of a shortage felt: tension raised for hunger or a good the work lacks (2S8).
    pub felt: u32,
    /// Walks to the inn begun by a person who is hungry (2S8).
    pub seeks: u32,
    /// Walks begun by a cook to the farms or the shop for a good its work lacks (2S8).
    pub trades: u32,
}

/// What a resident's line is, for the counts (packet M4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Greeting,
    Request,
    Offer,
    Mutter,
    News,
    Hearsay,
    AskAfter,
    Remark,
    Thanks,
}

impl Class {
    pub const ALL: [Class; 9] = [Class::Greeting, Class::Request, Class::Offer, Class::Mutter, Class::News, Class::Hearsay, Class::AskAfter, Class::Remark, Class::Thanks];

    /// The word of the class in the metrics.
    pub fn word(self) -> &'static str {
        match self {
            Class::Greeting => "greeting",
            Class::Request => "request",
            Class::Offer => "offer",
            Class::Mutter => "mutter",
            Class::News => "news",
            Class::Hearsay => "hearsay",
            Class::AskAfter => "ask_after",
            Class::Remark => "remark",
            Class::Thanks => "thanks",
        }
    }

    /// The class of a candidate that is said.
    pub fn of(c: &Candidate) -> Option<Class> {
        Some(match c.kind {
            CandKind::Greet | CandKind::LookingForMe => Class::Greeting,
            CandKind::ExpressNeed | CandKind::Negotiate => Class::Request,
            CandKind::Volunteer => Class::Offer,
            CandKind::Mutter => Class::Mutter,
            CandKind::Tell if tag(c) == 0x31 => Class::Hearsay,
            CandKind::Tell => Class::News,
            CandKind::AskMissing => Class::AskAfter,
            CandKind::Remark | CandKind::Suggest => Class::Remark,
            CandKind::Thank => Class::Thanks,
            _ => return None,
        })
    }
}

/// What the one asked said back, as the asker understood it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// "I have six wheat."
    Has(u32),
    /// "I don't have wheat."
    NoStock,
    /// A price for a number: "Two wheat is six coins."
    Quoted { qty: u32, coins: u32 },
    /// A plain no.
    Refused,
}

/// A request of one person to another for a thing, and what came of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Asked {
    pub kind: Stuff,
    pub at: GameTime,
    /// How many were lacking when it was asked.
    pub lacking: u32,
    /// How many times it was put today.
    pub tries: u8,
    pub answer: Option<Answer>,
}

/// How a need ended for the one who had it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    /// The thing changed hands: how many, for how many coins.
    Bought { qty: u32, coins: u32 },
    /// The one asked had none.
    NoStock,
    /// The price or the answer was not taken.
    Declined,
    /// Everyone near had been asked and the need stands: the resident goes without for now.
    Unmet,
}

/// One recorded end of a request, with whom it was put to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub who: PersonId,
    pub to: PersonId,
    pub kind: Stuff,
    pub at: GameTime,
    pub ending: Ending,
}

/// What a resident learns from what it heard or saw, applied to its beliefs at the next look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Learn {
    /// Told by `teller` that the state held.
    Told { who: PersonId, teller: PersonId, key: StateKey, value: Option<i32>, at: GameTime },
    /// A sale was seen by both sides: each looks at what it now holds.
    Sold { buyer: PersonId, seller: PersonId, kind: Stuff, qty: u32, carried: bool },
    /// The listener heard `reporter` say what it holds: an open report, checked when the listener
    /// next looks at the stock itself.
    Reported { who: PersonId, reporter: PersonId, key: StateKey, value: i32, at: GameTime },
    /// `holder` saw a promise or a loan of `about` kept or broken.
    Kept { holder: PersonId, about: PersonId, kept: bool },
    /// A gift, as the receiver read it: liking and suspicion changes in percent.
    Gift { receiver: PersonId, giver: PersonId, liking: i32, suspicion: i32, at: GameTime },
}

/// What a candidate is, for the cooldown between two lines of the same sort: the motive's slot for
/// the kinds of M1, and a slot of its own for each sort that M4 added (a mutter has one per need).
pub(crate) fn tag(c: &Candidate) -> u8 {
    let said = |concept: Concept| c.plan.as_ref().is_some_and(|p| crate::line::thing_is(p, concept));
    match c.kind {
        CandKind::Mutter => match c.motive {
            Motive::Shortage(k) => 0x40 | (k as u8 & 0x3F),
            _ if said(Concept::Sleep) => 0x21,
            _ => 0x20,
        },
        CandKind::Tell if c.plan.as_ref().is_some_and(|p| p.certainty == Certainty::Heard) => 0x31,
        CandKind::Tell => 0x30,
        CandKind::Remark if c.plan.as_ref().is_some_and(|p| p.utt.act == Act::Exclaim) => 0x33,
        CandKind::Remark => 0x32,
        CandKind::Thank => 0x34,
        CandKind::AskMissing => 0x35,
        CandKind::LookingForMe => 0x36,
        _ => c.motive.slot(),
    }
}

/// Game seconds before the same resident may speak a line of the same `tag` again.
pub(crate) fn cooldown_of(c: &Candidate) -> u64 {
    match tag(c) {
        0x20 => 3 * GameTime::HOUR,
        0x21 => 4 * GameTime::HOUR,
        0x30 | 0x31 => 2 * GameTime::HOUR,
        0x32 => 6 * GameTime::HOUR,
        0x33 | 0x34 => 0,
        0x35 => 2 * GameTime::HOUR,
        t if t >= 0x40 => 3 * GameTime::HOUR,
        _ => c.motive.cooldown(),
    }
}

/// When a content was last said, the value it told and how often lately.
type Said = (u32, Option<i32>, u8);

/// A thing of stock a resident was told, for passing it on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ToldOf {
    teller: PersonId,
    at: GameTime,
}

/// The half day of an instant, counted from one, so that zero means never.
fn half_day(now: GameTime) -> u32 {
    now.day() as u32 * 2 + u32::from(now.hour() >= 12) + 1
}

/// The thing a stock key is about, among the kinds the residents look at.
fn thing_of_key(key: StateKey) -> Option<Stuff> {
    [Stuff::Flour, Stuff::Grain, Stuff::Wood].into_iter().find(|&k| admit::stock_key(k, key.subject) == key)
}

/// The concepts a plan says, the verb included.
fn plan_concepts(p: &SpeechPlan) -> Vec<Concept> {
    let Some(k) = p.utt.content.as_ref() else { return Vec::new() };
    let mut v = vec![k.pred];
    for a in [&k.agent, &k.patient, &k.thing, &k.owner, &k.place] {
        if let Arg::Thing { concept, .. } = a {
            v.push(*concept);
        }
    }
    v
}

/// The word of a place for what it is.
fn place_concept(kind: PlaceKind) -> Option<Concept> {
    Some(match kind {
        PlaceKind::Tavern => Concept::Inn,
        PlaceKind::Farm => Concept::Farm,
        PlaceKind::Store => Concept::Shop,
        PlaceKind::Workshop => Concept::Workshop,
        PlaceKind::Home => Concept::Home,
        _ => return None,
    })
}

/// How far a witness stands from the one promised and still sees the handover.
const SIGHT_TILES: i32 = 6;

/// What the motive rules remember between looks. Kept in the chat, in no hash.
#[derive(Clone, Debug, Default)]
pub struct Motives {
    next_look: GameTime,
    off_grid: bool,
    last_said: BTreeMap<u32, GameTime>,
    by_motive: BTreeMap<(u32, u8), GameTime>,
    /// The half day (one more than its number) in which each pair last greeted, kept for both directions.
    greeted: BTreeMap<(u32, u32), u32>,
    /// What each resident was told of stock and by whom: (holder, key kind, key subject).
    told: BTreeMap<(u32, u16, u32), ToldOf>,
    /// The latest request outcome each resident has reacted to, by (who, to, kind).
    reacted: BTreeMap<(u32, u32, u16), GameTime>,
    volunteered: BTreeMap<(u32, u64), ()>,
    /// What each resident said of a content, to whom (0 for anyone), and how often lately (packet M5):
    /// (speaker, listener or 0, content) to (day, value told, count).
    content: BTreeMap<(u32, u32, String), Said>,
    /// The latest surfaces each resident said, with the day (bounded per resident).
    surfaces: BTreeMap<u32, Vec<(u32, String)>>,
    asked: BTreeMap<(u32, u32, u16), Asked>,
    outcomes: Vec<Outcome>,
    learn: Vec<Learn>,
    /// How wary each resident is of another, in percent, and when it was last raised: (holder, of).
    suspicion: BTreeMap<(u32, u32), (i32, GameTime)>,
    tally: Tally,
    sched: Scheduler,
    /// Promises and loans said and admitted, and how they ended (packet L5).
    spoken: crate::commitment::Promises,
    /// The fingerprint of the context of the last decision of a resident's own line, and how many
    /// such decisions built one (packet 3S6). Read by 3S9; in no hash.
    pub last_print: u64,
    pub prints: u32,
    /// The answer of the last self-started line said, and how the adapter took its plan (3S7c).
    /// Read by 3S9; in no hash.
    pub last_answer: Option<(crate::answer::Said, crate::answer::Via)>,
}

impl Motives {
    /// True while the clock is between two whole minutes: a driver that steps a second at a time
    /// while the chat is waiting then lands on the minute, where every look happens, so that a run
    /// and its replay look at the same instants whatever the driver's step.
    pub fn off_grid(&self) -> bool {
        self.off_grid
    }

    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// The pending lines of the residents and what became of them.
    pub fn scheduler(&self) -> &Scheduler {
        &self.sched
    }

    /// Counts a line of a resident that was emitted (called by the chat for every emission).
    pub fn count(&mut self, resident: bool, motive: Option<Motive>) {
        if !resident {
            return;
        }
        self.tally.lines += 1;
        if let Some(m) = motive {
            self.tally.motived += 1;
            self.tally.by_motive[m.slot() as usize] += 1;
        }
    }

    /// A promise or a loan of `about` came due and `holder` saw it kept or broken.
    pub(crate) fn note_kept(&mut self, holder: PersonId, about: PersonId, kept: bool) {
        self.learn.push(Learn::Kept { holder, about, kept });
    }

    /// A gift of `giver` was read by `receiver`: the changes it made, in percent.
    pub(crate) fn note_gift(&mut self, receiver: PersonId, giver: PersonId, liking: i32, suspicion: i32, now: GameTime) {
        self.learn.push(Learn::Gift { receiver, giver, liking, suspicion, at: now });
    }

    /// The promises and loans said so far.
    pub fn spoken(&self) -> &crate::commitment::Promises {
        &self.spoken
    }

    /// Where a promise or a lend admitted in speech becomes a commitment with a deadline.
    pub(crate) fn spoken_mut(&mut self) -> &mut crate::commitment::Promises {
        &mut self.spoken
    }

    /// Feeds the suspicions into a hash (organic speech only).
    pub(crate) fn hash_suspicion(&self, h: &mut kernel::Hash64) {
        self.spoken.hash_into(h);
        h.u64(self.suspicion.len() as u64);
        for (&(a, b), &(v, at)) in &self.suspicion {
            h.u32(a).u32(b).u32(v as u32).u64(at.0);
        }
        // Lines chosen and not yet said: they block a second proposal and say when the first goes out (S07).
        self.sched.hash_active(h);
    }

    /// How wary `holder` is of `of`, 0 to 100: raised by a gift read as a motive, one point less
    /// for every half hour since.
    pub fn suspicion(&self, holder: PersonId, of: PersonId, now: GameTime) -> i32 {
        self.suspicion.get(&(holder.0, of.0)).map_or(0, |&(v, at)| (v - (now.since(at) / (30 * GameTime::MINUTE)) as i32).max(0))
    }

    /// `who` has asked `to` for something that is still unanswered today.
    pub(crate) fn open_request(&self, who: PersonId, to: PersonId, now: GameTime) -> bool {
        self.asked.range((who.0, to.0, 0)..=(who.0, to.0, u16::MAX)).any(|(_, a)| a.answer.is_none() && a.at.day() == now.day())
    }

    /// A price between the two was refused, either way, within a day.
    pub(crate) fn recent_refusal(&self, a: PersonId, b: PersonId, now: GameTime) -> bool {
        self.outcomes.iter().any(|o| o.ending == Ending::Declined && now.since(o.at) <= GameTime::DAY && ((o.who == a && o.to == b) || (o.who == b && o.to == a)))
    }

    /// What requests ended in, oldest first (bounded).
    pub fn outcomes(&self) -> &[Outcome] {
        &self.outcomes
    }

    /// What `who` asked of whom for what, still unanswered today (for the context of a decision).
    pub(crate) fn asks_by(&self, who: PersonId, now: GameTime) -> Vec<(PersonId, Stuff, GameTime)> {
        self.asked
            .range((who.0, 0, 0)..=(who.0, u32::MAX, u16::MAX))
            .filter(|(_, a)| a.answer.is_none() && a.at.day() == now.day())
            .map(|(&(_, to, _), a)| (PersonId(to), a.kind, a.at))
            .collect()
    }

    /// What `who` asked of `to` for `kind` today, if anything.
    pub fn asked(&self, who: PersonId, to: PersonId, kind: Stuff) -> Option<&Asked> {
        self.asked.get(&(who.0, to.0, kind as u16))
    }

    /// The same unresolved request can draw attention and subsequently be answered.
    pub(crate) fn awaiting(&self, who: PersonId, to: PersonId, concept: lingua::mcl::Concept, now: GameTime) -> Option<Stuff> {
        let kinds = crate::concepts::things_of_mcl(concept);
        let mut open = kinds.iter().copied().filter(|&k| self.asked(who, to, k).is_some_and(|a| {
            a.answer.is_none() && a.at <= now && a.at.day() == now.day()
                && (kinds.len() == 1 || now.since(a.at) <= HEARD_FOR)
        }));
        let first = open.next()?;
        open.next().is_none().then_some(first)
    }

    /// True while putting the same request to the same person again would only repeat it: it was
    /// put today, was answered (or has been put twice), and the lack is the same. A new day, a
    /// changed lack or another person lifts it.
    fn blocked(&self, who: PersonId, to: PersonId, kind: Stuff, lacking: u32, now: GameTime) -> bool {
        self.asked(who, to, kind).is_some_and(|a| a.at.day() == now.day() && a.lacking == lacking && (a.answer.is_some() || a.tries >= 2))
    }

    /// A resident spoke a reply: it has had its say, and its own motives wait their turn.
    pub(crate) fn replied(&mut self, who: PersonId, now: GameTime) {
        self.last_said.insert(who.0, now);
    }

    fn push_outcome(&mut self, o: Outcome) {
        self.outcomes.push(o);
        if self.outcomes.len() > KEEP {
            self.outcomes.remove(0);
        }
    }

    /// Everyone near has been asked and the need stands: recorded once a day per kind.
    fn note_unmet(&mut self, who: PersonId, to: PersonId, kind: Stuff, now: GameTime) {
        let seen = self.outcomes.iter().any(|o| o.who == who && o.kind == kind && o.ending == Ending::Unmet && o.at.day() == now.day());
        if !seen {
            self.push_outcome(Outcome { who, to, kind, at: now, ending: Ending::Unmet });
        }
    }

    /// A sale was made: both sides will look at what they hold, and the buyer's open request ends.
    /// `carried`: the goods were the seller's own, in hand, so the buyer saw all the seller held.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn note_sold(&mut self, buyer: PersonId, seller: PersonId, kind: Stuff, qty: u32, coins: u32, carried: bool, now: GameTime) {
        self.learn.push(Learn::Sold { buyer, seller, kind, qty, carried });
        self.push_outcome(Outcome { who: buyer, to: seller, kind, at: now, ending: Ending::Bought { qty, coins } });
    }

    /// Others can learn about stock, but only the intended listener can count a directed answer.
    pub(crate) fn note_heard(&mut self, listener: PersonId, speaker: PersonId, to: Option<PersonId>, a: &lingua::english::Analysis, now: GameTime) {
        let Some(r) = a.readings.first().filter(|r| r.confidence >= 50 && a.unknown.is_empty() && a.class_only.is_empty()) else { return };
        let Some(c) = r.utt.content.as_ref() else { return };
        let concept = match &c.thing {
            Arg::Thing { concept, .. } => *concept,
            _ => return,
        };
        let addressed = to.is_none_or(|p| p == listener);
        let pending = if addressed { self.awaiting(listener, speaker, concept.mcl(), now) } else { None };
        let kind = pending.or_else(|| match crate::concepts::things_of_mcl(concept.mcl()) {
            [item] => Some(*item),
            _ => None,
        });
        let Some(kind) = kind else { return };
        let answer = match r.utt.act {
            Act::Assert if c.pred == Concept::Have && c.agent == Arg::Speaker => {
                let value = if c.neg { Some(0) } else { c.qty.map(|q| q as i32) };
                self.learn.push(Learn::Told { who: listener, teller: speaker, key: person_key(kind, speaker), value, at: now });
                if let Some(v) = value {
                    self.learn.push(Learn::Reported { who: listener, reporter: speaker, key: person_key(kind, speaker), value: v, at: now });
                }
                if c.neg {
                    Some(Answer::NoStock)
                } else {
                    c.qty.map(Answer::Has)
                }
            }
            Act::Assert if c.pred == Concept::Cost && c.coins.is_some() => Some(Answer::Quoted { qty: c.qty.unwrap_or(1), coins: c.coins.unwrap_or(0) }),
            _ => None,
        };
        let Some(answer) = answer.filter(|_| addressed) else { return };
        // A price can follow an earlier stock answer about this same item.
        let Some(ask) = self.asked.get_mut(&(listener.0, speaker.0, kind as u16)) else { return };
        let follow_up = matches!(answer, Answer::Quoted { .. }) && ask.at.day() == now.day()
            && matches!(ask.answer, Some(Answer::Has(_) | Answer::Quoted { .. }));
        if pending.is_none() && !follow_up {
            return;
        }
        ask.answer = Some(answer);
        if answer == Answer::NoStock {
            self.push_outcome(Outcome { who: listener, to: speaker, kind, at: now, ending: Ending::NoStock });
        }
    }

    /// The listener refused the price the speaker named: the request ends declined.
    pub(crate) fn note_declined(&mut self, who: PersonId, to: PersonId, concept: Concept, now: GameTime) {
        let kinds = kinds_for(concept);
        let Some(kind) = kinds.iter().copied().find(|&k| self.asked(who, to, k).is_some()).or_else(|| kinds.first().copied()) else { return };
        if let Some(ask) = self.asked.get_mut(&(who.0, to.0, kind as u16)) {
            ask.answer = Some(Answer::Refused);
        }
        self.push_outcome(Outcome { who, to, kind, at: now, ending: Ending::Declined });
    }

    /// A pair greets once a day, whoever begins: `who` may greet `o` when neither has today (packet M5:
    /// a second greeting in the afternoon only repeated the first).
    pub(crate) fn may_greet(&self, who: PersonId, o: PersonId, now: GameTime) -> bool {
        let half = now.day() as u32 + 1;
        self.greeted.get(&(who.0, o.0)).is_none_or(|&h| h < half) && self.greeted.get(&(o.0, who.0)).is_none_or(|&h| h < half)
    }

    /// Whether the pair greeted on the day before.
    pub(crate) fn greeted_yesterday(&self, who: PersonId, o: PersonId, now: GameTime) -> bool {
        let today = now.day() as u32 + 1;
        [(who.0, o.0), (o.0, who.0)].iter().any(|k| self.greeted.get(k).is_some_and(|&h| h + 1 == today))
    }

    /// The outcome of a request `who` put to `to`, ended since `who` last spoke of it, and when.
    fn fresh_outcome(&self, who: PersonId, to: PersonId, now: GameTime) -> Option<Outcome> {
        self.outcomes
            .iter()
            .rev()
            .take_while(|o| now.since(o.at) <= 20 * GameTime::MINUTE)
            .find(|o| o.who == who && o.to == to && !matches!(o.ending, Ending::Unmet) && self.reacted.get(&(who.0, to.0, o.kind as u16)).is_none_or(|&t| t < o.at))
            .copied()
    }

    /// What the content of a candidate is for the memory of repeats: the kinds that M4 added say a
    /// thing about the day or the stock; a fact is told to a person, a remark or a mutter is a
    /// resident's own and goes by day. Greetings, requests and replies have their own rules.
    fn content_key(who: PersonId, c: &Candidate) -> Option<(u32, u32, String)> {
        let p = c.plan.as_ref()?;
        let listener = match (c.kind, c.target) {
            (CandKind::Tell, SpeechTarget::Person(o)) => o.0 + 1,
            (CandKind::Tell | CandKind::Remark | CandKind::Suggest | CandKind::Mutter, _) => 0,
            _ => return None,
        };
        let claim = c.claim().map(|x| (x.key.kind, x.key.subject));
        Some((who.0, listener, format!("{:#x} {:?} {:?} {:?}", tag(c), p.utt.act, p.utt.content, claim)))
    }

    /// How many times `who` said this content lately, and whether saying it now would only repeat
    /// it: a fact already told to this listener (same value) today, or a remark or mutter already
    /// said today. A new day or a changed fact lifts it.
    pub(crate) fn repeat_state(&self, who: PersonId, c: &Candidate, now: GameTime) -> (u8, bool) {
        let Some(key) = Self::content_key(who, c) else { return (0, false) };
        let Some(&(day, value, count)) = self.content.get(&key) else { return (0, false) };
        let today = now.day() as u32;
        if today.saturating_sub(day) > 7 {
            return (0, false);
        }
        let same = c.claim().is_none_or(|x| x.value == value);
        (count, day == today && same)
    }

    /// True when `who` said `text` within the last seven days.
    pub(crate) fn said_lately(&self, who: PersonId, text: &str, now: GameTime) -> bool {
        let today = now.day() as u32;
        self.surfaces.get(&who.0).is_some_and(|v| v.iter().any(|(d, t)| t == text && today.saturating_sub(*d) <= 7))
    }

    /// Keeps what a resident said, for `said_lately`.
    pub(crate) fn note_surface(&mut self, who: PersonId, text: &str, now: GameTime) {
        let v = self.surfaces.entry(who.0).or_default();
        v.push((now.day() as u32, text.to_string()));
        if v.len() > 64 {
            v.remove(0);
        }
    }

    fn said(&mut self, who: PersonId, c: &Candidate, lacking: u32, now: GameTime) {
        let (m, to) = (c.motive, c.target);
        if let Some(key) = Self::content_key(who, c) {
            let today = now.day() as u32;
            let count = self.content.get(&key).filter(|e| today.saturating_sub(e.0) <= 7).map_or(0, |e| e.2);
            self.content.insert(key, (today, c.claim().and_then(|x| x.value), count.saturating_add(1)));
            if self.content.len() > KEEP {
                self.content.retain(|_, e| today.saturating_sub(e.0) <= 1);
            }
            while self.content.len() > KEEP {
                self.content.pop_first();
            }
        }
        if let Some(class) = Class::of(c) {
            self.tally.by_class[class as usize] += 1;
        }
        if let (Motive::Shortage(k), SpeechTarget::Person(o), CandKind::Thank | CandKind::Remark) = (m, to, c.kind) {
            self.reacted.insert((who.0, o.0, k as u16), now);
            while self.reacted.len() > KEEP {
                self.reacted.pop_first();
            }
        }
        let ask = match (m, to, c.kind) {
            (Motive::Shortage(k), SpeechTarget::Person(o), CandKind::ExpressNeed) => Some((k, o)),
            (Motive::Hunger, SpeechTarget::Person(o), CandKind::ExpressNeed) => Some((Stuff::Loaf, o)),
            _ => None,
        };
        if let Some((k, o)) = ask {
            let e = self.asked.entry((who.0, o.0, k as u16)).or_insert(Asked { kind: k, at: now, lacking, tries: 0, answer: None });
            if e.at.day() != now.day() || e.lacking != lacking {
                *e = Asked { kind: k, at: now, lacking, tries: 0, answer: None };
            }
            e.at = now;
            e.tries = e.tries.saturating_add(1);
            while self.asked.len() > KEEP {
                self.asked.pop_first();
            }
        }
        self.last_said.insert(who.0, now);
        self.by_motive.insert((who.0, tag(c)), now);
        if let (CandKind::Greet, SpeechTarget::Person(o)) = (c.kind, to) {
            let half = now.day() as u32 + 1;
            self.greeted.insert((who.0, o.0), half);
            self.greeted.insert((o.0, who.0), half);
            if self.greeted.len() > KEEP {
                self.greeted.retain(|_, &mut h| h + 2 >= half);
            }
            while self.greeted.len() > KEEP {
                self.greeted.pop_first();
            }
        }
    }
}

// --- What the words are --------------------------------------------------------------------

/// The concept a thing is spoken of by. Match the stock and its evidence.
pub fn concept_of(k: Stuff) -> Option<Concept> {
    Some(match k {
        Stuff::Flour => Concept::Flour,
        Stuff::Grain => Concept::Grain,
        Stuff::Loaf | Stuff::Stew => Concept::Bread,
        Stuff::Wood => Concept::Wood,
        Stuff::Plank => Concept::Plank,
        Stuff::Axe => Concept::Axe,
        Stuff::Saw => Concept::Saw,
        Stuff::Hammer => Concept::Hammer,
        Stuff::Cup => Concept::Cup,
        Stuff::Bowl => Concept::Bowl,
        Stuff::Notebook => Concept::Notebook,
        _ => return None,
    })
}

/// The things a spoken concept may mean, nearest first.
fn kinds_for(c: Concept) -> &'static [Stuff] {
    match c {
        Concept::Flour => &[Stuff::Flour],
        Concept::Wheat | Concept::Grain => &[Stuff::Grain],
        Concept::Bread | Concept::Food => &[Stuff::Loaf, Stuff::Stew],
        Concept::Wood => &[Stuff::Wood],
        Concept::Plank => &[Stuff::Plank],
        Concept::Axe => &[Stuff::Axe],
        Concept::Saw => &[Stuff::Saw],
        Concept::Hammer => &[Stuff::Hammer],
        Concept::Cup => &[Stuff::Cup],
        Concept::Bowl => &[Stuff::Bowl],
        Concept::Notebook => &[Stuff::Notebook],
        _ => &[],
    }
}

#[cfg(test)]
fn plan(act: Act, content: Option<lingua::english::Content>) -> SpeechPlan {
    lingua::english::say::Say::of_clause(act, content.as_ref()).plan()
}

/// "Can you bring me some wheat?": a request for a thing, said to whoever stands near.
pub fn need_plan(c: Concept, qty: u32) -> SpeechPlan {
    Say::new(Act::Request, Concept::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(if qty > 1 { Np::Bare(c) } else { Np::Some(c) }).qty_if((qty > 1).then_some(qty)).plan()
}

/// "I have 3 wheat.": an assertion about what the speaker holds.
pub fn have_plan(c: Concept, qty: u32) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(c)).qty(qty).plan()
}

fn daypart(now: GameTime) -> Daypart {
    match now.hour() {
        5..=10 => Daypart::Morning,
        11..=16 => Daypart::Day,
        17..=20 => Daypart::Evening,
        _ => Daypart::Night,
    }
}

// --- What the resident knows ---------------------------------------------------------------

/// The state key of stock held by a place.
pub fn place_key(kind: Stuff, place: PlaceId) -> StateKey {
    admit::stock_key(kind, place.0 | PLACE_BIT)
}

/// The state key of stock held by a person.
pub fn person_key(kind: Stuff, who: PersonId) -> StateKey {
    admit::stock_key(kind, who.0)
}

fn believed(minds: &know::Minds, who: PersonId, key: StateKey, now: GameTime) -> Option<i32> {
    minds.state(who, key, now).and_then(|v| v.value)
}

/// What a resident's work plans to use at its workplace, as (thing, quantity): one run of the
/// oven for each six loaves eaten in the recent ledger, at least one, at most three. This is the
/// day's expected use, read from the last days' ledger; there is no stored plan to read yet.
pub fn planned_need(living: &Living) -> Vec<(Stuff, u32)> {
    let entries = living.ledger.entries();
    let eaten: u32 = entries[entries.len().saturating_sub(RECENT)..]
        .iter()
        .map(|e| match e {
            Entry::Eaten { kind: Stuff::Loaf | Stuff::Stew, qty, .. } => u32::from(*qty),
            _ => 0,
        })
        .sum();
    let runs = (1 + eaten / 6).min(3);
    Recipe::Bake.info().inputs.iter().map(|&(k, n)| (k, u32::from(n) * runs)).collect()
}

/// A resident at its own workplace sees what lies there; that is how it comes to believe it.
fn perceive(who: PersonId, work: PlaceId, living: &Living, minds: &mut know::Minds, now: GameTime, stock: Option<&Stock>) {
    let kinds = [Stuff::Flour, Stuff::Grain, Stuff::Wood];
    for k in kinds {
        // What lies at the place and what the resident carries is at hand alike.
        let n = match stock {
            Some(s) => s.of(k, Holder::Place(work)) + s.of(k, Holder::Person(who)),
            None => admit::world_stock(&living.things, k, Holder::Place(work)) + admit::world_stock(&living.things, k, Holder::Person(who)),
        };
        let key = place_key(k, work);
        minds.observe_state(who, key, n, now, now, Stability::Mutable);
        minds.resolve_reports(who, key, now);
    }
}

/// How many of the three perceived kinds each holder has, counted in one pass over the things,
/// so that a minute's look does not count the whole world once for every resident. Equal to
/// `admit::world_stock` for those kinds while the things do not change.
pub(crate) struct Stock {
    held: BTreeMap<u32, [u32; 3]>,
    room: BTreeMap<u32, [u32; 3]>,
}

impl Stock {
    const KINDS: [Stuff; 3] = [Stuff::Flour, Stuff::Grain, Stuff::Wood];

    fn count(things: &world::things::Things) -> Stock {
        let mut s = Stock { held: BTreeMap::new(), room: BTreeMap::new() };
        for id in things.ids() {
            let Some(t) = things.get(id) else { continue };
            let Some(k) = Self::KINDS.iter().position(|&k| k == t.kind) else { continue };
            let (map, key) = match things.root(id) {
                world::things::At::Held(p) => (&mut s.held, p.0),
                world::things::At::Room(r, _) => (&mut s.room, r.0),
                _ => continue,
            };
            map.entry(key).or_insert([0; 3])[k] += u32::from(t.qty);
        }
        s
    }

    fn of(&self, kind: Stuff, holder: Holder) -> i32 {
        let Some(k) = Self::KINDS.iter().position(|&x| x == kind) else { return 0 };
        let n = match holder {
            Holder::Person(p) => self.held.get(&p.0),
            Holder::Place(p) => self.room.get(&p.0),
        };
        i32::try_from(n.map_or(0, |a| a[k])).unwrap_or(i32::MAX)
    }
}

/// The stands ordered by place and column, so that who stands within hearing of one is found by
/// a range of columns, not by looking at everybody.
pub(crate) struct Grid {
    v: Vec<(u64, i32, usize)>,
}

impl Grid {
    fn key(place: Option<PlaceId>) -> u64 {
        place.map_or(0, |p| u64::from(p.0) + 1)
    }

    fn build(stands: &[Stand]) -> Grid {
        let mut v: Vec<(u64, i32, usize)> = stands.iter().enumerate().map(|(i, s)| (Self::key(s.place), s.tile.x, i)).collect();
        v.sort_unstable();
        Grid { v }
    }

    /// The indexes of the stands in the same place within `NEAR` columns of `me`.
    fn column(&self, me: &Stand) -> impl Iterator<Item = usize> + '_ {
        let (k, mx) = (Self::key(me.place), me.tile.x);
        let lo = self.v.partition_point(|&(p, x, _)| (p, x) < (k, mx - NEAR));
        self.v[lo..].iter().take_while(move |&&(p, x, _)| p == k && x <= mx + NEAR).map(|&(_, _, i)| i)
    }
}

/// The believed shortages at a workplace: (thing, how many are lacking, evidence). Flour counts
/// the grain that could be milled (two grain to a flour). Unknown stock is no shortage: a resident
/// that has not seen its shelves has nothing to say about them.
pub(crate) fn shortages(who: PersonId, work: PlaceId, living: &Living, minds: &know::Minds, now: GameTime) -> Vec<(Stuff, u32, StateKey)> {
    let mut out = Vec::new();
    for (kind, need) in planned_need(living) {
        let key = place_key(kind, work);
        let Some(own) = believed(minds, who, key, now) else { continue };
        let have = if kind == Stuff::Flour {
            own.max(0) as u32 + believed(minds, who, place_key(Stuff::Grain, work), now).unwrap_or(0).max(0) as u32 / 2
        } else {
            own.max(0) as u32
        };
        if have < need {
            out.push((kind, need - have, key));
        }
    }
    out
}

/// The kind a spoken concept means to a resident who is short of it, with how many it lacks: the
/// first of the kinds the word may mean that the resident believes its workplace lacks.
pub(crate) fn needed_kind(me: PersonId, concept: Concept, g: &Ground, now: GameTime) -> Option<(Stuff, u32)> {
    let l = g.living?;
    let work = g.sim.world().people.get(me.index())?.work;
    let short = shortages(me, work, l, &g.soc.minds, now);
    kinds_for(concept).iter().find_map(|&k| short.iter().find(|s| s.0 == k).map(|s| (k, s.1)))
}

/// The food a resident who carries none and stands in an inn that is not its own takes a price for
/// (packet M7): a customer is short of bread though its workplace is not short of anything.
pub(crate) fn hungry_for(me: PersonId, concept: Concept, g: &Ground) -> Option<Stuff> {
    if !matches!(concept, Concept::Bread | Concept::Food) {
        return None;
    }
    let l = g.living?;
    let world = g.sim.world();
    let here = g.stands.iter().find(|s| s.who == me)?.place?;
    if world.place(here).kind != PlaceKind::Tavern || world.people.get(me.index())?.work == here {
        return None;
    }
    let food = admit::world_stock(&l.things, Stuff::Loaf, Holder::Person(me)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Person(me));
    (food == 0).then_some(Stuff::Loaf)
}
/// The resident believes `o` knows what it holds of `kind` (from seeing or hearing it say so), and
/// has no reason to doubt what `o` reports of stock: the trust is not below four in ten.
pub(crate) fn knows_and_trusted(minds: &know::Minds, who: PersonId, o: PersonId, kind: Stuff) -> bool {
    minds.believes_knows(who, o, person_key(kind, o)).is_some() && minds.trust(who, o, TrustDomain::StockReport).estimate().0 >= Fx::from_ratio(2, 5)
}

fn tile_gap(a: &Stand, b: &Stand) -> i32 {
    (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs())
}

/// Whether a said line from `a` carries to `b`.
fn within(a: &Stand, b: &Stand) -> bool {
    a.place == b.place && tile_gap(a, b) <= NEAR
}

/// The indices of the candidates, best first: by score, then by tie draw, then by id.
fn scores_order(cands: &[Candidate], scores: &[Fx], ties: &[u64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..cands.len()).collect();
    order.sort_by(|&a, &b| scores[b].cmp(&scores[a]).then(ties[a].cmp(&ties[b])).then(cands[a].id.cmp(&cands[b].id)));
    order
}

/// The candidate that is taken from this order: the first that is silence, or that scores above
/// zero. Silence is always there, so there is always one.
fn chosen(cands: &[Candidate], order: &[usize], scores: &[Fx]) -> usize {
    order.iter().copied().find(|&i| cands[i].kind.silent() || scores[i] > Fx::ZERO).unwrap_or(0)
}

impl Life {
    /// Once a game minute each awake resident looks at what it knows and needs and, if something
    /// matters enough and is allowed, says it. Called from the tick in organic mode only.
    pub(crate) fn motive_tick(&mut self, cx: &mut Ctx) {
        if self.mute {
            return;
        }
        let now = cx.sim.now();
        self.chat.motives_mut().off_grid = !now.0.is_multiple_of(LOOK);
        if !now.0.is_multiple_of(LOOK) || now < self.chat.motives().next_look || self.living.is_none() {
            return;
        }
        self.chat.motives_mut().next_look = now.plus(LOOK);
        let mut woken = self.attention.is_some().then(|| self.learn_wakes());
        self.learn_heard(cx);
        let stands = self.chat_stands(cx.sim);
        if let Some(w) = woken.as_mut() {
            self.other_wakes(w, &stands, cx);
        }
        self.settle_spoken(&stands, cx);
        self.release_due(&stands, cx);
        self.floor_look(cx);
        let stock = self.living.as_ref().map(|l| Stock::count(&l.things));
        let grid = Grid::build(&stands);
        if now.hour() == FEEL_HOUR && now.minute() == 0 {
            self.feel_shortages(cx);
        }
        self.customer_visits(cx);
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            if let (Some(a), Some(w)) = (self.attention.as_mut(), woken.as_ref()) {
                let tile = stands.get(i).map_or(a.focus(), |s| s.tile);
                let in_talk = self.wait.as_ref().is_some_and(|t| t.who == who);
                if !a.attends(who, tile, in_talk, now, w[i]) {
                    // The turn is not taken; what the resident perceived since it last spoke is still settled.
                    self.resolve_predictions(who, now);
                    continue;
                }
            }
            self.resident_turn(who, &stands, &grid, stock.as_ref(), cx);
        }
    }

    /// Who the news of this look woke (packet 7S1): those told, reported to, or who saw a sale, a
    /// promise or a gift. Read before the news is applied.
    fn learn_wakes(&self) -> Vec<bool> {
        let mut w = vec![false; self.folk];
        let mut wake = |p: PersonId| {
            if let Some(slot) = w.get_mut(p.index()) {
                *slot = true;
            }
        };
        for l in &self.chat.motives().learn {
            match *l {
                Learn::Told { who, .. } | Learn::Reported { who, .. } => wake(who),
                Learn::Sold { buyer, seller, .. } => {
                    wake(buyer);
                    wake(seller);
                }
                Learn::Kept { holder, .. } => wake(holder),
                Learn::Gift { receiver, .. } => wake(receiver),
            }
        }
        w
    }

    /// The rest of the wakes: anyone within hearing of a line said since the last look, anyone
    /// whose tension is high, and everyone while the town is in trouble.
    fn other_wakes(&self, w: &mut [bool], stands: &[Stand], cx: &Ctx) {
        let now = cx.sim.now();
        let Some(a) = self.attention.as_ref() else { return };
        if cx.sim.trouble().is_some() {
            w.iter_mut().for_each(|x| *x = true);
            return;
        }
        let heard: Vec<&Stand> = self.chat.motives().last_said.iter().filter(|(_, &t)| now.since(t) <= LOOK).filter_map(|(&id, _)| stands.get(id as usize)).collect();
        for (i, slot) in w.iter_mut().enumerate() {
            if *slot {
                continue;
            }
            let who = PersonId(i as u32);
            let me = stands.get(i);
            *slot = cx.sim.tension(who).level() >= a.config().tense || me.is_some_and(|m| heard.iter().any(|s| s.who != who && within(s, m)));
        }
    }

    /// A shortage felt (packet 2S8), once each morning: a person who is hungry, and a cook whose
    /// shelves lack a good it needs, have their tension raised by `drive::shortage_tension`. What a
    /// person then says and does is chosen from the same tension and need by the rules below.
    fn feel_shortages(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let Some(l) = self.living.as_ref() else { return };
        let world = cx.sim.world();
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let mut felt: Vec<(PersonId, u8, bool)> = Vec::new();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            let work = jobs[i];
            let lacking = world.place(work).kind == PlaceKind::Tavern && cook_of(world, &jobs, work) == Some(who) && !shortages(who, work, l, &cx.soc.minds, now).is_empty();
            let hunger = l.hunger(who);
            if hunger >= HUNGRY || lacking {
                felt.push((who, hunger, lacking));
            }
        }
        for (who, hunger, lacking) in felt {
            let t = cx.sim.tension(who);
            cx.sim.set_tension(who, crate::drive::shortage_tension(t, hunger, lacking));
            self.chat.motives_mut().tally.felt += 1;
        }
    }

    /// Customers (packet M7): a resident at its work who is hungry, has coins and carries no food
    /// walks to the inn in working hours to buy bread; the visit ends by itself after a while. A
    /// visit is an errand whose deadline ends in seven seconds (a tag that stays in the sim's own
    /// state, so nothing new needs hashing), and the draw is a function of the day and the hour.
    fn customer_visits(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let Some(l) = self.living.as_ref() else { return };
        let world = cx.sim.world();
        let seed = world.params.seed;
        let inns: Vec<PlaceId> = world.places.iter().filter(|p| p.kind == PlaceKind::Tavern).map(|p| p.id).collect();
        if inns.is_empty() {
            return;
        }
        let tagged = |until: GameTime| until.0 % GameTime::MINUTE == VISIT_TAG;
        let hour = now.hour();
        let farms: Vec<PlaceId> = world.places.iter().filter(|p| p.kind == PlaceKind::Farm).map(|p| p.id).collect();
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let mut trade: Vec<(PersonId, PlaceId)> = Vec::new();
        let mut send: Vec<(PersonId, PlaceId)> = Vec::new();
        let mut end: Vec<PersonId> = Vec::new();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            if let Some(e) = cx.sim.errand(who) {
                let asked = self.chat.motives().by_motive.get(&(who.0, Motive::Hunger.slot())).map(|&t| now.since(t));
                let inside = matches!(e.goal, sim::Goal::Place(p) if cx.sim.bodies()[i].inside == Some(p));
                if tagged(e.until) && (e.until.0 <= now.0 + 2 * GameTime::MINUTE || (inside && asked.is_some_and(|s| (VISIT_AFTER..VISIT_GAP).contains(&s)))) {
                    end.push(who);
                }
                continue;
            }
            if self.chat.motives().by_motive.get(&(who.0, Motive::Hunger.slot())).is_some_and(|&t| now.since(t) < VISIT_GAP) {
                continue;
            }
            let work = world.person(who).work;
            // A cook whose shelves lack grain goes to the farms for it, before any other errand (packet 2S8).
            if (VISIT_FROM..VISIT_TO).contains(&hour) && !asleep(cx.sim, who) && cx.sim.bodies()[i].activity == Activity::Work && world.place(work).kind == PlaceKind::Tavern && cook_of(world, &jobs, work) == Some(who) {
                let lacks = shortages(who, work, l, &cx.soc.minds, now).iter().any(|s| matches!(s.0, Stuff::Flour | Stuff::Grain));
                let from = world.place(work).entry;
                if let (true, Some(&farm)) = (lacks, farms.iter().filter(|&&p| !cx.sim.avoids(who, p)).min_by_key(|&&p| (from.steps_to(world.place(p).entry), p.0))) {
                    if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5452, now.day() * 24 + u64::from(hour), HUNGRY_ODDS) == 0 {
                        trade.push((who, farm));
                        continue;
                    }
                }
            }
            // A hungry resident goes to the inn for a meal three times as often as another (packet 2S8).
            let hungry = l.hunger(who) >= HUNGRY;
            let busy = cx.sim.bodies()[i].activity != Activity::Work;
            if !(VISIT_FROM..VISIT_TO).contains(&hour) || asleep(cx.sim, who) || busy || !self.plans[i].is_empty() || self.hunts.iter().any(|h| h.who == who) {
                continue;
            }
            if inns.contains(&work) || l.ledger.coins(crate::ledger::Account::Person(who)) < MEAL_PRICE {
                continue;
            }
            if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5649, now.day() * 24 + u64::from(hour), if hungry { HUNGRY_ODDS } else { VISIT_ODDS }) != 0 {
                continue;
            }
            let from = world.place(work).entry;
            let Some(&inn) = inns.iter().filter(|&&p| !cx.sim.avoids(who, p)).min_by_key(|&&p| (from.steps_to(world.place(p).entry), p.0)) else { continue };
            // It carries no food already, and the inn has bread on its counter.
            let food = admit::world_stock(&l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Person(who));
            if food > 0 || admit::world_stock(&l.things, Stuff::Loaf, Holder::Place(inn)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Place(inn)) < 2 {
                continue;
            }
            send.push((who, inn));
            if hungry {
                self.chat.motives_mut().tally.seeks += 1;
            }
        }
        for who in end {
            cx.sim.end_errand(who);
        }
        for (who, inn) in send {
            cx.sim.send(who, sim::Goal::Place(inn), now.plus(VISIT_FOR + VISIT_TAG));
        }
        for (who, farm) in trade {
            self.chat.motives_mut().tally.trades += 1;
            cx.sim.send(who, sim::Goal::Place(farm), now.plus(TRADE_FOR + VISIT_TAG));
        }
    }

    /// Promises and loans said in speech (packet L5): the residents who took part open a prediction
    /// of each as it is said; at every look each is judged from the world, and only those who saw
    /// it end have it resolved and, for the word of another, their trust in it moved.
    pub(crate) fn settle_spoken(&mut self, stands: &[Stand], cx: &mut Ctx) {
        if self.chat.motives().spoken().is_empty() {
            return;
        }
        let now = cx.sim.now();
        for c in self.chat.motives_mut().spoken_mut().take_fresh() {
            self.open_commitment_predictions(&c, cx.soc);
        }
        let Some(living) = self.living.as_ref() else { return };
        let folk = self.folk;
        let awake = |p: PersonId| p.index() >= folk || !asleep(cx.sim, p);
        let place = |p: PersonId| stands.iter().find(|s| s.who == p).copied();
        let near = |a: PersonId, b: PersonId| match (place(a), place(b)) {
            (Some(x), Some(y)) => x.place == y.place && (x.tile.x - y.tile.x).abs().max((x.tile.y - y.tile.y).abs()) <= SIGHT_TILES,
            _ => false,
        };
        let seen = self.chat.motives_mut().spoken_mut().settle(now, living, &awake, &near);

        for n in seen {
            if n.observer != n.about && n.observer.index() < folk {
                cx.soc.minds.note_promise(n.observer, n.about, n.kept, now);
            }
        }
    }

    /// Applies what was heard and seen since the last look to the residents' beliefs: a told state
    /// is learnt with the teller as its source; a sale is looked at by both sides.
    fn learn_heard(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        for l in std::mem::take(&mut self.chat.motives_mut().learn) {
            match l {
                Learn::Told { who, teller, key, value, at } => {
                    cx.soc.minds.hear_state(who, Some(teller), key, value, at, now, Stability::Mutable);
                    // 5S9: the listener now believes the teller believes the teller's own source knows it.
                    if self.nested {
                        let source = cx.soc.minds.state_accounts(teller, key, now).first().and_then(|v| v.teller);
                        if let Some(r) = source.filter(|&r| r != who && r != teller) {
                            cx.soc.minds.note_chain(who, &[teller, r], key, now);
                        }
                    }
                    if value.is_some() && thing_of_key(key).is_some() {
                        let m = self.chat.motives_mut();
                        m.told.insert((who.0, key.kind, key.subject), ToldOf { teller, at: now });
                        while m.told.len() > KEEP {
                            m.told.pop_first();
                        }
                    }
                }
                Learn::Sold { buyer, seller, kind, qty, carried } => {
                    let Some(living) = self.living.as_ref() else { continue };
                    if buyer.index() < self.folk {
                        let work = cx.sim.world().person(buyer).work;
                        perceive(buyer, work, living, &mut cx.soc.minds, now, None);
                    }
                    for who in [buyer, seller].into_iter().filter(|w| w.index() < self.folk) {
                        let n = admit::world_stock(&living.things, kind, Holder::Person(who));
                        cx.soc.minds.observe_state(who, person_key(kind, who), n, now, now, Stability::Mutable);
                        cx.soc.minds.resolve_reports(who, person_key(kind, who), now);
                    }
                    // The buyer saw what the seller held before handing it over: what was said of
                    // that stock is checked against it.
                    if buyer.index() < self.folk {
                        let was = admit::world_stock(&living.things, kind, Holder::Person(seller)) + if carried { qty as i32 } else { 0 };
                        let key = person_key(kind, seller);
                        cx.soc.minds.observe_state(buyer, key, was, now, now, Stability::Mutable);
                        cx.soc.minds.resolve_reports(buyer, key, now);
                        // ... and then what it gave: the buyer's own view of the seller's stock is the remainder.
                        if carried {
                            let left = was - qty as i32;
                            cx.soc.minds.observe_state(buyer, key, left, now, now, Stability::Mutable);
                            cx.soc.minds.resolve_reports(buyer, key, now);
                        }
                    }
                }
                Learn::Reported { who, reporter, key, value, at } => {
                    cx.soc.minds.note_report_heard(who, reporter, TrustDomain::StockReport, key, value, at, now);
                    cx.soc.minds.note_heard_say(who, reporter, OtherClaim::Knows(key), now);
                }
                Learn::Kept { holder, about, kept } => {
                    cx.soc.minds.note_promise(holder, about, kept, now);
                }
                Learn::Gift { receiver, giver, liking, suspicion, at } => {
                    if liking != 0 {
                        cx.soc.minds.adjust(receiver, giver, 0, liking.clamp(-100, 100) as i16, 0);
                    }
                    if suspicion > 0 {
                        let level = self.chat.motives().suspicion(receiver, giver, now) + suspicion;
                        self.chat.motives_mut().suspicion.insert((receiver.0, giver.0), (level.min(100), at.max(now)));
                    }
                }
            }
        }
    }

    /// One resident's turn: perceive, build the candidates, rank them, say the first that may be said.
    fn resident_turn(&mut self, who: PersonId, stands: &[Stand], grid: &Grid, stock: Option<&Stock>, cx: &mut Ctx) {
        let now = cx.sim.now();
        let snap = self.snap(who, Reader::Motive, cx);
        self.resolve_predictions(who, now); // L1: settle what the resident perceived since it spoke
        if snap.asleep || self.living.as_ref().is_some_and(|l| l.is_gone(who)) {
            return;
        }
        let silent_for = {
            let m = self.chat.motives();
            m.last_said.get(&who.0).map_or(u64::MAX / 2, |&t| now.since(t))
        };
        if self.chat.replying(who) {
            return;
        }
        if silent_for < RATE || self.chat.motives().sched.waiting_for(who) {
            return;
        }
        let Some(me) = stands.get(who.index()).filter(|s| s.who == who).or_else(|| stands.iter().find(|s| s.who == who)).copied() else { return };
        let (busy, working) = (snap.busy, snap.working);
        let work = cx.sim.world().person(who).work;
        if let Some(l) = self.living.as_ref() {
            if me.place == Some(work) {
                perceive(who, work, l, &mut cx.soc.minds, now, stock);
            }
        }
        let heads_on = self.minds.as_ref().is_some_and(|m| m.heads_on(who));
        let cands = self.candidates(who, &me, stands, grid, heads_on, working, cx);
        let state = |c: &Candidate| ScoreState {
            silent_for,
            since_motive: self.chat.motives().by_motive.get(&(who.0, tag(c))).map(|&t| now.since(t)),
            working,
            repeats: self.chat.motives().repeat_state(who, c, now).0,
            blocked: self.chat.motives().repeat_state(who, c, now).1,
        };
        let seed = cx.sim.world().params.seed;
        let rule: Vec<Fx> = cands.iter().map(|c| score(c, &state(c))).collect();
        // A variant for another listener shares the tie draw of the candidate it varies.
        let ties: Vec<u64> = cands.iter().map(|c| draw(seed, stream::TALK, who.0 as u64, SALT ^ u64::from(c.alt_of.unwrap_or(c.id)), now.0)).collect();
        // What the rules alone would take: the variants are not theirs to consider.
        let rules_view: Vec<Fx> = cands.iter().zip(&rule).map(|(c, &s)| if c.alt_of.is_some() { Fx::from_int(-1000) } else { s }).collect();
        let mut acting = rules_view.clone();
        let mut delays = vec![0u64; cands.len()];
        // A decision is live when something could be said that is not held back by its cooldown.
        let live = cands.iter().zip(&rule).any(|(c, &r)| !c.kind.silent() && r > Fx::from_int(-50));
        // The context of this decision, built and fingerprinted; the decision does not read it yet (3S6).
        // Only a live decision has one: a look with nothing to say, or only held back by a cooldown, builds none.
        let print = live.then(|| {
            let m = self.chat.motives();
            let asked = m.asks_by(who, now);
            let suspicion = |o: PersonId| m.suspicion(who, o, now);
            let input = crate::context::Input {
                me: who,
                now,
                sim: &*cx.sim,
                soc: &*cx.soc,
                living: self.living.as_ref(),
                projects: &self.projects,
                stands,
                facing: None,
                heard: &[],
                quotes: &[],
                spoken: m.spoken().all(),
                asked: &asked,
                suspicion: &suspicion,
                silence: silent_for,
                cooldown: RATE.saturating_sub(silent_for),
                candidates: &cands,
            };
            crate::context::decide(&input)
        });
        let mut picks: Option<(lingua::mcl::Context, Option<[u8; 4]>)> = None;
        if heads_on && live {
            let feats: Vec<Feats> = cands.iter().map(|c| self.features(&snap, &me, stands, c, &state(c), cx)).collect();
            let per = self.minds.as_mut().expect("heads on").head_scores(who, &feats, now.day() as u32);
            self.remember_candidates(who, &cands, &feats, &per); // L1: what the heads saw, for the line's prediction
            let m = self.minds.as_ref().expect("heads on");
            let full: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, None)).collect();
            let key = |scores: &[Fx]| {
                let i = chosen(&cands, &scores_order(&cands, scores, &ties), scores);
                (cands[i].kind, cands[i].target)
            };
            let net_key = key(&full);
            if m.points_speech() {
                // 5S3: the heads point over the context of this decision; counted, never taken.
                let mm = self.chat.motives();
                let asked = mm.asks_by(who, now);
                let suspicion = |o: PersonId| mm.suspicion(who, o, now);
                let ctx = crate::context::build(&crate::context::Input {
                    me: who,
                    now,
                    sim: &*cx.sim,
                    soc: &*cx.soc,
                    living: self.living.as_ref(),
                    projects: &self.projects,
                    stands,
                    facing: None,
                    heard: &[],
                    quotes: &[],
                    spoken: mm.spoken().all(),
                    asked: &asked,
                    suspicion: &suspicion,
                    silence: silent_for,
                    cooldown: RATE.saturating_sub(silent_for),
                    candidates: &cands,
                });
                let r = &cands[chosen(&cands, &scores_order(&cands, &rules_view, &ties), &rules_view)];
                let rules_took = (!r.kind.silent()).then(|| [crate::context::motive_code(r.motive), r.urgency, r.relevance, r.expected_cost]);
                picks = Some((ctx, rules_took));
            }
            let mut differs = [false; HEADS];
            for (h, d) in differs.iter_mut().enumerate() {
                let without: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, Some(h))).collect();
                *d = key(&without) != net_key;
            }
            let net_vs_rules = key(&rules_view) != net_key;
            let decide = m.heads_decide();
            // The floor head: a line it holds back waits a few minutes before it is looked at again.
            for (i, p) in per.iter().enumerate() {
                let f = p[mind::heads::Head::Floor as usize];
                delays[i] = if f < Fx::ZERO { GameTime::MINUTE * (1 + (((-f.0) as u64 * 3) >> 16)) } else { 0 };
            }
            self.minds.as_mut().expect("heads on").note_heads(differs, net_vs_rules);
            if let Some((ctx, rules_took)) = picks.take() {
                self.minds.as_mut().expect("heads on").note_pick(who, &ctx, rules_took);
            }
            if decide {
                acting = full;
            }
        }
        if let Some(p) = print {
            let m = self.chat.motives_mut();
            m.last_print = p;
            m.prints += 1;
        }
        let schedule = heads_on && self.minds.as_ref().is_some_and(|m| m.heads_decide());
        let order = scores_order(&cands, &acting, &ties);
        for i in order {
            let (s, c) = (acting[i], &cands[i]);
            if c.kind.silent() {
                if c.kind == CandKind::Wait {
                    self.chat.motives_mut().tally.silent += 1;
                }
                return;
            }
            if s <= Fx::ZERO {
                continue;
            }
            if busy {
                self.chat.motives_mut().tally.deferred += 1;
                continue;
            }
            if schedule {
                if self.proposable(who, c, cx) && self.chat.motives_mut().sched.propose(who, c.clone(), now, delays[i]).is_some() {
                    return;
                }
            } else if self.say_candidate(who, &me, c, cx) {
                return;
            }
        }
    }

    /// Whether the line's assertion, if it makes one, is admitted from the resident's own beliefs.
    fn proposable(&mut self, who: PersonId, c: &Candidate, cx: &Ctx) -> bool {
        let Some(p) = c.plan.as_ref() else { return false };
        let view = SpeakerView { minds: &cx.soc.minds, who, now: cx.sim.now() };
        let admission = admit::admit(p, c.claim(), &view, &c.intent);
        if let Admission::Refused(_) = admission {
            self.chat.motives_mut().tally.refused += 1;
            return false;
        }
        true
    }

    /// The features of a candidate for the decision heads, each from where the registry says.
    fn features(&self, snap: &Snapshot, me: &Stand, stands: &[Stand], c: &Candidate, st: &ScoreState, cx: &Ctx) -> Feats {
        let (who, now) = (snap.who, cx.sim.now());
        let pct = |v: u8| Fx(i32::from(v.min(100)) * 65536 / 100);
        let signed = |v: i8| Fx(i32::from(v) * 65536 / 100);
        let kind = match c.kind {
            CandKind::ExpressNeed | CandKind::AskMissing | CandKind::Negotiate | CandKind::Mutter => at::KIND_NEED,
            CandKind::Answer | CandKind::Volunteer | CandKind::Help | CandKind::Decline => at::KIND_REPLY,
            CandKind::Greet | CandKind::Suggest | CandKind::Leave | CandKind::Tell | CandKind::Remark | CandKind::Thank | CandKind::LookingForMe => at::KIND_SOCIAL,
            CandKind::Wait | CandKind::KeepWorking | CandKind::Withhold => at::KIND_SILENT,
        };
        let mut f = Feats::new().set(kind, Fx::ONE);
        if c.kind.silent() {
            return f;
        }
        f = f.set(at::URGENCY, pct(c.urgency)).set(at::RELEVANCE, pct(c.relevance)).set(at::COST, pct(c.expected_cost));
        f = match snap.hunger {
            Some(h) => f.set(at::HUNGER, pct(h)),
            None => f.unknown(at::HUNGER),
        };
        let awake = (now.hour() as i32 + 24 - 6) % 24;
        f = f.set(at::FATIGUE, Fx::from_ratio(awake.min(16), 16));
        f = match snap.affect {
            Some(a) => f.set(at::AFFECT, a.valence),
            None => f.unknown(at::AFFECT),
        };
        f = f.set(at::SINCE_LAST, Fx::from_ratio(st.silent_for.min(GameTime::HOUR) as i32, GameTime::HOUR as i32));
        let cool = cooldown_of(c);
        let mut cooling = Fx::ZERO;
        if let (Some(since), true) = (st.since_motive, cool > 0) {
            if since < cool {
                cooling = Fx::from_ratio((cool - since) as i32, cool as i32);
            }
        }
        // Having said the same thing lately weighs with the cooldown on the inhibit head: one
        // quarter for each time, whole when it would only repeat.
        let said = if st.blocked { Fx::ONE } else { Fx::from_ratio(i32::from(st.repeats.min(4)), 4) };
        if cooling > Fx::ZERO || said > Fx::ZERO {
            f = f.set(at::COOLDOWN, if said > cooling { said } else { cooling });
        }
        let SpeechTarget::Person(o) = c.target else {
            return f.unknown(at::LIKING).unknown(at::FAMILIAR).unknown(at::TRUST).unknown(at::COMPETENCE).unknown(at::AVAILABLE).unknown(at::NEARNESS);
        };
        let r = cx.soc.minds.relation(who, o);
        // Trust in what they report of stock, once checked, counts with the general trust.
        let reports = cx.soc.minds.trust(who, o, TrustDomain::StockReport);
        let trust = if reports.successes + reports.failures > 0 {
            Fx((signed(r.trust).0 + (reports.estimate().0 - Fx(1 << 15)).0 * 2) / 2).clamp(-Fx::ONE, Fx::ONE)
        } else {
            signed(r.trust)
        };
        f = f.set(at::LIKING, signed(r.liking)).set(at::FAMILIAR, pct(r.familiarity)).set(at::TRUST, trust);
        // What the resident believes the person holds of the thing the line is about.
        let thing = match c.motive {
            Motive::Shortage(k) => Some(k),
            Motive::Hunger => Some(Stuff::Loaf),
            _ => None,
        };
        f = match thing.and_then(|k| believed(&cx.soc.minds, who, person_key(k, o), now)) {
            Some(n) => f.set(at::COMPETENCE, if n > 0 { Fx::ONE } else { -Fx::ONE }),
            // No view of their stock, but they are believed to know it (and trusted): a half step.
            None if thing.is_some_and(|k| knows_and_trusted(&cx.soc.minds, who, o, k)) => f.set(at::COMPETENCE, Fx(1 << 15)),
            None => f.unknown(at::COMPETENCE),
        };
        f = if o.index() < self.folk {
            let busy = cx.sim.errand(o).is_some() || cx.sim.bodies()[o.index()].activity == Activity::Errand;
            f.set(at::AVAILABLE, if asleep(cx.sim, o) || busy { Fx::ZERO } else { Fx::ONE })
        } else {
            f.unknown(at::AVAILABLE)
        };
        match stands.iter().find(|s| s.who == o) {
            Some(t) if within(me, t) => f.set(at::NEARNESS, Fx::from_ratio(NEAR + 1 - tile_gap(me, t), NEAR + 1)),
            _ => f.unknown(at::NEARNESS),
        }
    }

    /// The facts of the moment a pending line is checked against before it goes out.
    fn facts_for(&mut self, p: &crate::scheduler::Pending, stands: &[Stand], cx: &mut Ctx) -> Facts {
        let now = cx.sim.now();
        let who = p.speaker;
        let c = &p.cand;
        let me = stands.iter().find(|s| s.who == who).copied();
        let present = me.is_some() && !asleep(cx.sim, who);
        let free = cx.sim.errand(who).is_none() && cx.sim.bodies()[who.index()].activity != Activity::Errand;
        let hearers: Vec<PersonId> = match me {
            Some(m) => {
                let mut v: Vec<(i32, PersonId)> = stands
                    .iter()
                    .filter(|s| s.who != who && within(&m, s))
                    .filter(|s| s.who.index() >= self.folk || !asleep(cx.sim, s.who))
                    .map(|s| (tile_gap(&m, s), s.who))
                    .collect();
                v.sort();
                v.into_iter().map(|(_, w)| w).collect()
            }
            None => Vec::new(),
        };
        let target = match c.target {
            SpeechTarget::Person(o) => Some(o),
            _ => None,
        };
        let near = match target {
            Some(o) => hearers.contains(&o),
            None => me.is_some(),
        };
        let supported = match c.plan.as_ref() {
            Some(plan) => {
                let view = SpeakerView { minds: &cx.soc.minds, who, now };
                !matches!(admit::admit(plan, c.claim(), &view, &c.intent), Admission::Refused(_))
            }
            None => false,
        };
        let relevant = match (c.motive, self.living.as_ref()) {
            (Motive::Shortage(_), _) if matches!(c.kind, CandKind::Thank | CandKind::Remark) => true,
            (Motive::Hunger, _) if tag(c) == 0x21 => true,
            (Motive::Shortage(k), Some(l)) => {
                let work = cx.sim.world().person(who).work;
                shortages(who, work, l, &cx.soc.minds, now).iter().any(|s| s.0 == k)
            }
            (Motive::Hunger, Some(l)) => l.hunger(who) >= HUNGRY,
            (Motive::Greeting, _) if c.kind == CandKind::Greet => target.is_none_or(|o| self.chat.motives().may_greet(who, o, now)),
            (Motive::Shortage(_) | Motive::Hunger, None) => false,
            _ => true,
        };
        let spoke_since = self.chat.motives().last_said.get(&who.0).is_some_and(|&t| t >= p.proposed_at);
        let other = hearers.iter().copied().find(|&h| Some(h) != target);
        Facts { present, free, near, supported, relevant, spoke_since, other }
    }

    /// Looks again at every scheduled line whose time has come: each is revalidated against the
    /// world as it is now and goes out, is given to another listener, or is dropped with a reason.
    fn release_due(&mut self, stands: &[Stand], cx: &mut Ctx) {
        let now = cx.sim.now();
        // Bounded: a replanned line is due at once but is replanned at most once.
        for _ in 0..4 * KEEP {
            let Some(p) = self.chat.motives().sched.next_due(now) else { return };
            let facts = self.facts_for(&p, stands, cx);
            match self.chat.motives_mut().sched.revalidate(p.id, &facts, now) {
                Some(Verdict::Emit) => {
                    let sent = match stands.iter().find(|s| s.who == p.speaker).copied() {
                        Some(me) => self.say_candidate(p.speaker, &me, &p.cand, cx),
                        None => false,
                    };
                    self.chat.motives_mut().sched.finish(p.id, sent, now);
                }
                Some(Verdict::Replanned(_)) | Some(Verdict::Cancelled(_)) => {}
                None => return,
            }
        }
    }

    /// Every legal thing the resident could say or do now. Silence is always among them.
    #[allow(clippy::too_many_arguments)]
    fn candidates(&mut self, who: PersonId, me: &Stand, stands: &[Stand], grid: &Grid, variants: bool, working: bool, cx: &mut Ctx) -> Vec<Candidate> {
        let now = cx.sim.now();
        let mut out = vec![Candidate { id: 0, kind: CandKind::Wait, target: SpeechTarget::SelfTalk, motive: Motive::Question, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None }];
        let push = |c: Candidate, out: &mut Vec<Candidate>| {
            let mut c = c;
            c.id = out.len() as u16;
            out.push(c);
        };
        if cx.sim.bodies()[who.index()].activity == Activity::Work {
            push(Candidate { kind: CandKind::KeepWorking, ..out[0].clone() }, &mut out);
        }
        // Who stands within hearing, nearest first, awake residents and visitors alike.
        let mut near: Vec<(i32, PersonId)> = grid
            .column(me)
            .map(|i| &stands[i])
            .filter(|s| s.who != who && within(me, s))
            .filter(|s| s.who.index() >= self.folk || !asleep(cx.sim, s.who))
            .map(|s| (tile_gap(me, s), s.who))
            .collect();
        near.sort();
        let world = cx.sim.world();
        let living = self.living.as_ref();
        let work = world.person(who).work;
        // A believed shortage at the workplace, for the one who cooks there.
        if let Some(l) = living {
            let cook = world.place(work).kind == PlaceKind::Tavern && {
                let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
                cook_of(world, &jobs, work) == Some(who)
            };
            if cook {
                if let Some(&(_, first)) = near.first() {
                    for (kind, lacking, key) in shortages(who, work, l, &cx.soc.minds, now) {
                        let Some(word) = concept_of(kind) else { continue };
                        // Whom to ask: the nearest not already asked, and answered, for the same lack. When
                        // everyone near has been, the need stands unmet and is recorded, not asked again.
                        // One believed to know the answer, and trusted to say, comes first.
                        let open = |o: PersonId| !self.chat.motives().blocked(who, o, kind, lacking, now);
                        let pick = near.iter().find(|&&(_, o)| open(o) && knows_and_trusted(&cx.soc.minds, who, o, kind)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
                        let Some(&(_, to)) = pick else {
                            self.chat.motives_mut().note_unmet(who, first, kind, now);
                            continue;
                        };
                        // Evidence older than a day presses less.
                        let stale = cx.soc.minds.evidence_age(who, key, now).is_some_and(|a| a.since_held > GameTime::DAY);
                        push(
                            Candidate {
                                id: 0,
                                kind: CandKind::ExpressNeed,
                                target: SpeechTarget::Person(to),
                                motive: Motive::Shortage(kind),
                                evidence: Some(key),
                                expected_cost: 5,
                                urgency: if stale { 40 } else { 70 },
                                relevance: 80,
                                plan: Some(need_plan(word, lacking)),
                               
                                intent: Intent::Sincere,
                                alt_of: None,
                            },
                            &mut out,
                        );
                    }
                }
            }
            // Hunger asks for food: to one believed to hold bread when any is near (packet 2S8). Each
            // person is asked once a day (docs/lingua.md 3S8e: wait a day, ask again), and one believed
            // to hold none is not asked; when no one is open the need stands unmet and is recorded.
            let hungry = l.hunger(who) >= HUNGRY;
            let loaves = |o: PersonId| believed(&cx.soc.minds, who, person_key(Stuff::Loaf, o), now);
            let open = |o: PersonId| !self.chat.motives().asked(who, o, Stuff::Loaf).is_some_and(|a| a.at.day() == now.day()) && loaves(o) != Some(0);
            let holder = near.iter().find(|&&(_, o)| open(o) && loaves(o).is_some_and(|n| n > 0)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
            if hungry && holder.is_none() {
                if let Some(&(_, first)) = near.first() {
                    self.chat.motives_mut().note_unmet(who, first, Stuff::Loaf, now);
                }
            }
            if let (Some(&(_, to)), true) = (holder, hungry) {
                push(
                    Candidate {
                        id: 0,
                        kind: CandKind::ExpressNeed,
                        target: SpeechTarget::Person(to),
                        motive: Motive::Hunger,
                        evidence: None,
                        expected_cost: 5,
                        urgency: l.hunger(who),
                        relevance: 80,
                        plan: Some(need_plan(Concept::Bread, 1)),
                       
                        intent: Intent::Sincere,
                        alt_of: None,
                    },
                    &mut out,
                );
            }
        }
        // A customer at the inn asks the one who sells there for bread (packet M7).
        if let (Some(l), Some(here)) = (living, me.place) {
            if world.place(here).kind == PlaceKind::Tavern && world.place(here).id != work && l.ledger.coins(crate::ledger::Account::Person(who)) >= MEAL_PRICE {
                let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
                let seller = crate::living::seller_of(world, &jobs, here);
                let food = admit::world_stock(&l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Person(who));
                if let (Some(to), 0) = (seller.filter(|s| near.iter().any(|n| n.1 == *s)), food) {
                    push(
                        Candidate {
                            id: 0,
                            kind: CandKind::ExpressNeed,
                            target: SpeechTarget::Person(to),
                            motive: Motive::Hunger,
                            evidence: None,
                            expected_cost: 5,
                            urgency: 70,
                            relevance: 85,
                            plan: Some(need_plan(Concept::Bread, 1)),
                           
                            intent: Intent::Sincere,
                            alt_of: None,
                        },
                        &mut out,
                    );
                }
            }
        }
        // A need heard lately from someone liked, and the thing in hand.
        self.volunteer_candidates(who, cx, &mut |c| push(c, &mut out));
        // Greet the person known and near, once a day for the pair; a pair that greeted yesterday
        // takes it for granted on about half the days (packet M5).
        let best = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk && self.chat.motives().may_greet(who, o, now))
            .filter(|&&(_, o)| {
                let habit = self.chat.motives().greeted_yesterday(who, o, now);
                let (a, b) = (who.0.min(o.0), who.0.max(o.0));
                !habit || draw_below(self.seed, stream::TALK, u64::from(a), SALT ^ 0x4752 ^ u64::from(b) << 8, u64::from(now.day() as u32), 2) == 0
            })
            .map(|&(gap, o)| (cx.soc.minds.relation(who, o), gap, o))
            .filter(|(r, _, _)| r.familiarity >= 20 && r.liking >= 0)
            .max_by_key(|(r, gap, o)| (r.familiarity, std::cmp::Reverse(*gap), std::cmp::Reverse(o.0)));
        if let Some((r, _, o)) = best {
            push(
                Candidate {
                    id: 0,
                    kind: CandKind::Greet,
                    target: SpeechTarget::Person(o),
                    motive: Motive::Greeting,
                    evidence: None,
                    expected_cost: 12,
                    urgency: 30,
                    relevance: 40 + r.familiarity / 2,
                    plan: Some(Say::bare(Act::Greet).plan()),
                   
                    intent: Intent::Sincere,
                    alt_of: None,
                },
                &mut out,
            );
        }
        self.murmur_candidates(who, me, &near, working, cx, &mut |c| push(c, &mut out));
        // The player's claims about themself (masterplan 4S7): passed on as heard to a liked townsman, said back to
        // the player as heard, and an open question to a player of whom nothing is held.
        self.player_candidates(who, &near, working, cx, &mut |c| push(c, &mut out));
        // With the decision heads on, the same need can be put to each of the nearest few people:
        // whom to ask is then for the recipient head, not for the order of standing.
        if variants {
            let first = near.first().map(|&(_, o)| o);
            let bases: Vec<Candidate> = out.iter().filter(|c| c.kind == CandKind::ExpressNeed && c.target == SpeechTarget::Person(first.unwrap_or(who))).cloned().collect();
            for b in bases {
                for &(_, o) in near.iter().skip(1).take(VARIANTS) {
                    push(Candidate { target: SpeechTarget::Person(o), alt_of: Some(b.id), ..b.clone() }, &mut out);
                }
            }
        }
        out
    }

    /// What a resident has to say besides asking and offering (packet M4), each from what only it
    /// has: an unmet need said into the air; news of what it saw at its work, to a liked person who
    /// is not believed to know it; something it was told, passed on as heard when the teller is
    /// trusted; a question about stock it lacks knowledge of; a remark on the day or the work; thanks
    /// or a complaint when a request has ended. Every one is a candidate that competes with silence.
    #[allow(clippy::too_many_arguments)]
    fn murmur_candidates(&mut self, who: PersonId, me: &Stand, near: &[(i32, PersonId)], working: bool, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        let now = cx.sim.now();
        let seed = cx.sim.world().params.seed;
        let world = cx.sim.world();
        let work = world.person(who).work;
        let at_work = me.place == Some(work);
        let pick = |salt: u64, n: u32| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ salt, now.0, n);
        let mk = |kind: CandKind, target: SpeechTarget, motive: Motive, urgency: u8, relevance: u8, cost: u8, plan: SpeechPlan, claim: Option<Claim>, intent: Intent| Candidate {
            id: 0,
            kind,
            target,
            motive,
            evidence: claim.map(|c| c.key),
            expected_cost: cost,
            urgency,
            relevance,
            plan: Some(plan),
            intent,
            alt_of: None,
        };
        let thing = Np::Bare;
        // Whom a liked, familiar townsman near enough to hear.
        let audience: Vec<PersonId> = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk)
            .filter(|&&(_, o)| {
                let r = cx.soc.minds.relation(who, o);
                r.liking >= 10 || (r.familiarity >= 30 && r.liking >= 0)
            })
            .map(|&(_, o)| o)
            .collect();
        let living = self.living.as_ref();
        // Whether the listener has the words of the plan: what it cannot follow, it is not told.
        let g = Ground { sim: &*cx.sim, soc: &*cx.soc, living, projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
        let follows = |chat: &mut crate::speech::Chat, o: PersonId, p: &SpeechPlan| {
            let (concepts, (knows, _), (_, says)) = (plan_concepts(p), chat.words(o, &g), chat.words(who, &g));
            concepts.iter().all(|c| knows.contains(c) && says.contains(c))
        };
        // The believed shortages of the cook at its own shelves.
        let short: Vec<(Stuff, u32, StateKey)> = match living {
            Some(l) if at_work && world.place(work).kind == PlaceKind::Tavern => {
                let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
                if cook_of(world, &jobs, work) == Some(who) {
                    shortages(who, work, l, &cx.soc.minds, now)
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        // 1. An unmet need, said to the air.
        for &(kind, _, key) in &short {
            let (Some(word), Some(own)) = (concept_of(kind), believed(&cx.soc.minds, who, key, now)) else { continue };
            let plan = if pick(u64::from(kind as u8), 2) == 1 {
                Say::new(Act::Assert, Concept::Bring).agent(Np::They).patient(Np::Speaker).thing(thing(word)).no().time(Time::Now).plan()
            } else {
                Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing(word)).plan()
            };
            push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Shortage(kind), 55, 70, 5, plan, Some(shortage_claim(key, own)), Intent::Sincere));
        }
        if let Some(l) = living {
            if l.hunger(who) >= HUNGRY {
                let (pred, word) = if pick(0x77, 2) == 0 { (Concept::Want, Concept::Eat) } else { (Concept::Need, Concept::Food) };
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Hunger, l.hunger(who), 60, 5, Say::new(Act::Assert, pred).agent(Np::Speaker).thing(thing(word)).plan(), None, Intent::Opinion));
            }
        }
        // A hungry resident complains to one who is liked and near: "I have no bread." (packet 2S8).
        if let (Some(l), Some(&o)) = (living, audience.first()) {
            if l.hunger(who) >= HUNGRY && admit::world_stock(&l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Person(who)) == 0 {
                let p = Say::new(Act::Exclaim, Concept::Have).agent(Np::Speaker).thing(thing(Concept::Bread)).no().plan();
                if follows(&mut self.chat, o, &p) {
                    push(mk(CandKind::Remark, SpeechTarget::Person(o), Motive::Hunger, l.hunger(who), 60, 5, p, None, Intent::Sincere));
                }
            }
        }
        // A weary day: the tiredness it has kept (`drive::Needs`) passed the line where it presses; a chilled one wants a fire.
        if let Some(n) = self.needs.as_ref() {
            let (rest, cold) = (n.rest(who), n.cold(who));
            let hour = now.day() * 24 + u64::from(now.hour());
            if rest >= crate::drive::PRESSING && draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x78, hour, 3) == 0 {
                let pred = if pick(0x79, 2) == 0 { Concept::Want } else { Concept::Need };
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Body, rest, 60, 5, Say::new(Act::Assert, pred).agent(Np::Speaker).thing(thing(Concept::Sleep)).plan(), None, Intent::Opinion));
            }
            if cold >= crate::drive::PRESSING && draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x7A, hour, 3) == 0 {
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Body, cold, 60, 5, Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing(Concept::Fire)).plan(), None, Intent::Opinion));
            }
        }
        // 2. News: what it saw at its work, to a liked person not believed to know it.
        if let (true, Some(pc)) = (at_work, place_concept(world.place(work).kind)) {
            'news: for &o in &audience {
                for kind in [Stuff::Grain, Stuff::Flour, Stuff::Wood] {
                    let key = place_key(kind, work);
                    let Some(v) = cx.soc.minds.state(who, key, now) else { continue };
                    let own = v.teller.is_none() && matches!(v.evidence, Evidence::Witnessed | Evidence::Own);
                    let (Some(n), Some(word), true) = (v.value, concept_of(kind), own) else { continue };
                    let silent = n == 0 && !short.iter().any(|s| s.0 == kind);
                    if silent || now.since(v.held_at) > 3 * GameTime::HOUR || cx.soc.minds.believes_knows(who, o, key).is_some() {
                        continue;
                    }
                    let p = Say::new(Act::Assert, Concept::Have).agent(Np::The(pc)).thing(thing(word)).qty_if((n > 0).then_some(n as u32)).negated(n <= 0).plan();
                    if !follows(&mut self.chat, o, &p) {
                        continue;
                    }
                    push(mk(CandKind::Tell, SpeechTarget::Person(o), Motive::Greeting, 40, 60, 8, p, Some(Claim { key, value: Some(n) }), Intent::Sincere));
                    break 'news;
                }
            }
        }
        // 3. Hearsay: what it was told lately, passed on as heard when the teller is trusted.
        let told: Vec<(StateKey, ToldOf)> = {
            let m = self.chat.motives();
            m.told.range((who.0, 0, 0)..=(who.0, u16::MAX, u32::MAX)).map(|(&(_, kind, subject), &t)| (StateKey { kind, subject }, t)).collect()
        };
        'hear: for (key, t) in told {
            if now.since(t.at) > 6 * GameTime::HOUR {
                continue;
            }
            let (Some(kind), Some(v)) = (thing_of_key(key), cx.soc.minds.state(who, key, now)) else { continue };
            let (Some(n), Some(word), true) = (v.value, concept_of(kind), v.teller == Some(t.teller)) else { continue };
            if cx.soc.minds.trust(who, t.teller, TrustDomain::StockReport).estimate().0 < Fx::from_ratio(2, 5) {
                continue;
            }
            let about = key.subject & PLACE_BIT == 0;
            let subject = if about {
                let p = PersonId(key.subject);
                match world.people.get(p.index()) {
                    Some(x) if p != who => Some((Np::Name(x.name.clone()), Some(p))),
                    _ => None,
                }
            } else {
                world.places.get((key.subject & !PLACE_BIT) as usize).and_then(|p| place_concept(p.kind)).map(|pc| (Np::The(pc), None))
            };
            let Some((agent, subject)) = subject else { continue };
            if n <= 0 && !matches!(&agent, Np::The(Concept::Inn)) {
                continue;
            }
            for &o in &audience {
                if o == t.teller || Some(o) == subject || cx.soc.minds.believes_knows(who, o, key).is_some() {
                    continue;
                }
                let p = Say::new(Act::Assert, Concept::Have).agent(agent.clone()).thing(thing(word)).qty_if((n > 0).then_some(n as u32)).negated(n <= 0).certainty(Certainty::Heard).plan();
                if !follows(&mut self.chat, o, &p) {
                    continue;
                }
                push(mk(CandKind::Tell, SpeechTarget::Person(o), Motive::Question, 35, 55, 8, p, Some(Claim { key, value: Some(n) }), Intent::Sincere));
                break 'hear;
            }
        }
        // 4. Asking after what it lacks and has no knowledge of: whether the farm has grain.
        if let Some(&(kind, _, _)) = short.iter().find(|s| matches!(s.0, Stuff::Flour | Stuff::Grain)) {
            let known = |o: PersonId| {
                let r = cx.soc.minds.relation(who, o);
                r.familiarity >= 20 && r.liking >= 0
            };
            let near_known = near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk).find(|&o| known(o));
            let unknown = |kind: PlaceKind| world.places.iter().any(|p| p.kind == kind && cx.soc.minds.state(who, place_key(Stuff::Grain, p.id), now).is_none());
            if let (Some(o), Some(word)) = (near_known, concept_of(kind)) {
                // 5S9: with belief about belief on, ask whom I believe knows, or believe knows who does.
                let friends: Vec<PersonId> = if self.nested { near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk).filter(|&o| known(o)).collect() } else { Vec::new() };
                let limit = know::nested::depth_limit(50, working);
                for (place, concept) in [(PlaceKind::Farm, Concept::Farm), (PlaceKind::Store, Concept::Shop)] {
                    if !unknown(place) {
                        continue;
                    }
                    let o = if self.nested {
                        world.places.iter().filter(|p| p.kind == place).find_map(|p| crate::context::ask_whom(&cx.soc.minds, who, &friends, place_key(Stuff::Grain, p.id), limit)).map_or(o, |(c, _)| c)
                    } else {
                        o
                    };
                    let p = Say::new(Act::AskIf, Concept::Have).agent(Np::The(concept)).thing(thing(word)).plan();
                    if follows(&mut self.chat, o, &p) {
                        push(mk(CandKind::AskMissing, SpeechTarget::Person(o), Motive::Shortage(kind), 50, 70, 6, p, None, Intent::Sincere));
                        break;
                    }
                }
            }
        }
        // 5. A remark on the day or the work, from what the resident perceives of them.
        if let (Some(&o), 0) = (audience.first(), draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x92, u64::from(half_day(now)), 4)) {
            let mut says: Vec<Say> = Vec::new();
            let daypart_word = match daypart(now) {
                Daypart::Morning => Some(Concept::Morning),
                Daypart::Day => Some(Concept::Day),
                Daypart::Evening => Some(Concept::Evening),
                Daypart::Night => None,
            };
            if let Some(w) = daypart_word {
                let day = if pick(0x93, 2) == 0 { Np::This(w) } else { Np::The(w) };
                says.push(Say::new(Act::Assert, Concept::Be).agent(day).quality(if pick(0x94, 2) == 0 { Quality::Fine } else { Quality::Good }));
            }
            if working && at_work {
                says.push(Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Work)).quality(Quality::Good));
                says.push(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(thing(Concept::Work)));
                says.push(Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).time(Time::Today));
            }
            if !says.is_empty() {
                let p = says.swap_remove(pick(0x91, says.len() as u32) as usize).plan();
                if follows(&mut self.chat, o, &p) {
                    push(mk(CandKind::Remark, SpeechTarget::Person(o), Motive::Greeting, 25, 60, 5, p, None, Intent::Opinion));
                }
            }
        }
        // 6. Thanks for a sale, a complaint for a refusal, within a few minutes of the end of the request.
        for &(_, o) in near.iter().filter(|&&(_, o)| o.index() < self.folk) {
            let Some(out) = self.chat.motives().fresh_outcome(who, o, now) else { continue };
            let Some(word) = concept_of(out.kind) else { continue };
            let motive = Motive::Shortage(out.kind);
            match out.ending {
                Ending::Bought { .. } => push(mk(CandKind::Thank, SpeechTarget::Person(o), motive, 60, 70, 4, Say::bare(Act::Thank).plan(), None, Intent::Sincere)),
                Ending::NoStock | Ending::Declined => {
                    let p = if out.ending == Ending::NoStock {
                        Say::new(Act::Exclaim, Concept::Have).agent(Np::Speaker).thing(thing(word)).no().plan()
                    } else {
                        Say::new(Act::Exclaim, Concept::Be).agent(Np::The(Concept::Price)).quality(Quality::Bad).plan()
                    };
                    if follows(&mut self.chat, o, &p) {
                        push(mk(CandKind::Remark, SpeechTarget::Person(o), motive, 50, 70, 4, p, None, Intent::Sincere));
                    }
                }
                Ending::Unmet => {}
            }
            break;
        }
    }

    /// Whether `listener` has the words of `plan` and `who` can say them.
    fn follows(&mut self, who: PersonId, listener: PersonId, plan: &SpeechPlan, cx: &Ctx) -> bool {
        let g = Ground { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
        let (concepts, (knows, _), (_, says)) = (plan_concepts(plan), self.chat.words(listener, &g), self.chat.words(who, &g));
        concepts.iter().all(|c| knows.contains(c) && says.contains(c))
    }

    /// Lines about the player (masterplan 4S7), in `murmur_candidates`' third and fourth place.
    fn player_candidates(&mut self, who: PersonId, near: &[(i32, PersonId)], working: bool, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        use crate::player_facts::{self as pf, Pending};
        let now = cx.sim.now();
        let day = now.day() as u32;
        self.chat.facts_mut().clear_pending(who);
        let seed = cx.sim.world().params.seed;
        let mk = |kind: CandKind, o: PersonId, urgency: u8, relevance: u8, plan: SpeechPlan| Candidate {
            id: 0,
            kind,
            target: SpeechTarget::Person(o),
            motive: Motive::Question,
            evidence: None,
            expected_cost: 6,
            urgency,
            relevance,
            plan: Some(plan),
           
            // What a person said of themself is no state of the world: it is passed on as heard, not asserted.
            intent: Intent::Opinion,
            alt_of: None,
        };
        let name_of = |chat: &crate::speech::Chat, s: PersonId| match chat.given_name(who, s) {
            Some(n) => Arg::Name(n.to_string()),
            None => Arg::Thing { concept: Concept::Stranger, det: Det::The, referent: None },
        };
        // Passed on: to a townsman who is near and liked, what it holds of a visitor and he does not.
        let audience: Vec<PersonId> = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk)
            .filter(|&&(_, o)| {
                let r = cx.soc.minds.relation(who, o);
                r.liking >= 10 || (r.familiarity >= 30 && r.liking >= 0)
            })
            .map(|&(_, o)| o)
            .collect();
        for subject in self.chat.facts().subjects(who) {
            let who_is = name_of(&self.chat, subject);
            for &o in &audience {
                if o == subject {
                    continue;
                }
                let Some(index) = self.chat.facts().to_pass(who, o, subject, now) else { continue };
                let said = self.chat.facts().of(who, subject)[index].said.clone();
                let Some(p) = pf::heard_plan(&said, &who_is, false) else { continue };
                // What the listener cannot follow, it is not told.
                if !self.follows(who, o, &p, cx) {
                    continue;
                }
                self.chat.facts_mut().set_pending(who, Pending::Gossip { to: o, subject, index, plan: p.clone() });
                push(mk(CandKind::Tell, o, 35, 55, p));
                break;
            }
        }
        // Said back, and asked: to a visitor near.
        let folk = self.folk;
        for &(_, o) in near.iter().filter(|&&(_, o)| o.index() >= folk) {
            if let Some(index) = self.chat.facts().to_voice(who, o) {
                let said = self.chat.facts().of(who, o)[index].said.clone();
                if let Some(p) = pf::heard_plan(&said, &Arg::Addressee, true).filter(|p| self.follows(who, o, p, cx)) {
                    self.chat.facts_mut().set_pending(who, Pending::Voice { subject: o, index, plan: p.clone() });
                    push(mk(CandKind::Tell, o, 45, 70, p));
                }
            } else if !working && self.chat.facts().may_ask(who, o, day) {
                let kind = if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x4F50, u64::from(day), 2) == 0 { pf::Kind::Trade } else { pf::Kind::Origin };
                if let Some(p) = pf::question_plan(kind) {
                    self.chat.facts_mut().set_pending(who, Pending::Ask { subject: o, kind, plan: p.clone() });
                    push(mk(CandKind::AskMissing, o, 40, 65, p));
                }
            }
        }
    }

    /// Lines the resident heard lately that ask for a thing it holds, from someone it likes.
    fn volunteer_candidates(&mut self, who: PersonId, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        let now = cx.sim.now();
        // The log is in time order: read it from the newest back, as far as lines are recent.
        let mut heard: Vec<(u64, PersonId, String)> = self
            .chat
            .heard_log()
            .iter()
            .rev()
            .take_while(|h| now.since(h.at) <= HEARD_FOR)
            .filter(|h| h.listener == who && !h.perceived_surface.contains("...") && h.perceived_address != PerceivedAddress::ToMe)
            .filter_map(|h| match h.perceived_speaker {
                PerceivedSpeaker::Known(p) if p != who => Some((h.speech.0, p, h.perceived_surface.clone())),
                _ => None,
            })
            .collect();
        heard.reverse();
        for (id, from, text) in heard {
            if self.chat.motives().volunteered.contains_key(&(who.0, id)) {
                continue;
            }
            let rel = cx.soc.minds.relation(who, from);
            if rel.liking < 10 && rel.familiarity < 30 {
                continue;
            }
            let a = Engine.analyze(&text, &LanguageContext::everything());
            let Some(r) = a.readings.first().filter(|r| r.confidence >= 50) else { continue };
            let wants = match r.utt.act {
                Act::Request => true,
                Act::Assert => r.utt.content.as_ref().is_some_and(|c| matches!(c.pred, Concept::Need | Concept::Want) && c.agent == Arg::Speaker),
                _ => false,
            };
            let Some(Arg::Thing { concept, .. }) = r.utt.content.as_ref().map(|c| c.thing.clone()).filter(|_| wants) else { continue };
            for &kind in kinds_for(concept) {
                // The resident sees what it carries.
                let n = self.living.as_ref().map_or(0, |l| admit::world_stock(&l.things, kind, Holder::Person(who)));
                let key = person_key(kind, who);
                cx.soc.minds.observe_state(who, key, n, now, now, Stability::Mutable);
                cx.soc.minds.resolve_reports(who, key, now);
                let Some(have) = believed(&cx.soc.minds, who, key, now).filter(|&v| v > 0) else { continue };
                let Some(word) = concept_of(kind) else { continue };
                self.chat.motives_mut().volunteered.insert((who.0, id), ());
                push(Candidate {
                    id: 0,
                    kind: CandKind::Volunteer,
                    target: SpeechTarget::Person(from),
                    motive: Motive::HeardNeed,
                    evidence: Some(key),
                    expected_cost: 5,
                    urgency: 60,
                    relevance: 90,
                    plan: Some(have_plan(word, have as u32)),
                    intent: Intent::Sincere,
                    alt_of: None,
                });
                break;
            }
        }
    }

    /// The thing a resident cares about in a line it overheard (not said to it), if any: a thing its
    /// work is short of, or one it holds that someone it likes asks for. This is what makes it
    /// join the talk. Nothing is cared about in a line that was not heard whole.
    pub(crate) fn cared_topic(&self, who: PersonId, from: PersonId, text: &str, cx: &Ctx) -> Option<Concept> {
        if text.contains("...") {
            return None;
        }
        let now = cx.sim.now();
        let a = Engine.analyze(text, &LanguageContext::everything());
        let r = a.readings.first().filter(|r| r.confidence >= 50)?;
        let c = r.utt.content.as_ref()?;
        let Arg::Thing { concept, .. } = &c.thing else { return None };
        let concept = *concept;
        let living = self.living.as_ref()?;
        let work = cx.sim.world().people.get(who.index())?.work;
        let lacks = shortages(who, work, living, &cx.soc.minds, now);
        let asked = match r.utt.act {
            Act::Request => true,
            Act::Assert => matches!(c.pred, Concept::Need | Concept::Want) && c.agent == Arg::Speaker,
            _ => false,
        };
        let liked = cx.soc.minds.relation(who, from).liking >= 10;
        kinds_for(concept)
            .iter()
            .any(|&k| lacks.iter().any(|s| s.0 == k) || (asked && liked && believed(&cx.soc.minds, who, person_key(k, who), now).is_some_and(|n| n > 0)))
            .then_some(concept)
    }

    /// Words, admits and says one candidate. False when it could not be said: the next is tried.
    fn say_candidate(&mut self, who: PersonId, me: &Stand, c: &Candidate, cx: &mut Ctx) -> bool {
        let Some(p) = c.plan.as_ref() else { return false };
        if !self.floor_allows(who, me, c, cx) {
            return false;
        }
        let now = cx.sim.now();
        let view = SpeakerView { minds: &cx.soc.minds, who, now };
        let admission = admit::admit(p, c.claim(), &view, &c.intent);
        if let Admission::Refused(_) = admission {
            self.chat.motives_mut().tally.refused += 1;
            return false;
        }
        // A fact told by a source the resident has found wanting is passed on as heard.
        let mut held = p.clone();
        held.certainty = admit::held_certainty(p, &admission, &cx.soc.minds, who);
        let to = match c.target {
            SpeechTarget::Person(o) => Some(o),
            _ => None,
        };
        // The answer of the decision: the held plan as a message (no record number: the context of
        // the decision is not read here), worded from `wording()`, an equal plan either way.
        let said = crate::answer::Said::of(held, None);
        let (p, via) = said.wording();
        let p = &p;
        let (text, line_var) = {
            let g = Ground { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
            let (knows, says) = self.chat.words(who, &g);
            let chat = &self.chat;
            let name = |p: PersonId| g.sim.world().people.get(p.index()).filter(|_| chat.nameable(p)).map(|x| x.name.clone());
            let cxl = LanguageContext { knows, says, referents: Vec::new(), last: None, mentions: Vec::new(), speaker_name: g.sim.world().people.get(who.index()).map(|x| x.name.clone()), addressee_name: to.and_then(name), daypart: Some(daypart(now)), here: None, learned: Vec::new(), coined: Vec::new() };
            let (var, lv) = self.chat.vary(who, p);
            let r = Engine.realize_varied(p, &cxl, var);
            if r.text.trim().is_empty() || !r.lost.is_empty() {
                return false;
            }
            // The surface form is drawn from the seed and the line's number; the first form the
            // resident has not said this week is taken, so a line is not said twice in the same words.
            let seed = cx.sim.world().params.seed;
            let mut start = draw(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5048, self.chat.totals().0) as u32 % PHRASES;
            if c.kind == CandKind::Greet && cxl.addressee_name.is_some() {
                // A person met is greeted by name more often than not.
                start = PHRASES / 2 + start % (PHRASES / 2);
            }
            let mut text = r.text.clone();
            if self.chat.motives().said_lately(who, &text, now) || start != 0 {
                for k in 0..PHRASES {
                    let t = Engine.realize_phrased(p, &cxl, var, (start + k) % PHRASES).text;
                    if !t.trim().is_empty() && !self.chat.motives().said_lately(who, &t, now) {
                        text = t;
                        break;
                    }
                }
            }
            (text, lv)
        };
        let id = self.chat.fresh_id();
        self.chat.motives_mut().note_surface(who, &text, now);
        let u = Utter { id, speaker: who, from: *me, text, volume: Volume::Say, to };
        #[cfg(test)]
        crate::pin_said::self_started(p);
        if self.chat.keeps_said() {
            let print = self.chat.motives().last_print;
            let parts = crate::said_record::Part::of(&said, via).into_iter().collect();
            let record = crate::said_record::SaidRecord { source: crate::said_record::Source::Own, who, to, at: now.0, print, text: crate::said_record::text_print(&u.text), parts };
            self.chat.keep_said_row(record);
        }
        self.chat.motives_mut().last_answer = Some((said.clone(), via));
        self.chat.set_next_motive(c.motive);
        self.chat.set_next_line_var(line_var);
        self.chat.count_act(&p.utt.act);
        let sent = c.plan.as_ref().and_then(|p| self.chat.facts_mut().take_pending(who, p));
        let deliveries = self.say(u, cx);
        let received = |listener| deliveries.iter().any(|d| d.listener == listener && d.understood);
        if let Some(sent) = sent.filter(|s| match s {
            crate::player_facts::Pending::Gossip { to, .. } => received(*to),
            crate::player_facts::Pending::Ask { subject, .. } => received(*subject),
            crate::player_facts::Pending::Voice { .. } => true,
        }) {
            self.chat.facts_mut().said(who, &sent, now);
        }
        let lacking = c.plan.as_ref().map_or(1, crate::line::qty_or_one);
        self.chat.motives_mut().said(who, c, lacking, now);
        // What the listener now has been told, and what the speaker takes it to know.
        if let (CandKind::Tell, Some(o), Some(Claim { key, value })) = (c.kind, to.filter(|&o| received(o)), c.claim()) {
            self.chat.motives_mut().learn.push(Learn::Told { who: o, teller: who, key, value, at: now });
            cx.soc.minds.note_saw_observe(who, o, key, now);
        }
        self.open_predictions_for(who, c, now); // L1: what the resident expects of the line
        true
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::board::Board;
    use crate::organic::SpeechMode;

    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    struct Fix {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
        inn: PlaceId,
        cook: PersonId,
        other: PersonId,
    }

    impl Fix {
        /// A living town in organic mode, with the cook at the inn and a neighbour beside the cook.
        fn new(without: &[crate::living::Without]) -> Fix {
            Fix::with_minds(without, None)
        }

        /// As `new`, with the residents' minds when a configuration is given.
        fn with_minds(without: &[crate::living::Without], minds: Option<crate::minds::Config>) -> Fix {
            let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
            let board = Board::on_square(&world);
            let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
            let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
            let cook = cook_of(&world, &jobs, inn).expect("a cook");
            let other = world.people.iter().map(|p| p.id).find(|&p| p != cook).expect("someone");
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            if let Some(cfg) = minds {
                life.set_minds(crate::minds::Minds::new(cfg, 7, sim.world().people.len()));
            }
            life.set_living(&sim);
            life.one_purse(&mut soc);
            life.set_without(without);
            life.set_speech_mode(SpeechMode::Organic);
            for _ in 0..(24 * 60) {
                if sim.bodies()[cook.index()].inside == Some(inn) && sim.bodies()[cook.index()].activity == Activity::Work {
                    break;
                }
                sim.advance(60);
            }
            assert_eq!(sim.bodies()[cook.index()].inside, Some(inn), "the cook reaches the inn");
            let mut f = Fix { sim, soc, board, life, inn, cook, other };
            f.stand_beside_cook();
            f
        }

        /// A visitor who is not a townsman stands beside the cook, so that someone is near to hear.
        fn stand_beside_cook(&mut self) {
            let at = crate::speech::resident_stands(&self.sim)[self.cook.index()];
            let v = PersonId(self.sim.world().people.len() as u32);
            self.life.set_visitors(vec![Stand { who: v, place: at.place, tile: at.tile }], 0);
        }

        fn run(&mut self, minutes: u32) {
            for _ in 0..minutes {
                self.sim.advance(60);
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                self.life.tick(&mut cx);
            }
        }

        fn cook_lines(&self) -> Vec<crate::organic::SpeechEmission> {
            self.life.chat().emissions().iter().filter(|e| e.speaker == self.cook && e.target != SpeechTarget::Open).cloned().collect()
        }
    }

    use crate::living::Without;

    /// Runs a world with the given things taken away, as many minutes as asked, and returns it.
    fn world(without: &[Without], minutes: u32) -> Fix {
        let mut f = Fix::new(without);
        f.run(minutes);
        f
    }


    #[test]
    fn t14_shortage_motivates_a_request_stock_does_not() {
        let short = world(&[Without::Food], 30);
        let lines = short.cook_lines();
        let ask = lines.iter().find(|e| e.motive == Some(Motive::Shortage(Stuff::Flour)));
        let ask = ask.unwrap_or_else(|| panic!("the cook with no grain asks: {lines:?}"));
        assert!(ask.surface.to_lowercase().contains("flour"), "{}", ask.surface);
        assert_eq!(ask.target, SpeechTarget::Person(PersonId(short.sim.world().people.len() as u32)), "said to the one beside the cook");
        // The belief it rests on was learnt by being at the shelves, and says none is there.
        let key = place_key(Stuff::Flour, short.inn);
        assert_eq!(short.soc.minds.state(short.cook, key, short.sim.now()).and_then(|v| v.value), Some(0));
        // The control: the same town, stocked, has no reason to ask.
        let stocked = world(&[], 30);
        assert!(stocked.cook_lines().iter().all(|e| !matches!(e.motive, Some(Motive::Shortage(_)))), "{:?}", stocked.cook_lines());
        let key = place_key(Stuff::Grain, stocked.inn);
        assert!(stocked.soc.minds.state(stocked.cook, key, stocked.sim.now()).and_then(|v| v.value).is_some_and(|n| n >= 2));
    }

    /// Packet 2S8: with the food taken away, hunger is felt (tension rises), said (requests for bread) and acted on, more than in the stocked town of the same seed.
    #[test]
    fn a_shortage_is_felt_and_spoken_of() {
        let count = |f: &Fix, pred: &dyn Fn(&crate::organic::SpeechEmission) -> bool| f.life.chat().emissions().iter().filter(|e| pred(e)).count();
        let tension = |f: &Fix| -> u32 { (0..f.sim.world().people.len()).map(|i| u32::from(f.sim.tension(PersonId(i as u32)).irritability.0)).sum() };
        let (short, fed) = (world(&[Without::Food], 4 * 1440), world(&[], 4 * 1440));
        let (ts, tf) = (short.life.chat().motives().tally(), fed.life.chat().motives().tally());
        assert!(ts.felt > tf.felt, "the shortage is felt on more person-days: {} against {}", ts.felt, tf.felt);
        assert!(tension(&short) > tension(&fed), "irritability {} against {}", tension(&short), tension(&fed));
        let asks = |e: &crate::organic::SpeechEmission| matches!(e.motive, Some(Motive::Hunger | Motive::Shortage(_))) && e.target != SpeechTarget::Open;
        assert!(count(&short, &asks) > count(&fed, &asks), "more is asked for");
        assert!(crate::drive::hunger_need(0) == 0 && crate::drive::hunger_need(100) == 100 && crate::drive::felt_food(10, 80) > 60);
    }

    /// Counts the minutes in which some resident (the cook included) is on an errand to the inn, over `days` days.
    fn inn_errand_minutes(f: &mut Fix, days: u32) -> u32 {
        let (inn, folk) = (f.inn, f.sim.world().people.len());
        let mut seen = 0;
        for _ in 0..days * 24 * 60 {
            f.run(1);
            seen += (0..folk).filter(|&i| f.sim.errand(PersonId(i as u32)).is_some_and(|e| e.goal == sim::Goal::Place(inn))).count() as u32;
        }
        seen
    }

    /// A resident who avoids the inn is not sent there on a trip of its own; the same town, not avoiding, does send some.
    #[test]
    fn a_resident_who_avoids_the_inn_makes_no_visit_to_it() {
        let mut free = Fix::new(&[]);
        assert!(inn_errand_minutes(&mut free, 3) > 0, "control: customers walk to the inn");
        let mut f = Fix::new(&[]);
        let (inn, folk) = (f.inn, f.sim.world().people.len());
        for i in 0..folk {
            f.sim.avoid(PersonId(i as u32), inn, 100);
        }
        assert_eq!(inn_errand_minutes(&mut f, 3), 0, "no errand to an avoided inn");
    }

    /// A resident who said it should go back to work walks there, unless it avoids the place; none sets out then.
    #[test]
    fn a_resident_told_to_go_back_does_not_walk_to_an_avoided_place() {
        use lingua::english::lead::Leaving;
        let mut f = Fix::new(&[]);
        let who = f.other;
        let work = f.sim.world().person(who).work;
        f.sim.end_errand(who);
        f.sim.avoid(who, work, 100);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.go_back(who, Leaving::Work, &mut cx);
        assert!(f.sim.errand(who).is_none(), "no errand to an avoided place");
        let free = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != who && f.sim.world().person(p).work != work).expect("another resident");
        let free_work = f.sim.world().person(free).work;
        f.sim.end_errand(free);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.go_back(free, Leaving::Work, &mut cx);
        assert_eq!(f.sim.errand(free).map(|e| e.goal), Some(sim::Goal::Place(free_work)), "control: one who avoids nothing goes");
    }

    #[test]
    fn t16_busy_resident_may_decline_or_defer() {
        let mut f = Fix::new(&[Without::Food]);
        let (inn, now) = (f.inn, f.sim.now());
        f.sim.send(f.cook, sim::Goal::Place(inn), now.plus(2 * GameTime::HOUR));
        f.run(15);
        assert!(f.cook_lines().is_empty(), "a resident on an urgent task does not stop to ask: {:?}", f.cook_lines());
        assert!(f.life.chat().motives().tally().deferred > 0, "the line was held back, not lost");
        f.sim.end_errand(f.cook);
        f.run(15);
        assert!(f.cook_lines().iter().any(|e| matches!(e.motive, Some(Motive::Shortage(_)))), "it asks once free");
    }

    #[test]
    fn every_organic_line_has_a_motive() {
        let mut f = world(&[Without::Food], 20);
        // A visitor asks the cook something; the reply is a line too.
        let v = PersonId(f.sim.world().people.len() as u32);
        let id = f.life.next_line_id();
        let from = f.life.chat().visitors()[0];
        let u = Utter { id, speaker: v, from, text: "Do you have bread?".into(), volume: Volume::Say, to: Some(f.cook) };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
        f.run(5);
        let folk = f.sim.world().people.len() as u32;
        let said: Vec<_> = f.life.chat().emissions().iter().filter(|e| e.speaker.0 < folk).collect();
        assert!(!said.is_empty());
        assert!(said.iter().all(|e| e.motive.is_some()), "{said:?}");
        assert!(said.iter().any(|e| e.motive == Some(Motive::Question)), "the answer carries its motive");
        let t = f.life.chat().motives().tally();
        assert_eq!((t.lines, t.motived), (said.len() as u32, said.len() as u32), "the count agrees");
    }

    #[test]
    fn a_self_started_line_carries_a_said() {
        let mut f = Fix::new(&[]);
        let me = crate::speech::resident_stands(&f.sim)[f.cook.index()];
        let v = PersonId(f.sim.world().people.len() as u32);
        let key = person_key(Stuff::Flour, f.cook);
        let cand = Candidate { id: 1, kind: CandKind::Volunteer, target: SpeechTarget::Person(v), motive: Motive::HeardNeed, evidence: Some(key), expected_cost: 0, urgency: 60, relevance: 90, plan: Some(have_plan(Concept::Flour, 3)), intent: Intent::Sincere, alt_of: None };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        assert!(f.life.chat().motives().last_answer.is_none());
        let now = cx.sim.now();
        cx.soc.minds.observe_state(f.cook, key, 3, now, now, Stability::Mutable);
        assert!(f.life.say_candidate(f.cook, &me, &cand, &mut cx));
        let (said, _) = f.life.chat().motives().last_answer.clone().expect("a said");
        // The held plan is the one converted: the certainty admit settled on is the message's, and
        // the plan beside it is the candidate's own but for that.
        assert_eq!(said.plan.utt, cand.plan.as_ref().unwrap().utt);
        assert!(matches!(said.op, lingua::mcl::Operation::Say { .. }));
        let (w, _) = said.wording();
        assert_eq!(w, said.plan, "the plan worded is equal to the held plan");
    }

    #[test]
    fn the_held_plan_is_the_one_converted() {
        // `Said::of` of a plan with a lowered certainty carries that certainty to the message and back.
        let mut p = have_plan(Concept::Flour, 3);
        p.certainty = Certainty::Heard;
        let said = crate::answer::Said::of(p.clone(), None);
        assert_eq!(said.plan.certainty, Certainty::Heard);
        let lingua::mcl::Operation::Say { message, .. } = &said.op else { panic!("not a Say") };
        assert_eq!(message.certainty, lingua::english::speech::said(&lingua::english::SpeechPlan { certainty: Certainty::Heard, ..p.clone() }).0.certainty);
    }

    #[test]
    fn refused_assertion_is_not_spoken() {
        let mut f = Fix::new(&[]);
        let me = crate::speech::resident_stands(&f.sim)[f.cook.index()];
        let v = PersonId(f.sim.world().people.len() as u32);
        let key = person_key(Stuff::Flour, f.cook);
        let claim = |value: Option<i32>| Candidate { id: 1, kind: CandKind::Volunteer, target: SpeechTarget::Person(v), motive: Motive::HeardNeed, evidence: Some(key), expected_cost: 0, urgency: 60, relevance: 90, plan: Some(have_plan(Concept::Flour, value.unwrap_or(0) as u32)), intent: Intent::Sincere, alt_of: None };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        assert!(!f.life.say_candidate(f.cook, &me, &claim(Some(3)), &mut cx), "no belief, no assertion");
        assert!(f.life.chat().emissions().is_empty());
        assert_eq!(f.life.chat().motives().tally().refused, 1);
        // Believing otherwise is refused too; believing it, the line goes out with its motive.
        let now = cx.sim.now();
        cx.soc.minds.observe_state(f.cook, key, 3, now, now, Stability::Mutable);
        assert!(!f.life.say_candidate(f.cook, &me, &claim(Some(5)), &mut cx));
        assert!(f.life.say_candidate(f.cook, &me, &claim(Some(3)), &mut cx));
        let e = f.life.chat().emissions().last().expect("one line");
        assert_eq!((e.speaker, e.motive), (f.cook, Some(Motive::HeardNeed)));
        assert_eq!(f.life.chat().emissions().len(), 1);
    }

    #[test]
    fn silence_is_chosen_when_nothing_matters() {
        let f = world(&[], 40);
        assert!(f.cook_lines().is_empty(), "{:?}", f.cook_lines());
        assert!(f.life.chat().motives().tally().silent > 0, "silence was the choice, not an accident");
        // The rule score: silence is zero, idle talk at work loses to it, a real need wins.
        let greet = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, evidence: None, expected_cost: 12, urgency: 30, relevance: 50, plan: None, intent: Intent::Sincere, alt_of: None };
        let need = Candidate { kind: CandKind::ExpressNeed, motive: Motive::Hunger, expected_cost: 5, urgency: 70, relevance: 80, ..greet.clone() };
        let at_work = ScoreState { working: true, ..ScoreState::default() };
        let keep = Candidate { kind: CandKind::KeepWorking, ..greet.clone() };
        assert!(score(&keep, &at_work) > score(&greet, &at_work));
        assert!(score(&need, &at_work) > score(&keep, &at_work));
        let wait = Candidate { kind: CandKind::Wait, ..greet.clone() };
        assert_eq!(score(&wait, &at_work), Fx::ZERO);
        // A motive that spoke a minute ago cannot speak again; a long silence helps, but only so far.
        let cooling = ScoreState { since_motive: Some(60), ..at_work };
        assert!(score(&need, &cooling) < Fx::ZERO);
        let aged = |s| score(&greet, &ScoreState { silent_for: s, ..ScoreState::default() });
        assert!(aged(AGE_STEP) > aged(0) && aged(100 * AGE_STEP) == aged(AGE_MAX as u64 * AGE_STEP));
    }

    #[test]
    fn an_organic_run_is_deterministic_and_a_request_is_made_once_an_hour() {
        let a = world(&[Without::Food], 90);
        let b = world(&[Without::Food], 90);
        assert_eq!(a.life.chat().emissions(), b.life.chat().emissions());
        assert_eq!(a.life.hash(), b.life.hash());
        let asks = a.cook_lines().iter().filter(|e| e.motive == Some(Motive::Shortage(Stuff::Flour)) && e.surface.contains("bring me")).count();
        assert!((1..=2).contains(&asks), "one at the start and at most one an hour later: {asks}");
    }

    // --- Heads and the scheduler (packet M2) ---

    use crate::minds::{Config, Minds, Mode};
    use crate::scheduler::{Reason, State};
    use mind::heads::Head;
    use mind::{Learner, Mask, Profile};
    use world::Pos;

    fn cfg(mode: Mode, mask: Mask) -> Config {
        Config { mode, profile: Profile::P64, learner: Learner::Off, mask, net_max: 20, weights: None }
    }

    fn folk(f: &Fix) -> u32 {
        f.sim.world().people.len() as u32
    }

    /// A visitor standing `dx` tiles from the cook, in the cook's room.
    fn visitor_at(f: &Fix, n: u32, dx: i32) -> Stand {
        let at = crate::speech::resident_stands(&f.sim)[f.cook.index()];
        Stand { who: PersonId(folk(f) + n), place: at.place, tile: Pos::new(at.tile.x + dx, at.tile.y) }
    }

    fn first_ask(f: &Fix) -> Option<crate::organic::SpeechEmission> {
        f.cook_lines().into_iter().find(|e| matches!(e.motive, Some(Motive::Shortage(_))))
    }

    /// A stranger stands beside the cook and an acquaintance, believed to hold flour, a little further.
    fn two_listeners(minds: Option<Config>) -> Fix {
        let mut f = Fix::with_minds(&[Without::Food], minds);
        let (stranger, acq) = (visitor_at(&f, 0, 1), visitor_at(&f, 1, 3));
        f.life.set_visitors(vec![stranger, acq], 0);
        let cook = f.cook;
        let now = f.sim.now();
        f.soc.minds.adjust(cook, acq.who, 60, 40, 40);
        f.soc.minds.observe_state(cook, person_key(Stuff::Flour, acq.who), 4, now, now, Stability::Mutable);
        f
    }

    #[test]
    fn t15_recipient_follows_perceived_competence() {
        let stranger = |f: &Fix| PersonId(folk(f));
        // The rules ask whoever stands nearest.
        let mut rules = two_listeners(None);
        rules.run(30);
        let ask = first_ask(&rules).expect("the cook asks");
        assert_eq!(ask.target, SpeechTarget::Person(stranger(&rules)));
        // With the heads on, the cook asks the one it believes holds the wheat.
        let mut net = two_listeners(Some(cfg(Mode::Net, Mask::none())));
        net.run(30);
        let ask = first_ask(&net).expect("the cook asks");
        assert_eq!(ask.target, SpeechTarget::Person(PersonId(folk(&net) + 1)), "{ask:?}");
        assert!(ask.surface.to_lowercase().contains("flour"));
        let t = net.life.minds().expect("minds").head_tally();
        assert!(t.decisions > 0 && t.net_vs_rules > 0, "{t:?}");
        // Without the recipient head's module the belief and the liking no longer count.
        let mut masked = two_listeners(Some(cfg(Mode::Net, Mask::none().off(Head::Recipient.module()))));
        masked.run(30);
        let ask = first_ask(&masked).expect("the cook asks");
        assert_eq!(ask.target, SpeechTarget::Person(stranger(&masked)), "{ask:?}");
        // A stranger who is not believed to lack it, and a rival who is believed to lack it: no change.
        let mut lacks = two_listeners(Some(cfg(Mode::Net, Mask::none())));
        let (cook, acq, now) = (lacks.cook, PersonId(folk(&lacks) + 1), lacks.sim.now());
        lacks.soc.minds.observe_state(cook, person_key(Stuff::Flour, acq), 0, now, now, Stability::Mutable);
        lacks.run(30);
        assert_eq!(first_ask(&lacks).expect("asks").target, SpeechTarget::Person(stranger(&lacks)), "known to have none");
    }

    #[test]
    fn recipient_prefers_believed_knower() {
        let flour = |f: &Fix, n: u32| PersonId(f.sim.world().people.len() as u32 + n);
        let set = |f: &mut Fix| {
            let (stranger, acq) = (visitor_at(f, 0, 1), visitor_at(f, 1, 3));
            f.life.set_visitors(vec![stranger, acq], 0);
        };
        // Nearest first when nobody is believed to know.
        let mut plain = Fix::with_minds(&[Without::Food], None);
        set(&mut plain);
        plain.run(30);
        assert_eq!(first_ask(&plain).expect("asks").target, SpeechTarget::Person(flour(&plain, 0)));
        // The cook heard the farther one say what they hold: asked first, and a wrong report undoes it.
        let know = |f: &mut Fix, bad: bool| {
            set(f);
            let (cook, acq, now) = (f.cook, flour(f, 1), f.sim.now());
            f.soc.minds.note_heard_say(cook, acq, OtherClaim::Knows(person_key(Stuff::Flour, acq)), now);
            if bad {
                for _ in 0..3 {
                    f.soc.minds.note_outcome(cook, acq, TrustDomain::StockReport, false, now);
                }
            }
        };
        let mut knower = Fix::with_minds(&[Without::Food], None);
        know(&mut knower, false);
        knower.run(30);
        assert_eq!(first_ask(&knower).expect("asks").target, SpeechTarget::Person(flour(&knower, 1)), "the believed knower");
        let mut doubted = Fix::with_minds(&[Without::Food], None);
        know(&mut doubted, true);
        doubted.run(30);
        assert_eq!(first_ask(&doubted).expect("asks").target, SpeechTarget::Person(flour(&doubted, 0)), "not trusted: the nearest");
    }

    #[test]
    fn compare_mode_records_what_the_heads_would_choose_and_changes_nothing() {
        let rules = two_listeners(Some(cfg(Mode::Rules, Mask::none())));
        let mut rules = rules;
        rules.run(40);
        let mut cmp = two_listeners(Some(cfg(Mode::Compare, Mask::none())));
        cmp.run(40);
        assert_eq!(rules.life.chat().emissions(), cmp.life.chat().emissions());
        assert_eq!(first_ask(&cmp).expect("asks").target, SpeechTarget::Person(PersonId(folk(&cmp))), "the rules' choice stands");
        let t = cmp.life.minds().expect("minds").head_tally();
        assert!(t.net_vs_rules > 0 && t.differs[Head::Recipient as usize] > 0, "the heads would have chosen the acquaintance: {t:?}");
        assert_eq!(rules.life.minds().expect("minds").head_tally().decisions, 0, "rules mode counts nothing");
        // Rules configuration and no minds speak alike.
        let mut none = two_listeners(None);
        none.run(40);
        assert_eq!(none.life.chat().emissions(), rules.life.chat().emissions());
    }

    #[test]
    fn net_mode_is_deterministic() {
        let run = || {
            let mut f = two_listeners(Some(cfg(Mode::Net, Mask::none())));
            f.run(90);
            (f.life.chat().emissions().to_vec(), f.life.hash(), f.life.chat().motives().scheduler().log().to_vec())
        };
        let (a, b) = (run(), run());
        assert!(!a.0.is_empty() && !a.2.is_empty());
        assert_eq!(a, b);
    }

    /// The candidates of the paired fixture without a world: silence, and a late, tiring, costly greeting.
    fn greeting_fixture() -> (Vec<Candidate>, Vec<Feats>) {
        let wait = Candidate { id: 0, kind: CandKind::Wait, target: SpeechTarget::SelfTalk, motive: Motive::Question, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
        let greet = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, expected_cost: 12, urgency: 30, relevance: 45, ..wait.clone() };
        let w = Feats::new().set(at::KIND_SILENT, Fx::ONE);
        let pct = |v: i32| Fx::from_ratio(v, 100);
        let g = Feats::new()
            .set(at::KIND_SOCIAL, Fx::ONE)
            .set(at::URGENCY, pct(30))
            .set(at::RELEVANCE, pct(45))
            .set(at::COST, pct(12))
            .set(at::FATIGUE, Fx::ONE)
            .set(at::SINCE_LAST, pct(20))
            .unknown(at::HUNGER)
            .unknown(at::AFFECT);
        (vec![wait, greet], vec![w, g])
    }

    /// The candidate taken when the heads, with this mask, add to the rule scores.
    fn taken(seed: u64, mask: Mask, cands: &[Candidate], feats: &[Feats], rule: &[Fx]) -> CandKind {
        let mut m = Minds::new(cfg(Mode::Net, mask), seed, 4);
        let per = m.head_scores(PersonId(3), feats, 0);
        let net: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, None)).collect();
        let ties = vec![0; cands.len()];
        cands[chosen(cands, &scores_order(cands, &net, &ties), &net)].kind
    }

    #[test]
    fn masked_head_changes_the_act() {
        let (cands, feats) = greeting_fixture();
        let st = ScoreState::default();
        let rule: Vec<Fx> = cands.iter().map(|c| score(c, &st)).collect();
        // The rules alone would greet.
        assert!(rule[1] > rule[0]);
        let mut flips = 0;
        for seed in 1..=8 {
            let full = taken(seed, Mask::none(), &cands, &feats, &rule);
            let no_inhibit = taken(seed, Mask::none().off(Head::Inhibit.module()), &cands, &feats, &rule);
            // Late and tiring, the inhibit head holds the greeting back; without it the greeting is said.
            assert_eq!(full, CandKind::Wait, "seed {seed}");
            assert_eq!(no_inhibit, CandKind::Greet, "seed {seed}");
            flips += 1;
            // Irrelevant: the recipient head reads nothing of a line said to no one in particular.
            let no_recipient = taken(seed, Mask::none().off(Head::Recipient.module()), &cands, &feats, &rule);
            assert_eq!(no_recipient, full, "seed {seed}");
        }
        assert_eq!(flips, 8);
    }

    #[test]
    fn t19_greeting_to_goodbye_releases() {
        let mut f = Fix::with_minds(&[], Some(cfg(Mode::Net, Mask::none())));
        let (v, cook) = (PersonId(folk(&f)), f.cook);
        let say = |f: &mut Fix, text: &str| {
            let id = f.life.next_line_id();
            let from = f.life.chat().visitors()[0];
            let u = Utter { id, speaker: v, from, text: text.into(), volume: Volume::Say, to: Some(cook) };
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.say(u, &mut cx);
        };
        say(&mut f, "Hello");
        f.run(3);
        assert_eq!(f.life.chat().engaged(v), Some(cook), "the greeting holds the cook's attention");
        assert!(f.cook_lines().iter().any(|e| e.motive == Some(Motive::Question)), "and is answered");
        say(&mut f, "Goodbye.");
        f.run(3);
        assert_eq!(f.life.chat().engaged(v), None, "released at goodbye");
        assert_eq!(f.sim.bodies()[cook.index()].activity, Activity::Work, "the cook is at work again");
        assert!(!f.life.chat().motives().scheduler().waiting_for(cook), "nothing is still waiting");
    }

    /// A line the cook means to say to `to`, for the scheduler fixtures.
    fn ask_of(_f: &Fix, kind: CandKind, to: PersonId) -> Candidate {
        Candidate { id: 1, kind, target: SpeechTarget::Person(to), motive: Motive::Shortage(Stuff::Flour), evidence: None, expected_cost: 5, urgency: 70, relevance: 80, plan: Some(need_plan(Concept::Flour, 2)), intent: Intent::Sincere, alt_of: None }
    }

    #[test]
    fn attention_to_a_request_survives_a_detour_and_matters_before_the_reply_closes_it() {
        let run = |ask: bool| {
            let mut f = Fix::new(&[]);
            f.life.set_organic(crate::features::Organic { native_vocab: true, listening: true, ..Default::default() });
            let from = f.life.chat().visitors()[0];
            let (who, other) = (f.cook, from.who);
            if ask {
                let mut c = ask_of(&f, CandKind::ExpressNeed, other);
                c.motive = Motive::Shortage(Stuff::Wood);
                c.plan = Some(need_plan(Concept::Wood, 2));
                f.life.chat.motives_mut().said(who, &c, 2, f.sim.now());
            }
            let mut levels = Vec::new();
            for text in ["I have two loaves.", "I have no wood."] {
                let u = Utter { id: f.life.next_line_id(), speaker: other, from, text: text.into(), volume: Volume::Say, to: Some(who) };
                let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
                let heard = f.life.say(u, &mut cx);
                assert!(heard.iter().any(|d| d.listener == who && d.understood), "{text}: {heard:?}");
                let chat = f.life.chat();
                levels.push(chat.engagement_of(who, other).unwrap());
                if ask {
                    let a = chat.motives().asked(who, other, Stuff::Wood).unwrap();
                    assert_eq!(a.answer, if levels.len() == 1 { None } else { Some(Answer::NoStock) });
                }
            }
            levels
        };
        let (plain, pending) = (run(false), run(true));
        assert_eq!(pending[0], plain[0]);
        assert!(pending[1] > plain[1], "{plain:?} / {pending:?}");
    }

    #[test]
    fn attention_to_a_category_requires_a_single_recent_compatible_request() {
        let mut f = Fix::new(&[]);
        let (who, other, now) = (f.cook, f.life.chat().visitors()[0].who, f.sim.now());
        let mut c = ask_of(&f, CandKind::ExpressNeed, other);
        let m = f.life.chat.motives_mut();
        m.said(who, &c, 2, now);
        let food = Concept::Food.mcl();
        assert_eq!(m.awaiting(who, other, food, now), Some(Stuff::Flour));
        assert_eq!(m.awaiting(who, other, food, now.plus(HEARD_FOR + 1)), None);
        assert_eq!(m.awaiting(who, other, Concept::Bread.mcl(), now), None);
        c.motive = Motive::Hunger;
        m.said(who, &c, 1, now);
        assert_eq!(m.awaiting(who, other, food, now), None);
        assert_eq!(m.awaiting(who, other, Concept::Bread.mcl(), now), Some(Stuff::Loaf));
        let report = Engine.analyze("I have no food.", &LanguageContext::everything());
        let before = m.learn.len();
        m.note_heard(who, other, Some(who), &report, now);
        assert_eq!(m.learn.len(), before, "no specific item was identified");
        m.note_heard(who, other, Some(who), &Engine.analyze("I have no bread.", &LanguageContext::everything()), now);
        m.note_heard(who, other, Some(who), &report, now);
        assert_eq!(m.asked(who, other, Stuff::Flour).unwrap().answer, Some(Answer::NoStock));
        assert!(m.learn.iter().any(|e| matches!(e, Learn::Told { key, value: Some(0), .. } if *key == person_key(Stuff::Flour, other))));
    }

    #[test]
    fn a_denial_can_inform_bystanders_but_settles_only_one_request_once() {
        let mut f = Fix::new(&[]);
        let (who, other, now) = (f.cook, f.life.chat().visitors()[0].who, f.sim.now());
        let mut c = ask_of(&f, CandKind::ExpressNeed, other);
        c.motive = Motive::Hunger;
        let m = f.life.chat.motives_mut();
        m.said(who, &c, 1, now);
        let denial = Engine.analyze("I have no bread.", &LanguageContext::everything());
        m.note_heard(who, other, Some(f.other), &denial, now);
        assert!(m.learn.iter().any(|e| matches!(e, Learn::Told { value: Some(0), .. })));
        assert_eq!(m.asked(who, other, Stuff::Loaf).unwrap().answer, None);
        assert!(m.outcomes().is_empty());
        for _ in 0..2 {
            m.note_heard(who, other, Some(who), &denial, now);
        }
        assert_eq!(m.outcomes().len(), 1);
        let price = Engine.analyze("Two loaves cost three coins.", &LanguageContext::everything());
        m.note_heard(who, other, Some(who), &price, now.plus(GameTime::DAY));
        assert_eq!(m.asked(who, other, Stuff::Loaf).unwrap().answer, Some(Answer::NoStock));
    }

    fn schedule(f: &mut Fix, c: Candidate, delay: u64) -> u32 {
        let (cook, now) = (f.cook, f.sim.now());
        f.life.chat.motives_mut().sched.propose(cook, c, now, delay).expect("scheduled")
    }
    include!("motive_sched_state_tests.rs");

    #[test]
    fn t20_scheduled_answer_cancelled_when_speaker_leaves() {
        let make = || {
            let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
            let v = visitor_at(&f, 0, 1);
            f.life.set_visitors(vec![v], 0);
            let (cook, now) = (f.cook, f.sim.now());
            let work = f.sim.world().person(cook).work;
            perceive(cook, work, f.life.living().expect("living"), &mut f.soc.minds, now, None);
            let c = ask_of(&f, CandKind::Answer, v.who);
            let id = schedule(&mut f, c, 120);
            (f, v, id)
        };
        // Control: nothing changes, and the line goes out when it is due, not before.
        let (mut f, _, id) = make();
        f.run(1);
        assert!(f.cook_lines().is_empty(), "not yet due");
        f.run(3);
        assert_eq!(f.life.chat().motives().scheduler().history(id), vec![State::Proposed, State::Scheduled, State::Revalidated, State::Emitted]);
        assert_eq!(f.cook_lines().len(), 1);
        // The listener walks out of hearing before it is due: the line is not said.
        let (mut f, v, id) = make();
        let far = Stand { who: v.who, place: None, tile: Pos::new(-900, -900) };
        f.life.set_visitors(vec![far], 0);
        f.run(4);
        assert!(f.cook_lines().is_empty(), "{:?}", f.cook_lines());
        assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::Left)));
        // The need goes away before it is due: the line is dropped as no longer relevant.
        let mut f = Fix::with_minds(&[], Some(cfg(Mode::Net, Mask::none())));
        let v = visitor_at(&f, 0, 1);
        f.life.set_visitors(vec![v], 0);
        let c = ask_of(&f, CandKind::ExpressNeed, v.who);
        let id = schedule(&mut f, c, 120);
        f.run(4);
        assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::NoLongerRelevant)));
        assert!(f.cook_lines().is_empty());
    }

    #[test]
    fn t21_others_continue_when_player_leaves() {
        let make = |keep_other: bool| {
            let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
            let (player, other) = (visitor_at(&f, 0, 1), visitor_at(&f, 1, 2));
            f.life.set_visitors(vec![player, other], 0);
            let c = ask_of(&f, CandKind::ExpressNeed, player.who);
            let id = schedule(&mut f, c, 120);
            // The player leaves; the other stays or not.
            let gone = Stand { who: player.who, place: None, tile: Pos::new(-900, -900) };
            f.life.set_visitors(if keep_other { vec![gone, other] } else { vec![gone] }, 0);
            f.run(4);
            (f, other, id)
        };
        let (f, other, id) = make(true);
        let lines = f.cook_lines();
        assert_eq!(lines.len(), 1, "the talk goes on without the player: {lines:?}");
        assert_eq!(lines[0].target, SpeechTarget::Person(other.who));
        let h = f.life.chat().motives().scheduler().history(id);
        assert_eq!(h.last(), Some(&State::Replanned));
        assert!(f.life.chat().motives().scheduler().log().iter().any(|e| e.state == State::Emitted));
        // With nobody else there, it is cancelled instead.
        let (f, _, id) = make(false);
        assert!(f.cook_lines().is_empty());
        assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::Left)));
    }

    /// Seeds 201 to 203, three days, `--living on --will net --speech organic`: how often leaving a
    /// head out changes the chosen kind or listener. Run with `--ignored --nocapture` for the numbers.
    #[test]
    #[ignore = "a measurement: prints the per-head ablation shares"]
    fn ablation_share_per_head() {
        let (mut total, mut differs, mut net_vs_rules, mut lines, mut cancelled) = (0u32, [0u32; HEADS], 0u32, 0usize, 0u32);
        for seed in 201..=203u64 {
            let world = genesis::generate(&Params { seed, ..Params::default() });
            let mut board = Board::on_square(&world);
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_minds(Minds::new(crate::minds::Config::with(Mode::Net, false), seed, sim.world().people.len()));
            life.set_living(&sim);
            life.set_speech_mode(SpeechMode::Organic);
            for _ in 0..3 * 24 * 60 {
                sim.advance(60);
                let mut timed = Vec::new();
                sim.drain_timed(&mut timed);
                let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
                for t in &timed {
                    life.happening(t, None, &mut cx);
                }
                life.tick(&mut cx);
                if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                    life.morning(&mut cx);
                }
                life.take();
            }
            let t = life.minds().expect("minds").head_tally();
            let folk = sim.world().people.len() as u32;
            let own = life.chat().emissions().iter().filter(|e| e.speaker.0 < folk && e.motive.is_some_and(|m| m != Motive::Question)).count();
            let (_, c, _) = life.chat().motives().scheduler().totals();
            eprintln!("seed {seed}: decisions {} differs {:?} net!=rules {} own lines {own} cancelled {c}", t.decisions, t.differs, t.net_vs_rules);
            total += t.decisions;
            net_vs_rules += t.net_vs_rules;
            lines += own;
            cancelled += c;
            for (a, b) in differs.iter_mut().zip(t.differs) {
                *a += b;
            }
        }
        eprintln!("all: decisions {total} net!=rules {net_vs_rules} own lines {lines} cancelled {cancelled}");
        for h in Head::ALL {
            eprintln!("  {:14} differs {:5} = {} per 10000 decisions", h.name(), differs[h as usize], differs[h as usize] * 10000 / total.max(1));
        }
        assert!(total > 0);
    }

    use crate::snapshot::Reader;

    /// All the readers of one resident's snapshot in one instant, with the serial each saw.
    fn readers_at(f: &Fix, who: PersonId, at: GameTime) -> Vec<(Reader, crate::snapshot::Snapshot)> {
        let same = |mut s: crate::snapshot::Snapshot| { s.serial = 0; s };
        f.life.snaps.reads.iter().filter(|r| r.1 == who && r.2 == at).map(|r| (r.0, same(r.3))).collect()
    }

    #[test]
    fn one_snapshot_feeds_policy_will_and_motives() {
        use overmind::{Moment, Society as _S};
        let _ = std::marker::PhantomData::<_S>;
        let mut f = two_listeners(Some(cfg(Mode::Net, Mask::none())));
        // Run until a motive look has read the cook's snapshot, then use that very instant.
        let mut found = None;
        for _ in 0..90 {
            f.run(1);
            let now = f.sim.now();
            if readers_at(&f, f.cook, now).iter().any(|r| r.0 == Reader::Motive) {
                found = Some(now);
                break;
            }
        }
        let now = found.expect("a motive look reads the cook's snapshot");
        let (cook, other) = (f.cook, f.other);
        // Will: a frame about the cook is weighed at this instant.
        let place = f.life.place_of(cook, &f.sim);
        let deed = world::social::deed("Attack", other, world::Who::Person(cook), world::Stuff::None, place.unwrap_or(f.inn), now.day() as u32);
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.weigh(cook, &know::claim::Claim::from_gist(&deed), &mut cx);
        }
        // Policy: one exchange with the cook as the listener.
        let mut policy = {
            let cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.policy_for(&[cook, other], &cx)
        };
        let n = f.sim.world().people.len();
        let mut tension: Vec<world::Tension> = (0..n as u32).map(|i| f.sim.tension(PersonId(i))).collect();
        tension.push(world::Tension::ZERO);
        let mut talk = talk::Talk::new();
        let mut m = Moment { now, seed: 7, mood: f.sim.mood(), place: f.inn, tension: &mut tension, near: &[], deal: None };
        let ex = f.soc.exchange(&mut policy, &mut talk, talk::Move { actor: other, target: cook, act: talk::Act::Greet, tone: talk::Tone::Plain, topic: None }, &mut m);
        assert!(ex.is_some(), "the exchange was admitted");
        assert!(policy.read > 0, "the policy found its snapshot");
        assert_eq!(policy.tension_differs, 0, "the situation's tension is the snapshot's");
        let seen = readers_at(&f, cook, now);
        for r in [Reader::Motive, Reader::Will, Reader::Policy] {
            assert!(seen.iter().any(|s| s.0 == r), "{r:?} read the snapshot");
        }
        assert!(seen.iter().all(|s| s.1 == seen[0].1), "all three read the same picture: {seen:?}");
    }

    #[test]
    fn rules_arm_unchanged() {
        let run = |minds: Option<Config>| {
            let mut f = two_listeners(minds);
            f.run(60);
            let will_reads = f.life.snaps.reads.iter().filter(|r| r.0 == Reader::Will).count();
            (f.life.chat().emissions().to_vec(), will_reads)
        };
        let (none, w0) = run(None);
        let (rules, w1) = run(Some(Config::rules()));
        assert!(!none.is_empty());
        assert_eq!(none, rules);
        assert_eq!((w0, w1), (0, 0), "the rule arm reads the world, not the shared picture");
    }

    #[test]
    fn review_reports_state_conflicts() {
        let mut f = Fix::new(&[]);
        let now = f.sim.now();
        let early = GameTime(now.0.saturating_sub(GameTime::HOUR));
        let key = place_key(Stuff::Flour, f.inn);
        let (a, b, c) = (f.cook, f.other, PersonId(if f.other.0 == 2 { 3 } else { 2 }));
        f.soc.minds.observe_state(a, key, 10, early, early, Stability::Mutable);
        f.soc.minds.observe_state(b, key, 7, now, now, Stability::Mutable);
        f.soc.minds.tell_state(a, c, key, true, now);
        f.soc.minds.tell_state(b, c, key, true, now);
        let before = f.life.hash();
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.review(&mut cx);
        assert_eq!(f.life.snaps.conflicts().iter().filter(|x| x.who == c && x.key == key).count(), 1);
        assert_eq!(f.life.hash(), before, "the review only records");
    }

    #[test]
    fn organic_tell_is_given_up_not_done() {
        use crate::intent::Intent as I;
        let mut f = Fix::new(&[]);
        let (who, to) = (f.cook, f.other);
        let now = f.sim.now();
        let claim = world::social::deed("Attack", to, world::Who::Person(who), world::Stuff::None, f.inn, now.day() as u32);
        f.life.plans[who.index()].push(crate::Plan { intent: I::Tell { to, claim: know::claim::Claim::from_gist(&claim) }, mark: 0, until: now.plus(GameTime::DAY), told: Vec::new(), sought: None });
        for _ in 0..(6 * 60) {
            f.run(1);
            if f.life.plans[who.index()].is_empty() { break; }
        }
        assert!(f.life.plans[who.index()].is_empty(), "the telling ended");
        assert!(f.soc.minds.holds(to, &claim).is_none(), "nothing was transferred");
    }

    // --- What residents say besides asking (packet M4) ---

    /// What the cook says to the air.
    fn cook_mutters(f: &Fix) -> Vec<(Option<Motive>, String)> {
        f.life.chat().emissions().iter().filter(|e| e.speaker == f.cook && e.target == SpeechTarget::Open).map(|e| (e.motive, e.surface.clone())).collect()
    }

    /// The candidates `who` has with `other` standing beside it, at a moment the town is at work.
    fn candidates_beside(f: &mut Fix, who: PersonId, other: PersonId) -> Vec<Candidate> {
        let mut stands = f.life.chat_stands(&f.sim);
        let at = stands[who.index()];
        stands[other.index()] = Stand { who: other, place: at.place, tile: at.tile };
        let grid = Grid::build(&stands);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.candidates(who, &at, &stands, &grid, false, true, &mut cx)
    }

    /// Packet 2S8 (hunger asks): a hungry resident asks each person once a day, skips one believed
    /// to hold none, and when everyone near has been asked makes no new ask until the next day.
    #[test]
    fn hunger_asks_each_person_once_a_day() {
        let mut f = Fix::new(&[crate::living::Without::Food]);
        let other = f.other;
        for _ in 0..6 {
            f.run(24 * 60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.morning(&mut cx);
        }
        let n = f.sim.world().people.len() as u32;
        let cook = (0..n).map(PersonId).find(|&p| p != other && f.life.living().expect("living").hunger(p) >= HUNGRY).expect("someone is hungry");
        assert!(f.life.living().expect("living").hunger(cook) >= HUNGRY, "the cook is hungry");
        let asks = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().filter(|c| c.kind == CandKind::ExpressNeed && c.motive == Motive::Hunger && c.target != SpeechTarget::Open).collect::<Vec<_>>();
        let mut asked = Vec::new();
        for _ in 0..40 {
            let Some(c) = asks(&mut f).into_iter().next() else { break };
            assert!(!asked.contains(&c.target), "{:?} was asked twice today: {asked:?}", c.target);
            asked.push(c.target);
            let now = f.sim.now();
            f.life.chat.motives_mut().said(cook, &c, 1, now);
        }
        assert!(!asked.is_empty() && asks(&mut f).is_empty(), "everyone refused: no new ask today: {asked:?}");
        let now = f.sim.now();
        assert!(f.life.chat().motives().outcomes().iter().any(|o| o.who == cook && o.kind == Stuff::Loaf && o.ending == Ending::Unmet && o.at.day() == now.day()));
        // The next day each may be asked again.
        f.run(24 * 60);
        assert!(!asks(&mut f).is_empty(), "a new day lifts it");
    }

    #[test]
    fn hunger_ask_goes_to_one_believed_to_hold_bread_and_skips_one_believed_empty() {
        let mut f = Fix::new(&[crate::living::Without::Food]);
        let other = f.other;
        for _ in 0..6 {
            f.run(24 * 60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.morning(&mut cx);
        }
        let n = f.sim.world().people.len() as u32;
        let cook = (0..n).map(PersonId).find(|&p| p != other && f.life.living().expect("living").hunger(p) >= HUNGRY).expect("someone is hungry");
        let now = f.sim.now();
        let ask_of = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().find(|c| c.kind == CandKind::ExpressNeed && c.motive == Motive::Hunger && c.target != SpeechTarget::Open).map(|c| c.target);
        f.soc.minds.observe_state(cook, person_key(Stuff::Loaf, other), 0, now, now, Stability::Mutable);
        assert_ne!(ask_of(&mut f), Some(SpeechTarget::Person(other)), "believed empty: not asked");
        f.soc.minds.observe_state(cook, person_key(Stuff::Loaf, other), 2, now, now, Stability::Mutable);
        assert_eq!(ask_of(&mut f), Some(SpeechTarget::Person(other)), "believed to hold bread: asked");
    }

    #[test]
    fn mutter_is_voiced_once_per_need() {
        let mut f = Fix::new(&[Without::Food]);
        f.run(150);
        let said = cook_mutters(&f);
        let flour: Vec<_> = said.iter().filter(|m| m.0 == Some(Motive::Shortage(Stuff::Flour))).collect();
        assert_eq!(flour.len(), 1, "one mutter for the need, to nobody in particular: {said:?}");
        assert!(flour[0].1.to_lowercase().contains("wheat") || flour[0].1.to_lowercase().contains("flour"), "{}", flour[0].1);
        // Every need has at most one in the cooldown, and the same need is voiced again after it.
        let mut by_need: BTreeMap<String, usize> = BTreeMap::new();
        for m in &said {
            *by_need.entry(format!("{:?}", m.0)).or_default() += 1;
        }
        assert!(by_need.values().all(|&n| n == 1), "{by_need:?}");
        f.run(240);
        let times: Vec<GameTime> = f.life.chat().emissions().iter().filter(|e| e.speaker == f.cook && e.target == SpeechTarget::Open && e.motive == Some(Motive::Shortage(Stuff::Flour))).map(|e| e.at).collect();
        assert!(times.len() >= 2, "{:?}", cook_mutters(&f));
        assert!(times.windows(2).all(|w| w[1].since(w[0]) >= 3 * GameTime::HOUR), "a few hours between two mutters of one need: {times:?}");
        // A stocked shelf has nothing to mutter about.
        let mut full = Fix::new(&[]);
        full.run(150);
        assert!(!cook_mutters(&full).iter().any(|m| matches!(m.0, Some(Motive::Shortage(_)))), "{:?}", cook_mutters(&full));
    }

    #[test]
    fn a_telling_out_of_earshot_does_not_teach_the_listener() {
        let mut f = Fix::new(&[]);
        let (cook, other) = (f.cook, f.other);
        f.soc.minds.adjust(cook, other, 40, 30, 0);
        f.run(1);
        let now = f.sim.now();
        perceive(cook, f.inn, f.life.living().unwrap(), &mut f.soc.minds, now, None);
        let candidate = candidates_beside(&mut f, cook, other).into_iter()
            .find(|c| c.kind == CandKind::Tell && c.target == SpeechTarget::Person(other)).unwrap();
        let key = candidate.claim().unwrap().key;
        // The two were together when the plan was made. At delivery they are far apart.
        let target = crate::speech::resident_stands(&f.sim)[other.index()];
        let far = Stand { who: cook, place: None, tile: world::Pos::new(if target.tile.x < 22 { 43 } else { 0 }, 0) };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        assert!(f.life.say_candidate(cook, &far, &candidate, &mut cx));
        let line = f.life.chat().recent().last().unwrap();
        assert!(line.deliveries.iter().any(|d| d.listener == other && d.reach == crate::speech::Reach::OutOfRange));
        assert!(!f.life.chat().motives().learn.iter().any(|l| {
            matches!(l, Learn::Told { who, teller, key: k, .. } if (*who, *teller, *k) == (other, cook, key))
        }));
    }

    #[test]
    fn news_goes_to_who_does_not_know() {
        let mut f = Fix::new(&[]);
        let (cook, other) = (f.cook, f.other);
        f.soc.minds.adjust(cook, other, 40, 30, 0);
        f.run(1);
        let (now, inn) = (f.sim.now(), f.inn);
        perceive(cook, inn, f.life.living().expect("living"), &mut f.soc.minds, now, None);
        let news = |c: &[Candidate]| c.iter().filter(|c| c.kind == CandKind::Tell).cloned().collect::<Vec<_>>();
        let first = news(&candidates_beside(&mut f, cook, other));
        assert_eq!(first.len(), 1, "something seen at the work is news to a liked neighbour");
        let c = &first[0];
        assert_eq!(c.target, SpeechTarget::Person(other));
        let claim = c.claim().expect("a claim");
        assert_eq!(claim.key.subject, inn.0 | PLACE_BIT, "it is about the inn it saw");
        assert!(matches!(admit::admit(c.plan.as_ref().expect("a plan"), c.claim(), &SpeakerView { minds: &f.soc.minds, who: cook, now }, &c.intent), Admission::Admitted(_)), "from its own observation");
        assert_ne!(c.plan.as_ref().expect("a plan").certainty, Certainty::Heard);
        // Once it is believed that the neighbour knows it, it is not news.
        f.soc.minds.note_saw_observe(cook, other, claim.key, now);
        let again = news(&candidates_beside(&mut f, cook, other));
        assert!(again.iter().all(|c| c.claim().map(|x| x.key) != Some(claim.key)), "{again:?}");
        // Nor to someone who is not liked.
        let mut cold = Fix::new(&[]);
        let (cook, other) = (cold.cook, cold.other);
        cold.soc.minds.adjust(cook, other, 40, -40, 0);
        cold.run(1);
        let (now, inn) = (cold.sim.now(), cold.inn);
        perceive(cook, inn, cold.life.living().expect("living"), &mut cold.soc.minds, now, None);
        assert!(news(&candidates_beside(&mut cold, cook, other)).is_empty());
    }

    #[test]
    fn hearsay_is_marked_heard() {
        let mut f = Fix::new(&[]);
        let (cook, other) = (f.cook, f.other);
        let teller = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != cook && p != other).expect("a third");
        f.soc.minds.adjust(cook, other, 40, 30, 0);
        f.run(1);
        let now = f.sim.now();
        let shop = f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).expect("a shop").id;
        let key = place_key(Stuff::Wood, shop);
        f.life.chat.motives_mut().learn.push(Learn::Told { who: cook, teller, key, value: Some(4), at: now });
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.learn_heard(&mut cx);
        }
        let says = |f: &mut Fix| candidates_beside(f, cook, other).into_iter().find(|c| c.kind == CandKind::Tell && c.claim().map(|x| x.key) == Some(key));
        let c = says(&mut f).expect("it passes on what it was told");
        let plan = c.plan.as_ref().expect("a plan");
        assert_eq!(plan.certainty, Certainty::Heard);
        assert_eq!(c.motive, Motive::Question);
        let view = SpeakerView { minds: &f.soc.minds, who: cook, now };
        assert!(matches!(admit::admit(plan, c.claim(), &view, &c.intent), Admission::Admitted(admit::Support::Told { teller: Some(t), .. }) if t == teller));
        // The one who told it is not told it back, and a teller found wanting is not passed on.
        assert_ne!(c.target, SpeechTarget::Person(teller));
        for _ in 0..8 {
            f.soc.minds.note_outcome(cook, teller, TrustDomain::StockReport, false, now);
        }
        assert!(says(&mut f).is_none(), "trust decides whether it is passed on");
    }

    #[test]
    fn greeting_once_per_pair_per_day() {
        let (a, b, c) = (PersonId(1), PersonId(2), PersonId(3));
        let greet = |to: PersonId| Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
        let at = |h: u64| GameTime(0).plus(3 * GameTime::DAY + h * GameTime::HOUR);
        let mut m = Motives::default();
        assert!(m.may_greet(a, b, at(8)));
        m.said(a, &greet(b), 0, at(8));
        // Neither of the two greets the other again the same day, and others are not held back.
        assert!(!m.may_greet(a, b, at(9)) && !m.may_greet(b, a, at(11)));
        assert!(m.may_greet(a, c, at(9)) && m.may_greet(b, c, at(9)));
        // The afternoon is the same day.
        assert!(!m.may_greet(a, b, at(12)) && !m.may_greet(b, a, at(13)));
        assert!(m.may_greet(a, b, at(8 + 24)));
        m.said(b, &greet(a), 0, at(8 + 25));
        assert!(!m.may_greet(a, b, at(8 + 30)));
        assert_eq!(m.tally().by_class[Class::Greeting as usize], 2);
    }

    #[test]
    fn a_fact_is_not_told_twice_to_one_listener_in_a_day_and_a_remark_not_twice_in_a_day() {
        let (a, b, c) = (PersonId(1), PersonId(2), PersonId(3));
        let key = StateKey { kind: 7, subject: 9 };
        let mut k = lingua::english::Content::new(Concept::Be);
        k.quality = Some(Quality::Fine);
        let tell = |to: PersonId, n: i32| Candidate { id: 1, kind: CandKind::Tell, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: Some(key), expected_cost: 0, urgency: 0, relevance: 0, plan: Some(have_plan(Concept::Flour, n as u32)), intent: Intent::Sincere, alt_of: None };
        let remark = |to: PersonId| Candidate { kind: CandKind::Remark, evidence: None, ..tell(to, 0) };
        let at = |d: u64, h: u64| GameTime(0).plus(d * GameTime::DAY + h * GameTime::HOUR);
        let mut m = Motives::default();
        assert_eq!(m.repeat_state(a, &tell(b, 4), at(3, 8)), (0, false));
        m.said(a, &tell(b, 4), 0, at(3, 8));
        // The same fact to the same listener is a repeat; to another it is not; a changed fact is new.
        assert_eq!(m.repeat_state(a, &tell(b, 4), at(3, 12)), (1, true));
        assert_eq!(m.repeat_state(a, &tell(c, 4), at(3, 12)), (0, false));
        assert!(!m.repeat_state(a, &tell(b, 3), at(3, 12)).1);
        // A day later it may be told again, with one said already counted.
        assert_eq!(m.repeat_state(a, &tell(b, 4), at(4, 8)), (1, false));
        // A remark is held for the day whoever hears it.
        m.said(a, &remark(b), 0, at(3, 9));
        assert!(m.repeat_state(a, &remark(c), at(3, 15)).1);
        assert!(!m.repeat_state(a, &remark(c), at(4, 9)).1);
        // The blocked line scores as cooling and the inhibit feature is whole.
        let st = ScoreState { blocked: true, repeats: 1, ..ScoreState::default() };
        assert!(score(&remark(c), &st) < Fx::ZERO);
        // The surfaces said lately are kept for a week and bounded.
        m.note_surface(a, "Well, hey.", at(3, 8));
        assert!(m.said_lately(a, "Well, hey.", at(9, 8)) && !m.said_lately(a, "Well, hey.", at(11, 8)) && !m.said_lately(b, "Well, hey.", at(3, 8)));
        for n in 0..100 {
            m.note_surface(a, &format!("line {n}"), at(3, 9));
        }
        assert!(m.surfaces[&a.0].len() <= 64);
    }
}

#[cfg(test)]
mod flour_tests {
    use super::*;
    use crate::fixtures::{self, FARMER, KEEPER};
    use crate::organic::SpeechMode;

    fn lines(f: &fixtures::Flour) -> Vec<(PersonId, SpeechTarget, Option<Motive>, String)> {
        f.life.chat().emissions().iter().map(|e| (e.speaker, e.target, e.motive, e.surface.clone())).collect()
    }

    fn coins(f: &fixtures::Flour, who: PersonId) -> u32 {
        f.life.living().expect("living").ledger.coins(crate::ledger::Account::Person(who))
    }

    fn flour_of(f: &fixtures::Flour, who: PersonId) -> i32 {
        admit::world_stock(&f.life.living().expect("living").things, Stuff::Flour, Holder::Person(who))
    }

    #[test]
    fn flour_fixture_follow_through() {
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        let (kc, fc, ff) = (coins(&f, KEEPER), coins(&f, FARMER), flour_of(&f, FARMER));
        // The purses are read as the flour sale is booked. Later in the window the keeper sells
        // loaves to the same neighbours (packet M7: hungry customers at the inn), which moves coins
        // between these purses again; the flour trade is judged by what it moved at the time.
        let mut at_sale = None;
        for _ in 0..360 {
            f.sim.advance(60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.tick(&mut cx);
            let booked = f.life.chat().motives().outcomes().iter().any(|o| o.who == KEEPER && o.to == FARMER && matches!(o.ending, Ending::Bought { .. }));
            if at_sale.is_none() && booked {
                at_sale = Some((coins(&f, KEEPER), coins(&f, FARMER)));
            }
        }
        let said = lines(&f);
        let to = |a: PersonId, b: PersonId| said.iter().filter(|l| l.0 == a && l.1 == SpeechTarget::Person(b)).count();
        // The request is put, and the farmer answers it.
        assert!(said.iter().any(|l| l.0 == KEEPER && l.1 == SpeechTarget::Person(FARMER) && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.3.contains("flour")));
        assert!(to(FARMER, KEEPER) >= 1, "the farmer answered");
        // Nobody says "Pardon?" to an answer it understood.
        assert!(!said.iter().any(|l| l.3.contains("Pardon")), "{said:?}");
        // The same request to the same person is put at most once.
        let asks = said.iter().filter(|l| l.0 == KEEPER && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.1 == SpeechTarget::Person(FARMER)).count();
        assert_eq!(asks, 1, "{said:?}");
        // The trade: stock and coins moved together, and both sides know what they saw.
        let outcomes = f.life.chat().motives().outcomes();
        let bought = outcomes.iter().find_map(|o| match o.ending {
            Ending::Bought { qty, coins } if o.who == KEEPER && o.to == FARMER => Some((qty, coins)),
            _ => None,
        });
        let (qty, paid) = bought.unwrap_or_else(|| panic!("no sale and no reason recorded: {outcomes:?} {said:?}"));
        assert_eq!((qty, paid), (2, 6), "two for six coins: three a measure to a neighbour");
        let (kc_sale, fc_sale) = at_sale.expect("the sale is booked within the window");
        assert_eq!((kc_sale, fc_sale), (kc - paid, fc + paid));
        assert_eq!((flour_of(&f, FARMER), flour_of(&f, KEEPER)), (ff - qty as i32, qty as i32));
        assert_eq!(f.life.living().unwrap().reconcile(), Ok(()));
        let now = f.sim.now();
        let farmer_sees = f.soc.minds.state(FARMER, person_key(Stuff::Flour, FARMER), now).and_then(|v| v.value);
        assert_eq!(farmer_sees, Some(ff - qty as i32));
        let keeper_sees = f.soc.minds.state(KEEPER, place_key(Stuff::Flour, f.at.inn), now).and_then(|v| v.value);
        assert_eq!(keeper_sees, Some(qty as i32));
    }

    #[test]
    fn answered_motive_does_not_repeat() {
        // The farmer holds none: the keeper is told so, is not made to ask again, and goes on to
        // others; when nobody is left the need is recorded as unmet. Nothing is asked twice.
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        let l = f.life.living.as_mut().expect("living");
        let lot = l.things.held_by(FARMER).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Stuff::Flour)).expect("a lot");
        l.things.move_to(lot, world::things::At::Held(fixtures::SMITH)).expect("moved away");
        l.things.set_owner(lot, world::things::Owner::Person(fixtures::SMITH)).expect("owned away");
        for _ in 0..(8 * 60) {
            f.sim.advance(60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.tick(&mut cx);
        }
        let said = lines(&f);
        assert!(!said.iter().any(|l| l.3.contains("Pardon")), "{said:?}");
        let mut asked: Vec<(PersonId, SpeechTarget)> = said.iter().filter(|l| l.0 == KEEPER && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.3.contains("bring me")).map(|l| (l.0, l.1)).collect();
        let n = asked.len();
        asked.sort_by_key(|a| format!("{:?}", a.1));
        asked.dedup();
        assert_eq!(asked.len(), n, "no one was asked twice: {said:?}");
        assert!(said.iter().any(|l| l.0 == FARMER && l.1 == SpeechTarget::Person(KEEPER) && l.3.contains("don't have")), "the farmer says why: {said:?}");
        let outcomes = f.life.chat().motives().outcomes();
        assert!(outcomes.iter().any(|o| o.ending == Ending::NoStock && o.to == FARMER), "{outcomes:?}");
        // The stranger, who names his grain, is asked next and sells; the farmer, who holds none, does not.
        assert!(!outcomes.iter().any(|o| matches!(o.ending, Ending::Bought { .. }) && o.to == FARMER), "{outcomes:?} {said:?}");
        // The keeper learnt from the answer, with the farmer as the source.
        let v = f.soc.minds.state(KEEPER, person_key(Stuff::Flour, FARMER), f.sim.now()).expect("the keeper was told");
        assert_eq!((v.value, v.teller), (Some(0), Some(FARMER)));
    }

    #[test]
    fn resident_answer_updates_listener_state_belief() {
        use crate::speech::{Utter, Volume};
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        let key = person_key(Stuff::Flour, FARMER);
        assert!(f.soc.minds.state(KEEPER, key, f.sim.now()).is_none(), "the keeper does not know what the farmer carries");
        let stands = crate::speech::resident_stands(&f.sim);
        let from = stands[FARMER.index()];
        let id = 9000;
        let u = Utter { id, speaker: FARMER, from, text: "I have six measures of flour.".into(), volume: Volume::Say, to: Some(KEEPER) };
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.say(u, &mut cx);
        }
        for _ in 0..3 {
            f.sim.advance(60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.tick(&mut cx);
        }
        let v = f.soc.minds.state(KEEPER, key, f.sim.now()).expect("the keeper heard it");
        assert_eq!((v.value, v.teller), (Some(6), Some(FARMER)));
        assert!(v.evidence < world::Evidence::Witnessed, "told, not seen");
        assert!(!lines(&f).iter().any(|l| l.3.contains("Pardon")), "an understood answer is not met with Pardon");
    }
    fn run_minutes(f: &mut fixtures::Flour, minutes: u32) {
        for _ in 0..minutes {
            f.sim.advance(60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.tick(&mut cx);
        }
    }

    #[test]
    fn heard_report_checked_moves_trust() {
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport).successes, 0);
        let stands = crate::speech::resident_stands(&f.sim);
        let u = crate::speech::Utter { id: 9000, speaker: FARMER, from: stands[FARMER.index()], text: "I have six measures of flour.".into(), volume: crate::speech::Volume::Say, to: Some(KEEPER) };
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.say(u, &mut cx);
        }
        run_minutes(&mut f, 360);
        // The farmer told the keeper what she held; the sale showed the keeper the same figure.
        let t = f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport);
        assert_eq!((t.successes, t.failures), (1, 0), "{:?}", lines(&f));
        // Hearing her say it also told the keeper that the farmer knows her stock.
        assert!(f.soc.minds.believes_knows(KEEPER, FARMER, person_key(Stuff::Flour, FARMER)).is_some());
        // Other domains and the other direction are untouched.
        assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::Price).successes, 0);
        assert_eq!(f.soc.minds.trust(FARMER, KEEPER, TrustDomain::StockReport).successes, 0);
    }

    #[test]
    fn a_wrong_report_checked_lowers_trust() {
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        let key = person_key(Stuff::Flour, FARMER);
        // The farmer says nine while she holds six; the keeper takes it in unchecked.
        let (stands, now) = (crate::speech::resident_stands(&f.sim), f.sim.now());
        let u = crate::speech::Utter { id: 9000, speaker: FARMER, from: stands[FARMER.index()], text: "I have nine measures of flour.".into(), volume: crate::speech::Volume::Say, to: Some(KEEPER) };
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.say(u, &mut cx);
        }
        run_minutes(&mut f, 2);
        assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport).failures, 0, "heard, not yet checked ({now:?})");
        // A sale in her hand shows the keeper what she held.
        f.life.chat.motives_mut().note_sold(KEEPER, FARMER, Stuff::Flour, 2, 6, true, f.sim.now());
        run_minutes(&mut f, 2);
        let t = f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport);
        assert_eq!((t.successes, t.failures), (0, 1));
        let _ = key;
    }

    #[test]
    fn stranger_names_his_grain() {
        let mut f = fixtures::flour(false);
        let (stands, words) = (crate::speech::resident_stands(&f.sim), |f: &mut fixtures::Flour| {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects, stands: Vec::new(), quote: None, requests: &[] };
            f.life.chat.words(fixtures::STRANGER, &g)
        });
        let _ = stands;
        assert!(!words(&mut f).1.contains(&Concept::Wheat), "old mode keeps its vocabulary");
        let mut o = fixtures::flour(false);
        o.life.set_speech_mode(SpeechMode::Organic);
        o.life.chat.set_mode(SpeechMode::Organic);
        let (knows, says) = words(&mut o);
        assert!(knows.contains(&Concept::Wheat) && says.contains(&Concept::Wheat));
    }

    #[test]
    fn gift_with_pending_request_raises_suspicion_in_town() {
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        let now = f.sim.now();
        f.life.chat.set_lab(true);
        let sales = f.life.chat().counters().sales;
        // The farmer has an open request of the keeper, and a gift to give: she likes the keeper well.
        let asked = Candidate { id: 1, kind: CandKind::ExpressNeed, target: SpeechTarget::Person(KEEPER), motive: Motive::Shortage(Stuff::Wood), evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
        f.life.chat.motives_mut().said(FARMER, &asked, 2, now);
        f.soc.minds.adjust(FARMER, KEEPER, 100, 100, 50);
        let liking = f.soc.minds.relation(KEEPER, FARMER).liking;
        let stands = crate::speech::resident_stands(&f.sim);
        let u = crate::speech::Utter { id: 9100, speaker: KEEPER, from: stands[KEEPER.index()], text: "Can you bring me some flour?".into(), volume: crate::speech::Volume::Say, to: Some(FARMER) };
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.say(u, &mut cx);
        }
        run_minutes(&mut f, 6);
        let said = lines(&f);
        assert!(said.iter().any(|l| l.0 == FARMER && l.3.contains("Yes")), "she gave it: {said:?}");
        let deeds = f.life.chat.take_deed_trace();
        let applied = deeds.iter().filter(|d| d.outcome == crate::speech::DeedOutcome::Applied).collect::<Vec<_>>();
        assert_eq!(applied.iter().filter(|d| d.trigger == 9100 && matches!(d.deed, crate::reply::Deed::Gift { .. })).count(), 1, "{deeds:?}");
        let other_sales = applied.iter().filter(|d| d.trigger != 9100 && matches!(d.deed, crate::reply::Deed::Sell { .. })).count();
        assert_eq!(f.life.chat().counters().sales - sales, other_sales as u32, "{deeds:?}");
        assert!(f.life.chat().motives().suspicion(KEEPER, FARMER, f.sim.now()) > 0, "{said:?}");
        assert_eq!(f.soc.minds.relation(KEEPER, FARMER).liking, liking, "a gift read as a motive does not warm");
        // A gift without a request open warms instead (when the receiver likes the thing) or leaves no suspicion.
        let mut g = fixtures::flour(false);
        g.life.set_speech_mode(SpeechMode::Organic);
        g.soc.minds.adjust(FARMER, KEEPER, 100, 100, 50);
        g.soc.minds.adjust(KEEPER, FARMER, 100, 50, 50);
        let u = crate::speech::Utter { id: 9100, speaker: KEEPER, from: stands[KEEPER.index()], text: "Can you bring me some flour?".into(), volume: crate::speech::Volume::Say, to: Some(FARMER) };
        {
            let mut cx = Ctx { sim: &mut g.sim, soc: &mut g.soc, board: &mut g.board };
            g.life.say(u, &mut cx);
        }
        run_minutes(&mut g, 6);
        assert_eq!(g.life.chat().motives().suspicion(KEEPER, FARMER, g.sim.now()), 0);
    }


    #[test]
    fn flour_follow_through_is_deterministic() {
        let go = || {
            let mut f = fixtures::flour(false);
            f.life.set_speech_mode(SpeechMode::Organic);
            for _ in 0..180 {
                f.sim.advance(60);
                let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
                f.life.tick(&mut cx);
            }
            (lines(&f), f.life.chat().motives().outcomes().to_vec(), f.life.hash())
        };
        assert_eq!(go(), go());
    }
}

/// 3S5b: admission reads the claim from the candidate's message.
#[cfg(test)]
mod message_claim {
    use super::*;
    use crate::timeline::{advance, Timeline};
    use crate::Board;
    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    struct Run {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
    }

    impl Timeline for Run {
        fn simulation(&mut self) -> &mut Sim {
            &mut self.sim
        }
        fn resolve(&mut self) {
            let mut timed = Vec::new();
            self.sim.drain_timed(&mut timed);
            for happening in timed {
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                let _ = self.life.happening(&happening, None, &mut cx);
            }
        }
        fn minute(&mut self) {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let _ = self.life.tick(&mut cx);
        }
        fn morning(&mut self) {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let _ = self.life.morning(&mut cx);
        }
    }

    /// Seed 1, ten days, organic speech: every (claim made, message made) pair of the candidates.
    fn made() -> Vec<(Option<Claim>, Option<lingua::mcl::Message>)> {
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.record_choices(false);
        life.set_living(&sim);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let mut t = Run { sim, soc, board, life };
        t.morning();
        MADE.with(|m| m.borrow_mut().clear());
        for _ in 0..10 {
            let _ = advance(&mut t, GameTime::DAY as u32);
        }
        MADE.with(|m| std::mem::take(&mut *m.borrow_mut()))
    }

    #[test]
    fn admission_reads_the_claim_from_the_message() {
        let all = made();
        let claims: Vec<_> = all.iter().filter(|(c, _)| c.is_some()).collect();
        assert!(!claims.is_empty(), "a ten-day run makes candidates that claim a state");
        for (claim, message) in &all {
            // A claim is read from the line's own message: a line that claims has one.
            assert!(claim.is_none() || message.is_some(), "{claim:?}");
        }
        // The named case keeps the work place's key: the shelf's, not the speaker's own.
        let key = place_key(Stuff::Flour, PlaceId(3));
        assert_eq!(shortage_claim(key, 2), Claim { key, value: Some(2) });
        assert_ne!(key, person_key(Stuff::Flour, PersonId(3)));
    }

    #[test]
    fn a_line_with_no_state_is_admitted_as_before() {
        let all = made();
        assert!(all.iter().any(|(c, _)| c.is_none()), "some lines claim no state");
        let cand = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
        assert_eq!(cand.claim(), None);
        // A message that is not "the subject has the kind" asserts no state.
        let greet = crate::answer::Said::of(have_plan(Concept::Flour, 3), None);
        let lingua::mcl::Operation::Say { message, .. } = &greet.op else { panic!("a say") };
        assert_eq!(admit::claim_of(Some(message)), None, "a plan's message names the speaker, not a state key");
        let minds = know::Minds::new(4);
        let view = SpeakerView { minds: &minds, who: PersonId(0), now: GameTime(0) };
        let hello = plan(Act::Greet, None);
        assert_eq!(admit::admit(&hello, cand.claim(), &view, &Intent::Sincere), Admission::Admitted(admit::Support::NotAssertive));
        assert_eq!(admit::admit(&have_plan(Concept::Flour, 3), cand.claim(), &view, &Intent::Sincere), Admission::Refused(admit::Reason::NoClaim));
    }

    #[test]
    fn a_mutters_claim_is_the_shelf_not_the_need() {
        let key = place_key(Stuff::Flour, PlaceId(3));
        let message = admit::claim_message(shortage_claim(key, 2));
        let (read, value) = know::state::from_message(&message).expect("a state");
        // "I need flour" says nothing of a place; the message holds the work place's stock.
        assert_eq!((read, value), (key, Some(2)));
        assert_ne!(read.subject & PLACE_BIT, 0, "the subject is a place");
        let mut k = lingua::english::Content::new(Concept::Need);
        k.agent = Arg::Speaker;
        k.thing = Arg::Thing { concept: Concept::Flour, det: Det::Bare, referent: None };
        let said = crate::answer::Said::of(plan(Act::Assert, Some(k)), None);
        let lingua::mcl::Operation::Say { message, .. } = &said.op else { panic!("a say") };
        assert_eq!(admit::claim_of(Some(message)), None, "the plan's own message holds no state key");
    }
}
