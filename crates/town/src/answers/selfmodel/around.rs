//! The people around the one asked, and what is for the other to decide: answered in fixed words that name them.
use kernel::PersonId;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::response::Response;
use world::{Activity, PlaceKind};

use crate::answers::own::Ask;

/// How many are named.
const NAMED: usize = 3;

/// The people of the town `is` holds of whom the one asked knows, the best known first.
fn known(a: &Ask, is: impl Fn(&world::Person) -> bool) -> Vec<String> {
    let bond = |p: PersonId| a.g.soc.minds.relation(a.me, p).familiarity;
    let mut held: Vec<&world::Person> = a.g.sim.world().people.iter()
        .filter(|p| p.id != a.me && p.id != a.asker && bond(p.id) > 0 && is(p)).collect();
    held.sort_by_key(|p| (std::cmp::Reverse(bond(p.id)), p.id));
    held.into_iter().take(NAMED).map(|p| p.name.clone()).collect()
}

/// "Who do you work with?", "Who do you live with?", "Who comes here in the evenings?", "Should I talk to the warden?".
pub(crate) fn words(a: &Ask, m: &Message) -> Option<Response> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    });
    if attrs.negative || matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let world = a.g.sim.world();
    let me = world.people.get(a.me.index())?;
    let name = legend::name_of(*concept);
    // here: no place said, or the one they stand in
    let here = |r: Role| match at(r) {
        None | Some(Ent::Unknown) => true,
        Some(Ent::Place(p)) => a.g.stands.iter().any(|s| s.who == a.me && s.place.is_some_and(|h| h.0 == *p)),
        _ => false,
    };
    match (m.act, name) {
        // "Who do you work with?", "Who works with you?", "Who else works here?"
        (MAct::AskWh, "Labour") if at(Role::Agent) == Some(&Ent::Addressee) && [Role::Side, Role::Theme, Role::Patient].into_iter().any(|r| at(r) == Some(&Ent::Asked))
            || at(Role::Agent) == Some(&Ent::Asked) && ([Role::Side, Role::Theme].into_iter().any(|r| at(r) == Some(&Ent::Addressee))
                || here(Role::Place) && at(Role::Theme).is_none() && at(Role::Side).is_none()) =>
            Some(Response::Fellows(known(a, |p| p.work == me.work))),
        // "Who do you live with?", "Who do you eat with?": the house is the company of both
        (MAct::AskWh, "Live" | "Eat" | "Sleep") if at(Role::Agent) == Some(&Ent::Addressee) && at(Role::Side) == Some(&Ent::Asked) =>
            crate::answers::own::housemates(a).map(Response::Housemates),
        (MAct::AskWh, "Come") if at(Role::Agent) == Some(&Ent::Asked) && here(Role::Goal) && here(Role::Place)
            && matches!(world.place(me.work).kind, PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Square | PlaceKind::Shrine) =>
            Some(Response::Regulars(known(a, |p| p.work != me.work && p.routine.iter().any(|s| s.place == me.work && s.activity != Activity::Work)))),
        // what the visitor ought to do is theirs to choose, where nothing else answers
        (MAct::AskIf, _) if attrs.modality == Modality::Should && at(Role::Agent) == Some(&Ent::Speaker) => Some(Response::YourChoice),
        (MAct::Assert, _) if attrs.modality == Modality::Should && at(Role::Agent) == Some(&Ent::Addressee) => Some(Response::Consider),
        _ => None,
    }
}
