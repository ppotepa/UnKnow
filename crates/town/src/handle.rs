//! Handling physical things: what a person can see and reach from where they
//! stand, and the checked deeds on them. The same rules serve the player and
//! the residents. Pure functions over `world::things::Things`; every move goes
//! through the store, so ownership and conservation are kept there. Nothing
//! here reveals hidden ownership.
//!
//! Two questions are kept apart. Which place a thing lies at (`lies_at`) is what owning, stock and knowing go by: the
//! whole house, cellar and storey with it. Whether somebody can lay a hand on it (`world::things::reachable`) goes by
//! level, room and distance, and so do taking, handing over and using.

use kernel::id::{PersonId, PlaceId};
use world::things::{check, hands_meet, reachable, At, Kind, Lot, Operation, Owner, Reason, Refuse, Stock, ThingId, Things};
use world::{Pos, World};

use crate::sight::Sight;

pub use world::things::Stand;

/// The stand of a holder: for an operation that reads no position (a lot in hands).
pub fn hands(who: PersonId) -> Stand {
    Stand::outdoors(who, Pos::new(0, 0))
}

/// The place whose building or ground a spot is in: the building of a floor, or out of doors the smallest open place
/// whose footprint holds the tile (the well on the square is the well). None in somebody's hands and out on the road.
pub fn place_at(world: &World, at: At) -> Option<PlaceId> {
    match at {
        At::Floor { place, .. } => Some(place),
        At::Tile(p) => {
            let holds = |q: &&world::Place| !q.indoor && p.x >= q.corner.x && p.x < q.corner.x + q.width && p.y >= q.corner.y && p.y < q.corner.y + q.height;
            world.places.iter().filter(holds).min_by_key(|q| (q.width * q.height, q.id)).map(|q| q.id)
        }
        At::In(_) | At::On(_) | At::Held(_) => None,
    }
}

/// The place a thing lies at, through whatever holds it. See `place_at`.
pub fn lies_at(world: &World, things: &Things, id: ThingId) -> Option<PlaceId> {
    things.get(id)?;
    place_at(world, things.root(id))
}

/// The stand of a lot's owner or user, placed where the lot lies. The ledger knows no positions,
/// so reach is judged by the caller's talk or deed; `check` still judges holding, ownership,
/// state and quantity.
pub fn at_lot(things: &Things, who: PersonId, id: ThingId) -> Stand {
    stand_at(who, things.root(id))
}

/// Somebody standing where a spot is; for a spot in hands, `hands`.
pub fn stand_at(who: PersonId, at: At) -> Stand {
    match at {
        At::Floor { place, level, x, y } => Stand::inside(who, place, level, x, y),
        At::Tile(p) => Stand::outdoors(who, p),
        _ => hands(who),
    }
}

/// Whether `op` may run for residents, by the one validator. Reads and changes nothing.
pub fn vet(world: &World, things: &Things, who: Stand, others: &[Stand], op: Operation) -> Result<(), Reason> {
    check(world, &Stock { things, holds: &[] }, who, others, &op)
}

/// How a visible thing shows itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seen {
    Plain,
    /// A closed container: its contents are not seen.
    Closed,
    /// Seen, but not within reach.
    Far,
}

/// What a person may do to a thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Examine(ThingId),
    Take(ThingId, u16),
    Put(ThingId, At),
    Open(ThingId),
    Close(ThingId),
    Give(ThingId, PersonId),
}

/// Why a deed was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    NotSeen,
    OutOfReach,
    Missing,
    NotYours,
    Refused(Refuse),
    Closed,
}

/// What an examination shows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Examined {
    pub id: ThingId,
    pub kind: Kind,
    pub qty: u16,
    pub condition: u8,
    /// Only the contents that can be seen.
    pub contents: Vec<(ThingId, Kind, u16)>,
    /// Only when the owner is the examiner, or the thing is held by its owner in view.
    pub owner_seen: Option<Owner>,
}

/// The outcome of a deed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Done {
    Examined(Examined),
    Moved { id: ThingId, qty: u16, to: At },
    Opened(ThingId),
    Closed(ThingId),
}

const SIGHT_HELD: i32 = 2;
/// Tiles an arm reaches out of doors.
pub(crate) const REACH: i32 = 1;

/// Every live id, in id order.
fn all_ids(things: &Things) -> Vec<ThingId> {
    things.ids()
}

