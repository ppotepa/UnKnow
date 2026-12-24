//! What a seller holds and how a sale is carried out: the workplace stock, the lots on offer and the sale itself.

use super::*;

/// The place `me` works at, when they stand inside it now: what the place owns is theirs to
/// quote and sell for as long as they are there.
pub fn workplace(world: &world::World, stands: &[Stand], me: PersonId) -> Option<PlaceId> {
    let at = stands.iter().find(|s| s.who == me)?.place?;
    (world.people.get(me.index())?.work == at).then_some(at)
}

/// True when `t` is the workplace's stock for a resident there: kept in the place's building and
/// owned by the place, or laid out on a surface of it by someone else who works there. A matter of the place: the
/// keeper fetches from the cellar what they sell at the counter.
pub(in crate::reply) fn place_stock(l: &crate::living::Living, world: &world::World, work: PlaceId, t: &world::things::Thing) -> bool {
    use world::things::At;
    if handle::lies_at(world, &l.things, t.id) != Some(work) {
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
            if workplace(world, &g.stands, me) != Some(place) || handle::lies_at(world, &l.things, id) != Some(place) {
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

/// The lots of a kind that are for sale: those the trade rules and flat prices serve (bread, grain, flour) as they
/// are, and any other good only when it lies on a counter or a shelf of the seller's workplace, owned by the place,
/// the seller or a co-worker of the seller (what the town lays out to be sold, as `answers::exchange::sells_at`
/// reads the place): the bowls on a tavern's tables, a notebook of a regular and a bench's tools are not offered.
pub(in crate::reply) fn shelf_lots(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let mut lots = sale_lots(g, me, kind);
    if item_of(kind).is_none() && !matches!(kind, Kind::Grain | Kind::Flour) {
        lots.retain(|&(id, _)| laid_out(g, me, id));
    }
    lots
}

pub(in crate::reply) fn sale_stock(g: &Ground, me: PersonId, kind: Kind) -> u32 {
    shelf_lots(g, me, kind).into_iter().map(|(_, quantity)| u32::from(quantity)).sum()
}

/// Whether a lot lies on a counter or shelf of the place `me` works at, and belongs to the place, to `me` or to
/// someone who works there.
pub(in crate::reply) fn laid_out(g: &Ground, me: PersonId, id: ThingId) -> bool {
    use world::things::At;
    let Some(l) = g.living else { return false };
    let world = g.sim.world();
    let Some(work) = workplace(world, &g.stands, me) else { return false };
    let Some(t) = l.things.get(id) else { return false };
    let on_sales_surface = matches!(t.at, At::On(s) if l.things.get(s).is_some_and(|s| matches!(s.kind, Kind::Counter | Kind::Shelf)));
    let owned = match t.owner {
        Owner::Place(p) => p == work,
        Owner::Person(o) => o == me || world.people.get(o.index()).is_some_and(|p| p.work == work),
        Owner::Nobody => false,
    };
    on_sales_surface && owned && handle::lies_at(world, &l.things, id) == Some(work)
}

/// Whether a sale of `qty` of lot `thing` can be carried out: the lot is there for the whole count, or the count is
/// met from the seller's other lots for sale (`sale_plan`).
pub fn sale_stands(g: &Ground, me: PersonId, thing: ThingId, qty: u16) -> bool {
    if in_stock(g, me, thing, qty) {
        return true;
    }
    let Some(held) = g.living.and_then(|l| l.things.get(thing)).map(|t| t.qty) else { return false };
    held < qty && in_stock(g, me, thing, held) && !sale_plan(g, me, thing, qty, 0).is_empty()
}

/// The lots that meet a sale of `qty` of the kind of lot `first`, with the coins of each: the lot itself, and when
/// it holds fewer than `qty`, the seller's other lots laid out for sale in id order. Coins are split by count and sum to
/// `coins`. Empty when the seller's stock does not reach `qty`.
pub fn sale_plan(g: &Ground, me: PersonId, first: ThingId, qty: u16, coins: u32) -> Vec<(ThingId, u16, u32)> {
    let Some(t) = g.living.and_then(|l| l.things.get(first)) else { return Vec::new() };
    if t.qty >= qty {
        return vec![(first, qty, coins)];
    }
    let kind = t.kind;
    // The lot asked for goes first; the others complete the count only when they lie out for sale, never from a pocket.
    let mut lots = shelf_lots(g, me, kind);
    lots.retain(|&(id, _)| id == first || laid_out(g, me, id));
    lots.sort_by_key(|&(id, _)| (id != first, id));
    let mut left = qty;
    let mut plan: Vec<(ThingId, u16)> = Vec::new();
    for (id, held) in lots {
        if left == 0 {
            break;
        }
        let take = held.min(left);
        plan.push((id, take));
        left -= take;
    }
    if left > 0 || plan.is_empty() {
        return Vec::new();
    }
    let mut paid = 0u32;
    let last = plan.len() - 1;
    plan.into_iter().enumerate().map(|(i, (id, n))| {
        let c = if i == last { coins - paid } else { (u64::from(coins) * u64::from(n) / u64::from(qty.max(1))) as u32 };
        paid += c;
        (id, n, c)
    }).collect()
}

/// Carries out the lots of `sale_plan` for `buyer`, all or nothing: when any lot fails, the things and the ledger
/// are as they were before the first.
#[allow(clippy::too_many_arguments)]
pub fn sell_lots(l: &mut crate::living::Living, world: &world::World, stands: &[Stand], parts: &[(ThingId, u16, u32)], me: PersonId, buyer: PersonId, why: u32) -> bool {
    if parts.is_empty() {
        return false;
    }
    let owed: u32 = parts.iter().map(|p| p.2).sum();
    if l.ledger.coins(crate::ledger::Account::Person(buyer)) < owed {
        return false;
    }
    let snap = (parts.len() > 1).then(|| (l.things.clone(), l.ledger.clone()));
    let mut ok = true;
    for &(lot, n, c) in parts {
        ok = if l.things.get(lot).is_some_and(|t| matches!(t.owner, Owner::Place(_))) {
            sell_from_place(l, world, stands, lot, n, me, buyer, c, why)
        } else {
            let seller = seller_of_stock(l, lot, me);
            l.ledger.sell(world, &mut l.things, lot, n, seller, buyer, c, why).is_ok()
        };
        if !ok {
            break;
        }
    }
    if !ok {
        if let Some((things, ledger)) = snap {
            l.things = things;
            l.ledger = ledger;
        }
    }
    ok
}

/// What `me` holds or owns of a kind, with the quantities, in id order. A resident at their
/// own workplace also counts what the place owns and keeps, on every level.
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
/// to the buyer and the coins to the place's own account, not to the worker. All or nothing. The keeper needs no lot
/// within reach (`world::things::check` lets them take their place's stock from anywhere in it): they bring it.
#[allow(clippy::too_many_arguments)]
pub fn sell_from_place(l: &mut crate::living::Living, world: &world::World, stands: &[Stand], thing: ThingId, qty: u16, me: PersonId, buyer: PersonId, coins: u32, why: u32) -> bool {
    use crate::ledger::Account;
    use world::things::{At, Lot, Operation};
    let Some(t) = l.things.get(thing).copied() else { return false };
    let (Owner::Place(place), Some(work)) = (t.owner, workplace(world, stands, me)) else { return false };
    if place != work || handle::lies_at(world, &l.things, thing) != Some(work) || qty == 0 || qty > t.qty {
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
    handle::visible(g.sim.world(), &l.things, s, &others)
        .into_iter()
        .filter(|(id, _)| l.things.get(*id).is_some_and(|t| t.kind == kind))
        .map(|(id, _)| id)
        .collect()
}
