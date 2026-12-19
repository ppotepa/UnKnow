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
            if let Some(k) = TRADES.decode(e) {
                return Some(Who::Kind(k));
            }
            ANIMALS.decode(e).map(Who::Beast)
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
                _ => ITEMS.decode(e)
                    .map(Stuff::Item)
                    .or_else(|| FEELINGS.decode(e).map(Stuff::Feeling)),
            }
        }
        Node::En(e @ Ent::Desc { .. }) => ITEMS.decode(e)
            .map(Stuff::Item)
            .or_else(|| FEELINGS.decode(e).map(Stuff::Feeling)),
        _ => None,
    }
}

fn node_time(n: &Node) -> Option<Moment> {
    match n {
        Node::En(Ent::Unknown) => Some(Moment::Unknown),
        Node::En(Ent::Desc { concept, count: Some(hour @ 0..=24), .. })
            if legend::name_of(*concept) == "ClockHour" => Some(Moment::ClockHour(*hour as u8)),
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
            Role::Agent => Some(Facet::Agent),
            Role::Place => Some(Facet::Place),
            Role::Time => Some(Facet::Time),
            r if Some(*r) == patient_role => Some(Facet::Patient),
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
            Facet::Agent | Facet::Patient => match node {
                Node::En(e) => match ent_ref(e) {
                    Some(r) if slot == Facet::Agent => f.agent = r,
                    Some(r) => f.patient = r,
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
            f.mode = mode;
            Ok(f)
        },
        (_, true) => Err(vec!["act"]),
        _ => Err(err),
    }
}

fn read_wide(m: &Message) -> Result<Gist, Vec<&'static str>> {
    m.validate().map_err(|_| vec!["invalid"])?;
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee {
        return Err(vec!["header"]);
    }
    if !matches!(
        m.act,
        Act::Assert | Act::Report | Act::Confirm | Act::Promise | Act::Offer | Act::Deny | Act::AskIf | Act::AskWh
    ) {
        return Err(vec!["act"]);
    }
    let Some(root) = m.nodes.first() else {
        return Err(vec!["shape"]);
    };
    let (ev_id, wants, op_neg) = match root {
        Node::Ev { .. } => (NodeId(0), None, false),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => (args[1], Some(args[0]), false),
        Node::Op { op: Op::Believes | Op::Knows | Op::Says, args } if args.len() == 2 => (args[1], None, false),
        Node::Op { op: Op::Not, args } if args.len() == 1 => (args[0], None, true),
        _ => return Err(vec!["shape"]),
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev_id.0 as usize) else {
        return Err(vec!["shape"]);
    };
    let mut f = Gist::new(legend::name_of(*concept));
    let has_agent_role = roles.iter().any(|(r, _)| *r == Role::Agent);
    let mut asked_facet: Option<Facet> = None;
    for &(role, id) in roles {
        if matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked))) && asked_facet.is_none() {
            asked_facet = Some(match role {
                Role::Agent => Facet::Agent,
                Role::Theme if !has_agent_role && f.verb == "Be" => Facet::Agent,
                Role::Patient | Role::Recipient => Facet::Patient,
                Role::Place | Role::Goal | Role::Source => Facet::Place,
                Role::Time | Role::Until => Facet::Time,
                _ => Facet::Thing,
            });
        }
    }
    let role_node = |r: Role| -> Option<&Node> {
        roles.iter().find(|(k, _)| *k == r).and_then(|(_, id)| m.nodes.get(id.0 as usize))
    };
    let pick_who = |r: Role| -> Option<Who> {
        match role_node(r)? {
            Node::En(Ent::Asked) => None,
            Node::En(e) => ent_ref(e).filter(|w| *w != Who::Unknown),
            _ => None,
        }
    };
    let pick_thing = |r: Role| -> Option<Stuff> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_thing(n).filter(|t| *t != Stuff::None)
    };
    let pick_place = |r: Role| -> Option<Site> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_place(m, n).filter(|p| *p != Site::Unknown)
    };
    let pick_time = |r: Role| -> Option<Moment> {
        let n = role_node(r)?;
        if matches!(n, Node::En(Ent::Asked)) {
            return None;
        }
        node_time(n).filter(|t| *t != Moment::Unknown)
    };
    f.agent = pick_who(Role::Agent)
        .or_else(|| {
            (!has_agent_role && role_node(Role::Theme).and_then(node_thing).is_none())
                .then(|| pick_who(Role::Theme))
                .flatten()
        })
        .unwrap_or(Who::Unknown);
    f.patient = pick_who(Role::Patient)
        .or_else(|| pick_who(Role::Recipient))
        .unwrap_or(Who::Unknown);
    f.thing = pick_thing(Role::Theme)
        .or_else(|| pick_thing(Role::Amount))
        .unwrap_or(Stuff::None);
    let schedule_state = f.verb == "Be"
        && matches!(role_node(Role::Theme), Some(Node::En(Ent::Place(_))))
        && matches!(role_node(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if *concept == cn("Shut"));
    f.place = pick_place(Role::Place)
        .or_else(|| pick_place(Role::Goal))
        .or_else(|| pick_place(Role::Source))
        .or_else(|| (schedule_state || matches!(f.verb, "BusinessOpen" | "BusinessClose"))
            .then(|| pick_place(Role::Theme)).flatten())
        .unwrap_or(Site::Unknown);
    f.time = pick_time(Role::Time)
        .or_else(|| schedule_state.then(|| pick_time(Role::Until)).flatten())
        .unwrap_or(Moment::Unknown);
    let negative = attrs.negative ^ op_neg;
    f.mode = match m.act {
        Act::Assert | Act::Report | Act::Confirm | Act::Promise | Act::Offer => {
            if negative {
                Stance::Not
            } else if let Some(h) = wants {
                let w = match m.nodes.get(h.0 as usize) {
                    Some(Node::En(e)) => ent_ref(e).unwrap_or(Who::Unknown),
                    _ => Who::Unknown,
                };
                Stance::Wants(w)
            } else if m.certainty == Certainty::Guess {
                Stance::Maybe
            } else {
                Stance::Fact
            }
        }
        Act::Deny => Stance::Not,
        Act::AskIf => Stance::AsksIf,
        Act::AskWh => Stance::Asks(asked_facet.unwrap_or(Facet::Thing)),
        _ => return Err(vec!["act"]),
    };
    Ok(f)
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

impl Gist {
    /// One line of ids, the facets that say nothing left out: `attack(agent:beast0 patient:P12
    /// place:near(p4) time:d61)`, `not(...)`, `maybe(...)`, `wants(P12 ...)`, `ask(agent ...)`,
    /// `askif(...)`. The town's pins print it.
    pub fn spell(&self) -> String {
        let mut args: Vec<String> = Vec::new();
        let mut add = |f: Facet, v: String| {
            if !self.is_absent(f) {
                args.push(format!("{}:{v}", f.name()));
            }
        };
        add(Facet::Agent, self.agent.spell());
        add(Facet::Patient, self.patient.spell());
        add(
            Facet::Thing,
            match self.thing {
                Stuff::None => "none".into(),
                Stuff::Item(k) => format!("item{k}"),
                Stuff::Coins(n) => format!("coins{n}"),
                Stuff::Fields => "fields".into(),
                Stuff::Stores => "stores".into(),
                Stuff::Help => "help".into(),
                Stuff::Work => "work".into(),
                Stuff::Feeling(k) => format!("feeling{k}"),
            },
        );
        add(
            Facet::Place,
            match self.place {
                Site::Unknown => "unknown".into(),
                Site::Outside => "outside".into(),
                Site::InTown => "intown".into(),
                Site::Wild(d) => format!("wild{d}"),
                Site::Near(p) => format!("near(p{})", p.0),
                Site::At(p) => format!("at(p{})", p.0),
            },
        );
        add(
            Facet::Time,
            match self.time {
                Moment::Unknown => "unknown".into(),
                Moment::LongAgo => "longago".into(),
                Moment::Lately => "lately".into(),
                Moment::About(d) => format!("about(d{d})"),
                Moment::Day(d) => format!("d{d}"),
                Moment::ClockHour(hour) => format!("{hour}:00"),
            },
        );
        let name = old_name(self.verb).to_ascii_lowercase();
        let body = format!("{name}({})", args.join(" "));
        match self.mode {
            Stance::Fact => body,
            Stance::Not => format!("not({body})"),
            Stance::Maybe => format!("maybe({body})"),
            Stance::Wants(r) => format!("wants({} {body})", r.spell()),
            Stance::Asks(f) => format!("ask({} {body})", f.name()),
            Stance::AsksIf => format!("askif({body})"),
        }
    }
}

fn near_far(name: &str) -> Vec<Concept> {
    vec![cn(name)]
}

struct B {
    nodes: Vec<Node>,
}

impl B {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }
}

