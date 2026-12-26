//! Questions about one event that was told (packet P23b): after "What did you do today?" the visitor asks "Who?",
//! "Why?", "When?", "Where?" or "What?" about one of the things said. The caller keeps the event's `source`
//! (`day::Told::source`, the `Mem::fp` in the resident's memory); the answer comes from that one record and from
//! nothing else.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{Act as MAct, Ent, Message, Modality, Node, Role, Tense};

use super::day::{self, Withheld};
use super::own::Ask;
use super::query::{self, Query};
use crate::basis::Basis;
use crate::reply::Turn;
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
pub(super) fn past(mut plan: SpeechPlan) -> SpeechPlan {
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

/// The key of a told part: the meaning of its message.
pub(crate) fn key_of(plan: &SpeechPlan) -> Option<u64> {
    crate::line::message(plan).and_then(crate::episodes::meaning_key)
}

/// A deed asked after that was done to the one asked.
struct Done {
    concept: lingua::mcl::Concept,
    /// "What happened to you?": any deed answers.
    any: bool,
}

/// What a question about the past of the one asked asks after, when it is what was done to them.
fn done_asked(m: &Message) -> Option<Done> {
    if !matches!(m.act, MAct::AskIf | MAct::AskWh) {
        return None;
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let me = |role: Role| roles.iter().any(|(r, id)| *r == role && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    let name = lingua::mcl::legend::name_of(*concept);
    let any = (name == "Happen" && (me(Role::Place) || me(Role::Patient))) || (name == "Do" && (me(Role::Recipient) || me(Role::Goal) || me(Role::Patient)));
    (any || me(Role::Patient)).then_some(Done { concept: *concept, any })
}

/// A line that asks to be told of something: "Tell me ...", "What do you know about ...", what befell the one asked.
pub(crate) fn open(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    let you = roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
    let asks = match lingua::mcl::legend::name_of(*concept) {
        "Tell" => m.act == MAct::Request,
        "Know" => matches!(m.act, MAct::AskIf | MAct::AskWh),
        _ => false,
    };
    (you && asks) || done_asked(m).is_some()
}

/// Anchor a relative day to the original question for "Tell me more".
/// Only the topic's own time node changes. Preserve tense, aspect and other clauses.
pub(crate) fn anchor_topic(mut topic: Message, heard: GameTime) -> Message {
    if done_asked(&topic).is_some() {
        if let when::RequestedDay::Exact(s) = when::RequestedDay::of(&topic, heard) {
            let Some(Node::Ev { roles, .. }) = topic.nodes.first() else { return topic };
            if let Some((_, id)) = roles.iter().find(|(role, _)| *role == Role::Time) {
                let at = usize::from(id.0);
                if let Some(n) = s.day().and_then(|d| u32::try_from(d).ok()) {
                    topic.nodes[at] = Node::Nu { n, coins: false };
                }
            }
        }
    }
    topic
}
/// The next parts of a telling begun with `m`, those in `told` left out.
pub(crate) fn more(q: &Query, m: &Message, told: &[u64], reg: Register) -> Option<Turn> {
    super::canon::reply(q, m, reg, told).or_else(|| befell(q, m, reg, told))
}

/// "Have you seen the boar?": its own sight, which it knows. A thing heard of and never seen is "No."; with nothing
/// held of it at all the question goes on to the other answers.
pub(crate) fn unseen(q: &Query, m: &Message, reg: Register) -> Option<Turn> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative || lingua::mcl::legend::name_of(*concept) != "See" {
        return None;
    }
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if role(Role::Agent) != Some(&Node::En(Ent::Addressee)) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: thing, .. } | Ent::Kind(thing))) = role(Role::Theme) else { return None };
    let mut held = query::beliefs(q, true)
        .filter(|h| h.claim.message().nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept: c, .. } | Ent::Kind(c)) if c == thing)))
        .peekable();
    held.peek()?;
    if held.any(|h| h.evidence >= world::Evidence::Witnessed) {
        return None;
    }
    Some(super::canon::turn(vec![(Say::bare(Act::Refuse).register(reg).said_plan(), Basis::Inferred("own-past"))]))
}

