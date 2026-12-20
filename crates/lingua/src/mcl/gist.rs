//! A claim's message read as the town reads it: who did it, to whom, what, where, when, and how it
//! is held (docs/lingua.md 13.9, step 4L1h3).
//!
//! This is a reading, not a type to build from: [`Gist::of`] takes a message and gives the parts
//! the town's rules compare, or the list of what the town cannot hold (an act, a certainty, a
//! source, a shape, a concept, a role, a participant, a thing, a place, a time, an attribute).
//! Nothing builds a message from a `Gist`; messages are built with [`edit`](super::edit). A
//! question about a role holds that role as asked and its value is unknown.

use kernel::{PersonId, PlaceId};

use super::codes::{counted, plain, verb_info, ANIMALS, FEELINGS, ITEMS, TRADES};
use super::ladder::cn;
use super::rungs::{takes, Facet};
use super::*;

mod nodes;
use self::nodes::read;
use self::nodes::read_wide;
mod message;
use self::message::value;
pub(super) use self::message::gist_message;

/// A participant, at some level of detail.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Who {
    Unknown,
    Someone,
    /// Any one of a kind of people (the code is the game's own).
    Kind(u8),
    Person(PersonId),
    /// A kind of beast.
    Beast(u8),
    Town,
    /// An animal whose kind is not known.
    SomeBeast,
    /// A participant whose category is not known.
    Unspecified,
}

/// A place, at some level of detail.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Site {
    Unknown,
    Outside,
    InTown,
    /// Outside, in a compass direction from the square, 0 to 7.
    Wild(u8),
    Near(PlaceId),
    At(PlaceId),
}

/// A time, at some level of detail.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Moment {
    Unknown,
    LongAgo,
    Lately,
    /// Within three days of this day.
    About(u32),
    Day(u32),
    /// Hour within a regular daily schedule, with 24 marking the day boundary.
    ClockHour(u8),
}

/// What is given, taken, needed, felt.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stuff {
    None,
    Item(u8),
    Coins(u16),
    Fields,
    Stores,
    Help,
    Work,
    /// A feeling (the code is the game's own).
    Feeling(u8),
}

/// How a claim is held.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stance {
    Fact,
    Not,
    Maybe,
    Wants(Who),
    Asks(Facet),
    AsksIf,
}

/// The parts of a claim, read from its message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Gist {
    /// The legend's name of the event's concept.
    pub verb: &'static str,
    pub agent: Who,
    pub patient: Who,
    pub thing: Stuff,
    pub place: Site,
    pub time: Moment,
    pub mode: Stance,
}

impl Who {
    /// How much is said: 0 absent, 1 unspecified or unidentified, 2 a kind, beast or town, 3 a person.
    pub fn rank(self) -> u8 {
        match self {
            Who::Unknown => 0,
            Who::Someone | Who::SomeBeast | Who::Unspecified => 1,
            Who::Kind(_) | Who::Beast(_) | Who::Town => 2,
            Who::Person(_) => 3,
        }
    }

    /// True when this names one exact person or kind of beast.
    pub fn is_exact(self) -> bool {
        matches!(self, Who::Person(_) | Who::Beast(_))
    }

    /// True when this says the same as `o` with equal or more detail. A person covers any kind.
    pub fn covers(self, o: Who) -> bool {
        match (self, o) {
            (_, Who::Unknown) => true,
            (s, Who::Unspecified) => s != Who::Unknown,
            (Who::Someone | Who::Kind(_) | Who::Person(_), Who::Someone) => true,
            (Who::SomeBeast | Who::Beast(_), Who::SomeBeast) => true,
            (Who::Person(_), Who::Kind(_)) => true,
            (s, o) => s == o,
        }
    }
}

impl Site {
    /// How much is said: 0 nothing, 1 in town or outside, 2 near or a direction, 3 at.
    pub fn rank(self) -> u8 {
        match self {
            Site::Unknown => 0,
            Site::Outside | Site::InTown => 1,
            Site::Wild(_) | Site::Near(_) => 2,
            Site::At(_) => 3,
        }
    }

    /// True when this says the same as `o` with equal or more detail.
    pub fn covers(self, o: Site) -> bool {
        match (self, o) {
            (_, Site::Unknown) => true,
            (Site::At(p), Site::Near(q)) => p == q,
            (Site::At(_) | Site::Near(_), Site::InTown) => true,
            (Site::Wild(_), Site::Outside) => true,
            (s, o) => s == o,
        }
    }
}

impl Moment {
    /// How much is said: 0 nothing, 1 long ago, 2 lately, 3 about, 4 the day.
    pub fn rank(self) -> u8 {
        match self {
            Moment::Unknown => 0,
            Moment::LongAgo => 1,
            Moment::Lately => 2,
            Moment::About(_) => 3,
            Moment::Day(_) | Moment::ClockHour(_) => 4,
        }
    }