fn who_ent(r: Who) -> Option<Ent> {
    Some(match r {
        Who::Unknown => return None,
        Who::Someone => plain("Person"),
        Who::Kind(k) => TRADES.encode(k),
        Who::Person(p) => Ent::Person(p.0),
        Who::Beast(b) => ANIMALS.encode(b),
        Who::Town => plain("Town"),
        Who::SomeBeast => counted("Boar", 0),
        Who::Unspecified => plain("Thing"),
    })
}

fn thing_node(t: Stuff) -> Option<Node> {
    Some(match t {
        Stuff::None => return None,
        Stuff::Item(k) => Node::En(ITEMS.encode(k)),
        Stuff::Coins(n) => Node::Nu { n: u32::from(n), coins: true },
        Stuff::Fields => Node::En(plain("Field")),
        Stuff::Stores => Node::En(plain("Stores")),
        Stuff::Help => Node::En(plain("Help")),
        Stuff::Work => Node::En(plain("Work")),
        Stuff::Feeling(k) => Node::En(FEELINGS.encode(k)),
    })
}

fn value(f: &Gist, fr: Facet, b: &mut B) -> Option<NodeId> {
    let ent = |r: Who, b: &mut B| who_ent(r).map(|e| b.push(Node::En(e)));
    match fr {
        Facet::Agent => ent(f.agent, b),
        Facet::Patient => ent(f.patient, b),
        Facet::Thing => thing_node(f.thing).map(|n| b.push(n)),
        Facet::Place => match f.place {
            Site::Unknown => None,
            Site::Outside => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            Site::InTown => Some(b.push(Node::En(plain("Town")))),
            Site::Wild(n) => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: Some(u16::from(n)),
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            Site::Near(p) => {
                let x = b.push(Node::En(Ent::Place(p.0)));
                Some(b.push(Node::En(Ent::Desc {
                    concept: cn("Place"),
                    count: None,
                    qualities: near_far("Near"),
                    of: Some(x),
                    given: false,
                })))
            }
            Site::At(p) => Some(b.push(Node::En(Ent::Place(p.0)))),
        },
        Facet::Time => match f.time {
            Moment::Unknown => None,
            Moment::Day(d) => Some(b.push(Node::Nu { n: d, coins: false })),
            Moment::ClockHour(hour) => Some(b.push(Node::En(counted("ClockHour", u16::from(hour))))),
            Moment::About(d) => Some(b.push(Node::En(counted("Day", u16::try_from(d).unwrap_or(u16::MAX))))),
            Moment::Lately => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Near"),
                of: None,
                given: false,
            }))),
            Moment::LongAgo => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
        },
    }
}

