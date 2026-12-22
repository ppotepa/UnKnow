//! What agreement means (docs/lingua.md 22.23): a record answers a question when it is the same event, or one the dictionary
//! calls a kind of the event asked, and every role the question gives is filled by something that agrees. A role the record
//! does not name by that name is found by the filler among the record's arguments the question does not use (the subject of
//! "to be" is the agent of one message and the theme of the other). A slot the question leaves open ("anything", "anyone",
//! "someone") agrees with any filler, and the record must fill it. A kind agrees with its own kinds by the world's files. No
//! rule here names a concept.
use lingua::mcl::dict;
use worldgraph::{graph, Named};

use super::*;

/// The roles that carry who or what an event is about, and so may stand for each other between two messages.
fn core(r: Role) -> bool {
    matches!(r, Role::Agent | Role::Patient | Role::Theme)
}

/// Whether a record's kind is the kind asked or one of its kinds by the world's files (the record is a boar, the question an animal).
pub(super) fn kind_under(record: MConcept, asked: MConcept) -> bool {
    let g = graph();
    let node = |c: MConcept| match g.named("legend", lingua::mcl::legend::name_of(c)) {
        Some(Named::Concept(n)) => Some(n),
        _ => None,
    };
    match (node(record), node(asked)) {
        (Some(r), Some(a)) => g.under(r, &g.node(a).id),
        _ => false,
    }
}

/// Whether a description names no kind in particular: "anything" and "anyone" read as the kind at the top of the files' chain.
fn open_kind(e: &Ent) -> bool {
    let Ent::Desc { concept, count: None, qualities, of: None, given: false } = e else { return false };
    let g = graph();
    qualities.is_empty() && matches!(g.named("legend", lingua::mcl::legend::name_of(*concept)), Some(Named::Concept(n)) if g.node(n).parent.is_none())
}

fn open_slot(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Unknown)) || matches!(n, Node::En(e) if open_kind(e))
}

fn filled(q: &Query, record: &Message, r: Option<&Node>) -> bool {
    match r {
        Some(Node::En(e)) => who(q, record, e) != Who::Open,
        Some(Node::Nu { .. }) => true,
        _ => false,
    }
}

/// Whether the record's event answers the question's: the same, or a kind of it by the dictionary.
pub(super) fn event_agrees(asked: MConcept, held: MConcept) -> bool {
    // A kind of the event stands for it only when the question's event is a general one ("What did you do?").
    asked == held || (general(asked) && dict::is_a(held, asked) && !lingua::mcl::implied::is_state(held))
}

/// Whether the record is of the same event and every role of `used` the question gives agrees and the asked role is filled.
/// A yes-or-no question takes the record's own sign; the tense is left to the caller.
pub(super) fn roles_agree(q: &Query, question: &Message, record: &Message, used: &dyn Fn(Role) -> bool) -> bool {
    let (Some((qc, qroles, qattrs)), Some((rc, rroles, rattrs))) = (event(question), event(record)) else { return false };
    if !event_agrees(qc, rc) || (question.act != MAct::AskIf && qattrs.negative != rattrs.negative) {
        return false;
    }
    let general = qc != rc;
    let mut taken: Vec<Role> = Vec::new();
    for (role, id) in qroles.iter().filter(|(r, _)| used(*r)) {
        let Some(asked) = node(question, *id) else { continue };
        let exact = rroles.iter().find(|(r, _)| r == role).map(|(r, id)| (*r, node(record, *id)));
        // The same role by another name: a core role of the record that the question does not use itself.
        let found = exact.or_else(|| {
            (!general).then_some(()).filter(|_| core(*role)).and_then(|_| rroles.iter().find(|(r, _)| core(*r) && !taken.contains(r) && !qroles.iter().any(|(x, _)| x == r)).map(|(r, id)| (*r, node(record, *id))))
        });
        if let Some((r, _)) = found {
            taken.push(r);
        }
        let held = found.and_then(|(_, n)| n);
        let ok = match (asked, held) {
            // What was done is the answer to "what did you do?": a record of a kind of the event stands for it.
            // ... but only when the record has no object of its own that the asked role would stand for ("I like milk" is no deed asked by "What do you want?")
            (Node::En(Ent::Asked), None) if general => !rroles.iter().any(|(r, _)| core(*r) && !taken.contains(r) && !qroles.iter().any(|(x, _)| x == r) && *r != Role::Agent),
            // An open slot of a yes-or-no question must be filled by the record; in a question word it only leaves the role unsaid.
            (asked, held) if (open_slot(asked) && question.act == MAct::AskIf) || matches!(asked, Node::En(Ent::Asked)) => filled(q, record, held),
            (Node::En(Ent::Unknown), _) => true,
            (_, None) => false,
            (Node::En(a), Some(Node::En(b))) => agrees(q, &who(q, question, a), &who(q, record, b)),
            (Node::Nu { n, coins }, Some(Node::Nu { n: m, coins: c })) => n == m && coins == c,
            // any other node (an empty proposition, an operator) agrees when it is the same
            (a, Some(b)) => a == b,
            _ => false,
        };
        if !ok {
            return false;
        }
    }
    true
}

/// The events that stand over others in the dictionary: no kind of anything above them, and kinds of them below ("do" over every
/// deed). A question of such an event with nothing else asked takes what is held of whom it asks after, and a record of a
/// kind of it stands for it; any other event has to find its own record.
pub(super) fn general(event: MConcept) -> bool {
    // what a "say" or a "promise" says is its content, which a kind of it does not give
    dict::related(event, dict::Rel::KindOf).is_empty()
        && !dict::inverse(event, dict::Rel::KindOf).is_empty()
        && lingua::mcl::legend::signature(event).proposition.is_empty()
}