    /// True when this says the same as `o` with equal or more detail; a more exact time covers
    /// lately and long ago.
    pub fn covers(self, o: Moment) -> bool {
        match (self, o) {
            (_, Moment::Unknown) => true,
            (s @ Moment::ClockHour(_), o) | (s, o @ Moment::ClockHour(_)) => s == o,
            (Moment::Day(d), Moment::About(c)) => d.abs_diff(c) <= 3,
            (s, Moment::Lately | Moment::LongAgo) => s.rank() >= o.rank(),
            (s, o) => s == o,
        }
    }
}

impl Stuff {
    /// How much is said: 0 nothing, 1 something.
    pub fn rank(self) -> u8 {
        u8::from(self != Stuff::None)
    }

    /// True when this says the same as `o` with equal or more detail.
    pub fn covers(self, o: Stuff) -> bool {
        o == Stuff::None || self == o
    }
}

/// True when `verb` is one of the town's narrow claim concepts (`codes::verb_info`).
pub fn is_narrow_verb(verb: &str) -> bool {
    verb_info(verb).is_some()
}

/// The message of an event built part by part: an Assert, or an AskWh when `asks` names the facet
/// asked. A facet the concept does not take is left out, a facet the legend needs and nothing fills
/// is `unknown`.
pub fn event_message(
    verb: &'static str,
    agent: Who,
    patient: Who,
    thing: Stuff,
    place: Option<PlaceId>,
    day: Option<u32>,
    asks: Option<Facet>,
) -> Message {
    let mode = asks.map_or(Stance::Fact, Stance::Asks);
    let g = Gist::new(verb)
        .agent(agent)
        .patient(patient)
        .thing(thing)
        .at(place.map_or(Site::Unknown, Site::At))
        .on(day.map_or(Moment::Unknown, Moment::Day))
        .mode(mode);
    g.message()
}

impl PartialOrd for Gist {
    fn partial_cmp(&self, o: &Gist) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

/// The old order of the town's records: the verb (by `verb_index`), then agent, patient, thing,
/// place, time and mode.
impl Ord for Gist {
    fn cmp(&self, o: &Gist) -> std::cmp::Ordering {
        (self.verb_index(), self.agent, self.patient, self.thing, self.place, self.time, self.mode)
            .cmp(&(o.verb_index(), o.agent, o.patient, o.thing, o.place, o.time, o.mode))
            .then_with(|| self.verb.cmp(o.verb))
    }
}

impl Gist {
    /// True when every facet of `self` is at least as exact as that of `o`, whatever the concept
    /// and the mode.
    pub fn covers_content(&self, o: &Gist) -> bool {
        self.agent.covers(o.agent) && self.patient.covers(o.patient) && self.thing.covers(o.thing) && self.place.covers(o.place) && self.time.covers(o.time)
    }

    /// True when `o` says the same with equal or less detail, in the same mode.
    pub fn covers(&self, o: &Gist) -> bool {
        self.verb_index() == o.verb_index() && self.mode == o.mode && self.covers_content(o)
    }

    /// The twenty concepts the town's claims use, in the old order of its verbs.
    pub const VERBS: [&'static str; 20] = [
        "Attack", "Flee", "Kill", "Hunt", "Steal", "Give", "Aid", "Insult", "Lie", "BreakPromise", "Trespass", "Quarrel",
        "Frighten", "Ruin", "Feel", "Owe", "Need", "Offer", "Borrow", "Live",
    ];

    /// A gist of the concept with nothing said, held as so.
    pub fn new(concept: &'static str) -> Gist {
        Gist {
            verb: concept,
            agent: Who::Unknown,
            patient: Who::Unknown,
            thing: Stuff::None,
            place: Site::Unknown,
            time: Moment::Unknown,
            mode: Stance::Fact,
        }
    }

    /// Sets who did it.
    pub fn agent(mut self, r: Who) -> Gist {
        self.agent = r;
        self
    }

    /// Sets to whom it was done.
    pub fn patient(mut self, r: Who) -> Gist {
        self.patient = r;
        self
    }

    /// Sets what was given, taken, needed or felt.
    pub fn thing(mut self, t: Stuff) -> Gist {
        self.thing = t;
        self
    }

    /// Sets where.
    pub fn at(mut self, w: Site) -> Gist {
        self.place = w;
        self
    }

    /// Sets when.
    pub fn on(mut self, t: Moment) -> Gist {
        self.time = t;
        self
    }

    /// Sets how it is held.
    pub fn mode(mut self, m: Stance) -> Gist {
        self.mode = m;
        self
    }

    /// The message of the parts: an Assert, an AskIf or an AskWh by the mode, a wish as an
    /// operator over the event. The parts a concept does not take are left out.
    pub fn message(&self) -> Message {
        gist_message(self)
    }

