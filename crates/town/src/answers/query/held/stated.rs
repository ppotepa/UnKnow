//! Two judgements on a record that answers: whether what was told in the present still holds, and what stands against a
//! yes-or-no question that another record answers.
use know::Held;
use lingua::mcl::implied::is_state;

use super::*;

/// Feelings toward something, which the language's states (`implied::STATES`) do not name.
const FEELINGS: [&str; 3] = ["Feel", "Like", "Hate"];

/// Whether the day of a belief is only the day it was told in the present: a hearer dates a thing said of now with that
/// day, and a state or a feeling told so ("Yora is afraid.") still holds, it is no thing of the past.
pub(super) fn told_as_now(q: &Query, h: &Held) -> bool {
    let c = &h.claim;
    let Some((concept, _, attrs)) = event(c.message()) else { return false };
    // Not what this very line told (the town keeps a told line before it is answered), and not what is said of the one
    // asked: what it is, it knows of itself.
    let of_me = c.message().nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == q.me.0));
    h.teller.is_some()
        && !(h.teller == Some(q.asker) && h.acquired >= q.tr.heard.unwrap_or(q.now))
        && !of_me
        && !c.is_deed()
        && c.day() == u32::try_from(h.acquired.day()).ok()
        && !matches!(attrs.tense, Some((Tense::Past, _)))
        && (is_state(concept) || FEELINGS.contains(&lingua::mcl::legend::name_of(concept)))
}

/// The other half of an answer by another record ([`instead`]): the question's own proposition, denied, for the record
/// names another agent or place than the one asked. None when the record agrees with the question.
pub(in crate::answers::query) fn denied(q: &Query, question: &Message, record: &Message) -> Option<Message> {
    if question.act != MAct::AskIf || record.act == MAct::Correct {
        return None;
    }
    let differs = [Role::Agent, Role::Place].into_iter().any(|r| match (role_node(question, r), role_node(record, r)) {
        (Some(Node::En(a)), Some(Node::En(b))) => {
            let (a, b) = (who(q, question, a), who(q, record, b));
            a != Who::Open && b != Who::Open && !agrees(q, &a, &b)
        }
        _ => false,
    });
    if !differs {
        return None;
    }
    let mut m = question.clone();
    m.act = MAct::Assert;
    m.certainty = MCertainty::Sure;
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        attrs.negative = true;
    }
    crate::memory::bound(&m, q.asker, q.me)
}
