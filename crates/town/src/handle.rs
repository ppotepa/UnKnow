//! Handling physical things: what a person can see and reach from where they
//! stand, and the checked deeds on them. The same rules serve the player and
//! the residents. Pure functions over `world::things::Things`; every move goes
//! through the store, so ownership and conservation are kept there. Nothing
//! here reveals hidden ownership.

use kernel::id::PersonId;
#[cfg(test)]
use kernel::id::PlaceId;
use world::things::{check, At, Kind, Lot, Operation, Owner, Reason, Refuse, Stock, ThingId, Things};
use world::{Map, Params, Pos, Scenario, Tile, World};

pub use world::things::Stand;

/// The stand of a holder: for an operation that reads no position (a lot in hands).
pub fn hands(who: PersonId) -> Stand {
    Stand { who, place: None, tile: Pos::new(0, 0) }
}

/// The stand of a lot's owner or user, placed where the lot lies. The ledger knows no positions,
/// so reach is judged by the caller's talk or deed; `check` still judges holding, ownership,
/// state and quantity.
pub fn at_lot(things: &Things, who: PersonId, id: ThingId) -> Stand {
    match things.root(id) {
        At::Room(pl, p) => Stand { who, place: Some(pl), tile: p },
        At::Tile(p) => Stand { who, place: None, tile: p },
        _ => hands(who),
    }
}

/// The world `check` is handed. `check` reads the world only for a store, and no operation the
/// residents ask of `vet` is one, so an empty world stands in: the ledger and `act` carry none.
fn unread_world() -> World {
    World {
        params: Params { seed: 0, size: 0, people: 0, scenario: Scenario::Town },
        name: String::new(),
        map: Map::new(0, Tile::Grass),
        places: Vec::new(),
        people: Vec::new(),
        lair: None,
        wild: Vec::new(),
    }
}

/// Whether `op` may run for residents, by the one validator. Reads and changes nothing.
pub fn vet(things: &Things, who: Stand, others: &[Stand], op: Operation) -> Result<(), Reason> {
    check(&unread_world(), &Stock { things, holds: &[] }, who, others, &op)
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

const SIGHT_OUTDOORS: i32 = 4;
const SIGHT_HELD: i32 = 2;
const REACH: i32 = 1;

fn near(a: Pos, b: Pos, d: i32) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= d
}

/// Every live id, in id order.
fn all_ids(things: &Things) -> Vec<ThingId> {
    things.ids()
}

fn is_closed(things: &Things, id: ThingId) -> bool {
    things.get(id).is_some_and(|t| t.kind.info().openable && !t.open)
}

/// Whether the root of a thing can be seen from `s`.
fn root_seen(s: &Stand, others: &[Stand], at: At) -> bool {
    match at {
        At::Room(pl, _) => s.place == Some(pl),
        At::Tile(p) => s.place.is_none() && near(p, s.tile, SIGHT_OUTDOORS),
        At::Held(w) => {
            w == s.who
                || others.iter().any(|o| o.who == w && o.place == s.place && near(o.tile, s.tile, SIGHT_HELD))
        }
        _ => false,
    }
}

fn seen(things: &Things, s: &Stand, others: &[Stand], id: ThingId) -> Option<Seen> {
    let t = things.get(id)?;
    if !root_seen(s, others, things.root(id)) {
        return None;
    }
    let mut cur = t.at;
    while let At::In(p) | At::On(p) = cur {
        if matches!(cur, At::In(_)) && is_closed(things, p) {
            return None;
        }
        cur = things.get(p)?.at;
    }
    Some(if is_closed(things, id) {
        Seen::Closed
    } else if reachable(things, s, id) {
        Seen::Plain
    } else {
        Seen::Far
    })
}

/// Everything `s` can see, in id order. Things held by others are seen only
/// when the holder is in `others` and within 2 tiles.
pub fn visible(things: &Things, s: &Stand, others: &[Stand]) -> Vec<(ThingId, Seen)> {
    all_ids(things).into_iter().filter_map(|id| seen(things, s, others, id).map(|v| (id, v))).collect()
}

