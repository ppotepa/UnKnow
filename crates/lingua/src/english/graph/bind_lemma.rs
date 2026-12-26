//! Verbs with no event of their own in the legend (docs/lingua.md 22.25): what one stands in to another ("I trust him." is the trust
//! one has of him), and the weather ("It will rain.").

use super::clause::Bound;
use crate::english::{entry, morph};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Concept, Ent, Node, NodeId, Role};

/// The noun of the lexicon that a verb with no event of its own is the having of, when it names how one stands to another: "I
/// trust him." is the trust one has of him.
pub(super) fn relation(lemma: &str) -> Option<Concept> {
    let of = |cat: morph::Cat| entry::entries_for(lemma).filter(move |e| e.cat == cat).find_map(|e| e.concept);
    of(morph::Cat::Noun).filter(|c| of(morph::Cat::Verb).is_none() && legend::get(*c).is_some_and(|e| e.class == Class::Relation))
}

/// The weather a verb with no event of its own names of an "it" that is nothing ("It will rain."): the thing its noun stands for.
pub(super) fn weather(lemma: &str, held: &[(Role, NodeId)], ents: &[Node]) -> Option<Node> {
    let [(Role::Agent, it)] = held else { return None };
    if ents.get(usize::from(it.0).checked_sub(1)?) != Some(&Node::En(Ent::Unknown)) || entry::entries_for(lemma).any(|e| e.cat == morph::Cat::Verb && e.concept.is_some()) {
        return None;
    }
    let concept = entry::entries_for(lemma).filter(|e| e.cat == morph::Cat::Noun).find_map(|e| e.concept)?;
    let thing = legend::get(concept).is_some_and(|e| e.class == Class::Thing);
    thing.then(|| given(concept))
}

/// The one thing of its kind.
pub(super) fn given(concept: Concept) -> Node {
    Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: true })
}

/// What a day is like.
pub(in crate::english) const SKY: [&str; 12] = ["Cloudy", "Foggy", "Rainy", "Snowy", "Cold", "Warm", "Hot", "Cool", "Wet", "Dry", "Dark", "Fine"];

/// The place among the nodes of an "it" that is the weather: at some time it is what a day is like ("Is it going to be hot
/// tomorrow?"), or what a thing outdoors makes of it ("windy").
pub(super) fn sky(way: &Bound, ents: &[Node]) -> Option<usize> {
    let of = |role: Role| way.roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| usize::from(id.0).checked_sub(1));
    let like = |node: &Node| match node {
        Node::En(Ent::Desc { concept, .. }) => SKY.contains(&legend::name_of(*concept)),
        Node::En(Ent::Entry(_)) => true,
        _ => false,
    };
    let it = of(Role::Theme).filter(|&k| legend::name_of(way.concept) == "Be" && ents.get(k) == Some(&Node::En(Ent::Unknown)))?;
    // "Is it too windy for the market?": something is so for an end, and that is more than the weather
    (of(Role::Time).is_some() && of(Role::Purpose).is_none() && of(Role::Quality).and_then(|k| ents.get(k)).is_some_and(like)).then_some(it)
}

/// Makes the one a relation is to the holder of its noun, in every way that has one; how many ways are left.
pub(super) fn relate(ways: &mut [Bound], noun: Concept, next: usize) -> usize {
    let mut kept = 0;
    for at in 0..ways.len() {
        let Some(role) = ways[at].roles.iter_mut().find(|(r, _)| !matches!(r, Role::Time | Role::Place | Role::Until)) else { continue };
        let of = std::mem::replace(role, (Role::Theme, NodeId(u8::try_from(next + 1).unwrap_or(u8::MAX)))).1;
        ways[at].nodes = vec![Node::En(Ent::Desc { concept: noun, count: None, qualities: Vec::new(), of: Some(of), given: false })];
        ways.swap(kept, at);
        kept += 1;
    }
    kept
}