fn is_closed(things: &Things, id: ThingId) -> bool {
    things.get(id).is_some_and(|t| t.kind.info().openable && !t.open)
}

/// Whether the root of a thing can be seen from `s`: on a floor of the building `s` is in, on the same level and in
/// sight (`Sight::sees`: a wall or a shut door hides it, furniture does not); on the ground within
/// `sight::SIGHT_OUTDOORS` tiles; in the hands of somebody seen within `SIGHT_HELD` tiles.
fn root_seen(world: &World, s: &Stand, others: &[Stand], at: At) -> bool {
    let sight = Sight::of(world, others);
    match at {
        At::Floor { .. } | At::Tile(_) => sight.sees_root(s, at),
        At::Held(w) => w == s.who || others.iter().any(|o| o.who == w && sight.together(o, s, SIGHT_HELD)),
        _ => false,
    }
}

/// Whether a thing lies in something closed, at any depth.
pub(crate) fn shut_in(things: &Things, id: ThingId) -> bool {
    let mut cur = things.get(id).map(|t| t.at);
    while let Some(At::In(p) | At::On(p)) = cur {
        if matches!(cur, Some(At::In(_))) && is_closed(things, p) {
            return true;
        }
        cur = things.get(p).map(|t| t.at);
    }
    false
}

fn seen(world: &World, things: &Things, s: &Stand, others: &[Stand], id: ThingId) -> Option<Seen> {
    things.get(id)?;
    if !root_seen(world, s, others, things.root(id)) {
        return None;
    }
    if shut_in(things, id) {
        return None;
    }
    Some(if is_closed(things, id) {
        Seen::Closed
    } else if reachable(world, things, s, id) {
        Seen::Plain
    } else {
        Seen::Far
    })
}

/// Everything `s` can see, in id order. Things held by others are seen only
/// when the holder is in `others` and within 2 tiles.
pub fn visible(world: &World, things: &Things, s: &Stand, others: &[Stand]) -> Vec<(ThingId, Seen)> {
    all_ids(things).into_iter().filter_map(|id| seen(world, things, s, others, id).map(|v| (id, v))).collect()
}

fn allow_take(things: &Things, s: &Stand, id: ThingId) -> bool {
    let Some(t) = things.get(id) else { return false };
    match t.owner {
        Owner::Nobody => true,
        Owner::Person(p) => p == s.who,
        Owner::Place(pl) => s.place == Some(pl) && matches!(t.at, At::On(_)),
    }
}

/// Seen and within reach, or the reason it is not.
fn grasp(world: &World, things: &Things, s: &Stand, others: &[Stand], id: ThingId) -> Result<(), Why> {
    things.get(id).ok_or(Why::Missing)?;
    seen(world, things, s, others, id).ok_or(Why::NotSeen)?;
    if reachable(world, things, s, id) {
        Ok(())
    } else {
        Err(Why::OutOfReach)
    }
}

fn refused(r: Refuse) -> Why {
    match r {
        Refuse::Closed => Why::Closed,
        Refuse::Missing => Why::Missing,
        r => Why::Refused(r),
    }
}

/// The deed's word for a refusal of `vet`.
fn why(r: Reason) -> Why {
    match r {
        Reason::Missing => Why::Missing,
        Reason::NotHeld | Reason::NotYours => Why::NotYours,
        Reason::OutOfReach => Why::OutOfReach,
        Reason::NoTaker => Why::NotSeen,
        Reason::Closed(_) => Why::Closed,
        Reason::TooFew => Why::Refused(Refuse::TooFew),
        Reason::Refused(e) => refused(e),
        Reason::Ruined(_) | Reason::NotUsable | Reason::NotFood | Reason::NotEquippable | Reason::NotAStore => {
            Why::Refused(Refuse::Different)
        }
    }
}