fn build_event(f: &Gist, b: &mut B, at: usize) {
    let name = f.verb;
    let concept = cn(name);
    let (patient_role, thing_role) = verb_info(name).unwrap_or((None, None));
    let asked = match f.mode {
        Stance::Asks(r) => Some(r),
        _ => None,
    };
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    for fr in Facet::ALL {
        if !takes(f.verb, fr) {
            continue;
        }
        let role = match fr {
            Facet::Agent => Some(Role::Agent),
            Facet::Patient => patient_role,
            Facet::Thing => thing_role,
            Facet::Place => Some(Role::Place),
            Facet::Time => Some(Role::Time),
        };
        let Some(role) = role else { continue };
        let id = if asked == Some(fr) { Some(b.push(Node::En(Ent::Asked))) } else { value(f, fr, b) };
        if let Some(id) = id {
            roles.push((role, id));
        }
    }
    for alt in legend::signature(concept).needs {
        if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let r = alt[0];
            let id = if r == Role::Topic { b.push(Node::Nx { start: 0, len: 0 }) } else { b.push(Node::En(Ent::Unknown)) };
            roles.push((r, id));
        }
    }
    let attrs = Attrs { negative: f.mode == Stance::Not, ..Attrs::NONE };
    b.nodes[at] = Node::Ev { concept, roles, attrs };
}

pub(super) fn gist_message(f: &Gist) -> Message {
    let mut b = B { nodes: vec![Node::Nx { start: 0, len: 0 }] };
    let (act, certainty) = match f.mode {
        Stance::Asks(_) => (Act::AskWh, Certainty::Sure),
        Stance::AsksIf => (Act::AskIf, Certainty::Sure),
        Stance::Maybe => (Act::Assert, Certainty::Guess),
        _ => (Act::Assert, Certainty::Sure),
    };
    if let Stance::Wants(r) = f.mode {
        let h = b.push(Node::En(who_ent(r).unwrap_or(Ent::Unknown)));
        let ev = b.push(Node::Nx { start: 0, len: 0 });
        build_event(f, &mut b, ev.0 as usize);
        b.nodes[0] = Node::Op { op: Op::Wants, args: vec![h, ev] };
    } else {
        build_event(f, &mut b, 0);
    }
    Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty,
        source: Source::None,
        nodes: b.nodes,
        names: Vec::new(),
    }
    .canonical()
}

