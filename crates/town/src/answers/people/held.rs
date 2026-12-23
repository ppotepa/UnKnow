//! What the one asked holds of another person: their home, trade and workplace, from its beliefs and never from the world.
use kernel::PersonId;
use lingua::mcl::{Ent, Node, Role};

use super::Ask;
use crate::speech::Ground;

/// The home of a person as the one asked believes it, the surest such belief.
pub(crate) fn home_held<'a>(a: &Ask<'a>, who: PersonId) -> Option<&'a know::Held> {
    let g = a.g;
    g.soc.minds.held_of(a.me).iter()
        .filter(|h| h.claim.asserts() && !h.claim.beyond() && h.claim.gist().verb == "Live"
            && h.claim.gist().agent == lingua::mcl::gist::Who::Person(who)
            && matches!(h.claim.gist().place, lingua::mcl::gist::Site::At(_)))
        .max_by_key(|h| h.confidence.0)
}

/// What fills `role` in the surest belief of `event` about `who`, with that belief.
pub(crate) fn held_node<'a>(g: &'a Ground<'a>, me: PersonId, who: PersonId, event: &str, role: Role) -> Option<(&'a know::Held, &'a Node)> {
    g.soc.minds.held_of(me).iter()
        .filter(|h| h.claim.asserts() && !h.claim.beyond())
        .filter_map(|h| {
            let m = h.claim.message();
            let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
            let node = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
            if lingua::mcl::legend::name_of(*concept) != event {
                return None;
            }
            let about = [Role::Agent, Role::Theme].into_iter().any(|r| matches!(node(r), Some(Node::En(Ent::Person(p))) if *p == who.0));
            node(role).filter(|_| about).map(|n| (h, n))
        })
        .max_by_key(|(h, _)| h.confidence.0)
}