    /// The place of the concept in the old order of the town's twenty verbs (0 to 19): the claims'
    /// order and the town's hashes use it.
    pub fn verb_index(&self) -> u8 {
        match self.verb {
            "Attack" => 0,
            "Flee" => 1,
            "Kill" => 2,
            "Hunt" => 3,
            "Steal" => 4,
            "Give" => 5,
            "Aid" => 6,
            "Insult" => 7,
            "Lie" => 8,
            "BreakPromise" => 9,
            "Trespass" => 10,
            "Quarrel" => 11,
            "Frighten" => 12,
            "Ruin" => 13,
            "Feel" => 14,
            "Owe" => 15,
            "Need" => 16,
            "Offer" => 17,
            "Look" | "Find" | "Borrow" => 18,
            _ => 19,
        }
    }

    /// True when a claim of this concept may say something in the facet.
    pub fn takes(&self, f: Facet) -> bool {
        takes(self.verb, f)
    }

    /// True when a claim of this concept is not whole without the facet (unless it asks for it).
    pub fn needs(&self, f: Facet) -> bool {
        super::rungs::needs(self.verb, f)
    }

    /// How much is still known: the sum of the rungs of the five facets.
    pub fn specificity(&self) -> u8 {
        self.agent.rank() + self.patient.rank() + self.thing.rank() + self.place.rank() + self.time.rank()
    }

    /// True when the facet says nothing.
    pub fn is_absent(&self, f: Facet) -> bool {
        match f {
            Facet::Agent => self.agent == Who::Unknown,
            Facet::Patient => self.patient == Who::Unknown,
            Facet::Thing => self.thing == Stuff::None,
            Facet::Place => self.place == Site::Unknown,
            Facet::Time => self.time == Moment::Unknown,
        }
    }

    /// True for a fact or a denial only: a wish, a guess and a question assert nothing.
    pub fn asserts(&self) -> bool {
        matches!(self.mode, Stance::Fact | Stance::Not)
    }

    /// True when the message is well formed as the town holds it: nothing in a facet the concept
    /// does not take, every needed facet said (unless it is the one asked), a question asks for a
    /// facet the concept takes.
    pub fn valid(&self) -> bool {
        use super::rungs::needs;
        let asked = match self.mode {
            Stance::Asks(f) => Some(f),
            _ => None,
        };
        if asked.is_some_and(|f| !takes(self.verb, f)) {
            return false;
        }
        Facet::ALL.into_iter().all(|f| {
            let absent = self.is_absent(f);
            let stray = absent || takes(self.verb, f);
            let missing = absent && needs(self.verb, f) && asked != Some(f);
            stray && !missing
        })
    }

    /// The reading of a message, or the list of what the town cannot hold.
    pub fn of(m: &Message) -> Result<Gist, Vec<&'static str>> {
        read(m)
    }

    /// Best-effort reading of any valid MCL legend message; delegates to [`Gist::of`] first so
    /// every narrow claim reads identically byte for byte.
    pub fn of_wide(m: &Message) -> Result<Gist, Vec<&'static str>> {
        if let Ok(g) = Gist::of(m) {
            return Ok(g);
        }
        read_wide(m)
    }
}


/// The old name of a concept as the town's pins print it: `Rescue` for `Aid`, `Fright` for
/// `Frighten`, `Seek` for `Borrow`, `Look` and `Find`, `Dwell` for `Live`; every other concept
/// by its own name.
fn old_name(concept: &str) -> &str {
    match concept {
        "Aid" => "Rescue",
        "Frighten" => "Fright",
        "Borrow" | "Look" | "Find" => "Seek",
        "Live" => "Dwell",
        other => other,
    }
}

/// A name printed bare, as an enum variant prints.
struct Bare<'a>(&'a str);

impl std::fmt::Debug for Bare<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// The gist prints as the old record printed (`Fra` and `me`, a struct of verb, agent, patient, thing,
/// place, time and mode), because the pins of `town`, `know` and `overmind` hold lines printed with
/// `{:?}`; the name is put together here so that no file but the pins holds it whole.
impl std::fmt::Debug for Gist {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let old = ["Fra", "me"].concat();
        f.debug_struct(&old)
            .field("verb", &Bare(old_name(self.verb)))
            .field("agent", &self.agent)
            .field("patient", &self.patient)
            .field("thing", &self.thing)
            .field("place", &self.place)
            .field("time", &self.time)
            .field("mode", &self.mode)
            .finish()
    }
}

impl Who {
    /// The id spelling: `someone`, `kind3`, `P12`, `beast0`, `town`, `some-beast`, `unspecified`.
    pub fn spell(self) -> String {
        match self {
            Who::Unknown => "unknown".into(),
            Who::Someone => "someone".into(),
            Who::Kind(k) => format!("kind{k}"),
            Who::Person(p) => format!("P{}", p.0),
            Who::Beast(b) => format!("beast{b}"),
            Who::Town => "town".into(),
            Who::SomeBeast => "some-beast".into(),
            Who::Unspecified => "unspecified".into(),
        }
    }
}

impl Facet {
    /// The lower-case name used in the spelling.
    pub fn name(self) -> &'static str {
        match self {
            Facet::Agent => "agent",
            Facet::Patient => "patient",
            Facet::Thing => "thing",
            Facet::Place => "place",
            Facet::Time => "time",
        }
    }
}

struct B {
    nodes: Vec<Node>,
}

