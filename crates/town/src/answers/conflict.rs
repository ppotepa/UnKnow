//! What a resident can tell of a quarrel or a fight (packet P28b). Read only: a clash is read from one record of the
//! resident's memory and nothing is worded, decided or written here.
//!
//! A clash is a deed record (`Kind::Deed`) whose event is `Quarrel`, `Fight` or `Attack`.
//! Each field is read from that record alone:
//! - the sides: the persons of the roles `Agent` and `Patient` (`Ent::Person`, or the persons of an `Op::And` of them).
//!   A beast is an `Ent::Desc` of an animal (`edit::beast`) and an unnamed person is `Ent::Desc` of `Person`
//!   (`edit::bare`), so neither is a side. The record has no role for a bystander, so "with John" or "alongside John"
//!   never becomes a side;
//! - `over`: `memory::topic_of` (the `Topic` role);
//! - `with`: the `Instrument` role, when it names a thing the town sells (`reply::GOODS`); `attack_claim` names none;
//! - `place`: the `Place` role; `at`: the day and the first minute of the record (`Mem::day`, `Mem::first`);
//! - `how`: `Mem::ev`, as the record was laid down (`speech.rs` `remember_witnesses`: `Did`, `Got` for the one it was done
//!   to, `Saw` for a witness); `teller`: `Mem::from`, only for `Told`;
//! - `ended`: only what the record says. The legend has `Flee` and `Leave` but no win and no parting, and no record
//!   links an ending, so `Fled` is read only from a `Flee` node of the message and the rest is `Unknown`;
//! - `kept_back`: `day::withheld`, the same rule the account uses. A record the account keeps back is returned with
//!   that reason, not left out.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId};
use lingua::mcl::{legend, Ent, Message, Node, NodeId, Op, Role};
use world::things::Kind as ThingKind;
use world::PlaceKind;

use super::day::Withheld;
use super::own::Ask;
use crate::memory::{topic_of, Ev, Kind, Mem, Memory, Topic};

/// How many clashes one answer lists.
const MOST: usize = 5;

/// The two events a clash can be.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ClashKind {
    Fight,
    Quarrel,
    Attack,
}

/// How the resident knows the clash, as the record was laid down: done by it, done to it, seen, heard said, or told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum How {
    Did,
    /// Done to the resident (`Ev::Got`). The packet's list had no such value; the record has one.
    Got,
    Saw,
    Heard,
    Told,
}

/// How a clash ended, only when the record says so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ended {
    /// No record holds a win (the legend has no such concept).
    Won,
    /// The message has a `Flee` node.
    Fled,
    /// No record holds a parting (the legend has `Leave`, which is not read as a parting).
    Parted,
    Unknown,
}

/// One clash the resident keeps, as its record gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Clash {
    /// The record's fingerprint (`Mem::fp`): the `source` that `telling::about` takes.
    pub source: u64,
    pub kind: ClashKind,
    /// The named persons on the agent's side and on the patient's side, each in the order of ids.
    pub sides: (Vec<PersonId>, Vec<PersonId>),
    /// What it was over, when the record names a topic.
    pub over: Option<Topic>,
    /// The thing it was done with, when the record names one the town sells.
    pub with: Option<ThingKind>,
    pub place: Option<PlaceId>,
    /// The day and the first minute of the record.
    pub at: GameTime,
    pub how: How,
    /// The teller, when the record says it was told (`How::Told`).
    pub teller: Option<PersonId>,
    pub ended: Ended,
    /// The reason the account keeps this record back (`day::withheld`), when it does.
    pub kept_back: Option<Withheld>,
}

/// The event of the message's root, when it is a clash.
fn clash_kind(m: &Message) -> Option<ClashKind> {
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return None };
    match legend::name_of(*concept) {
        "Quarrel" => Some(ClashKind::Quarrel),
        "Attack" => Some(ClashKind::Attack),
        "Fight" => Some(ClashKind::Fight),
        _ => None,
    }
}

/// The node of the root's role, if the role is there.
fn node_of(m: &Message, role: Role) -> Option<&Node> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == role)?;
    m.nodes.get(usize::from(id.0))
}

/// The named persons of a role's node: one person, or the persons of a conjunction of them (one level). A description
/// (a beast, an unnamed person, a thing) names none.
fn persons_of(m: &Message, node: Option<&Node>) -> Vec<PersonId> {
    let of_arg = |id: &NodeId| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Person(p))) => Some(PersonId(*p)),
        _ => None,
    };
    let mut out: Vec<PersonId> = match node {
        Some(Node::En(Ent::Person(p))) => vec![PersonId(*p)],
        Some(Node::Op { op: Op::And, args }) => args.iter().filter_map(of_arg).collect(),
        _ => Vec::new(),
    };
    out.sort();
    out.dedup();
    out
}

