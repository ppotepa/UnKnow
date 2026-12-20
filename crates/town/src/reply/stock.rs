//! What a seller holds and how a sale is carried out: the workplace stock, the lots on offer and the sale itself.

use super::*;

/// The place `me` works at, when they stand inside it now: what the place owns is theirs to
/// quote and sell for as long as they are there.
pub fn workplace(world: &world::World, stands: &[Stand], me: PersonId) -> Option<PlaceId> {
    let at = stands.iter().find(|s| s.who == me)?.place?;
    (world.people.get(me.index())?.work == at).then_some(at)
}

/// True when `t` is the workplace's stock for a resident there: kept in the place's room and
/// owned by the place, or laid out on a surface of the room by someone else who works there.
pub(in crate::reply) fn place_stock(l: &crate::living::Living, world: &world::World, work: PlaceId, t: &world::things::Thing) -> bool {
    use world::things::At;
    if !matches!(l.things.root(t.id), At::Room(r, _) if r == work) {
        return false;
    }
    match t.owner {
        Owner::Place(p) => p == work,
        Owner::Person(o) => matches!(t.at, At::On(_)) && world.people.get(o.index()).is_some_and(|p| p.work == work),
        Owner::Nobody => false,
    }
}

/// Who sells a thing when `me` sells it: its owner when that is a coworker, else `me`.
pub fn seller_of_stock(l: &crate::living::Living, thing: ThingId, me: PersonId) -> PersonId {
    match l.things.get(thing) {
        Some(t) if t.at != world::things::At::Held(me) => match t.owner {
            Owner::Person(o) => o,
            _ => me,
        },
        _ => me,
    }
}

pub(in crate::reply) fn available(g: &Ground, l: &crate::living::Living, me: PersonId, work: Option<PlaceId>, t: &world::things::Thing) -> bool {
    t.at == world::things::At::Held(me) || t.owner == Owner::Person(me)
        || work.is_some_and(|w| place_stock(l, g.sim.world(), w, t))
}

/// A price refers to one lot. Stock elsewhere may affect its price, never fulfil it.
pub(crate) fn in_stock(g: &Ground, me: PersonId, id: ThingId, qty: u16) -> bool {
    use world::things::{At, Lot, Operation};
    let Some(l) = g.living else { return false };
    let Some(t) = l.things.get(id) else { return false };
    let world = g.sim.world();
    if !available(g, l, me, workplace(world, &g.stands, me), t) { return false; }
    // Match the respective delivery paths in sell_from_place and Ledger::sell.
    let stand = match t.owner {
        Owner::Place(place) => {
            if workplace(world, &g.stands, me) != Some(place) || !matches!(l.things.root(id), At::Room(p, _) if p == place) {
                return false;
            }
            let Some(stand) = g.stands.iter().find(|s| s.who == me) else { return false };
            *stand
        }
        Owner::Person(owner) if owner != me && t.at == At::Held(me) => return false,
        _ => handle::at_lot(&l.things, seller_of_stock(l, id, me), id),
    };
    handle::vet(world, &l.things, stand, &[], Operation::Take(Lot::Thing(id, qty))).is_ok()
}

pub(in crate::reply) fn sale_lots(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let mut lots = own_things(g, me, kind);
    lots.retain(|&(id, qty)| in_stock(g, me, id, qty));
    lots
}

pub(in crate::reply) fn sale_stock(g: &Ground, me: PersonId, kind: Kind) -> u32 {
    sale_lots(g, me, kind).into_iter().map(|(_, quantity)| u32::from(quantity)).sum()
}

/// What `me` holds or owns of a kind, with the quantities, in id order. A resident at their
/// own workplace also counts what the place owns and keeps in its room.
pub fn own_things(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let Some(l) = g.living else { return Vec::new() };
    let work = workplace(g.sim.world(), &g.stands, me);
    l.things
        .ids()
        .into_iter()
        .filter_map(|id| l.things.get(id))
        .filter(|t| t.kind == kind && available(g, l, me, work, t))
        .map(|t| (t.id, t.qty))
        .collect()
}

/// A sale of goods the place owns, by a resident working there and standing inside: the goods go
/// to the buyer and the coins to the place's own account, not to the worker. All or nothing.
#[allow(clippy::too_many_arguments)]
pub fn sell_from_place(l: &mut crate::living::Living, world: &world::World, stands: &[Stand], thing: ThingId, qty: u16, me: PersonId, buyer: PersonId, coins: u32, why: u32) -> bool {
    use crate::ledger::Account;
    use world::things::{At, Lot, Operation};
    let Some(t) = l.things.get(thing).copied() else { return false };
    let (Owner::Place(place), Some(work)) = (t.owner, workplace(world, stands, me)) else { return false };
    if place != work || !matches!(l.things.root(thing), At::Room(r, _) if r == work) || qty == 0 || qty > t.qty {
        return false;
    }
    // The lot is checked first, by the one validator, as a take by the seller where they stand.
    let Some(stand) = stands.iter().copied().find(|s| s.who == me) else { return false };
    if handle::vet(world, &l.things, stand, &[], Operation::Take(Lot::Thing(thing, qty))).is_err() {
        return false;
    }
    let (from, to) = (Account::Person(buyer), Account::Place(place));
    if l.ledger.coins(from) < coins {
        return false;
    }
    let snap = l.things.clone();
    let moved = if qty == t.qty { l.things.move_to(thing, At::Held(buyer)).map(|_| thing) } else { l.things.split(thing, qty, At::Held(buyer)) };
    let ok = moved.and_then(|id| l.things.set_owner(id, Owner::Person(buyer))).is_ok() && l.ledger.pay(from, to, coins, why).is_ok();
    if !ok {
        l.things = snap;
    }
    ok
}

/// The things of a kind `me` sees, in id order.
pub(in crate::reply) fn seen_of(me: PersonId, kind: Kind, g: &Ground) -> Vec<ThingId> {
    let (Some(l), Some(s)) = (g.living, g.stands.iter().find(|s| s.who == me)) else { return Vec::new() };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    handle::visible(&l.things, s, &others)
        .into_iter()
        .filter(|(id, _)| l.things.get(*id).is_some_and(|t| t.kind == kind))
        .map(|(id, _)| id)
        .collect()
}