/// What was done to the one asked: its beliefs of deeds done to it, newest first, at most three.
pub(crate) fn befell(q: &Query, m: &Message, reg: Register, told: &[u64]) -> Option<Turn> {
    let asked = done_asked(m)?;
    let requested = when::RequestedDay::of(m, q.tr.heard.unwrap_or(q.now));
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let world = q.g.sim.world();
    // The doer the question names: a person, a name nobody has (Some(None)), or left open (None).
    let doer = roles.iter().find(|(r, _)| *r == Role::Agent).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let named: Option<Option<PersonId>> = match doer {
        Some(Node::En(Ent::Speaker)) => Some(Some(q.asker)),
        Some(Node::En(Ent::Person(p))) => Some(Some(PersonId(*p))),
        Some(Node::En(Ent::Name(i))) => Some(m.names.get(usize::from(*i)).and_then(|n| world.people.iter()
            .find(|p| p.name == *n || p.name.split_whitespace().next() == Some(n.as_str())).map(|p| p.id))),
        _ => None,
    };
    let mut hits: Vec<&know::Held> = query::beliefs(q, false).filter(|h| {
        let c = &h.claim;
        c.is_deed() && c.done_to() == Some(q.me) && c.doer() != Some(q.me)
            && (asked.any || matches!(c.message().nodes.first(), Some(Node::Ev { concept, .. }) if *concept == asked.concept))
            && named.is_none_or(|who| who.is_some() && c.doer() == who)
    }).collect();
    // Only the already admissible, role-matched rows above may enter lab diagnostics.
    let record = |h: Option<&know::Held>, outcome, plan_key| {
        crate::trace::observe_answer(q.tr.trace, |trace| {
            let evidence = h.map(|h| {
                let mut hash = kernel::Hash64::new();
                h.claim.hash_into(&mut hash);
                let day = h.claim.day();
                crate::trace::EvidenceRef { id: hash.finish(), day, learned: h.acquired.0,
                    age_days: day.and_then(|d| q.now.day().checked_sub(u64::from(d))) }
            });
            let matched = match (asked.any, named.is_some()) {
                _ if h.is_none() => "none",
                (true, false) => "patient",
                (true, true) => "patient+agent",
                (false, false) => "patient+verb",
                (false, true) => "patient+verb+agent",
            };
            let asked = query::asked_role(m);
            let supplied = h.is_some_and(|h| {
                let claim = h.claim.message();
                let Some(Node::Ev { roles, .. }) = claim.nodes.first() else { return false };
                roles.iter().any(|(role, id)| Some(*role) == asked && !matches!(
                    claim.nodes.get(usize::from(id.0)), None | Some(Node::En(Ent::Unknown | Ent::Asked))))
            });
            trace.observe(crate::trace::AnswerChoice {
                branch: "befell", matched, time: requested.status(),
                asked, supplied, evidence, outcome, plan_key,
            });
        });
    };
    if hits.is_empty() { record(None, "no-admissible-evidence", None); }
    // A time constraint applies to the event, never the day it was learned. Only the
    // role-matched, tellable rows above are visible to the laboratory.
    hits.retain(|&h| {
        if let Some(reason) = requested.rejection(h.claim.day()) {
            record(Some(h), reason, None);
            return false;
        }
        true
    });
    hits.sort_by(|x, y| y.claim.day().cmp(&x.claim.day()).then_with(|| x.claim.message().spell().cmp(&y.claim.message().spell())));
    let mut parts = Vec::new();
    for (i, &h) in hits.iter().enumerate() {
        if parts.len() == crate::reply::PARTS {
            if q.tr.trace.is_some() {
                for &rest in &hits[i..] { record(Some(rest), "beyond-cap", None); }
            }
            break;
        }
        let Some(Node::Ev { concept, .. }) = h.claim.message().nodes.first() else {
            record(Some(h), "no-event", None);
            continue;
        };
        let mut f = query::found_of(q, h, *concept);
        if let Some(t) = h.claim.day().and_then(|d| when::day_word(u64::from(d), q.now)) {
            let _ = day::set_time(&mut f.message, &t);
        }
        let Some(plan) = query::said_plan(q, &f, reg) else {
            record(Some(h), "plan-unavailable", None);
            continue;
        };
        let key = key_of(&plan);
        if key.is_some_and(|k| told.contains(&k)) {
            record(Some(h), "already-told", key);
            continue;
        }
        record(Some(h), "selected", key);
        parts.push((plan, f.basis));
    }
    if parts.is_empty() && requested != when::RequestedDay::Unrestricted {
        // No matching record does not establish that nothing happened. A continuation
        // with no further parts still ends through ToldMore.
        return told.is_empty().then(|| super::canon::turn(vec![
            (super::nonanswer::not_known(None, reg), Basis::Inferred("nothing-held")),
        ]));
    }
    if parts.is_empty() && m.act == MAct::AskWh && asked.any && told.is_empty() {
        return nothing_happened(reg).map(|plan| super::canon::turn(vec![(plan, Basis::Inferred("own-past"))]));
    }
    if parts.is_empty() {
        return (m.act == MAct::AskIf && told.is_empty())
            .then(|| super::canon::turn(vec![(Say::bare(Act::Refuse).register(reg).said_plan(), Basis::Inferred("own-past"))]));
    }
    Some(super::canon::turn(parts))
}

/// "Nothing happened to me."
fn nothing_happened(reg: Register) -> Option<SpeechPlan> {
    let m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Happen patient:n1 topic:n2 t:past neg | n1 En speaker | n2 En unknown").ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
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
