//! Questions about one event that was told (packet P23b): after "What did you do today?" the visitor asks "Who?",
//! "Why?", "When?", "Where?" or "What?" about one of the things said. The caller keeps the event's `source`
//! (`day::Told::source`, the `Mem::fp` in the resident's memory); the answer comes from that one record and from
//! nothing else.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::english::SpeechPlan;
use lingua::mcl::{Ent, Modality, Node, Role, Tense};

use super::day::{self, Withheld};
use super::own::Ask;
use super::when;
use crate::memory::{Kind, Mem, Memory};

/// What the visitor asks about the event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Point {
    Who,
    Why,
    When,
    Where,
    What,
}

/// The answer.
#[derive(Clone, Debug)]
pub(crate) enum Answer {
    /// Said whole: the plan carries its message.
    Told(SpeechPlan),
    /// The record does not hold that part.
    NotKept,
    /// The record is kept back by a rule of the account (`day::withheld`).
    NotTold(Withheld),
    /// The record was forgotten since it was told.
    Gone,
}

/// The most people a "Who?" names.
const MOST_NAMED: usize = 2;

/// "It was ...": the past of "be" with the thing said, the base of every short answer here.
fn it_was(a: &Ask<'_>) -> Say {
    Say::new(Act::Assert, Concept::Be)
        .agent(Np::Third(2))
        .verb_group(Some(Tense::Past), None, Modality::None)
        .certainty(Certainty::Sure)
        .register(a.reg)
}

/// A plan whose message says the event happened (past), even when a day word set another tense.
fn past(mut plan: SpeechPlan) -> SpeechPlan {
    if let Some(Node::Ev { attrs, .. }) = plan.utt.content.as_mut()
        .and_then(|content| content.frame.as_mut())
        .and_then(|frame| frame.message.as_mut())
        .and_then(|message| message.nodes.first_mut())
    {
        attrs.tense = Some((Tense::Past, None));
    }
    plan
}

/// The place a record puts its event in: its place, else its goal.
fn place_in(m: &Mem) -> Option<u32> {
    let Some(Node::Ev { roles, .. }) = m.msg.nodes.first() else { return None };
    [Role::Place, Role::Goal].into_iter().find_map(|want| {
        let (_, id) = roles.iter().find(|(role, _)| *role == want)?;
        match m.msg.nodes.get(usize::from(id.0)) {
            Some(Node::En(Ent::Place(l))) => Some(*l),
            _ => None,
        }
    })
}

/// The people of a record other than the resident, in the order of its nodes, once each.
fn others(m: &Mem, me: PersonId) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for node in &m.msg.nodes {
        if let Node::En(Ent::Person(p)) = node {
            if *p != me.0 && !out.contains(p) {
                out.push(*p);
            }
        }
    }
    out
}

/// What the resident answers about one event it told, from the record `source` alone.
///
/// - `Who`: the other people of the record, named as `day.rs` names them (the asker is "you", a person the resident
///   does not know is not named: that record is `NotTold(Unnamed)` before any answer); at most two.
/// - `Why`: only when the record itself holds a cause or a purpose; the event is then said whole with it. No
///   commitment of the engine (`commitment.rs`) is recorded in the memory of an event, so none is read here. Order in
///   time is no cause.
/// - `When`: the part of the day from `when.rs`, with the day as the answer's hour names it; the minute only when the
///   record is one exact happening (`n == 1`, `first == last`).
/// - `Where`: the place of the record, never a home or a farm (`NotTold(Private)`).
/// - `What`: the event said again as the account said it.
pub(crate) fn about(a: &Ask<'_>, memory: &Memory, source: u64, point: Point) -> Answer {
    let Some(m) = memory.of(a.me).into_iter().find(|m| m.fp == source) else { return Answer::Gone };
    if let Some(why) = day::withheld(a, m) {
        return Answer::NotTold(why);
    }
    let world = a.g.sim.world();
    let Some(label) = when::day_word(u64::from(m.day), a.now) else { return Answer::NotKept };
    match point {
        Point::What => day::restate(a, m, &label).map_or(Answer::NotKept, Answer::Told),
        Point::Why => {
            let Some(Node::Ev { roles, .. }) = m.msg.nodes.first() else { return Answer::NotKept };
            if !roles.iter().any(|(role, _)| matches!(role, Role::Cause | Role::Purpose)) {
                return Answer::NotKept;
            }
            day::restate(a, m, &label).map_or(Answer::NotKept, Answer::Told)
        }
        Point::Where => {
            let Some(place) = place_in(m).and_then(|l| world.places.get(l as usize)) else { return Answer::NotKept };
            let said = it_was(a).place(Np::site(place.name.clone(), place.id.0)).said_plan();
            Answer::Told(said)
        }
        Point::When => {
            let at = GameTime(u64::from(m.day) * GameTime::DAY + u64::from(m.first) * GameTime::MINUTE);
            let exact = m.n == 1 && m.first == m.last && matches!(m.kind, Kind::Deed | Kind::Trade | Kind::Talk);
            let thing = if exact {
                Np::Name(format!("{:02}:{:02}", m.first / 60, m.first % 60))
            } else {
                Np::The(when::part(at).concept())
            };
            Answer::Told(past(it_was(a).thing(thing).time(label).said_plan()))
        }
        Point::Who => {
            let mut names: Vec<Np> = Vec::new();
            for p in others(m, a.me) {
                if names.len() == MOST_NAMED {
                    break;
                }
                if p == a.asker.0 {
                    names.push(Np::Addressee);
                } else if let Some(name) = day::nameable(a, p) {
                    names.push(Np::Name(name));
                }
            }
            let mut names = names.into_iter();
            let Some(first) = names.next() else { return Answer::NotKept };
            let rest: Vec<Say> = names.map(|np| it_was(a).thing(np)).collect();
            let mut say = it_was(a).thing(first);
            if !rest.is_empty() {
                say = say.link(lingua::mcl::Op::And, rest, None);
            }
            Answer::Told(say.said_plan())
        }
    }
}

/// `Say` to plan, through the same `Said` that every answer uses (a message the legend cannot hold is dropped).
trait SaidPlan {
    fn said_plan(self) -> SpeechPlan;
}

impl SaidPlan for Say {
    fn said_plan(self) -> SpeechPlan {
        use super::Said;
        self.said()
    }
}
