//! The town as the resident knows it, as messages with the world's ids (docs/lingua.md 22.16): the second source of
//! `answers::query`, beside `selfmodel`.
//!
//! What any resident can say of its own town, each from one store of the world: the name, the places by kind, who
//! works where and what trade a person has (only for the people the one asked knows), the leader in office when the
//! chain holds one, and how many people live in it. What is public in a town is told to anyone; where a named person
//! lives is not (`selfmodel` and `people` keep that rule). The order is total and the same for the same town.
//!
//! A place is of a kind when the world says so (`PlaceKind`) and, for a finer kind such as a forge, when somebody works
//! there whose trade the dictionary finds at that kind (`Rel::FoundAt`): a workshop where a smith works is a forge, one
//! where a carpenter works is not.
use kernel::PersonId;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{Concept as MConcept, Ent, Message, Node, Role};
use lingua::say::{Np, Say};
use world::{Place, PlaceKind, World};

use super::people::held_node;
use super::query::Query;

/// A place of this kind is the town's: a home is somebody's and is not told.
fn public(kind: PlaceKind) -> bool {
    kind != PlaceKind::Home
}

/// What a place is, as legend concepts in a fixed order: the concept of its kind, then each finer kind its workers
/// show.
pub(crate) fn kinds_of(world: &World, place: &Place) -> Vec<MConcept> {
    let mut kinds = vec![crate::concepts::eng_of_place_kind(place.kind).mcl()];
    for p in world.people.iter().filter(|p| p.work == place.id) {
        let Some(trade) = crate::concepts::mcl_of_trade(&p.trade) else { continue };
        for c in dict::related(trade, Rel::FoundAt) {
            if crate::concepts::place_kinds_of_mcl(c).contains(&place.kind) {
                kinds.push(c);
            }
        }
    }
    kinds.sort_by_key(|c| c.0);
    kinds.dedup();
    kinds
}

/// The places of the town that are of a kind (a legend concept), in id order.
pub(crate) fn places_of<'w>(world: &'w World, kind: MConcept) -> Vec<&'w Place> {
    world.places.iter().filter(|p| public(p.kind) && kinds_of(world, p).contains(&kind)).collect()
}

/// The people the one asked knows or knows of: itself and those it has met. The bar `answers::people` uses.
pub(crate) fn known(q: &Query) -> Vec<PersonId> {
    let world = q.g.sim.world();
    world.people.iter().filter(|p| p.id == q.me || q.g.soc.minds.relation(q.me, p.id).familiarity > 0).map(|p| p.id).collect()
}

/// The leader in office, when the chain holds one.
pub(crate) fn leader(q: &Query) -> Option<PersonId> {
    q.tr.chain.map(|c| c.lead.leader.who).filter(|w| q.g.sim.world().people.get(w.index()).is_some())
}

/// How many people live in the town.
pub(crate) fn residents(world: &World) -> u32 {
    world.people.len() as u32
}

/// A place by its name, as the town knows it by its id.
pub(crate) fn site(place: &Place) -> Np {
    Np::site(place.name.clone(), place.id.0)
}

/// Keeps a line when its message says all of it and is valid, with the two who talk bound to their ids.
fn keep(out: &mut Vec<Message>, say: Say, q: &Query) {
    if !say.lossless() {
        return;
    }
    let message = say.message();
    if message.validate().is_err() {
        return;
    }
    out.extend(crate::memory::bound(&message, q.me, q.asker));
}

/// What the resident holds of its town, as messages.
pub(crate) fn facts(q: &Query) -> Vec<Message> {
    let world = q.g.sim.world();
    let mut out = Vec::new();
    let eng = |c: MConcept| lingua::concepts::from_mcl(c);
    keep(&mut out, Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Town)).thing(Np::Name(world.name.clone())), q);
    // that the town has a place of a kind, once for each kind, in the order of the legend
    let mut kinds: Vec<MConcept> = world.places.iter().filter(|p| public(p.kind)).flat_map(|p| kinds_of(world, p)).collect();
    kinds.sort_by_key(|c| c.0);
    kinds.dedup();
    for kind in kinds.iter().filter_map(|c| eng(*c)) {
        keep(&mut out, Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::Town)).thing(Np::A(kind)), q);
    }
    // what each place is
    for place in world.places.iter().filter(|p| public(p.kind)) {
        for kind in kinds_of(world, place).into_iter().filter_map(eng) {
            keep(&mut out, Say::new(Act::Assert, Concept::Be).agent(site(place)).thing(Np::A(kind)), q);
        }
    }
    // who works where, and the trade of each: its own from its life, of those known what it believes
    for id in known(q) {
        let Some(person) = world.people.get(id.index()) else { continue };
        let who = if id == q.me { Np::Speaker } else { Np::Name(person.name.clone()) };
        let (place, trade) = if id == q.me {
            (Some(world.place(person.work)), crate::concepts::mcl_of_trade(&person.trade))
        } else {
            let place = held_node(q.g, q.me, id, "Labour", Role::Place).and_then(|(_, n)| match n {
                Node::En(Ent::Place(p)) => world.places.iter().find(|x| x.id.0 == *p),
                _ => None,
            });
            let trade = held_node(q.g, q.me, id, "Be", Role::Quality).and_then(|(_, n)| match n {
                Node::En(Ent::Desc { concept, .. }) => Some(*concept),
                _ => None,
            });
            (place, trade)
        };
        if let Some(place) = place {
            keep(&mut out, Say::new(Act::Assert, Concept::WorkV).agent(who.clone()).place(site(place)), q);
        }
        if let Some(trade) = trade.and_then(eng) {
            keep(&mut out, Say::new(Act::Assert, Concept::Be).agent(who).thing(Np::A(trade)), q);
        }
    }
    if let Some(id) = leader(q).and_then(|w| world.people.get(w.index())) {
        keep(&mut out, Say::new(Act::Assert, Concept::Be).agent(Np::Name(id.name.clone())).thing(Np::The(Concept::Mayor)), q);
    }
    keep(&mut out, Say::new(Act::Assert, Concept::Have).agent(Np::Name(world.name.clone())).thing(Np::Bare(Concept::Person)).qty(residents(world)), q);
    out
}

#[cfg(test)]
mod tests;
