//! Pure, read-only selectors over a [`Message`]: where its event is, what fills a role, what the root wants. Nothing
//! here reads words or writes a node; a malformed index gives `None`, never a panic (contract C4, docs/lingua.md 22.22).

use super::{Concept, Message, Node, NodeId, Op, Role};

/// Operators are walked at most this deep: a valid message is no deeper than `MAX_DEPTH`, and a cyclic one stops here.
const WALK: usize = super::MAX_DEPTH + 2;

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// The first event under the root, in argument order, with the operator that wraps it: the outermost operator at the
/// root (`Wants`, `Not`, `Says`, ...), or `None` when the root is the event itself. Arguments that are entities (a
/// holder) are skipped. `None` when the root holds no event, or an index is out of the table.
pub fn root_event(m: &Message) -> Option<(NodeId, Option<Op>)> {
    let root = NodeId(0);
    match node(m, root)? {
        Node::Ev { .. } => Some((root, None)),
        Node::Op { op, args } => {
            let ev = args.iter().find_map(|a| first_event(m, *a, WALK))?;
            Some((ev, Some(*op)))
        }
        _ => None,
    }
}

fn first_event(m: &Message, id: NodeId, left: usize) -> Option<NodeId> {
    match node(m, id)? {
        Node::Ev { .. } => Some(id),
        Node::Op { args, .. } if left > 0 => args.iter().find_map(|a| first_event(m, *a, left - 1)),
        _ => None,
    }
}

/// The node that fills role `r` of event `ev`; `None` when `ev` is no event, lacks the role, or the filler's index is
/// out of the table.
pub fn role(m: &Message, ev: NodeId, r: Role) -> Option<&Node> {
    match node(m, ev)? {
        Node::Ev { roles, .. } => roles.iter().find(|(role, _)| *role == r).and_then(|(_, id)| node(m, *id)),
        _ => None,
    }
}

/// `(holder, event)` of a root `Wants`: its two arguments, when both are in the table.
pub fn wants_over(m: &Message) -> Option<(NodeId, NodeId)> {
    match node(m, NodeId(0))? {
        Node::Op { op: Op::Wants, args } => match args.as_slice() {
            [holder, event] if node(m, *holder).is_some() && node(m, *event).is_some() => Some((*holder, *event)),
            _ => None,
        },
        _ => None,
    }
}

/// The concept of event `ev`; `None` when it is no event.
pub fn event_concept(m: &Message, ev: NodeId) -> Option<Concept> {
    match node(m, ev)? {
        Node::Ev { concept, .. } => Some(*concept),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../select_tests.rs"]
mod select_tests;
