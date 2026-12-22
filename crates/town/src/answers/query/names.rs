//! A name the resident cannot place (packet Q rule 12): a question that carries a name bound to no person, place or entry of the
//! canon the resident knows is not answered by a source or an arm that leaves the name out ("What is the capital of France?"
//! is not "A capital exists."). It gets the line the town has for an unknown name: "I don't know France.".
use super::*;
use crate::answers::Said as _;

/// Whether the name is one the resident can place: a person of the town (by the full or the first name), a place, an entry of
/// the canon, or the one who asks.
fn placed(q: &Query, name: &str) -> bool {
    let world = q.g.sim.world();
    let first = |n: &str| n.split_whitespace().next().unwrap_or("").to_string();
    world.people.iter().any(|p| p.name == name || first(&p.name) == name)
        || world.places.iter().any(|p| p.name == name)
        || world.canon.entries.iter().any(|e| e.name.as_deref() == Some(name))
}

/// The line for the first name of the question that is bound to nothing, as a turn; none when every name is placed or the
/// message is not a question.
pub(crate) fn unknown_name(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    if !matches!(question.act, MAct::AskWh | MAct::AskIf) {
        return None;
    }
    let name = question.nodes.iter().find_map(|n| match n {
        Node::En(Ent::Name(k)) => question.names.get(usize::from(*k)).filter(|name| !placed(q, name)),
        _ => None,
    })?;
    let plan = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name.clone())).no().register(reg).said();
    Some(Turn::of(vec![plan], 0, None, 0).with_basis(Basis::Formula))
}
