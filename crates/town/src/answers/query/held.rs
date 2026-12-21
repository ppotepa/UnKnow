//! Sources (2) and (3) of the one query: what the one asked believes (the beliefs of what lies beyond the town are read by
//! `believed`) and what the visitor said of themself. A belief answers as a record of the memory does: the same event,
//! every role the question gives agrees, the asked role is filled. Its tense is judged from the claim (a deed, or a thing of
//! an earlier day, answers a past question), its certainty follows the confidence and the evidence, and what came by telling
//! is said as told, with its teller. A resident does not offer its own wrong, and tells of a third person as far as the trust
//! in the asker allows (`answers::people::tells`).
use kernel::Hash64;
use know::claim::Claim;
use know::Held;
use lingua::mcl::implied::is_state;
use lingua::mcl::{Aspect, MAX_NAMES};
use world::Evidence;

use super::*;
use crate::answers::people::{tells, Tells};
use crate::player_facts::{Fact, Kind as FactKind};

const HELD: u8 = 3;
const VISITOR: u8 = 5;

/// The roles whose value a question asks after: who or what it is about.
fn about_role(r: Role) -> bool {
    matches!(r, Role::Agent | Role::Patient | Role::Theme | Role::Topic)
}

/// Whether the person is the one a name gives: the full name, or the first name when no other resident has it or the one
/// asked has met this person (a name is not guessed between two).
pub(super) fn is_named(q: &Query, person: u32, name: &str) -> bool {
    let people = &q.g.sim.world().people;
    let first = |n: &str| n.split_whitespace().next().unwrap_or("").to_string();
    let hit = |n: &str| n == name || first(n) == name;
    let Some(p) = people.get(person as usize).filter(|p| hit(&p.name)) else { return false };
    p.name == name || people.iter().filter(|x| hit(&x.name)).count() == 1 || q.g.soc.minds.relation(q.me, p.id).familiarity > 0
}

/// Whether a belief is kept back from the asker: the resident's own wrong, and what is held of a third person to one the
/// resident does not trust enough.
fn kept_back(q: &Query, h: &Held) -> bool {
    let c = &h.claim;
    if c.doer() == Some(q.me) && c.is_deed() && c.wrong() {
        return true;
    }
    if h.teller == Some(q.asker) || c.involves(q.me) || c.involves(q.asker) || (c.doer().is_none() && c.done_to().is_none()) {
        return false;
    }
    // Guarded tells what is held, as the answers about people do of a deed; only one the resident will not speak to is told nothing.
    tells(q.g.soc.minds.relation(q.me, q.asker).trust) == Tells::Not
}

/// The beliefs of the one asked that are about this town and may be told to the asker.
fn beliefs<'a>(q: &'a Query) -> impl Iterator<Item = &'a Held> + 'a {
    q.g.soc.minds.held_of(q.me).iter().filter(move |h| !h.claim.beyond() && h.claim.asserts() && !kept_back(q, h))
}

/// Whether the claim is of a time before now: a deed, an event that is no state, or a thing of an earlier day.
fn past_of(c: &Claim, concept: MConcept, today: u32) -> bool {
    c.is_deed() || (c.is_wide() && !is_state(concept)) || c.day().is_some_and(|d| d < today)
}

/// Whether the claim may answer a question of this tense: a past question wants a thing that was and is not later than
/// today, a present one any belief but the resident's own past deed (a reader gives "What did Kas give you?" the present), a
/// future one none.
fn fits_tense(q: &Query, attrs: &lingua::mcl::Attrs, c: &Claim, concept: MConcept) -> bool {
    let today = q.now.day() as u32;
    match tense(attrs) {
        Tense::Future => false,
        // A present question is of the state of things: what the resident did itself is for its own arms to say.
        Tense::Now => !(past_of(c, concept, today) && c.doer() == Some(q.me)),
        Tense::Past => past_of(c, concept, today) && c.day().is_none_or(|d| d <= today),
    }
}

/// How sure a thing is said that someone told: by the percent they were held at.
fn certainty_by(percent: u8) -> Certainty {
    match percent {
        80.. => Certainty::Sure,
        50..=79 => Certainty::Think,
        _ => Certainty::Guess,
    }
}