/// Does one deed, or says why not.
pub fn act(world: &World, things: &mut Things, s: &Stand, others: &[Stand], d: &Deed) -> Result<Done, Why> {
    match *d {
        Deed::Examine(id) => {
            let t = *things.get(id).ok_or(Why::Missing)?;
            seen(world, things, s, others, id).ok_or(Why::NotSeen)?;
            let open = !is_closed(things, id);
            let contents = if open && (t.kind.info().container || t.kind.info().surface) {
                things
                    .contents(id)
                    .into_iter()
                    .filter_map(|c| things.get(c).map(|x| (c, x.kind, x.qty)))
                    .collect()
            } else {
                Vec::new()
            };
            let owner_seen = match (t.owner, t.at) {
                (Owner::Person(p), _) if p == s.who => Some(t.owner),
                (Owner::Person(p), At::Held(h)) if p == h => Some(t.owner),
                _ => None,
            };
            Ok(Done::Examined(Examined { id, kind: t.kind, qty: t.qty, condition: t.condition, contents, owner_seen }))
        }
        Deed::Take(id, qty) => {
            grasp(world, things, s, others, id)?;
            if !allow_take(things, s, id) {
                return Err(Why::NotYours);
            }
            let have = things.get(id).ok_or(Why::Missing)?.qty;
            if qty == 0 || qty > have {
                return Err(Why::Refused(Refuse::TooFew));
            }
            vet(world, things, *s, others, Operation::Take(Lot::Thing(id, qty))).map_err(why)?;
            let to = At::Held(s.who);
            if qty == have {
                things.move_to(id, to).map_err(refused)?;
                Ok(Done::Moved { id, qty, to })
            } else {
                let nid = things.split(id, qty, to).map_err(refused)?;
                Ok(Done::Moved { id: nid, qty, to })
            }
        }
        Deed::Put(id, to) => {
            grasp(world, things, s, others, id)?;
            let held = things.get(id).map(|t| t.at) == Some(At::Held(s.who));
            if !held && !allow_take(things, s, id) {
                return Err(Why::NotYours);
            }
            match to {
                At::In(p) | At::On(p) => grasp(world, things, s, others, p)?,
                At::Held(w) if w == s.who => {}
                At::Held(_) => return Err(Why::OutOfReach),
                // `vet` says whether the spot is within reach.
                At::Floor { .. } | At::Tile(_) => {}
            }
            let qty = things.get(id).ok_or(Why::Missing)?.qty;
            vet(world, things, *s, others, Operation::Place(Lot::Thing(id, qty), to)).map_err(why)?;
            things.move_to(id, to).map_err(refused)?;
            Ok(Done::Moved { id, qty, to })
        }
        Deed::Open(id) => {
            grasp(world, things, s, others, id)?;
            things.set_open(id, true).map_err(refused)?;
            Ok(Done::Opened(id))
        }
        Deed::Close(id) => {
            grasp(world, things, s, others, id)?;
            things.set_open(id, false).map_err(refused)?;
            Ok(Done::Closed(id))
        }
        Deed::Give(id, to) => {
            grasp(world, things, s, others, id)?;
            let t = things.get(id).ok_or(Why::Missing)?;
            if t.at != At::Held(s.who) {
                return Err(Why::NotYours);
            }
            let qty = t.qty;
            let r = others.iter().find(|o| o.who == to && Sight::of(world, others).sees(s, o)).ok_or(Why::NotSeen)?;
            if !hands_meet(world, s, r) {
                return Err(Why::OutOfReach);
            }
            let dest = At::Held(to);
            vet(world, things, *s, others, Operation::Give(Lot::Thing(id, qty), to)).map_err(why)?;
            things.move_to(id, dest).map_err(refused)?;
            Ok(Done::Moved { id, qty, to: dest })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::built::{Building, Cell};

    const INN: PlaceId = PlaceId(1);
    const COOK: PersonId = PersonId(1);
    const NEW: PersonId = PersonId(2);

    fn town() -> World {
        let mut w = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        w.built.retain(|b| b.place != INN);
        w.built.push(Building::sample(INN, Pos::new(0, 0)));
        w.built.sort_by_key(|b| b.place);
        w
    }

    /// In a building, on the middle of a cell of its ground floor; outdoors, on a tile.
    fn stand(who: PersonId, place: Option<PlaceId>, x: i32, y: i32) -> Stand {
        let (cx, cy) = Cell::new(x, y).middle();
        place.map_or(Stand::outdoors(who, Pos::new(x, y)), |p| Stand::inside(who, p, 0, cx, cy))
    }

    /// On the floor of the inn's shop: cells 1 to 13 by 1 to 14, four to a tile, a counter across 3 to 10 by 5 and 6.
    fn floor(level: i8, x: i32, y: i32) -> At {
        let (x, y) = Cell::new(x, y).middle();
        At::Floor { place: INN, level, x, y }
    }

    struct Inn {
        t: Things,
        table: ThingId,
        bowl: ThingId,
        loaf: ThingId,
        book: ThingId,
        world: World,
    }

    fn inn() -> Inn {
        let mut t = Things::new();
        let table = t.spawn(Kind::Table, floor(0, 8, 10), 1, Owner::Place(INN)).unwrap();
        let bowl = t.spawn(Kind::Bowl, At::On(table), 1, Owner::Nobody).unwrap();
        let loaf = t.spawn(Kind::Loaf, At::On(table), 3, Owner::Place(INN)).unwrap();
        let book = t.spawn(Kind::Notebook, At::On(table), 1, Owner::Person(COOK)).unwrap();
        Inn { t, world: town(), table, bowl, loaf, book }
    }

    fn examined(r: Result<Done, Why>) -> Examined {
        match r {
            Ok(Done::Examined(e)) => e,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn newcomer_sees_the_table_but_not_the_owner() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 4, 10);
        let ids: Vec<ThingId> = visible(&w.world, &w.t, &new, &[]).into_iter().map(|(i, _)| i).collect();
        for id in [w.table, w.bowl, w.loaf, w.book] {
            assert!(ids.contains(&id));
        }
        let e = examined(act(&w.world, &mut w.t, &new, &[], &Deed::Examine(w.table)));
        let got: Vec<ThingId> = e.contents.iter().map(|c| c.0).collect();
        assert_eq!(got, vec![w.bowl, w.loaf, w.book]);
        assert_eq!(e.owner_seen, None);
        let b = examined(act(&w.world, &mut w.t, &new, &[], &Deed::Examine(w.book)));
        assert_eq!(b.owner_seen, None);
        let cook = stand(COOK, Some(INN), 4, 10);
        let b = examined(act(&w.world, &mut w.t, &cook, &[], &Deed::Examine(w.book)));
        assert_eq!(b.owner_seen, Some(Owner::Person(COOK)));
    }

    #[test]
    fn closed_barrel_hides_its_contents() {
        let world = town();
        let mut t = Things::new();
        let barrel = t.spawn(Kind::Barrel, floor(0, 8, 10), 1, Owner::Nobody).unwrap();
        let grain = t.spawn(Kind::Grain, At::In(barrel), 5, Owner::Nobody).unwrap();
        t.set_open(barrel, false).unwrap();
        let s = stand(NEW, Some(INN), 4, 10);
        let v = visible(&world, &t, &s, &[]);
        assert_eq!(v, vec![(barrel, Seen::Closed)]);
        assert!(examined(act(&world, &mut t, &s, &[], &Deed::Examine(barrel))).contents.is_empty());
        assert_eq!(act(&world, &mut t, &s, &[], &Deed::Take(grain, 1)), Err(Why::NotSeen));
        assert_eq!(act(&world, &mut t, &s, &[], &Deed::Open(barrel)), Ok(Done::Opened(barrel)));
        assert_eq!(examined(act(&world, &mut t, &s, &[], &Deed::Examine(barrel))).contents, vec![(grain, Kind::Grain, 5)]);
        assert!(visible(&world, &t, &s, &[]).contains(&(grain, Seen::Plain)));
        assert_eq!(act(&world, &mut t, &s, &[], &Deed::Close(barrel)), Ok(Done::Closed(barrel)));
        let lamp = t.spawn(Kind::Lamp, floor(0, 4, 10), 1, Owner::Nobody).unwrap();
        assert_eq!(act(&world, &mut t, &s, &[], &Deed::Put(lamp, At::In(barrel))), Err(Why::Closed));
    }

    #[test]
    fn reach_and_distance() {
        let mut w = inn();
        let far = stand(NEW, Some(INN), 2, 2);
        assert!(visible(&w.world, &w.t, &far, &[]).contains(&(w.loaf, Seen::Far)));
        assert_eq!(act(&w.world, &mut w.t, &far, &[], &Deed::Take(w.loaf, 1)), Err(Why::OutOfReach));
        let world = town();
        let mut t = Things::new();
        let axe = t.spawn(Kind::Axe, At::Tile(Pos::new(10, 0)), 1, Owner::Nobody).unwrap();
        assert!(visible(&world, &t, &stand(NEW, None, 6, 0), &[]).contains(&(axe, Seen::Far)));
        assert!(visible(&world, &t, &stand(NEW, None, 5, 0), &[]).is_empty());
        assert!(visible(&world, &t, &stand(NEW, None, 4, 0), &[]).is_empty());
    }

    #[test]
    fn taking_splits_and_respects_owners() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 4, 10);
        assert_eq!(act(&w.world, &mut w.t, &new, &[], &Deed::Take(w.book, 1)), Err(Why::NotYours));
        let Ok(Done::Moved { id, qty, to }) = act(&w.world, &mut w.t, &new, &[], &Deed::Take(w.loaf, 1)) else {
            panic!("take failed")
        };
        assert_eq!((qty, to), (1, At::Held(NEW)));
        assert_ne!(id, w.loaf);
        assert_eq!(w.t.get(w.loaf).unwrap().qty, 2);
        assert_eq!(w.t.total(Kind::Loaf), 3);
        assert_eq!(w.t.get(id).unwrap().owner, Owner::Place(INN));
        assert_eq!(act(&w.world, &mut w.t, &new, &[], &Deed::Take(w.loaf, 9)), Err(Why::Refused(Refuse::TooFew)));
        w.t.check().unwrap();
    }

    #[test]
    fn giving_needs_the_receiver_close() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 4, 10);
        let Ok(Done::Moved { id, .. }) = act(&w.world, &mut w.t, &new, &[], &Deed::Take(w.bowl, 1)) else { panic!() };
        let near_cook = stand(COOK, Some(INN), 2, 12);
        let far_cook = stand(COOK, Some(INN), 13, 10);
        assert_eq!(act(&w.world, &mut w.t, &new, &[far_cook], &Deed::Give(id, COOK)), Err(Why::OutOfReach));
        assert_eq!(act(&w.world, &mut w.t, &new, &[], &Deed::Give(id, COOK)), Err(Why::NotSeen));
        let r = act(&w.world, &mut w.t, &new, &[near_cook], &Deed::Give(id, COOK));
        assert_eq!(r, Ok(Done::Moved { id, qty: 1, to: At::Held(COOK) }));
        assert_eq!(w.t.get(id).unwrap().owner, Owner::Nobody);
        // Carried things of others are seen only when close.
        assert!(visible(&w.world, &w.t, &new, &[near_cook]).iter().any(|v| v.0 == id));
        assert!(!visible(&w.world, &w.t, &new, &[far_cook]).iter().any(|v| v.0 == id));
        w.t.check().unwrap();
    }

    #[test]
    fn another_room_is_never_visible() {
        let mut w = inn();
        let elsewhere = stand(NEW, Some(PlaceId(2)), 4, 10);
        assert!(visible(&w.world, &w.t, &elsewhere, &[]).is_empty());
        assert_eq!(act(&w.world, &mut w.t, &elsewhere, &[], &Deed::Examine(w.table)), Err(Why::NotSeen));
        assert_eq!(act(&w.world, &mut w.t, &elsewhere, &[], &Deed::Examine(ThingId(99))), Err(Why::Missing));
    }

    #[test]
    fn handle_give_checks_the_receiver_in_reach() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 4, 10);
        let Ok(Done::Moved { id, .. }) = act(&w.world, &mut w.t, &new, &[], &Deed::Take(w.bowl, 1)) else { panic!() };
        let near_cook = stand(COOK, Some(INN), 2, 12);
        let far_cook = stand(COOK, Some(INN), 13, 10);
        // The validator and the deed agree: a receiver out of reach is refused, one within reach is not.
        assert_eq!(vet(&w.world, &w.t, new, &[far_cook], Operation::Give(Lot::Thing(id, 1), COOK)), Err(Reason::NoTaker));
        assert_eq!(vet(&w.world, &w.t, new, &[near_cook], Operation::Give(Lot::Thing(id, 1), COOK)), Ok(()));
        assert_eq!(act(&w.world, &mut w.t, &new, &[far_cook], &Deed::Give(id, COOK)), Err(Why::OutOfReach));
        assert_eq!(w.t.get(id).unwrap().at, At::Held(NEW));
        assert_eq!(act(&w.world, &mut w.t, &new, &[near_cook], &Deed::Give(id, COOK)), Ok(Done::Moved { id, qty: 1, to: At::Held(COOK) }));
        w.t.check().unwrap();
    }
}
