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
//!
//! Layout (S08): `motive/rank.rs` holds the candidate and its score, `motive/candidates.rs` and
//! `motive/murmur.rs` the sources of candidates, `motive/trace.rs` the record of why each decision came
//! out as it did (written by the turn, read by nothing that decides), `motive/tests*` the fixtures and tests.

use crate::item_words::ThingWords;
use std::collections::BTreeMap;

use kernel::{draw, draw_below, stream, Fx, GameTime, PersonId, PlaceId};
use mind::heads::{at, Feats, HEADS};
use know::other::{Claim as OtherClaim, TrustDomain};
use know::state::{Stability, StateKey};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Daypart, Det, Quality, Time};
use lingua::say::Arg;
use lingua::speech_plan::{LanguageContext, SpeechPlan};
use lingua::voice::PHRASES;
// Test files of the lane T4 still read through `Engine`; T4 drops this line.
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
    /// The claim each resident's line of news or passing on would tell: to whom, and of which intent.
    passing: BTreeMap<u32, (PersonId, know::claim::Claim, Option<u32>)>,
    small: SmallTalk,
    /// Promises and loans said and admitted, and how they ended (packet L5).
    spoken: crate::commitment::Promises,
    /// The fingerprint of the context of the last decision of a resident's own line, and how many
    /// such decisions built one (packet 3S6). Read by 3S9; in no hash.
    pub last_print: u64,
    pub prints: u32,
    /// The answer of the last self-started line said, and how the adapter took its plan (3S7c).
    /// Read by 3S9; in no hash.
    pub last_answer: Option<(crate::answer::Said, crate::answer::Via)>,
    /// Why each resident's decisions came out as they did (B05B). Written by the turn, read by nothing
    /// that decides; in no hash.
    trace: trace::Trace,
    /// A bounded laboratory projection, outside the hash.
    initiative: Option<Box<initiative::InitiativeTrace>>,
}


pub mod appraisal;
pub mod initiative;
mod say;
mod state;
mod stock;
mod tick;
mod trace;
mod turn;
mod words;

pub use trace::{Decision, Fate, Passed, Pick, Trace, TRACE_KEEP};
use trace::Turn;

pub use words::{concept_of, have_plan, need_plan, person_key, place_key, planned_need};
pub(crate) use stock::{hungry_for, knows_and_trusted, needed_kind, shortages, Grid, Stock};
#[allow(unused_imports)]
use stock::{perceive, within};
use crate::sight::{gap, Sight};
#[allow(unused_imports)]
use words::{believed, daypart, kinds_for};
#[cfg(test)]
use words::plan;

mod candidates;
mod murmur;
mod news;
mod passed;
mod people;
mod rank;

pub use rank::{score, terms, CandKind, Candidate, ScoreState, Terms};
pub(crate) use rank::{cooldown_of, tag};
use rank::{chosen, scores_order};
pub(crate) use passed::{Tellings, Wordings};
use passed::SmallTalk;

#[cfg(test)]
mod flour_tests;
#[cfg(test)]
mod message_claim;
#[cfg(test)]
mod tests;
