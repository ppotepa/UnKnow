//! Roles any deed may carry beside those a path asks for: with whom, with what, for whom, what for and why.
use lingua::mcl::{Ent, Message, Node, NodeId, Role};

/// How many roles stand that the line needs to be what it is: one of any deed counts only when it is the one asked.
pub(crate) fn core(m: &Message, roles: &[(Role, NodeId)]) -> usize {
    roles.iter().filter(|(role, id)| !matches!(role, Role::Side | Role::Instrument | Role::Beneficiary | Role::Purpose | Role::Cause)
        || matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Asked)))).count()
}
