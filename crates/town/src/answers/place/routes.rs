//! Routes between a start and a place, with the bearing.

use super::*;

/// Where a bearing starts: at the asker, or at the resident's own door.
pub(super) fn origin(a: &Ask, from_home: bool) -> Option<(world::Pos, Option<PlaceId>)> {
    if from_home {
        if a.me.index() >= a.g.sim.bodies().len() {
            return None;
        }
        let world = a.g.sim.world();
        let home = world.people.get(a.me.index())?.home;
        return Some((world.places.get(home.index())?.entry, Some(home)));
    }
    let stand = at(a.g, a.asker)?;
    Some((stand.tile(), stand.place))
}

pub(super) fn bearing(place: &Place, (origin, inside): (world::Pos, Option<PlaceId>)) -> Route {
    Route {
        id: place.id,
        name: place.name.clone(),
        dx: place.entry.x - origin.x,
        dy: place.entry.y - origin.y,
        here: inside == Some(place.id),
    }
}

/// A bearing to one place, while the resident still knows it.
pub(crate) fn route_to(a: &Ask, id: PlaceId, from_home: bool) -> Option<Route> {
    let place = a.g.sim.world().places.get(id.index())?;
    if !known_places(a).contains(&id) {
        return None;
    }
    Some(bearing(place, origin(a, from_home)?))
}

/// A bearing to a place the resident can identify, from the asker or from the resident's own door. "Where is the forge?"
/// and the way to it mean one place: a kind of the world's own or a finer kind its workers show (`is_of`), else the
/// workplace of a known person of the trade the dictionary gives for the kind.
pub(crate) fn route(a: &Ask, destination: Concept, from_home: bool) -> Option<Route> {
    let known = known_places(a);
    let world = a.g.sim.world();
    let (kinds, works) = match kinds_of(destination) {
        Some(kinds) => (Some(kinds), None),
        None => (None, Some(known_trade_works(a, trade_of(destination)?))),
    };
    let from = origin(a, from_home)?;
    let place = nearest_from(a, &known, Some(from.0), |p| {
        kinds.as_ref().is_some_and(|ks| is_of(world, p, ks, destination))
            || works.as_ref().is_some_and(|ps| ps.contains(&p.id))
    })?;
    Some(bearing(place, from))
}
