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
use lingua::english::{Act, Certainty, Concept as C};
use lingua::mcl::{Modality, Role, Tense};

use super::conflict::{self, Clash, ClashKind, How};
use super::families::{cannot_say, np_person, np_place, Ask, Event, Reply, Who};
use super::own;
use super::when;
use crate::memory::Topic;

fn own_ask<'a>(a: &Ask<'a>) -> own::Ask<'a> {
    own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g }
}

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated || !(e.is("Quarrel") || e.is("Attack")) {
        return None;
    }
    let (agent, patient) = (e.who(a, Role::Agent), e.who(a, Role::Patient));
    let id = |w: &Who| match w {
        Who::Me => Some(a.me),
        Who::Asker => Some(a.asker),
        Who::Person(p) => Some(*p),
        _ => None,
    };
    let kind = if e.is("Quarrel") { ClashKind::Quarrel } else { ClashKind::Attack };
    let Some(memory) = a.memory else { return cannot_say(a) };
    let o = own_ask(a);
    match (&agent, &patient) {
        // "Who did you fight?" and "Who fought you?": the clashes of one person, with whom the record names.
        (x, Who::Asked) | (Who::Asked, x) if id(x).is_some() => {
            let x = id(x)?;
            // Look-alike: "Who fought Yora?" asks about a third person and is told only from what the resident holds.
            let list = conflict::against(&o, memory, x);
            tell_first(a, &list, kind, x, true)
        }
        // "Did you fight Yora?" "Did Yora quarrel with Tom?": the clashes on opposite sides.
        (x, y) if id(x).is_some() && id(y).is_some() => {
            let (x, y) = (id(x)?, id(y)?);
            let list = conflict::between(&o, memory, x, y);
            tell_first(a, &list, kind, x, false)
        }
        // "Did you fight anyone?" "Did Yora get into a fight?": any clash of that person.
        (x, Who::Other) if id(x).is_some() => {
            let x = id(x)?;
            let list: Vec<Clash> = conflict::clashes(&o, memory).into_iter()
                .filter(|c| c.sides.0.contains(&x) || c.sides.1.contains(&x)).collect();
            tell_first(a, &list, kind, x, false)
        }
        _ => None,
    }
}

/// A person as the answer says them: the resident and the asker by pronoun, a person met by name, else somebody.
fn side(a: &Ask, p: PersonId) -> Np {
    if p == a.me || p == a.asker {
        return np_person(a, p).unwrap_or(Np::Unknown);
    }
    match super::day::nameable(&own_ask(a), p.0) {
        Some(name) => Np::Name(name),
        None => Np::Unknown,
    }
}

fn certainty(how: How) -> Certainty {
    match how {
        How::Did | How::Got | How::Saw => Certainty::Sure,
        How::Told | How::Heard => Certainty::Heard,
    }
}

/// The first of the clashes of the kind asked, said as the record has it; none held is a thought, never a flat "no".
fn tell_first(a: &Ask, list: &[Clash], kind: ClashKind, subject: PersonId, who_asked: bool) -> Option<Reply> {
    let concept = if kind == ClashKind::Quarrel { C::Quarrel } else { C::Attack };
    let Some(c) = list.iter().find(|c| c.kind == kind) else {
        // Of itself the resident knows; of another, nothing held is nothing known.
        if subject != a.me {
            return Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg));
        }
        let none = Say::new(Act::Assert, concept).agent(side(a, subject)).negated(true)
            .verb_group(Some(Tense::Past), None, Modality::None).register(a.reg);
        let none = if who_asked { none.patient(Np::Unknown) } else { none };
        return Reply::of(none);
    };
    // A clash the account keeps back is refused with no hint of what is hidden.
    if c.kept_back.is_some() {
        return cannot_say(a);
    }
    let first = |v: &[PersonId]| v.first().map(|&p| side(a, p)).unwrap_or(Np::Unknown);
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
pub(crate) fn matter(a: &Ask, fight: bool, whom: Option<PersonId>) -> Option<Reply> {
    let kind = if fight { ClashKind::Attack } else { ClashKind::Quarrel };
    let held = conflict::clashes(&own_ask(a), a.memory?);
    let of_whom = |c: &&Clash| c.kind == kind && whom.is_none_or(|p| c.sides.0.contains(&p) || c.sides.1.contains(&p));
    let told = |c: &&Clash| whom.is_some() || a.tr.recent.is_empty() || a.tr.recent.contains(&c.source);
    let c = held.iter().filter(of_whom).find(told)?;
    if c.kept_back.is_some() {
        return cannot_say(a);
    }
    let words = match c.over {
        Some(Topic::Thing(name)) => Response::Matter(lingua::mcl::legend::concept(name).and_then(lingua::concepts::from_mcl)?),
        Some(Topic::Person(p)) => match side(a, p) {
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
