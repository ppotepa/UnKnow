//! The no of a model that is whole (packet Q rule 6): a yes-or-no question about the one who answers, of an event whose every
//! true fact the self model lists (`selfmodel::complete`), that no record agrees with. The nearest record of the same event
//! answers it ("I need flour." to "Do you need bread?"); with none, the question's own content is denied ("I do not need
//! anything."). Never for an incomplete family, never about another person, never of one who keeps itself to itself.
use super::*;

/// Whether a role of the question gives the one who answers as who it is about.
fn about_me(question: &Message) -> bool {
    event(question).is_some_and(|(_, roles, _)| {
        roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Patient | Role::Theme) && matches!(node(question, *id), Some(Node::En(Ent::Addressee))))
    })
}

pub(super) fn no(q: &Query, question: &Message, found: &mut Vec<Cand>) {
    let Some((concept, _, qattrs)) = event(question) else { return };
    if question.act != MAct::AskIf || qattrs.negative || !super::selfmodel_complete(concept) || !about_me(question) {
        return;
    }
    if super::super::selfmodel::private(q.me, q.asker, q.now, q.g) {
        return;
    }
    let near = super::super::selfmodel::facts(q.me, q.asker, q.now, q.g).into_iter().find(|m| event(m).is_some_and(|(c, _, a)| semantic::event_agrees(concept, c) && !a.negative && tense(a) == tense(qattrs)));
    let message = match near {
        Some(message) => message,
        None => {
            let Some(mut denied) = crate::memory::bound(question, q.asker, q.me) else { return };
            if let Some(Node::Ev { attrs, .. }) = denied.nodes.first_mut() {
                attrs.negative = true;
            }
            denied
        }
    };
    push(found, SELF, Found { message, basis: Basis::SelfModel, certainty: Certainty::Sure });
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
            push(found, SELF, Found { message, basis: Basis::World("town"), certainty: Certainty::Sure });
        }
    }
}
