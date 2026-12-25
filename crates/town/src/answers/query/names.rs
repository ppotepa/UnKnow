//! A name the resident cannot place (packet Q rule 12): a question that carries a name bound to no person, place or entry of the
//! canon the resident knows is not answered by a source or an arm that leaves the name out ("What is the capital of France?"
//! is not "A capital exists."). It gets the line the town has for an unknown name: "I don't know France.".
use super::*;
use crate::answers::Said as _;

/// Whether the name is one the resident can place: the town's own, a person of the town (by the full or the first name), a place,
/// an entry of the canon, a name its beliefs hold, or the one who asks.
fn placed(q: &Query, name: &str) -> bool {
    let world = q.g.sim.world();
    // A name is placed by the whole or by any word of it ("Brantham" for Bedre Brantham).
    let hit = |n: &str| n == name || n.split_whitespace().any(|w| w == name)
        // "Ember Plow" is The Ember Plow (the article of a name may be left out or added, as in `site.rs`)
        || n.split_once(' ').is_some_and(|(article, rest)| rest == name && crate::speech::default_tongue().is_article(&article.to_lowercase()));
    hit(&world.name)
        || world.people.iter().any(|p| hit(&p.name))
        || world.places.iter().any(|p| hit(&p.name))
        || world.canon.entries.iter().any(|e| e.name.as_deref().is_some_and(hit))
        // a place or a person far away that the resident holds a belief of
        || crate::answers::hush::held_of(&q.g.soc.minds, q.me).any(|h| h.claim.message().names.iter().any(|n| hit(n)))
        // what the one who asks told of themself, the name of the asker included
        || q.tr.facts.iter().any(|f| hit(&f.said.text))
}

/// The line for the first name of the question that is bound to nothing, as a turn; none when every name is placed or the
/// message is not a question.
pub(crate) fn unknown_name(q: &Query, question: &Message, reg: Register) -> Option<Turn> {
    if !matches!(question.act, MAct::AskWh | MAct::AskIf) {
        return None;
    }
    // every name the message carries, whether or not a node points at it
    let name = question.names.iter().find(|name| !placed(q, name))?;
    let plan = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name.clone())).no().register(reg).said();
    Some(Turn::of(vec![plan], 0, None, 0).with_basis(Basis::Formula))
}
