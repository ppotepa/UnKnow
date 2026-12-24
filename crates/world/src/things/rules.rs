//! The rules of who may do what to which thing: reach, hiding, seals, the counter and `check`.

use super::*;
use crate::built::{units, FixtureKind};

/// How far a hand reaches out of doors, in tiles.
pub(super) const REACH: i32 = 1;
/// How far a hand reaches in a building, in centimetres.
const REACH_CM: i32 = 120;

pub(super) fn near(a: Pos, b: Pos, d: i32) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= d
}

/// Whether two positions in units are no further apart than `cm` centimetres, along either axis.
fn close(world: &World, a: (i32, i32), b: (i32, i32), cm: i32) -> bool {
    (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= units(cm, i32::from(world.params.tile_cm))
}

/// Whether `who` reaches a position on a level of a building: they are in that building on that level, in the same
/// room or in a doorway of it, and no further away than `REACH_CM`. Nobody reaches anything in a building without a plan.
pub(super) fn reaches_floor(world: &World, who: &Stand, place: PlaceId, level: i8, at: (i32, i32)) -> bool {
    who.place == Some(place) && who.level == level && close(world, at, (who.x, who.y), REACH_CM) && world.building(place).and_then(|b| b.level(level)).is_some_and(|l| l.together(at, (who.x, who.y)))
}

/// Whether `who` can lay a hand on a thing: its root is within reach on the
/// ground outdoors or on a floor (see `reaches_floor`), or it is held by `who`.
pub fn reachable(world: &World, things: &Things, who: &Stand, id: ThingId) -> bool {
    match things.root(id) {
        At::Floor { place, level, x, y } => reaches_floor(world, who, place, level, (x, y)),
        At::Tile(p) => who.place.is_none() && near(p, who.tile(), REACH),
        At::Held(w) => w == who.who,
        _ => false,
    }
}

/// Whether `who` may take a thing: nobody owns it, or `who` owns it, or a place
/// owns it and it lies on one of its surfaces with `who` there.
pub(super) fn may_take(things: &Things, who: &Stand, id: ThingId) -> bool {
    things.get(id).is_some_and(|t| match t.owner {
        Owner::Nobody => true,
        Owner::Person(p) => p == who.who,
        Owner::Place(pl) => who.place == Some(pl) && matches!(t.at, At::On(_)),
    })
}

/// The nearest closed container the thing is inside, if any.
pub(super) fn hidden_by(things: &Things, id: ThingId) -> Option<ThingId> {
    let mut cur = things.get(id)?.at;
    for _ in 0..=things.slots.len() {
        match cur {
            At::In(p) => {
                let pt = things.get(p)?;
                if pt.kind.info().openable && !pt.open {
                    return Some(p);
                }
                cur = pt.at;
            }
            At::On(p) => cur = things.get(p)?.at,
            _ => return None,
        }
    }
    None
}

/// The closed container a thing would go into: itself, or one it is inside.
pub(super) fn sealed(things: &Things, id: ThingId) -> Option<ThingId> {
    let t = things.get(id)?;
    if t.kind.info().openable && !t.open {
        Some(id)
    } else {
        hidden_by(things, id)
    }
}

/// Whether a place's own stock is the actor's to take where it lies: the actor works at that
/// place (`Person::work`) and stands inside it, and the thing is in the building, inside a
/// container or on a surface. Such a keeper reaches their own stock from anywhere in the place.
pub(super) fn keepers_stock(world: &World, things: &Things, who: &Stand, id: ThingId) -> bool {
    let Some(t) = things.get(id) else { return false };
    let Owner::Place(pl) = t.owner else { return false };
    let works = world.people.get(who.who.index()).is_some_and(|p| p.work == pl);
    works && who.place == Some(pl) && matches!(t.at, At::In(_) | At::On(_)) && matches!(things.root(id), At::Floor { place, .. } if place == pl)
}

/// The lot must be in the actor's hands; when `take` is set it may instead lie
/// within reach and be one the actor may take, or be the place's own stock kept by its
/// keeper (see `keepers_stock`). Counts are only ever in hands.
pub(super) fn grip(world: &World, stock: &Stock<'_>, who: &Stand, lot: Lot, take: bool) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, n) => {
            let have = stock.holds.get(who.who.index()).map_or(0, |h| h.count(item));
            if n == 0 {
                return Err(Reason::TooFew);
            }
            if have == 0 {
                return Err(Reason::NotHeld);
            }
            if have < n {
                return Err(Reason::TooFew);
            }
            Ok(())
        }
        Lot::Thing(id, n) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            // A keeper opens their own place's closed container to take from it, so `Closed` does not refuse them.
            let keeps = take && keepers_stock(world, stock.things, who, id);
            match t.at {
                At::Held(h) if h == who.who => {}
                At::Held(_) => return Err(Reason::NotYours),
                _ if !take => return Err(Reason::NotHeld),
                _ if keeps => {}
                _ => {
                    if !reachable(world, stock.things, who, id) {
                        return Err(Reason::OutOfReach);
                    }
                    if !may_take(stock.things, who, id) {
                        return Err(Reason::NotYours);
                    }
                }
            }
            if !keeps {
                if let Some(c) = hidden_by(stock.things, id) {
                    return Err(Reason::Closed(c));
                }
            }
            if n == 0 || n > t.qty {
                return Err(Reason::TooFew);
            }
            Ok(())
        }
    }
}

