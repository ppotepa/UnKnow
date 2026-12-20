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
//! `motive/murmur.rs` the sources of candidates, `motive/tests*` the fixtures and tests.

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

mod candidates;
mod murmur;
mod rank;

pub use rank::{score, CandKind, Candidate, ScoreState};
pub(crate) use rank::{cooldown_of, tag};
use rank::{chosen, scores_order};

#[cfg(test)]
mod flour_tests;
#[cfg(test)]
mod message_claim;
#[cfg(test)]
mod tests;
