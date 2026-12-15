//! The frame's rule of contradiction, run on the message (lingua.md 13.1, packet 3S1b).
//!
//! [`Message::contradicts`](super::Message::contradicts) has a rule the frame does not: two
//! exact places for one person at one time, also for `Be` and `Cost` (13.1, loss 2). The town
//! must not adopt it by accident, so [`contradicts_as_frame`] is the frame's rule and no more:
//! two messages that both assert (Assert, Sure, no wish) of one verb contradict when one is a
//! fact and the other denies it and the fact is at least as exact as the denial in every role,
//! or when both are facts of a verb with one agent (kill) that name the same exact victim and
//! two different exact agents.
//!
//! The comparison reads the nodes. Only the verb, and with it which role of the message holds
//! which of the frame's five, comes through [`to_frame`](super::frame_conv::to_frame); 4L1,
//! which deletes the frame, must read both from the legend's signature instead. The trades and
//! animals copy the tables of `frame_conv` and must follow them.
//!
//! [`round_trips`] is loss 3: a frame the message holds without loss.

use super::frame_conv::{from_frame, to_frame};
use super::*;
use crate::{Frame, Verb, When, Where};
use kernel::PlaceId;

const ANIMALS: [&str; 4] = ["Boar", "Wolf", "Deer", "Squirrel"];

/// A participant as the frame ranks them, read off a node.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Who {
    Unknown,
    Unspecified,
    Someone,
    Person(u32),
    Kind(Concept, Option<u16>),
    SomeBeast,
    Beast(Concept, Option<u16>),
    Town,
}

impl Who {
    fn exact(self) -> bool {
        matches!(self, Who::Person(_) | Who::Beast(..))
    }

    /// `Ref::covers` of the frame.
    fn covers(self, o: Who) -> bool {
        match (self, o) {
            (_, Who::Unknown) => true,
            (s, Who::Unspecified) => s != Who::Unknown,
            (Who::Someone | Who::Kind(..) | Who::Person(_), Who::Someone) => true,
            (Who::SomeBeast | Who::Beast(..), Who::SomeBeast) => true,
            (Who::Person(_), Who::Kind(..)) => true,
            (s, o) => s == o,
        }
    }
}

fn who(n: Option<&Node>) -> Who {
    match n {
        Some(Node::En(Ent::Person(p))) => Who::Person(*p),
        Some(Node::En(Ent::Desc { concept, count, .. })) => match (legend::name_of(*concept), count) {
            ("Boar", Some(0)) => Who::SomeBeast,
            ("Person", None) => Who::Someone,
            ("Town", None) => Who::Town,
            ("Thing", None) => Who::Unspecified,
            (n, _) if ANIMALS.contains(&n) => Who::Beast(*concept, *count),
            _ => Who::Kind(*concept, *count),
        },
        _ => Who::Unknown,
    }
}

fn place(m: &Message, n: Option<&Node>) -> Where {
    match n {
        Some(Node::En(Ent::Place(p))) => Where::At(PlaceId(*p)),
        Some(Node::En(Ent::Desc { concept, count, qualities, of, .. })) => {
            match (legend::name_of(*concept), count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Where::InTown,
                ("Place", None, [_], None) => Where::Outside,
                ("Place", Some(k), [_], None) => Where::Wild(u8::try_from(*k).unwrap_or(u8::MAX)),
                ("Place", None, [_], Some(x)) => match m.nodes.get(x.0 as usize) {
                    Some(Node::En(Ent::Place(p))) => Where::Near(PlaceId(*p)),
                    _ => Where::Unknown,
                },
                _ => Where::Unknown,
            }
        }
        _ => Where::Unknown,
    }
}

