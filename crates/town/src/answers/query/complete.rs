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
