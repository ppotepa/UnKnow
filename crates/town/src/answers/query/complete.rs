//! The no of a model that is whole (packet Q rule 6): a yes-or-no question about the one who answers, of an event whose every
//! true fact the self model lists (`selfmodel::listed`), that no record agrees with. The nearest record of the same event
//! answers it ("I need flour." to "Do you need bread?"); with none, the question's own content is denied ("I do not need
//! anything."). Never for an incomplete family, never about another person, never of one who keeps itself to itself.
use super::*;
use crate::answers::people::{tells, Tells};

/// Whether a role of the question gives the one who answers as who it is about.
fn about_me(question: &Message) -> bool {
    event(question).is_some_and(|(_, roles, _)| {
        roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Patient | Role::Theme) && matches!(node(question, *id), Some(Node::En(Ent::Addressee))))
    })
}

/// Whether the question names what the event is done to ("a worker", "wolves"), as opposed to leaving it open ("anything") or
/// giving only the two who talk.
fn object_given(question: &Message) -> bool {
    event(question).is_some_and(|(_, roles, _)| {
        roles.iter().any(|(r, id)| {
            matches!(r, Role::Patient | Role::Theme | Role::Topic)
                && node(question, *id).is_some_and(|n| !semantic::open_slot(n) && !matches!(n, Node::En(Ent::Addressee | Ent::Speaker)))
        })
    })
}

pub(super) fn no(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((concept, _, qattrs)) = event(question) else { return };
    // "What are you afraid of?" with no fear held is denied, not left unknown
    let wh = question.act == MAct::AskWh && lingua::mcl::legend::name_of(concept) == "Frighten" && asked_role(question) == Some(Role::Agent);
    if !(question.act == MAct::AskIf || wh) || qattrs.negative || super::super::selfmodel::listed(concept) != super::super::selfmodel::Listed::Whole || !about_me(question) {
        return;
    }
    // where it lives and works is told to anyone; needs, wants and fears are not
    let plain = [lingua::concepts::Concept::Live, lingua::concepts::Concept::WorkV].iter().any(|c| c.mcl() == concept);
    if !plain && super::super::selfmodel::private(q.me, q.asker, q.now, q.g) {
        return;
    }
    // The nearest record answers only a question that leaves its object open ("Do you need anything?" gets "I need timber."); a
    // question that gives an object no record has ("Do you need a worker?") is not the self model's to deny: the arms of the
    // work and the stock, which know what that object is, answer it.
    let object = object_given(question);
    let near = (!object).then(|| super::super::selfmodel::facts(q.me, q.asker, q.now, q.g).into_iter().find(|m| event(m).is_some_and(|(c, _, a)| semantic::event_agrees(concept, c) && !a.negative && tense(a) == tense(qattrs)))).flatten();
    let message = match near {
        Some(message) => message,
        None if object => return,
        None => {
            let Some(mut denied) = crate::memory::bound(question, q.asker, q.me) else { return };
            if wh {
                if not_afraid(&mut denied).is_none() {
                    return;
                }
            } else if let Some(Node::Ev { attrs, .. }) = denied.nodes.first_mut() {
                attrs.negative = true;
            }
            denied
        }
    };
    push(found, SELF, Found { message, basis: Basis::SelfModel, certainty: Certainty::Sure });
}

