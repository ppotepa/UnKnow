//! A claim's message read as the town reads it: who did it, to whom, what, where, when, and how it
//! is held (docs/lingua.md 13.9, step 4L1h3).
//!
//! This is a reading, not a type to build from: [`Gist::of`] takes a message and gives the parts
//! the town's rules compare, or the list of what the town cannot hold (an act, a certainty, a
//! source, a shape, a concept, a role, a participant, a thing, a place, a time, an attribute).
//! Nothing builds a message from a `Gist`; messages are built with [`edit`](super::edit). A
//! question about a role holds that role as asked and its value is unknown.

use kernel::{PersonId, PlaceId};

use super::codes::{verb_info, ANIMALS, FEELINGS, ITEMS, TRADES};
use super::ladder::cn;
use super::rungs::Facet;
use super::*;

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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gist {
    /// The legend's name of the event's concept.
    pub concept: &'static str,
    pub doer: Who,
    pub done: Who,
    pub thing: Stuff,
    pub place: Site,
    pub time: Moment,
    pub stance: Stance,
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
            Moment::Day(_) => 4,
        }
    }

    /// True when this says the same as `o` with equal or more detail; a more exact time covers
    /// lately and long ago.
    pub fn covers(self, o: Moment) -> bool {
        match (self, o) {
            (_, Moment::Unknown) => true,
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

impl Gist {
    /// A gist of the concept with nothing said, held as so.
    fn new(concept: &'static str) -> Gist {
        Gist {
            concept,
            doer: Who::Unknown,
            done: Who::Unknown,
            thing: Stuff::None,
            place: Site::Unknown,
            time: Moment::Unknown,
            stance: Stance::Fact,
        }
    }

    /// How much is still known: the sum of the rungs of the five facets.
    pub fn specificity(&self) -> u8 {
        self.doer.rank() + self.done.rank() + self.thing.rank() + self.place.rank() + self.time.rank()
    }

    /// True when the facet says nothing.
    pub fn is_absent(&self, f: Facet) -> bool {
        match f {
            Facet::Doer => self.doer == Who::Unknown,
            Facet::Done => self.done == Who::Unknown,
            Facet::Thing => self.thing == Stuff::None,
            Facet::Place => self.place == Site::Unknown,
            Facet::Time => self.time == Moment::Unknown,
        }
    }

    /// True for a fact or a denial only: a wish, a guess and a question assert nothing.
    pub fn asserts(&self) -> bool {
        matches!(self.stance, Stance::Fact | Stance::Not)
    }

    /// True when the message is well formed as the town holds it: nothing in a facet the concept
    /// does not take, every needed facet said (unless it is the one asked), a question asks for a
    /// facet the concept takes.
    pub fn valid(&self) -> bool {
        use super::rungs::{needs, takes};
        let asked = match self.stance {
            Stance::Asks(f) => Some(f),
            _ => None,
        };
        if asked.is_some_and(|f| !takes(self.concept, f)) {
            return false;
        }
        Facet::ALL.into_iter().all(|f| {
            let absent = self.is_absent(f);
            let stray = absent || takes(self.concept, f);
            let missing = absent && needs(self.concept, f) && asked != Some(f);
            stray && !missing
        })
    }

    /// The reading of a message, or the list of what the town cannot hold.
    pub fn of(m: &Message) -> Result<Gist, Vec<&'static str>> {
        read(m)
    }
}

/// The code of a description: its place in the table, or the count it rides in.
fn uncode(e: &Ent, table: &[&str], fallback: &str) -> Option<u8> {
    let Ent::Desc { concept, count, qualities, of: None, .. } = e else { return None };
    if !qualities.is_empty() {
        return None;
    }
    let name = legend::name_of(*concept);
    match count {
        None => table.iter().position(|n| *n == name).map(|i| i as u8),
        Some(k) if name == fallback && usize::from(*k) >= table.len() => u8::try_from(*k).ok(),
        _ => None,
    }
}

fn ent_ref(e: &Ent) -> Option<Who> {
    match e {
        Ent::Unknown => Some(Who::Unknown),
        Ent::Person(p) => Some(Who::Person(PersonId(*p))),
        Ent::Desc { concept, count, qualities, of: None, .. } if qualities.is_empty() => {
            let name = legend::name_of(*concept);
            if *count == Some(0) && name == "Boar" {
                return Some(Who::SomeBeast);
            }
            if count.is_none() && name == "Person" {
                return Some(Who::Someone);
            }
            if count.is_none() && name == "Town" {
                return Some(Who::Town);
            }
            if count.is_none() && name == "Thing" {
                return Some(Who::Unspecified);
            }
            if let Some(k) = uncode(e, &TRADES, "Person") {
                return Some(Who::Kind(k));
            }
            uncode(e, &ANIMALS, "Boar").map(Who::Beast)
        }
        _ => None,
    }
}

fn node_thing(n: &Node) -> Option<Stuff> {
    match n {
        Node::En(Ent::Unknown) => Some(Stuff::None),
        Node::Nu { n, coins: true } => u16::try_from(*n).ok().map(Stuff::Coins),
        Node::En(e @ Ent::Desc { concept, count: None, qualities, of: None, .. }) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Field" => Some(Stuff::Fields),
                "Stores" => Some(Stuff::Stores),
                "Help" => Some(Stuff::Help),
                "Work" => Some(Stuff::Work),
                _ => uncode(e, &ITEMS, "Thing")
                    .map(Stuff::Item)
                    .or_else(|| uncode(e, &FEELINGS, "Joy").map(Stuff::Feeling)),
            }
        }
        Node::En(e @ Ent::Desc { .. }) => uncode(e, &ITEMS, "Thing")
            .map(Stuff::Item)
            .or_else(|| uncode(e, &FEELINGS, "Joy").map(Stuff::Feeling)),
        _ => None,
    }
}