/// Whether a thing may be set at `to`: a container or surface within reach that is not
/// sealed, or a tile or a spot on a floor within reach where nothing stands, or the actor's own hands.
pub(super) fn place_ok(world: &World, stock: &Stock<'_>, who: &Stand, to: At) -> Result<(), Reason> {
    match to {
        At::In(p) | At::On(p) => {
            stock.things.get(p).ok_or(Reason::Missing)?;
            if !reachable(world, stock.things, who, p) {
                return Err(Reason::OutOfReach);
            }
            match sealed(stock.things, p) {
                Some(c) => Err(Reason::Closed(c)),
                None => Ok(()),
            }
        }
        At::Floor { place, level, x, y } if reaches_floor(world, who, place, level, (x, y)) => {
            let under = world.building(place).and_then(|b| b.level(level)).is_some_and(|l| l.fixture_at(x, y).is_some_and(|i| l.fixtures[i].kind.in_the_way()));
            if under { Err(Reason::Refused(Refuse::Full)) } else { Ok(()) }
        }
        At::Tile(q) if who.place.is_none() && near(q, who.tile(), REACH) => Ok(()),
        At::Held(w) if w == who.who => Ok(()),
        _ => Err(Reason::OutOfReach),
    }
}

/// A lot that can be equipped: a weapon or armour, or a tool that is not ruined.
pub(super) fn equippable(stock: &Stock<'_>, lot: Lot) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, _) => match item.kind() {
            ItemKind::Weapon | ItemKind::Armour => Ok(()),
            _ => Err(Reason::NotEquippable),
        },
        Lot::Thing(id, _) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            if t.condition == 0 {
                Err(Reason::Ruined(id))
            } else if t.kind.info().tool {
                Ok(())
            } else {
                Err(Reason::NotEquippable)
            }
        }
    }
}

/// A lot that can be used up: food or a potion; goods are not usable, and a ruined thing is not.
pub(super) fn usable(stock: &Stock<'_>, lot: Lot) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, _) => match item.kind() {
            ItemKind::Food | ItemKind::Potion => Ok(()),
            ItemKind::Goods => Err(Reason::NotUsable),
            ItemKind::Weapon | ItemKind::Armour => Err(Reason::NotFood),
        },
        Lot::Thing(id, _) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            if t.condition == 0 {
                Err(Reason::Ruined(id))
            } else if t.kind.info().food {
                Ok(())
            } else {
                Err(Reason::NotFood)
            }
        }
    }
}

/// Whether two people on one level of a building, no more than twice a hand's reach apart in one room, have a counter
/// between them: a hand can pass over a counter, as speech does (fault W6). A wall or open floor between does
/// not count.
pub(super) fn across_counter(world: &World, a: &Stand, b: &Stand) -> bool {
    let (from, to) = ((a.x, a.y), (b.x, b.y));
    let level = a.place.filter(|_| a.place == b.place && a.level == b.level).and_then(|p| world.building(p)?.level(a.level));
    close(world, from, to, 2 * REACH_CM) && level.is_some_and(|l| l.together(from, to) && l.fixture_between(FixtureKind::Counter, from, to).is_some())
}

/// Whether one person can hand a thing to another: they are within reach of each other, or a counter is all that
/// is between them.
pub fn hands_meet(world: &World, a: &Stand, b: &Stand) -> bool {
    a.who != b.who
        && match b.place {
            None => a.place.is_none() && near(a.tile(), b.tile(), REACH),
            Some(place) => reaches_floor(world, a, place, b.level, (b.x, b.y)) || across_counter(world, a, b),
        }
}

/// The most items of one kind a single take of a count yields from the land.
pub const MAX_TAKE: u16 = 4;

/// Whether the operation may run, and if not, why. Pure: it reads `world` and
/// `stock` and changes nothing. `others` are the other people standing about.
pub fn check(world: &World, stock: &Stock<'_>, who: Stand, others: &[Stand], op: &Operation) -> Result<(), Reason> {
    match *op {
        Operation::Drop(lot) => grip(world, stock, &who, lot, false),
        Operation::Place(lot, to) => {
            grip(world, stock, &who, lot, true)?;
            place_ok(world, stock, &who, to)
        }
        Operation::Give(lot, to) => {
            grip(world, stock, &who, lot, false)?;
            if others.iter().any(|o| o.who == to && hands_meet(world, &who, o)) {
                Ok(())
            } else {
                Err(Reason::NoTaker)
            }
        }
        Operation::Store(lot, p) => {
            let place = world.places.get(p.index()).filter(|pl| pl.kind == PlaceKind::Store).ok_or(Reason::NotAStore)?;
            let at_door = who.place == Some(p) || (who.place.is_none() && place.entry.steps_to(who.tile()) <= 1);
            if !at_door {
                return Err(Reason::OutOfReach);
            }
            grip(world, stock, &who, lot, false)
        }
        Operation::Equip(lot) => {
            grip(world, stock, &who, lot, false)?;
            equippable(stock, lot)
        }
        Operation::Use(lot) | Operation::Consume(lot) => {
            grip(world, stock, &who, lot, false)?;
            usable(stock, lot)
        }
        // A count taken is what the land yields (the spoils of a kill): it is not in hand yet, so
        // it is bounded, not held. Only a thing is taken from where it lies.
        Operation::Take(Lot::Count(_, n)) if n == 0 || n > MAX_TAKE => Err(Reason::TooFew),
        Operation::Take(Lot::Count(..)) => Ok(()),
        Operation::Take(lot) => grip(world, stock, &who, lot, true),
    }
}
