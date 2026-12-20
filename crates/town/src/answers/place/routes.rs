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
    Some((stand.tile, stand.place))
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

/// A bearing to a place the resident can identify, from the asker or from the resident's own door.
pub(crate) fn route(a: &Ask, destination: Concept, from_home: bool) -> Option<Route> {
    let known = known_places(a);
    let (kinds, works) = match destination {
        // A forge is the smith's workplace, while an ordinary workshop may be a joinery.
        Concept::Forge => (None, Some(known_trade_works(a, &["smith"]))),
        // There is no mill place kind or mill trade in this world yet; a generic workshop is not a mill.
        Concept::Mill => return None,
        _ => {
            let kinds = kinds_of(destination);
            let works = if kinds.is_none() {
                Some(known_trade_works(a, trade_of(destination)?))
            } else {
                None
            };
            (kinds, works)
        }
    };
    let from = origin(a, from_home)?;
    let place = nearest_from(a, &known, Some(from.0), |p| {
        kinds.as_ref().is_some_and(|ks| ks.contains(&p.kind))
            || works.as_ref().is_some_and(|ps| ps.contains(&p.id))
    })?;
    Some(bearing(place, from))
}