fn node_time(n: &Node) -> Option<Moment> {
    match n {
        Node::En(Ent::Unknown) => Some(Moment::Unknown),
        Node::Nu { n, coins: false } => Some(Moment::Day(*n)),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            match (count, qualities.as_slice()) {
                (Some(c), []) => Some(Moment::About(u32::from(*c))),
                (None, [q]) if *q == cn("Near") => Some(Moment::Lately),
                (None, [q]) if *q == cn("Far") => Some(Moment::LongAgo),
                _ => None,
            }
        }
        _ => None,
    }
}

fn node_place(m: &Message, n: &Node) -> Option<Site> {
    match n {
        Node::En(Ent::Unknown) => Some(Site::Unknown),
        Node::En(Ent::Place(p)) => Some(Site::At(PlaceId(*p))),
        Node::En(Ent::Desc { concept, count, qualities, of, .. }) => {
            let name = legend::name_of(*concept);
            match (name, count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Some(Site::InTown),
                ("Place", None, [q], None) if *q == cn("Far") => Some(Site::Outside),
                ("Place", Some(k), [q], None) if *q == cn("Far") => u8::try_from(*k).ok().map(Site::Wild),
                ("Place", None, [q], Some(x)) if *q == cn("Near") => match m.nodes.get(x.0 as usize)? {
                    Node::En(Ent::Place(p)) => Some(Site::Near(PlaceId(*p))),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}


fn read(m: &Message) -> Result<Gist, Vec<&'static str>> {
    let mut err: Vec<&'static str> = Vec::new();
    let bad = |e: &'static str, err: &mut Vec<&'static str>| {
        if !err.contains(&e) {
            err.push(e);
        }
    };
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee {
        bad("header", &mut err);
    }
    if m.source != Source::None {
        bad("source", &mut err);
    }
    let Some(root) = m.nodes.first() else { return Err(vec!["shape"]) };
    let (ev_id, wants) = match root {
        Node::Ev { .. } => (NodeId(0), None),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => (args[1], Some(args[0])),
        _ => return Err(vec!["shape"]),
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev_id.0 as usize) else { return Err(vec!["shape"]) };
    let name = legend::name_of(*concept);
    let Some((patient_role, thing_role)) = verb_info(name) else {
        return Err(vec!["concept"]);
    };
    if attrs.tense.is_some() || attrs.aspect.is_some() || attrs.modality != Modality::None {
        bad("attribute", &mut err);
    }
    let mut f = Gist::new(name);
    let mut asked: Option<Facet> = None;
    for (role, id) in roles {
        let Some(node) = m.nodes.get(id.0 as usize) else {
            bad("shape", &mut err);
            continue;
        };
        let slot = match role {
            Role::Agent => Some(Facet::Doer),
            Role::Place => Some(Facet::Place),
            Role::Time => Some(Facet::Time),
            r if Some(*r) == patient_role => Some(Facet::Done),
            r if Some(*r) == thing_role => Some(Facet::Thing),
            Role::Topic if matches!(node, Node::Nx { start: 0, len: 0 }) => continue,
            _ => None,
        };
        let Some(slot) = slot else {
            bad("role", &mut err);
            continue;
        };
        if let Node::En(Ent::Asked) = node {
            if asked.replace(slot).is_some() {
                bad("role", &mut err);
            }
            continue;
        }
        match slot {
            Facet::Doer | Facet::Done => match node {
                Node::En(e) => match ent_ref(e) {
                    Some(r) if slot == Facet::Doer => f.doer = r,
                    Some(r) => f.done = r,
                    None => bad("participant", &mut err),
                },
                _ => bad("participant", &mut err),
            },
            Facet::Thing => match node_thing(node) {
                Some(t) => f.thing = t,
                None => bad("thing", &mut err),
            },
            Facet::Place => match node_place(m, node) {
                Some(p) => f.place = p,
                None => bad("place", &mut err),
            },
            Facet::Time => match node_time(node) {
                Some(t) => f.time = t,
                None => bad("time", &mut err),
            },
        }
    }
    let negative = attrs.negative;
    let mode = match (m.act, m.certainty, wants) {
        (Act::Assert, Certainty::Sure, None) => Some(if negative { Stance::Not } else { Stance::Fact }),
        (Act::Assert, Certainty::Guess, None) if !negative => Some(Stance::Maybe),
        (Act::Assert, Certainty::Sure, Some(h)) if !negative => match m.nodes.get(h.0 as usize) {
            Some(Node::En(e)) => ent_ref(e).map(Stance::Wants),
            _ => None,
        },
        (Act::AskIf, _, None) if !negative => Some(Stance::AsksIf),
        (Act::AskWh, _, None) if !negative => asked.map(Stance::Asks),
        (Act::Assert | Act::AskIf | Act::AskWh, ..) => {
            bad("certainty", &mut err);
            None
        }
        _ => {
            bad("act", &mut err);
            None
        }
    };
    match (mode, err.is_empty()) {
        (Some(mode), true) => {
            f.stance = mode;
            Ok(f)
        },
        (_, true) => Err(vec!["act"]),
        _ => Err(err),
    }
}