/// Puts the teller into the message as its source: "You told me that ...", "Fana Haskley said that ...". False when the
/// teller cannot be named (the resident itself, an unknown person, no room for a name).
fn told_by(q: &Query, m: &mut Message, teller: PersonId) -> bool {
    if teller == q.asker {
        m.source = MSource::Told(Ent::Addressee);
        return true;
    }
    let Some(name) = (teller != q.me).then(|| q.g.sim.world().people.get(teller.index()).map(|p| p.name.clone())).flatten() else { return false };
    if m.names.len() >= MAX_NAMES {
        return false;
    }
    m.names.push(name);
    m.source = MSource::Told(Ent::Name((m.names.len() - 1) as u8));
    true
}

/// The people and places of a record by their names, as a line that names them says them: a name is said whoever knows it, a
/// bare id is said as "she" and "there". A record that has no room for another name keeps its ids.
pub(super) fn named(q: &Query, m: &mut Message) {
    let world = q.g.sim.world();
    for i in 0..m.nodes.len() {
        let name = match m.nodes[i] {
            Node::En(Ent::Person(p)) => world.people.get(p as usize).map(|x| x.name.clone()),
            Node::En(Ent::Place(p)) => world.places.iter().find(|x| x.id.0 == p).map(|x| x.name.clone()),
            _ => None,
        };
        let Some(name) = name else { continue };
        let at = match m.names.iter().position(|n| *n == name) {
            Some(at) => at,
            None if m.names.len() < MAX_NAMES => {
                m.names.push(name);
                m.names.len() - 1
            }
            None => continue,
        };
        m.nodes[i] = Node::En(Ent::Name(at as u8));
    }
}

/// The record of a belief as it is said: with a tense (a past of a deed, a present of a state) and, when it came by
/// telling, its teller.
fn found_of(q: &Query, h: &Held, concept: MConcept) -> Found {
    let mut message = h.claim.message().clone();
    let past = past_of(&h.claim, concept, q.now.day() as u32);
    if let Some(Node::Ev { attrs, .. }) = message.nodes.first_mut() {
        attrs.tense = Some((if past { Tense::Past } else { Tense::Now }, None));
        if !past && is_state(concept) {
            attrs.aspect = Some(Aspect::State);
        }
    }
    let by_telling = matches!(h.evidence, Evidence::Told | Evidence::Hearsay);
    let basis = match h.teller.filter(|t| by_telling && told_by(q, &mut message, *t)) {
        Some(teller) => Basis::Told(teller),
        None => {
            let mut hash = Hash64::new();
            h.claim.hash_into(&mut hash);
            Basis::Held(hash.finish())
        }
    };
    Found { message, basis, certainty: super::certainty_of(h) }
}

/// The beliefs that answer role for role.
fn strict(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((_, _, qattrs)) = event(question) else { return };
    for h in beliefs(q) {
        let record = h.claim.message();
        let Some((concept, _, _)) = event(record) else { continue };
        // The day a question gives is no role of a belief: its time is judged from the claim.
        if fits_tense(q, qattrs, &h.claim, concept) && roles_agree(q, question, record, &|r| r != Role::Time) {
            push(found, HELD, found_of(q, h, concept));
        }
    }
}

/// A yes-or-no question no record agrees with: the record of the same event whose every role agrees but the agent and the
/// place, which the question gave and the record names otherwise, answers it with what is held instead.
fn instead(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((_, qroles, qattrs)) = event(question) else { return };
    let gave_who_or_where = qroles.iter().any(|(r, id)| {
        matches!(r, Role::Agent | Role::Place) && matches!(node(question, *id), Some(Node::En(e)) if who(q, question, e) != Who::Open)
    });
    if !gave_who_or_where {
        return;
    }
    let other = |r: Role| !matches!(r, Role::Agent | Role::Place | Role::Time);
    for h in beliefs(q) {
        let record = h.claim.message();
        let Some((concept, rroles, _)) = event(record) else { continue };
        let names_another = rroles.iter().any(|(r, id)| {
            matches!(r, Role::Agent | Role::Place) && matches!(node(record, *id), Some(Node::En(e)) if who(q, record, e) != Who::Open)
        });
        if names_another && fits_tense(q, qattrs, &h.claim, concept) && roles_agree(q, question, record, &other) {
            push(found, HELD, found_of(q, h, concept));
        }
    }
}

/// Who or what a present question asks after: the persons and kinds its roles name, but not the two who talk.
fn asked_after(q: &Query, question: &Message) -> Vec<Who> {
    let Some((_, roles, _)) = event(question) else { return Vec::new() };
    roles
        .iter()
        .filter(|(r, _)| about_role(*r))
        .filter_map(|(_, id)| match node(question, *id) {
            Some(Node::En(e)) => Some(who(q, question, e)),
            _ => None,
        })
        .filter(|w| *w != Who::Open && *w != Who::Person(q.me.0) && *w != Who::Person(q.asker.0))
        .collect()
}

