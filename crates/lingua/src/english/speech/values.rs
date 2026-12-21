//! Statements of one event that differ in the filler of one role, as the one statement that says them together.

use crate::mcl::{Act, Ent, Message, Node, NodeId, Op, Role};

/// The roles whose fillers the writer joins in one clause: the participants of the event.
const JOINABLE: [Role; 7] = [Role::Agent, Role::Patient, Role::Theme, Role::Recipient, Role::Source, Role::Instrument, Role::Beneficiary];

/// Two or three assertions of one event that say the same but for the filler of one role (who does it, to whom, what it is
/// done to), as the one message the writer words with that role's fillers joined: "Wolves hunt sheep and deer.", "Hosts sell
/// bread, stew and ale." None when they differ in more, in a role that is no participant, in a filler that is not an
/// entity, or when two fillers are the same; and when the speaker, the addressee, the certainty or the source differ.
pub fn joined_values(ms: &[Message]) -> Option<Message> {
    if !(2..=3).contains(&ms.len()) || ms.iter().any(|m| m.act != Act::Assert) {
        return None;
    }
    let joined = super::super::frame::conjoin(ms.to_vec())?;
    reducible(&joined)?;
    // the complete report must also fit the depth and node limits, as that of `asserted_together`
    super::super::lead::report_plan(&joined).map(|_| joined)
}

/// Whether a message is `And` over two or three events that say the same but for the filler of one participant role, which
/// is an entity in each and never the same twice: the message `joined_values` makes, and the one the writer words as one clause.
pub(in crate::english) fn reducible(joined: &Message) -> Option<()> {
    let Some(Node::Op { op: Op::And, args }) = joined.nodes.first() else { return None };
    if !(2..=3).contains(&args.len()) || joined.act != Act::Assert {
        return None;
    }
    let events: Vec<(&crate::mcl::Attrs, &Vec<(Role, NodeId)>, crate::mcl::Concept)> = args
        .iter()
        .map(|a| match joined.nodes.get(a.0 as usize) {
            Some(Node::Ev { concept, roles, attrs }) => Some((attrs, roles, *concept)),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let (attrs, roles, concept) = events[0];
    let mut differing: Option<Role> = None;
    for (a, r, c) in &events[1..] {
        if *a != attrs || *c != concept || r.len() != roles.len() {
            return None;
        }
        for ((role, x), (other, y)) in roles.iter().zip(r.iter()) {
            if role != other {
                return None;
            }
            if !same(joined, *x, *y) {
                if differing.is_some_and(|d| d != *role) {
                    return None;
                }
                differing = Some(*role);
            }
        }
    }
    let role = differing.filter(|r| JOINABLE.contains(r))?;
    // every filler of that role is an entity, and no two are the same
    let fillers: Vec<NodeId> = events.iter().map(|(_, r, _)| r.iter().find(|(k, _)| *k == role).map(|(_, n)| *n)).collect::<Option<_>>()?;
    let entity = |n: &NodeId| matches!(joined.nodes.get(n.0 as usize), Some(Node::En(e)) if !matches!(e, Ent::Asked | Ent::Unknown | Ent::Record(_)));
    if !fillers.iter().all(entity) || fillers.iter().enumerate().any(|(i, a)| fillers[..i].iter().any(|b| same(joined, *a, *b))) {
        return None;
    }
    Some(())
}

/// Whether two nodes of a message are the same thing said: the same entity, number or event, the descriptions down to their holders.
fn same(m: &Message, a: NodeId, b: NodeId) -> bool {
    match (m.nodes.get(a.0 as usize), m.nodes.get(b.0 as usize)) {
        (Some(Node::En(Ent::Desc { concept: c, count: n, qualities: q, of: x, given: g })), Some(Node::En(Ent::Desc { concept: d, count: k, qualities: r, of: y, given: h }))) => {
            c == d && n == k && q == r && g == h && match (x, y) {
                (None, None) => true,
                (Some(x), Some(y)) => same(m, *x, *y),
                _ => false,
            }
        }
        (Some(Node::En(x)), Some(Node::En(y))) => x == y,
        (Some(Node::Nu { n, coins }), Some(Node::Nu { n: k, coins: j })) => n == k && coins == j,
        (Some(Node::Ev { concept: c, roles: r, attrs: s }), Some(Node::Ev { concept: d, roles: t, attrs: u })) => {
            c == d && s == u && r.len() == t.len() && r.iter().zip(t).all(|((p, x), (q, y))| p == q && same(m, *x, *y))
        }
        _ => false,
    }
}
