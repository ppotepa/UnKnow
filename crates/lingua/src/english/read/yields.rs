//! Whether the reader of recall questions gives a line up to the constructions: it does when their reading says no less.

use super::Analysis;
use crate::mcl::{legend, Aspect, Ent, Message, Node, Role, Tense};

/// Whether the listener knows every word the message of a reading needs. A row knows only the grammar: a line with a word the
/// listener lacks goes to the readers that say which word it was.
pub(super) fn within(a: &Analysis, cx: &super::LanguageContext) -> bool {
    if cx.knows.len() >= super::Concept::ALL.len() {
        return true;
    }
    let knows = |c: &crate::mcl::Concept| super::adapt::from_legend(*c).is_none_or(|c| super::known(cx, c));
    a.readings.iter().chain(&a.sentences).all(|r| {
        super::adapt::reading_to_mcl(r).0.nodes.iter().all(|n| match n {
            Node::Ev { concept, .. } => knows(concept),
            Node::En(Ent::Desc { concept, qualities, .. }) => knows(concept) && qualities.iter().all(knows),
            _ => true,
        })
    })
}

/// Whether `new` says all that `old`, the recall reader's reading, does: the same act and event, and every role of `old` with
/// the same filler or one that says more. A question of the past is also asked in the perfect ("Have you seen Bran?").
pub(super) fn says_as_much(new: &Analysis, old: &Analysis) -> bool {
    let (Some(a), Some(b)) = (new.readings.first(), old.readings.first()) else { return false };
    if a.utt.act != b.utt.act || new.readings.len() != 1 || new.seq.messages.len() < old.seq.messages.len() {
        return false;
    }
    // a time the older reading names ("this morning") is named by the new one too
    let timed = |r: &super::Reading| r.utt.content.as_ref().is_some_and(|c| c.time != super::Time::None);
    if timed(b) && !timed(a) {
        return false;
    }
    let (a, b) = (super::adapt::reading_to_mcl(a).0, super::adapt::reading_to_mcl(b).0);
    covers(&a, &b)
}

fn covers(new: &Message, old: &Message) -> bool {
    let (Some(Node::Ev { concept: c, roles: r, attrs: x }), Some(Node::Ev { concept: d, roles: s, attrs: y })) = (new.nodes.first(), old.nodes.first()) else {
        return false;
    };
    let past = |t: Option<(Tense, Option<i16>)>| matches!(t, Some((Tense::Past, _)));
    let done = matches!(x.aspect, Some(Aspect::Done | Aspect::DoneOngoing));
    if new.act != old.act || c != d || x.negative != y.negative || past(y.tense) && !(past(x.tense) || done) {
        return false;
    }
    let owes = legend::name_of(*c) == "Owe";
    s.iter().all(|(role, id)| {
        // the one owed is the patient to the recall reader and the recipient to the clause
        let found = r.iter().find(|(k, _)| k == role).or_else(|| r.iter().find(|(k, _)| owes && *role == Role::Patient && *k == Role::Recipient));
        let (Some((_, n)), Some(o)) = (found, old.nodes.get(usize::from(id.0))) else { return false };
        new.nodes.get(usize::from(n.0)).is_some_and(|n| same(new, n, old, o))
    })
}

fn same(new: &Message, n: &Node, old: &Message, o: &Node) -> bool {
    match (n, o) {
        (_, Node::En(Ent::Unknown)) => true,
        (Node::En(Ent::Name(i)), Node::En(Ent::Name(j))) => new.names.get(usize::from(*i)) == old.names.get(usize::from(*j)),
        (Node::En(Ent::Desc { concept: c, count: k, .. }), Node::En(Ent::Desc { concept: d, count: l, .. })) => c == d && (l.is_none() || k == l),
        _ => n == o,
    }
}