/// Whether `s` can lay a hand on `id`: its root is within 1 tile in the same
/// place, or it is held by `s.who`.
pub fn reachable(things: &Things, s: &Stand, id: ThingId) -> bool {
    if things.get(id).is_none() {
        return false;
    }
    match things.root(id) {
        At::Room(pl, p) => s.place == Some(pl) && near(p, s.tile, REACH),
        At::Tile(p) => s.place.is_none() && near(p, s.tile, REACH),
        At::Held(w) => w == s.who,
        _ => false,
    }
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
fn grasp(things: &Things, s: &Stand, others: &[Stand], id: ThingId) -> Result<(), Why> {
    things.get(id).ok_or(Why::Missing)?;
    seen(things, s, others, id).ok_or(Why::NotSeen)?;
    if reachable(things, s, id) {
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

fn near_dest(s: &Stand, at: At) -> bool {
    match at {
        At::Room(pl, p) => s.place == Some(pl) && near(p, s.tile, REACH),
        At::Tile(p) => s.place.is_none() && near(p, s.tile, REACH),
        _ => false,
    }
}

/// Does one deed, or says why not.
pub fn act(things: &mut Things, s: &Stand, others: &[Stand], d: &Deed) -> Result<Done, Why> {
    match *d {
        Deed::Examine(id) => {
            let t = *things.get(id).ok_or(Why::Missing)?;
            seen(things, s, others, id).ok_or(Why::NotSeen)?;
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
            grasp(things, s, others, id)?;
            if !allow_take(things, s, id) {
                return Err(Why::NotYours);
            }
            let have = things.get(id).ok_or(Why::Missing)?.qty;
            if qty == 0 || qty > have {
                return Err(Why::Refused(Refuse::TooFew));
            }
            vet(things, *s, others, Operation::Take(Lot::Thing(id, qty))).map_err(why)?;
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
            grasp(things, s, others, id)?;
            let held = things.get(id).map(|t| t.at) == Some(At::Held(s.who));
            if !held && !allow_take(things, s, id) {
                return Err(Why::NotYours);
            }
            match to {
                At::In(p) | At::On(p) => grasp(things, s, others, p)?,
                At::Held(w) if w == s.who => {}
                At::Held(_) => return Err(Why::OutOfReach),
                _ => {
                    if !near_dest(s, to) {
                        return Err(Why::OutOfReach);
                    }
                }
            }
            let qty = things.get(id).ok_or(Why::Missing)?.qty;
            vet(things, *s, others, Operation::Place(Lot::Thing(id, qty), to)).map_err(why)?;
            things.move_to(id, to).map_err(refused)?;
            Ok(Done::Moved { id, qty, to })
        }
        Deed::Open(id) => {
            grasp(things, s, others, id)?;
            things.set_open(id, true).map_err(refused)?;
            Ok(Done::Opened(id))
        }
        Deed::Close(id) => {
            grasp(things, s, others, id)?;
            things.set_open(id, false).map_err(refused)?;
            Ok(Done::Closed(id))
        }
        Deed::Give(id, to) => {
            grasp(things, s, others, id)?;
            let t = things.get(id).ok_or(Why::Missing)?;
            if t.at != At::Held(s.who) {
                return Err(Why::NotYours);
            }
            let qty = t.qty;
            let r = others.iter().find(|o| o.who == to && o.place == s.place).ok_or(Why::NotSeen)?;
            if !near(r.tile, s.tile, REACH) {
                return Err(Why::OutOfReach);
            }
            let dest = At::Held(to);
            vet(things, *s, others, Operation::Give(Lot::Thing(id, qty), to)).map_err(why)?;
            things.move_to(id, dest).map_err(refused)?;
            Ok(Done::Moved { id, qty, to: dest })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INN: PlaceId = PlaceId(1);
    const COOK: PersonId = PersonId(1);
    const NEW: PersonId = PersonId(2);

    fn stand(who: PersonId, place: Option<PlaceId>, x: i32, y: i32) -> Stand {
        Stand { who, place, tile: Pos::new(x, y) }
    }

    struct Inn {
        t: Things,
        table: ThingId,
        bowl: ThingId,
        loaf: ThingId,
        book: ThingId,
    }

    fn inn() -> Inn {
        let mut t = Things::new();
        let table = t.spawn(Kind::Table, At::Room(INN, Pos::new(4, 3)), 1, Owner::Place(INN)).unwrap();
        let bowl = t.spawn(Kind::Bowl, At::On(table), 1, Owner::Nobody).unwrap();
        let loaf = t.spawn(Kind::Loaf, At::On(table), 3, Owner::Place(INN)).unwrap();
        let book = t.spawn(Kind::Notebook, At::On(table), 1, Owner::Person(COOK)).unwrap();
        Inn { t, table, bowl, loaf, book }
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
        let new = stand(NEW, Some(INN), 3, 3);
        let ids: Vec<ThingId> = visible(&w.t, &new, &[]).into_iter().map(|(i, _)| i).collect();
        for id in [w.table, w.bowl, w.loaf, w.book] {
            assert!(ids.contains(&id));
        }
        let e = examined(act(&mut w.t, &new, &[], &Deed::Examine(w.table)));
        let got: Vec<ThingId> = e.contents.iter().map(|c| c.0).collect();
        assert_eq!(got, vec![w.bowl, w.loaf, w.book]);
        assert_eq!(e.owner_seen, None);
        let b = examined(act(&mut w.t, &new, &[], &Deed::Examine(w.book)));
        assert_eq!(b.owner_seen, None);
        let cook = stand(COOK, Some(INN), 3, 3);
        let b = examined(act(&mut w.t, &cook, &[], &Deed::Examine(w.book)));
        assert_eq!(b.owner_seen, Some(Owner::Person(COOK)));
    }

    #[test]
    fn closed_barrel_hides_its_contents() {
        let mut t = Things::new();
        let barrel = t.spawn(Kind::Barrel, At::Room(INN, Pos::new(4, 3)), 1, Owner::Nobody).unwrap();
        let grain = t.spawn(Kind::Grain, At::In(barrel), 5, Owner::Nobody).unwrap();
        t.set_open(barrel, false).unwrap();
        let s = stand(NEW, Some(INN), 3, 3);
        let v = visible(&t, &s, &[]);
        assert_eq!(v, vec![(barrel, Seen::Closed)]);
        assert!(examined(act(&mut t, &s, &[], &Deed::Examine(barrel))).contents.is_empty());
        assert_eq!(act(&mut t, &s, &[], &Deed::Take(grain, 1)), Err(Why::NotSeen));
        assert_eq!(act(&mut t, &s, &[], &Deed::Open(barrel)), Ok(Done::Opened(barrel)));
        assert_eq!(examined(act(&mut t, &s, &[], &Deed::Examine(barrel))).contents, vec![(grain, Kind::Grain, 5)]);
        assert!(visible(&t, &s, &[]).contains(&(grain, Seen::Plain)));
        assert_eq!(act(&mut t, &s, &[], &Deed::Close(barrel)), Ok(Done::Closed(barrel)));
        let lamp = t.spawn(Kind::Lamp, At::Room(INN, Pos::new(3, 3)), 1, Owner::Nobody).unwrap();
        assert_eq!(act(&mut t, &s, &[], &Deed::Put(lamp, At::In(barrel))), Err(Why::Closed));
    }

    #[test]
    fn reach_and_distance() {
        let mut w = inn();
        let far = stand(NEW, Some(INN), 1, 3);
        assert!(visible(&w.t, &far, &[]).contains(&(w.loaf, Seen::Far)));
        assert_eq!(act(&mut w.t, &far, &[], &Deed::Take(w.loaf, 1)), Err(Why::OutOfReach));
        let mut t = Things::new();
        let axe = t.spawn(Kind::Axe, At::Tile(Pos::new(10, 0)), 1, Owner::Nobody).unwrap();
        assert!(visible(&t, &stand(NEW, None, 6, 0), &[]).contains(&(axe, Seen::Far)));
        assert!(visible(&t, &stand(NEW, None, 5, 0), &[]).is_empty());
        assert!(visible(&t, &stand(NEW, None, 4, 0), &[]).is_empty());
    }

    #[test]
    fn taking_splits_and_respects_owners() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 3, 3);
        assert_eq!(act(&mut w.t, &new, &[], &Deed::Take(w.book, 1)), Err(Why::NotYours));
        let Ok(Done::Moved { id, qty, to }) = act(&mut w.t, &new, &[], &Deed::Take(w.loaf, 1)) else {
            panic!("take failed")
        };
        assert_eq!((qty, to), (1, At::Held(NEW)));
        assert_ne!(id, w.loaf);
        assert_eq!(w.t.get(w.loaf).unwrap().qty, 2);
        assert_eq!(w.t.total(Kind::Loaf), 3);
        assert_eq!(w.t.get(id).unwrap().owner, Owner::Place(INN));
        assert_eq!(act(&mut w.t, &new, &[], &Deed::Take(w.loaf, 9)), Err(Why::Refused(Refuse::TooFew)));
        w.t.check().unwrap();
    }

    #[test]
    fn giving_needs_the_receiver_close() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 3, 3);
        let Ok(Done::Moved { id, .. }) = act(&mut w.t, &new, &[], &Deed::Take(w.bowl, 1)) else { panic!() };
        let near_cook = stand(COOK, Some(INN), 2, 3);
        let far_cook = stand(COOK, Some(INN), 6, 3);
        assert_eq!(act(&mut w.t, &new, &[far_cook], &Deed::Give(id, COOK)), Err(Why::OutOfReach));
        assert_eq!(act(&mut w.t, &new, &[], &Deed::Give(id, COOK)), Err(Why::NotSeen));
        let r = act(&mut w.t, &new, &[near_cook], &Deed::Give(id, COOK));
        assert_eq!(r, Ok(Done::Moved { id, qty: 1, to: At::Held(COOK) }));
        assert_eq!(w.t.get(id).unwrap().owner, Owner::Nobody);
        // Carried things of others are seen only when close.
        assert!(visible(&w.t, &new, &[near_cook]).iter().any(|v| v.0 == id));
        assert!(!visible(&w.t, &new, &[far_cook]).iter().any(|v| v.0 == id));
        w.t.check().unwrap();
    }

    #[test]
    fn another_room_is_never_visible() {
        let mut w = inn();
        let elsewhere = stand(NEW, Some(PlaceId(2)), 4, 3);
        assert!(visible(&w.t, &elsewhere, &[]).is_empty());
        assert_eq!(act(&mut w.t, &elsewhere, &[], &Deed::Examine(w.table)), Err(Why::NotSeen));
        assert_eq!(act(&mut w.t, &elsewhere, &[], &Deed::Examine(ThingId(99))), Err(Why::Missing));
    }

    #[test]
    fn handle_give_checks_the_receiver_in_reach() {
        let mut w = inn();
        let new = stand(NEW, Some(INN), 3, 3);
        let Ok(Done::Moved { id, .. }) = act(&mut w.t, &new, &[], &Deed::Take(w.bowl, 1)) else { panic!() };
        let near_cook = stand(COOK, Some(INN), 2, 3);
        let far_cook = stand(COOK, Some(INN), 6, 3);
        // The validator and the deed agree: a receiver out of reach is refused, one within reach is not.
        assert_eq!(vet(&w.t, new, &[far_cook], Operation::Give(Lot::Thing(id, 1), COOK)), Err(Reason::NoTaker));
        assert_eq!(vet(&w.t, new, &[near_cook], Operation::Give(Lot::Thing(id, 1), COOK)), Ok(()));
        assert_eq!(act(&mut w.t, &new, &[far_cook], &Deed::Give(id, COOK)), Err(Why::OutOfReach));
        assert_eq!(w.t.get(id).unwrap().at, At::Held(NEW));
        assert_eq!(act(&mut w.t, &new, &[near_cook], &Deed::Give(id, COOK)), Ok(Done::Moved { id, qty: 1, to: At::Held(COOK) }));
        w.t.check().unwrap();
    }
}
