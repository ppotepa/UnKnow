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

/// What is held of the family of a person: who else is held to live in their home (of the family as a whole only, as a
/// shared home names no kind of kin), else that their family is not known.
pub(super) fn family(a: &Ask, name: &str, kin: lingua::concepts::Concept) -> lingua::speech_plan::SpeechPlan {
    use crate::answers::Said as _;
    use lingua::acts::Act;
    use lingua::concepts::Concept;
    use lingua::say::{Np, Say};
    let Some(who) = super::met(a, name) else { return super::strange(a, name) };
    let world = a.g.sim.world();
    let held_home = |p: PersonId| home_held(a, p).and_then(|h| match h.claim.gist().place {
        lingua::mcl::gist::Site::At(pl) => Some(pl),
        _ => None,
    });
    let open = super::tells(a.g.soc.minds.relation(a.me, a.asker).trust) != super::Tells::Not;
    // what the rule of telling keeps back is refused, not unknown
    if !open && kin == Concept::Family && held_home(who).is_some() {
        return crate::answers::nonanswer::not_told(a.reg);
    }
    if let Some(home) = held_home(who).filter(|_| kin == Concept::Family) {
        let other = world.people.iter().find(|p| p.id != who && p.id != a.asker
            && if p.id == a.me { p.home == home } else { held_home(p.id) == Some(home) });
        if let Some(p) = other {
            let agent = if p.id == a.me { Np::Speaker } else { Np::Name(p.name.clone()) };
            return Say::new(Act::Assert, Concept::Live).agent(agent).place(Np::Name(world.place(home).name.clone()))
                .certainty(lingua::marks::Certainty::Think).register(a.reg).said();
        }
    }
    let subject = world.people[who.index()].name.clone();
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(kin)).owner(Np::Name(subject)).no().register(a.reg).said()
}