/// The thing it was done with, only when the record names one the town sells (`reply::GOODS`, as `memory::work_of`).
fn with_of(m: &Message) -> Option<ThingKind> {
    let Some(Node::En(Ent::Desc { concept, .. })) = node_of(m, Role::Instrument) else { return None };
    crate::reply::GOODS.into_iter().find(|&k| crate::reply::concept_of(k).is_some_and(|c| c.mcl() == *concept))
}

/// The place of the root's `Place` role.
fn place_of(m: &Message) -> Option<PlaceId> {
    match node_of(m, Role::Place) {
        Some(Node::En(Ent::Place(l))) => Some(PlaceId(*l)),
        _ => None,
    }
}

/// `Ended::Fled` when the message holds a `Flee` event; the record says nothing else of an end.
fn ended_of(m: &Message) -> Ended {
    let fled = m.nodes.iter().any(|n| matches!(n, Node::Ev { concept, .. } if legend::name_of(*concept) == "Flee"));
    if fled {
        Ended::Fled
    } else {
        Ended::Unknown
    }
}

/// The clash of one record of the resident's memory, or none when the record is not a quarrel or an attack.
fn clash_of(a: &Ask<'_>, m: &Mem) -> Option<Clash> {
    if m.kind != Kind::Deed {
        return None;
    }
    let kind = clash_kind(&m.msg)?;
    let how = match m.ev {
        Ev::Did => How::Did,
        Ev::Got => How::Got,
        Ev::Saw => How::Saw,
        Ev::Heard => How::Heard,
        Ev::Told => How::Told,
    };
    Some(Clash {
        source: m.fp,
        kind,
        sides: (persons_of(&m.msg, node_of(&m.msg, Role::Agent)), persons_of(&m.msg, node_of(&m.msg, Role::Patient))),
        over: topic_of(&m.msg),
        with: with_of(&m.msg),
        place: place_of(&m.msg),
        at: GameTime(u64::from(m.day) * GameTime::DAY + u64::from(m.first) * GameTime::MINUTE),
        how,
        teller: if m.ev == Ev::Told { m.from } else { None },
        ended: ended_of(&m.msg),
        kept_back: withheld(a, m, kind),
    })
}

fn withheld(a: &Ask<'_>, m: &Mem, kind: ClashKind) -> Option<Withheld> {
    let world = a.g.sim.world();
    let private = m.msg.nodes.iter().any(|node| match node {
        Node::En(Ent::Place(place)) => world.places.get(*place as usize)
            .is_none_or(|p| p.id.0 != *place || matches!(p.kind, PlaceKind::Home | PlaceKind::Farm)),
        _ => false,
    });
    if private {
        return Some(Withheld::Private);
    }
    let with_asker = m.msg.nodes.iter().any(|node| matches!(node, Node::En(Ent::Person(p)) if *p == a.asker.0));
    match (kind, m.ev) {
        (ClashKind::Attack, Ev::Got | Ev::Saw) => None,
        (ClashKind::Quarrel, Ev::Got) if !with_asker => None,
        _ => Some(Withheld::Rule),
    }
}

/// Every clash the resident keeps, newest first: by day, then by the first minute, then by fingerprint.
pub(super) fn all(a: &Ask<'_>, memory: &Memory) -> Vec<Clash> {
    let mut rows: Vec<(u32, u16, u64, Clash)> = memory
        .of(a.me)
        .into_iter()
        .filter_map(|m| clash_of(a, m).map(|c| (m.day, m.first, m.fp, c)))
        .collect();
    rows.sort_by(|x, y| (y.0, y.1, y.2).cmp(&(x.0, x.1, x.2)));
    rows.into_iter().map(|r| r.3).collect()
}

/// The clashes the resident keeps, newest first, at most [`MOST`]. A record the account keeps back is listed with its
/// `kept_back` reason.
pub(crate) fn clashes(a: &Ask<'_>, memory: &Memory) -> Vec<Clash> {
    all(a, memory).into_iter().take(MOST).collect()
}

/// The clashes in which `x` and `y` stand on opposite sides, as the record names them, newest first, at most [`MOST`].
pub(crate) fn between(a: &Ask<'_>, memory: &Memory, x: PersonId, y: PersonId) -> Vec<Clash> {
    let opposed = |c: &Clash| {
        let (left, right) = (&c.sides.0, &c.sides.1);
        (left.contains(&x) && right.contains(&y)) || (left.contains(&y) && right.contains(&x))
    };
    all(a, memory).into_iter().filter(opposed).take(MOST).collect()
}

/// The clashes in which `whom` stands on one side with a named person on the other: whom the resident knows to have
/// fought, and with whom. A clash with a beast or an unnamed person on the other side names no opponent and is not
/// listed here. Newest first, at most [`MOST`].
pub(crate) fn against(a: &Ask<'_>, memory: &Memory, whom: PersonId) -> Vec<Clash> {
    let fought = |c: &Clash| {
        (c.sides.0.contains(&whom) && !c.sides.1.is_empty()) || (c.sides.1.contains(&whom) && !c.sides.0.is_empty())
    };
    all(a, memory).into_iter().filter(fought).take(MOST).collect()
}