fn time(n: Option<&Node>) -> When {
    match n {
        Some(Node::Nu { n, coins: false }) => When::Day(*n),
        Some(Node::En(Ent::Desc { count: Some(c), .. })) => When::About(u32::from(*c)),
        Some(Node::En(Ent::Desc { qualities, .. })) => match qualities.first() {
            Some(q) if legend::name_of(*q) == "Near" => When::Lately,
            Some(_) => When::LongAgo,
            None => When::Unknown,
        },
        _ => When::Unknown,
    }
}

/// The five roles of a message that is a frame's, as the frame sees them.
struct Roles {
    verb: Verb,
    agent: Who,
    patient: Who,
    thing: Option<Node>,
    place: Where,
    time: When,
}

impl Roles {
    fn covers(&self, o: &Roles) -> bool {
        self.agent.covers(o.agent)
            && self.patient.covers(o.patient)
            && (o.thing.is_none() || self.thing == o.thing)
            && self.place.covers(o.place)
            && self.time.covers(o.time)
    }
}

/// The role of the message that holds the frame's patient and thing, for this verb.
fn slots(v: Verb) -> (Option<Role>, Option<Role>) {
    match v {
        Verb::Attack | Verb::Hunt | Verb::Insult | Verb::Quarrel | Verb::Kill | Verb::Fright => (Some(Role::Patient), None),
        Verb::Flee => (Some(Role::Source), None),
        Verb::Steal | Verb::Seek => (Some(Role::Source), Some(Role::Theme)),
        Verb::Give | Verb::Offer | Verb::Owe => (Some(Role::Recipient), Some(Role::Theme)),
        Verb::Rescue | Verb::Lie | Verb::BreakPromise => (Some(Role::Recipient), None),
        Verb::Feel => (Some(Role::Patient), Some(Role::Quality)),
        Verb::Ruin | Verb::Need => (None, Some(Role::Theme)),
        Verb::Trespass | Verb::Dwell => (None, None),
    }
}

/// The roles and whether the message denies, for a message that asserts as a fact or a denial;
/// none for a wish, a guess, a question or a message that is not a frame's.
fn asserted(m: &Message) -> Option<(Roles, bool)> {
    if m.act != Act::Assert || m.certainty != Certainty::Sure {
        return None;
    }
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return None };
    let verb = to_frame(m).ok()?.verb;
    let (patient, thing) = slots(verb);
    let get = |r: Option<Role>| {
        let r = r?;
        let (_, id) = roles.iter().find(|(k, _)| *k == r)?;
        m.nodes.get(id.0 as usize)
    };
    let held = |r: Role| get(Some(r));
    let thing = match get(thing) {
        None | Some(Node::En(Ent::Unknown)) => None,
        Some(n) => Some(n.clone()),
    };
    let r = Roles {
        verb,
        agent: who(held(Role::Agent)),
        patient: who(get(patient)),
        thing,
        place: place(m, held(Role::Place)),
        time: time(held(Role::Time)),
    };
    Some((r, attrs.negative))
}

/// True when the two messages cannot both be so by the frame's rule of `Frame::contradicts`,
/// and by no other: for the messages of frames it equals the frame's answer. False for any
/// message that is not a frame's.
pub fn contradicts_as_frame(a: &Message, b: &Message) -> bool {
    let (Some((x, xn)), Some((y, yn))) = (asserted(a), asserted(b)) else { return false };
    if x.verb != y.verb {
        return false;
    }
    match (xn, yn) {
        (false, true) => x.covers(&y),
        (true, false) => y.covers(&x),
        (false, false) => {
            x.verb.one_agent() && x.patient.exact() && x.patient == y.patient && x.agent.exact() && y.agent.exact() && x.agent != y.agent
        }
        (true, true) => false,
    }
}

/// True when the message of the frame gives the frame back: false for a question about a role
/// the frame also fills (the message keeps no value there) and for a time `About` more than
/// 65,535 days (the count is 16 bits); true for every other frame (13.1, loss 3).
pub fn round_trips(f: &Frame) -> bool {
    to_frame(&from_frame(f)) == Ok(*f)
}