/// "I do not need a worker. I need flour.": a thing of some kind asked of a set the one who answers holds whole, that is not in it,
/// is denied, with the nearest of the set after it. Only of a ware: what else one may be short of (money, company) the set does not
/// list. Asked at the last resort only: the arms of the work and the stock know more of
/// some things than the set does. None of a thing known to both or named.
pub(super) fn object_denied(q: &Query, question: &Message) -> Option<Vec<Found>> {
    use super::super::selfmodel::{self, Listed};
    let (concept, roles, attrs) = event(question)?;
    let me = roles.iter().any(|(r, id)| *r == Role::Agent && node(question, *id) == Some(&Node::En(Ent::Addressee)));
    let thing = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| match node(question, *id)? {
        Node::En(Ent::Desc { concept, of: None, given: false, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    })?;
    if question.act != MAct::AskIf || attrs.negative || attrs.modality != Modality::None || tense(attrs) != Tense::Now || !me || roles.len() != 2
        || crate::concepts::item_of_mcl(thing).is_none() || selfmodel::listed(concept) != Listed::Whole || selfmodel::private(q.me, q.asker, q.now, q.g) {
        return None;
    }
    let own = |message: Message| Found { message, basis: Basis::SelfModel, certainty: Certainty::Sure };
    let mut said = crate::memory::bound(question, q.asker, q.me)?;
    // the facts name the first need only: another good its work is short of is needed as well
    let needed = lingua::concepts::from_mcl(thing).is_some_and(|item| selfmodel::wants::needs(q.me, item, q.g, q.now));
    if needed && concept != lingua::concepts::Concept::Need.mcl() {
        return None;
    }
    if let Some(Node::Ev { attrs, .. }) = said.nodes.first_mut() {
        attrs.negative = !needed;
    }
    let nearest = selfmodel::facts(q.me, q.asker, q.now, q.g).into_iter()
        .find(|m| !needed && event(m).is_some_and(|(c, _, a)| c == concept && !a.negative && tense(a) == Tense::Now));
    Some(std::iter::once(own(said)).chain(nearest.map(own)).collect())
}

/// Turns "what frightens me" into "I am not afraid.": the one frightened is, and is not, afraid.
fn not_afraid(m: &mut Message) -> Option<()> {
    use lingua::mcl::legend;
    let (be, afraid) = (legend::concept("Be")?, legend::concept("Afraid")?);
    let (_, roles, _) = event(m)?;
    let asked = roles.iter().find(|(r, _)| *r == Role::Agent)?.1;
    let frightened = roles.iter().find(|(r, _)| matches!(r, Role::Patient | Role::Theme))?.1;
    *m.nodes.get_mut(usize::from(asked.0))? = Node::En(Ent::Desc { concept: afraid, count: None, qualities: Vec::new(), of: None, given: false });
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first_mut() else { return None };
    *concept = be;
    roles.retain(|(_, id)| *id != asked && *id != frightened);
    roles.extend([(Role::Theme, frightened), (Role::Quality, asked)]);
    roles.sort_by_key(|(r, _)| *r);
    attrs.negative = true;
    Some(())
}

/// The ends of a clause of being or having: who it is of, and what is said of them, as the entities the roles hold.
fn ends(m: &Message) -> Option<(Ent, Ent)> {
    let (_, roles, _) = event(m)?;
    // by role in a fixed order: the one it is of is the first, what is said of them the second
    let mut held = [Role::Agent, Role::Theme, Role::Patient, Role::Quality].into_iter().filter_map(|want| {
        roles.iter().find(|(r, _)| *r == want).and_then(|(_, id)| match node(m, *id) {
            Some(Node::En(e)) => Some(e.clone()),
            _ => None,
        })
    });
    Some((held.next()?, held.next()?))
}

/// A yes-or-no question about a person that no record agrees with ("Is Alta a baker?", "Are you the mayor?"): the record of the
/// town of the same event that holds the same person, or the same office or trade, says what is so, in its own words ("Alta
/// Garr is a smith.", "Alta Garr is the mayor."). Only for a question of a person, never of a thing or of the town.
pub(super) fn neighbour(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((concept, _, qattrs)) = event(question) else { return };
    if question.act != MAct::AskIf || qattrs.negative {
        return;
    }
    let Some((subject, object)) = ends(question) else { return };
    let (subject, object) = (who(q, question, &subject), who(q, question, &object));
    if !matches!(subject, Who::Person(_) | Who::Name(_)) || object == Who::Open {
        return;
    }
    // What a resident tells of a third person is ruled by the trust it has in the asker (`people::tells`).
    if tells(q.g.soc.minds.relation(q.me, q.asker).trust) == Tells::Not {
        return;
    }
    for message in super::super::townmodel::facts(q) {
        let Some((c, _, a)) = event(&message) else { continue };
        let Some((s, o)) = ends(&message) else { continue };
        if !semantic::event_agrees(concept, c) || a.negative || tense(a) != tense(qattrs) {
            continue;
        }
        let (s, o) = (who(q, &message, &s), who(q, &message, &o));
        // the same person, and a trade or office of the same class as the one asked; or the same office, and another person
        let class = |w: &Who| match w {
            Who::Kind(c) => lingua::mcl::legend::get(*c).map(|e| e.class),
            _ => None,
        };
        let person = |w: &Who| matches!(w, Who::Person(_) | Who::Name(_));
        let same_person = agrees(q, &subject, &s) && class(&object).is_some() && class(&object) == class(&o);
        let same_office = agrees(q, &object, &o) && person(&s);
        if same_person || same_office {
            // The record contradicts the question: it is said under a no ("No. Alta Garr is a smith.").
            let message = Message { act: MAct::Correct, ..message };
            push(found, SELF, Found { message, basis: Basis::World("town"), certainty: Certainty::Sure });
        }
    }
}
