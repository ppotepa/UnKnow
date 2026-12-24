//! The places of the town in what is heard: a place called by its name, a family's house, the only place of its kind.

use kernel::PlaceId;
use lingua::mcl::{Concept, Ent, Message, Node, NodeId};
use world::{Place, PlaceKind};

/// The place of that name; the article of a name ("The Ember Plow") may be left out.
pub(crate) fn called(places: &[Place], name: &str) -> Option<PlaceId> {
    let key = |name: &str| {
        let mut words: Vec<String> = name.split_whitespace().map(str::to_lowercase).collect();
        if words.len() > 1 && crate::speech::default_tongue().is_article(&words[0]) {
            words.remove(0);
        }
        words
    };
    let wanted = key(name);
    let mut found = places.iter().filter(|p| key(&p.name) == wanted);
    let (one, None) = (found.next()?, found.next()) else { return None };
    Some(one.id)
}

/// The place a noun with the article points at: the house of the family it names ("the Brantham house"), or the one place of
/// that kind there is ("the inn"). None when there are more, or none.
pub(crate) fn described(places: &[Place], m: &Message, kind: Concept, of: Option<NodeId>) -> Option<PlaceId> {
    let of_kind = |p: &&Place| crate::concepts::eng_of_place_kind(p.kind).mcl() == kind;
    let family = match of {
        None => None,
        Some(id) => match m.nodes.get(usize::from(id.0))? {
            Node::En(Ent::Name(k)) => Some(m.names.get(usize::from(*k))?),
            _ => return None,
        },
    };
    let mut found = places.iter().filter(of_kind).filter(|p| match family {
        Some(family) => p.kind == PlaceKind::Home && p.name.split_whitespace().next() == Some(family.as_str()),
        None => p.kind != PlaceKind::Home,
    });
    let (one, None) = (found.next()?, found.next()) else { return None };
    Some(one.id)
}
