//! Questions about a quarrel or a fight (packet P29c, commit 1), answered from `conflict.rs` (P28b).
//!
//! What the record does not name is not said: a beast or an unnamed person is "somebody", a side only when recorded,
//! no winner and no cause. A person the asker does not know by name (and the resident has not met) is "somebody" too.
//! A clash the account keeps back (`Clash::kept_back`) is refused as `telling.rs` refuses: a bare "I can't say.".
//! The messages are those of rows 46 onward of the contract; the matchers read the event (`Quarrel` or `Attack`) and
//! who fills agent and patient, so one construction serves all the rows.

use kernel::PersonId;
use lingua::english::lead::Response;
use lingua::english::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::english::Certainty;
use lingua::mcl::{legend, Ent, Modality, Node, Role, Tense};

use super::conflict::{self, Clash, ClashKind, How};
use super::families::{cannot_say, disclosed_person, np_place, Ask, Event, Reply, Who};
use super::own;
use super::when;
use crate::memory::Topic;

fn own_ask<'a>(a: &Ask<'a>) -> own::Ask<'a> {
    own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, intent: a.tr.intent }
}

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    let (agent, patient) = (e.who(a, Role::Agent), e.who(a, Role::Patient));
    let id = |w: &Who| match w {
        Who::Me => Some(a.me),
        Who::Asker => Some(a.asker),
        Who::Person(p) => Some(*p),
        _ => None,
    };
    let kind = if e.is("Quarrel") { ClashKind::Quarrel } else if e.is("Fight") { ClashKind::Fight }
        else if e.is("Attack") { ClashKind::Attack } else { return None };
    let Some(memory) = a.memory else { return cannot_say(a) };
    let o = own_ask(a);
    let (left, right) = (id(&agent), id(&patient));
    left.or(right)?;
    let open = |role| match e.node(role) {
        None | Some(Node::En(Ent::Asked)) => true,
        Some(Node::En(Ent::Unknown)) => role == Role::Agent && kind == ClashKind::Attack,
        Some(Node::En(Ent::Desc { concept, .. })) => legend::concept("Person") == Some(*concept),
        _ => false,
    };
    if (left.is_none() && !open(Role::Agent)) || (right.is_none() && !open(Role::Patient)) {
        return Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg));
    }
    let fits = |side: &[PersonId], who: Option<PersonId>| who.is_none_or(|p| side.contains(&p));
    let found = conflict::all(&o, memory).into_iter().find(|c| {
        c.kind == kind && (fits(&c.sides.0, left) && fits(&c.sides.1, right)
            || kind == ClashKind::Quarrel && fits(&c.sides.1, left) && fits(&c.sides.0, right))
    });
    tell(a, found.as_ref(), kind)
}

fn certainty(how: How) -> Certainty {
    match how {
        How::Did | How::Got | How::Saw => Certainty::Sure,
        How::Told | How::Heard => Certainty::Heard,
    }
}

/// The first of the clashes of the kind asked, said as the record has it; none held is a thought, never a flat "no".
fn tell(a: &Ask, clash: Option<&Clash>, kind: ClashKind) -> Option<Reply> {
    let concept = match kind { ClashKind::Quarrel => C::Quarrel, ClashKind::Fight => C::Fight, ClashKind::Attack => C::Attack };
    let Some(c) = clash.filter(|c| c.kept_back.is_none()) else {
        return Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg));
    };
    let first = |v: &[PersonId]| v.first().map(|&p| disclosed_person(a, p)).unwrap_or(Np::Unknown);
    let mut say = Say::new(Act::Assert, concept).agent(first(&c.sides.0)).patient(first(&c.sides.1))
        .verb_group(Some(Tense::Past), None, Modality::None).certainty(certainty(c.how)).register(a.reg);
    if let Some(place) = c.place.filter(|&p| !super::going::home(a, p)).and_then(|p| np_place(a, p)) {
        say = say.place(place);
    }
    if let Some(t) = when::day_word(c.at.day(), a.now) {
        say = say.time(t);
    }
    Some(Reply { plan: super::Said::said(say), source: Some(c.source), words: None })
}

/// "What did you quarrel about?" (`Form::DisputeMatter`): `whom` is the one who quarrelled, or none for those of the
/// thing just told. The matter is told only when the record names it.
pub(crate) fn matter(a: &Ask, event: C, whom: Option<PersonId>) -> Option<Reply> {
    let kind = match event { C::Quarrel => ClashKind::Quarrel, C::Fight => ClashKind::Fight, C::Attack => ClashKind::Attack, _ => return None };
    let held = conflict::all(&own_ask(a), a.memory?);
    let of_whom = |c: &&Clash| c.kind == kind && whom.is_none_or(|p| c.sides.0.contains(&p) || c.sides.1.contains(&p));
    let told = |c: &&Clash| whom.is_some() || a.tr.dispute == Some(c.source) || (!a.tr.aside && a.tr.recent.contains(&c.source));
    let c = held.iter().filter(of_whom).find(told)?;
    if c.kept_back.is_some() {
        return None;
    }
    let words = match c.over {
        Some(Topic::Thing(name)) => Response::Matter(lingua::mcl::legend::concept(name).and_then(lingua::concepts::from_mcl)?),
        Some(Topic::Person(p)) => match disclosed_person(a, p) {
            Np::Name(name) => Response::MatterOf(name),
            _ => return cannot_say(a),
        },
        None => Response::NoReason,
    };
    let mut r = Reply::fixed(a, words)?;
    r.source = Some(c.source);
    Some(r)
}

/// Whether the event is of this family's rows: any quarrel or fight.
pub(super) fn mine(e: &Event) -> bool {
    !e.negated && (e.is("Quarrel") || e.is("Attack"))
}