/// What is held about the thing asked after, when no record answers role for role: the beliefs that name it as their agent,
/// patient, theme or topic and fill the asked role, the resident's own sight first, then a sight told, then what is a state,
/// then the rest; then by certainty, then by text.
fn about(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((_, _, qattrs)) = event(question) else { return };
    if tense(qattrs) != Tense::Now {
        return;
    }
    let after = asked_after(q, question);
    if after.is_empty() {
        return;
    }
    let asked = asked_role(question);
    for h in beliefs(q) {
        let record = h.claim.message();
        let Some((concept, rroles, _)) = event(record) else { continue };
        let value = |role: Role| rroles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| node(record, *id));
        let named = rroles.iter().filter(|(r, _)| about_role(*r)).any(|(_, id)| match node(record, *id) {
            Some(Node::En(e)) => after.iter().any(|a| agrees(q, a, &who(q, record, e))),
            _ => false,
        });
        let filled = asked.is_none_or(|r| match value(r) {
            Some(Node::En(e)) => {
                let w = who(q, record, e);
                w != Who::Open && !after.iter().any(|a| agrees(q, a, &w))
            }
            Some(Node::Nu { .. }) => true,
            _ => false,
        });
        if !named || !filled {
            continue;
        }
        let own_sight = h.evidence >= Evidence::Witnessed && h.teller.is_none();
        let told_sight = h.teller.is_some() && !is_state(concept);
        let class: u8 = if own_sight { 0 } else if told_sight { 1 } else if !h.claim.is_deed() { 2 } else { 3 };
        let f = found_of(q, h, concept);
        let key = class * 8 + rank(f.certainty);
        found.push((key, HELD, f.message.spell(), f));
    }
}

/// The message of a fact the visitor told of themself, one row by kind: the event and the role the fact fills. None for a
/// kind that has no sentence of its own.
fn fact_message(f: &Fact) -> Option<Message> {
    let me = Np::Speaker;
    let say = |event: Concept| Say::new(Act::Assert, event);
    let s = match f.said.kind {
        FactKind::Trade => say(Concept::Do).agent(me).thing(Np::A(f.said.concept?)),
        FactKind::Origin => say(Concept::Come).agent(me).place(Np::Name(f.said.text.clone())),
        FactKind::Kin if f.said.text.is_empty() => say(Concept::Have).agent(me).thing(Np::A(f.said.concept?)),
        FactKind::Age => say(Concept::Have).agent(me).thing(Np::Bare(Concept::Year)).qty(f.said.text.parse().ok()?),
        FactKind::State => {
            let plan = crate::player_facts::heard_plan(&f.said, &lingua::say::Arg::Speaker, false)?;
            return crate::line::message(&plan).cloned();
        }
        FactKind::Plan => say(f.said.pred?).agent(me).time(f.said.time.clone()),
        _ => return None,
    };
    s.lossless().then(|| s.message())
}

/// What the visitor told of themself and the resident holds, as records: each said as told, by the teller it has.
fn visitor(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    for fact in q.tr.facts {
        let Some(mut message) = fact_message(fact).and_then(|m| crate::memory::bound(&m, q.asker, q.me)) else { continue };
        if !matches(q, question, &message) || !told_by(q, &mut message, fact.teller) {
            continue;
        }
        push(found, VISITOR, Found { message, basis: Basis::Told(fact.teller), certainty: certainty_by(fact.percent) });
    }
}

/// Whether a yes-or-no question leaves a role unsaid ("Are you sure?"): it says too little for a record to agree with it.
pub(super) fn unsaid(question: &Message) -> bool {
    question.act == MAct::AskIf
        && event(question).is_some_and(|(_, roles, _)| roles.iter().any(|(_, id)| matches!(node(question, *id), Some(Node::En(Ent::Unknown)))))
}

/// The beliefs and the visitor's facts as sources of the query. When no record answers role for role, a yes-or-no question
/// is answered by the record that names another agent or place, and any question by what is held of the thing it asks after.
pub(super) fn held(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    if !unsaid(question) {
        strict(q, question, found);
        visitor(q, question, found);
        if found.is_empty() && question.act == MAct::AskIf {
            instead(q, question, found);
        }
    }
    if found.is_empty() {
        about(q, question, found);
    }
}

#[cfg(test)]
mod tests;
