use super::*;

fn dig(t: &Things) -> u64 {
    let mut h = Hash64::new();
    t.digest(&mut h);
    h.finish()
}

const ROOM: At = At::Floor { place: PlaceId(1), level: 0, x: 600, y: 900 };

#[test]
fn table_with_things_and_a_move() {
    let mut t = Things::new();
    let who = PersonId(7);
    let table = t.spawn(Kind::Table, ROOM, 1, Owner::Place(PlaceId(1))).unwrap();
    let bowl = t.spawn(Kind::Bowl, At::On(table), 1, Owner::Nobody).unwrap();
    let loaf = t.spawn(Kind::Loaf, At::On(table), 1, Owner::Person(who)).unwrap();
    let book = t.spawn(Kind::Notebook, At::On(table), 1, Owner::Nobody).unwrap();
    assert_eq!(t.contents(table), vec![bowl, loaf, book]);
    let around = Rect::new(512, 768, 768, 1024);
    assert_eq!(t.on_floor(PlaceId(1), 0, around), vec![table]);
    assert!(t.on_floor(PlaceId(1), 1, around).is_empty() && t.on_floor(PlaceId(2), 0, around).is_empty());
    assert!(t.on_floor(PlaceId(1), 0, Rect::new(0, 0, 600, 900)).is_empty());
    assert_eq!(t.root(loaf), ROOM);
    t.move_to(loaf, At::Held(who)).unwrap();
    assert_eq!(t.contents(table), vec![bowl, book]);
    assert_eq!(t.held_by(who), vec![loaf]);
    assert_eq!(t.get(loaf).unwrap().owner, Owner::Person(who));
    assert_eq!(t.root(loaf), At::Held(who));
    // Moving the table carries what is on it.
    t.move_to(table, At::Tile(Pos::new(9, 9))).unwrap();
    assert_eq!(t.root(bowl), At::Tile(Pos::new(9, 9)));
    assert_eq!(t.at_tile(Pos::new(9, 9)), vec![table]);
    assert!(t.on_floor(PlaceId(1), 0, around).is_empty());
    t.check().unwrap();
}

#[test]
fn refusals() {
    let mut t = Things::new();
    let basket = t.spawn(Kind::Basket, ROOM, 1, Owner::Nobody).unwrap();
    let cup = t.spawn(Kind::Cup, At::In(basket), 1, Owner::Nobody).unwrap();
    assert_eq!(t.move_to(basket, At::In(cup)), Err(Refuse::Cycle));
    assert_eq!(t.move_to(basket, At::In(basket)), Err(Refuse::Cycle));
    t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody).unwrap();
    t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody).unwrap();
    assert_eq!(t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody), Err(Refuse::Full));
    let lamp = t.spawn(Kind::Lamp, ROOM, 1, Owner::Nobody).unwrap();
    assert_eq!(t.move_to(lamp, At::In(cup)), Err(Refuse::Full));
    assert_eq!(t.move_to(lamp, At::On(cup)), Err(Refuse::NotSurface));
    assert_eq!(t.move_to(lamp, At::In(lamp)), Err(Refuse::NotContainer));
    let chest = t.spawn(Kind::Chest, ROOM, 1, Owner::Nobody).unwrap();
    t.set_open(chest, false).unwrap();
    assert_eq!(t.move_to(lamp, At::In(chest)), Err(Refuse::Closed));
    t.set_open(chest, true).unwrap();
    t.move_to(lamp, At::In(chest)).unwrap();
    assert_eq!(t.set_open(lamp, false), Err(Refuse::NotContainer));
    assert_eq!(t.move_to(ThingId(99), ROOM), Err(Refuse::Missing));
    t.check().unwrap();
}

#[test]
fn split_merge_consume() {
    let mut t = Things::new();
    let a = t.spawn(Kind::Grain, ROOM, 10, Owner::Nobody).unwrap();
    assert_eq!(t.spawn(Kind::Axe, ROOM, 2, Owner::Nobody), Err(Refuse::NotStackable));
    let b = t.split(a, 4, At::Tile(Pos::new(1, 1))).unwrap();
    assert_eq!((t.get(a).unwrap().qty, t.get(b).unwrap().qty), (6, 4));
    assert_eq!(t.total(Kind::Grain), 10);
    assert_eq!(t.split(a, 6, ROOM), Err(Refuse::TooFew));
    assert_eq!(t.split(a, 0, ROOM), Err(Refuse::TooFew));
    t.merge(b, a).unwrap();
    assert_eq!(t.total(Kind::Grain), 10);
    assert!(t.get(b).is_none());
    t.consume(a, 3).unwrap();
    assert_eq!(t.total(Kind::Grain), 7);
    assert_eq!(t.consume(a, 8), Err(Refuse::TooFew));
    t.consume(a, 7).unwrap();
    assert!(t.get(a).is_none());
    assert_eq!(t.total(Kind::Grain), 0);
    let c = t.spawn(Kind::Grain, ROOM, 1, Owner::Nobody).unwrap();
    assert_eq!(c, ThingId(2), "ids are never reused");
    let w = t.spawn(Kind::Wood, ROOM, 1, Owner::Nobody).unwrap();
    assert_eq!(t.merge(w, c), Err(Refuse::Different));
    t.check().unwrap();
}

fn build_random(seed: u64) -> (Things, [u32; 22]) {
    let mut t = Things::new();
    let mut expect = [0u32; 22];
    let places = [ROOM, At::Tile(Pos::new(0, 0)), At::Held(PersonId(1)), At::Held(PersonId(2))];
    for step in 0..5000u64 {
        let r = |k: u64, n: u32| kernel::draw_below(seed, 99, step, k, 0, n);
        let n = t.slots.len() as u32;
        let pick = ThingId(r(1, n.max(1)));
        let dest = match r(2, 6) {
            0 | 1 => places[r(3, 4) as usize],
            2 => At::In(ThingId(r(3, n.max(1)))),
            3 => At::On(ThingId(r(3, n.max(1)))),
            4 => At::In(ThingId(r(3, n.max(1)))),
            _ => places[0],
        };
        match r(0, 7) {
            0 | 1 => {
                let kind = ALL_KINDS[r(4, 22) as usize];
                let q = 1 + r(5, 9) as u16;
                let q = if kind.info().stacks { q } else { 1 };
                if t.spawn(kind, dest, q, Owner::Nobody).is_ok() {
                    expect[kind as usize] += q as u32;
                }
            }
            2 | 3 => {
                let _ = t.move_to(pick, dest);
            }
            4 => {
                let _ = t.split(pick, 1 + r(5, 5) as u16, dest);
            }
            5 => {
                let other = ThingId(r(6, n.max(1)));
                let _ = t.merge(pick, other);
            }
            _ => {
                let q = 1 + r(5, 3) as u16;
                if let Some(k) = t.get(pick).map(|x| x.kind) {
                    if t.consume(pick, q).is_ok() {
                        expect[k as usize] -= q as u32;
                    }
                }
            }
        }
        if step % 100 == 0 {
            t.check().unwrap();
        }
    }
    (t, expect)
}

#[test]
fn random_operations_hold_invariants() {
    let (t, expect) = build_random(5);
    t.check().unwrap();
    for k in ALL_KINDS {
        assert_eq!(t.total(k), expect[k as usize], "{k:?}");
    }
    assert!(t.slots.iter().flatten().count() > 20);
}

#[test]
fn digest_encode_and_cache() {
    let (t, _) = build_random(11);
    let mut bytes = Vec::new();
    t.encode(&mut bytes);
    let back = Things::decode(&bytes).unwrap();
    assert_eq!(dig(&t), dig(&back));
    let mut again = Vec::new();
    back.encode(&mut again);
    assert_eq!(bytes, again);
    let mut cleared = t.clone();
    cleared.index.clear();
    assert_eq!(dig(&t), dig(&cleared));
    cleared.rebuild_index();
    assert_eq!(dig(&t), dig(&cleared));
    assert!(cleared.check().is_ok());
    assert!(Things::decode(&bytes[..bytes.len() - 1]).is_none());
    let mut w = t.clone();
    w.wear(ThingId(0), 5);
    if w.get(ThingId(0)).is_some() {
        assert_ne!(dig(&t), dig(&w));
    }
}

/// A thing in a cellar keeps its level when it is written and read.
#[test]
fn a_level_below_the_ground_is_saved() {
    let mut t = Things::new();
    let cellar = At::Floor { place: PlaceId(3), level: -1, x: -70, y: 1300 };
    let rack = t.spawn(Kind::Shelf, cellar, 1, Owner::Nobody).unwrap();
    let mut bytes = Vec::new();
    t.encode(&mut bytes);
    assert_eq!(Things::decode(&bytes).unwrap().get(rack).unwrap().at, cellar);
    let before = dig(&t);
    t.move_to(rack, At::Floor { place: PlaceId(3), level: 1, x: -70, y: 1300 }).unwrap();
    assert_ne!(before, dig(&t));
}

use crate::built::{Building, Cell, FINE};
use crate::{Map, Params, Place, Tile};

const STORE: Pos = Pos::new(4, 4);
const INN: Pos = Pos::new(10, 4);

/// Place 0 is a store and place 1 an inn, both the sample house; the tiles before their doors are (5, 8) and (11, 8).
fn town() -> World {
    let place = |id: u32, kind: PlaceKind, corner: Pos, entry: Pos| Place {
        id: PlaceId(id),
        kind,
        name: format!("place {id}"),
        corner,
        width: 6,
        height: 4,
        entry,
        indoor: true,
    };
    World {
        params: Params::default(),
        name: "test".to_string(),
        map: Map::new(16, Tile::Grass),
        places: vec![
            place(0, PlaceKind::Store, STORE, Pos::new(5, 8)),
            place(1, PlaceKind::Tavern, INN, Pos::new(11, 8)),
        ],
        people: Vec::new(),
        bios: Vec::new(),
        lair: None,
        wild: Vec::new(),
        built: vec![Building::sample(PlaceId(0), STORE), Building::sample(PlaceId(1), INN)],
        canon: Default::default(),
    }
}

/// Holdings for four people, with `n` of `item` held by person `who`.
fn holds(who: u32, item: Item, n: u16) -> Vec<Holdings> {
    let mut v = vec![Holdings::default(); 4];
    v[who as usize].add(item, n);
    v
}

/// Outdoors on a tile.
fn stand(who: u32, x: i32, y: i32) -> Stand {
    Stand::outdoors(PersonId(who), Pos::new(x, y))
}

/// The middle of a cell of a house, counted from the house's corner, as a position.
fn cell_of(corner: Pos, x: i32, y: i32) -> (i32, i32) {
    Cell::new(corner.x * FINE + x, corner.y * FINE + y).middle()
}

/// In the inn, in the middle of a cell counted from its corner.
fn inn_on(who: u32, level: i8, x: i32, y: i32) -> Stand {
    let (x, y) = cell_of(INN, x, y);
    Stand::inside(PersonId(who), PlaceId(1), level, x, y)
}

fn inn(who: u32, x: i32, y: i32) -> Stand {
    inn_on(who, 0, x, y)
}

/// On the floor of the inn, in the middle of a cell counted from its corner.
fn inn_floor(level: i8, x: i32, y: i32) -> At {
    let (x, y) = cell_of(INN, x, y);
    At::Floor { place: PlaceId(1), level, x, y }
}

#[test]
fn check_refuses_a_give_to_nobody_in_reach() {
    let w = town();
    let things = Things::new();
    let h = holds(1, Item::Bread, 2);
    let stock = Stock { things: &things, holds: &h };
    let me = stand(1, 3, 3);
    let give = Operation::Give(Lot::Count(Item::Bread, 1), PersonId(2));
    assert_eq!(check(&w, &stock, me, &[], &give), Err(Reason::NoTaker));
    assert_eq!(check(&w, &stock, me, &[stand(2, 9, 9)], &give), Err(Reason::NoTaker));
    assert_eq!(check(&w, &stock, me, &[inn(2, 9, 8)], &give), Err(Reason::NoTaker));
    assert_eq!(check(&w, &stock, me, &[stand(2, 4, 4)], &give), Ok(()));
    let two = Operation::Give(Lot::Count(Item::Bread, 3), PersonId(2));
    assert_eq!(check(&w, &stock, me, &[stand(2, 4, 4)], &two), Err(Reason::TooFew));
}

#[test]
fn check_allows_a_give_across_a_counter() {
    let w = town();
    let things = Things::new();
    let h = holds(1, Item::Bread, 2);
    let stock = Stock { things: &things, holds: &h };
    let give = Operation::Give(Lot::Count(Item::Bread, 1), PersonId(2));
    let give_to = |me: Stand, other: Stand| check(&w, &stock, me, &[other], &give);
    // The keeper stands behind the counter, the buyer before it, straight across or a little aside.
    assert_eq!(give_to(inn(1, 7, 8), inn(2, 7, 3)), Ok(()));
    assert_eq!(give_to(inn(1, 7, 3), inn(2, 9, 8)), Ok(()));
    // As far apart over open floor, beside the counter's end, there is no counter between them.
    assert_eq!(give_to(inn(1, 12, 3), inn(2, 12, 8)), Err(Reason::NoTaker));
    // Too far even across the counter.
    assert_eq!(give_to(inn(1, 7, 3), inn(2, 7, 13)), Err(Reason::NoTaker));
    // Upstairs, over the same spot.
    assert_eq!(give_to(inn(1, 7, 8), inn_on(2, 1, 7, 3)), Err(Reason::NoTaker));
}

#[test]
fn a_hand_reaches_in_one_room_and_its_doorways() {
    let w = town();
    let meet = |a: Stand, b: Stand| {
        assert_eq!(hands_meet(&w, &a, &b), hands_meet(&w, &b, &a));
        hands_meet(&w, &a, &b)
    };
    assert!(meet(inn(1, 12, 9), inn(2, 12, 12)));
    // a tile is the most, whichever cells they stand in
    assert!(meet(inn(1, 12, 8), inn(2, 12, 12)) && !meet(inn(1, 12, 8), inn(2, 12, 13)));
    // the wall between shop and living room, and the two rooms on either side of the doorway
    assert!(!meet(inn(1, 12, 3), inn(2, 16, 3)));
    assert!(!meet(inn(1, 13, 7), inn(2, 15, 7)));
    // who stands in the doorway reaches both ways
    assert!(meet(inn(1, 14, 7), inn(2, 12, 7)) && meet(inn(1, 14, 7), inn(2, 16, 7)));
    // the ground floor and the cellar under it, the house and the street before its door
    assert!(!meet(inn(1, 5, 12), inn_on(2, -1, 5, 12)));
    assert!(!meet(inn(1, 7, 15), stand(2, 11, 8)));

    let mut things = Things::new();
    let barrel = things.spawn(Kind::Barrel, inn_floor(-1, 11, 13), 1, Owner::Nobody).unwrap();
    assert!(reachable(&w, &things, &inn_on(1, -1, 10, 11), barrel));
    assert!(!reachable(&w, &things, &inn(1, 10, 11), barrel));
    // without a plan of the house nothing in it is reached
    let mut bare = town();
    bare.built.clear();
    assert!(!reachable(&bare, &things, &inn_on(1, -1, 10, 11), barrel));
    // a thing is set down no further than a hand reaches
    let cup = things.spawn(Kind::Cup, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    let put = |x: i32, y: i32| check(&w, &stock, inn(1, 12, 3), &[], &Operation::Place(Lot::Thing(cup, 1), inn_floor(0, x, y)));
    assert_eq!((put(12, 5), put(16, 3)), (Ok(()), Err(Reason::OutOfReach)));
    // nor into the counter, though it is at hand
    let at_counter = check(&w, &stock, inn(1, 7, 8), &[], &Operation::Place(Lot::Thing(cup, 1), inn_floor(0, 7, 6)));
    assert_eq!(at_counter, Err(Reason::Refused(Refuse::Full)));
}

#[test]
fn check_refuses_goods_to_use() {
    let w = town();
    let things = Things::new();
    let mut h = holds(1, Item::Hide, 1);
    h[1].add(Item::Knife, 1);
    h[1].add(Item::Bread, 1);
    let stock = Stock { things: &things, holds: &h };
    let me = stand(1, 3, 3);
    assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Hide, 1))), Err(Reason::NotUsable));
    assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Knife, 1))), Err(Reason::NotFood));
    assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Bread, 1))), Ok(()));
}

#[test]
fn check_refuses_ruined_food_to_eat() {
    let w = town();
    let mut things = Things::new();
    let loaf = things.spawn(Kind::Loaf, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
    let cup = things.spawn(Kind::Cup, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
    let h = vec![Holdings::default(); 4];
    let me = stand(1, 3, 3);
    let eat = Operation::Consume(Lot::Thing(loaf, 1));
    {
        let stock = Stock { things: &things, holds: &h };
        assert_eq!(check(&w, &stock, me, &[], &eat), Ok(()));
        assert_eq!(check(&w, &stock, me, &[], &Operation::Consume(Lot::Thing(cup, 1))), Err(Reason::NotFood));
    }
    things.wear(loaf, 100);
    let stock = Stock { things: &things, holds: &h };
    assert_eq!(check(&w, &stock, me, &[], &eat), Err(Reason::Ruined(loaf)));
}

#[test]
fn check_refuses_a_store_away_from_its_door() {
    let w = town();
    let things = Things::new();
    let h = holds(1, Item::Meat, 2);
    let stock = Stock { things: &things, holds: &h };
    let store = Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(0));
    let outside = stand(1, 20, 20);
    assert_eq!(check(&w, &stock, outside, &[], &store), Err(Reason::OutOfReach));
    assert_eq!(check(&w, &stock, stand(1, 5, 8), &[], &store), Ok(()));
    assert_eq!(check(&w, &stock, Stand::inside(PersonId(1), PlaceId(0), 0, 1400, 1400), &[], &store), Ok(()));
    assert_eq!(check(&w, &stock, inn(1, 7, 13), &[], &store), Err(Reason::OutOfReach));
    let inn = Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(1));
    assert_eq!(check(&w, &stock, stand(1, 11, 8), &[], &inn), Err(Reason::NotAStore));
    assert_eq!(check(&w, &stock, stand(1, 5, 8), &[], &Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(9))), Err(Reason::NotAStore));
}

#[test]
fn check_refuses_a_take_from_a_closed_chest() {
    let w = town();
    let mut things = Things::new();
    let room = inn_floor(0, 9, 12);
    let chest = things.spawn(Kind::Chest, room, 1, Owner::Nobody).unwrap();
    let cup = things.spawn(Kind::Cup, At::In(chest), 1, Owner::Nobody).unwrap();
    things.set_open(chest, false).unwrap();
    let h = vec![Holdings::default(); 4];
    let me = inn(1, 9, 10);
    let take = Operation::Take(Lot::Thing(cup, 1));
    {
        let stock = Stock { things: &things, holds: &h };
        assert_eq!(check(&w, &stock, me, &[], &take), Err(Reason::Closed(chest)));
        assert_eq!(check(&w, &stock, me, &[], &Operation::Take(Lot::Thing(chest, 1))), Ok(()));
    }
    things.set_open(chest, true).unwrap();
    let stock = Stock { things: &things, holds: &h };
    assert_eq!(check(&w, &stock, me, &[], &take), Ok(()));
}

/// Person 0 works at the inn (place 1), person 1 at the store (place 0); nobody else has a record.
fn keeper_town() -> World {
    use crate::{Activity, Look, Person, Sheet, Skill, Slot, Temperament, Tension};
    use kernel::Unit;
    let person = |id: u32, work: u32| Person {
        id: PersonId(id),
        name: String::new(),
        trade: String::new(),
        age: 30,
        sex: crate::Sex::Man,
        look: Look::default(),
        temperament: Temperament { openness: Unit::HALF, discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF },
        home: PlaceId(work),
        work: PlaceId(work),
        routine: vec![Slot { minute: 0, activity: Activity::Work, place: PlaceId(work) }],
        rest: Tension::ZERO,
        sheet: Sheet::new([5; 7], [Skill::Read, Skill::Speak, Skill::Charm]),
        character: crate::Character::MID,
    };
    let mut w = town();
    w.people = vec![person(0, 1), person(1, 0)];
    w
}

/// The inn's barrel of grain, owned by the inn, in its room.
fn inn_barrel() -> (Things, ThingId, ThingId) {
    let mut things = Things::new();
    let barrel = things.spawn(Kind::Barrel, inn_floor(0, 9, 12), 1, Owner::Place(PlaceId(1))).unwrap();
    let grain = things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Place(PlaceId(1))).unwrap();
    (things, barrel, grain)
}

#[test]
fn a_keeper_takes_the_places_stock_from_a_barrel() {
    let w = keeper_town();
    let (things, _, grain) = inn_barrel();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    let take = Operation::Take(Lot::Thing(grain, 2));
    // The keeper stands inside the inn, far from the barrel: the stock is theirs wherever they stand there.
    assert_eq!(check(&w, &stock, inn(0, 12, 3), &[], &take), Ok(()));
    // Outside the inn the keeper cannot reach it.
    assert_eq!(check(&w, &stock, stand(0, 11, 9), &[], &take), Err(Reason::OutOfReach));
}

#[test]
fn a_keeper_takes_from_a_closed_barrel_of_their_place() {
    let w = keeper_town();
    let (mut things, barrel, grain) = inn_barrel();
    things.set_open(barrel, false).unwrap();
    let h = vec![Holdings::default(); 4];
    let take = Operation::Take(Lot::Thing(grain, 2));
    let stock = Stock { things: &things, holds: &h };
    assert_eq!(check(&w, &stock, inn(0, 12, 3), &[], &take), Ok(()));
    // A stranger is refused by ownership before the lid is read.
    assert_eq!(check(&w, &stock, inn(9, 9, 10), &[], &take), Err(Reason::NotYours));
    // The worker of another place is refused the same way.
    assert_eq!(check(&w, &stock, inn(1, 9, 10), &[], &take), Err(Reason::NotYours));
}

#[test]
fn a_closed_container_of_another_owner_still_refuses() {
    let w = keeper_town();
    let mut things = Things::new();
    let room = inn_floor(0, 9, 12);
    let chest = things.spawn(Kind::Chest, room, 1, Owner::Person(PersonId(0))).unwrap();
    let cup = things.spawn(Kind::Cup, At::In(chest), 1, Owner::Person(PersonId(0))).unwrap();
    things.set_open(chest, false).unwrap();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    // The keeper owns this chest, not the place: the lid is not theirs to open for the place's stock.
    assert_eq!(check(&w, &stock, inn(0, 9, 10), &[], &Operation::Take(Lot::Thing(cup, 1))), Err(Reason::Closed(chest)));
}

#[test]
fn a_stranger_may_not() {
    let w = keeper_town();
    let (things, _, grain) = inn_barrel();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    let take = Operation::Take(Lot::Thing(grain, 2));
    // Person 9 has no record in the town: standing in the inn within reach, still not theirs.
    assert_eq!(check(&w, &stock, inn(9, 9, 10), &[], &take), Err(Reason::NotYours));
}

#[test]
fn a_worker_of_another_place_may_not() {
    let w = keeper_town();
    let (things, _, grain) = inn_barrel();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    let take = Operation::Take(Lot::Thing(grain, 2));
    // Person 1 works at the store, and stands in the inn within reach of the barrel.
    assert_eq!(check(&w, &stock, inn(1, 9, 10), &[], &take), Err(Reason::NotYours));
}

#[test]
fn check_refuses_what_another_person_holds() {
    let w = town();
    let mut things = Things::new();
    let loaf = things.spawn(Kind::Loaf, At::Held(PersonId(2)), 1, Owner::Nobody).unwrap();
    let mine = things.spawn(Kind::Loaf, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
    let h = vec![Holdings::default(); 4];
    let stock = Stock { things: &things, holds: &h };
    let me = inn(1, 9, 10);
    let other = inn(3, 9, 10);
    let theirs = Lot::Thing(loaf, 1);
    assert_eq!(check(&w, &stock, me, &[other], &Operation::Give(theirs, PersonId(3))), Err(Reason::NotYours));
    assert_eq!(check(&w, &stock, me, &[other], &Operation::Drop(theirs)), Err(Reason::NotYours));
    assert_eq!(check(&w, &stock, me, &[other], &Operation::Take(theirs)), Err(Reason::NotYours));
    assert_eq!(check(&w, &stock, me, &[other], &Operation::Drop(Lot::Thing(mine, 1))), Ok(()));
    assert_eq!(check(&w, &stock, me, &[other], &Operation::Give(Lot::Thing(mine, 1), PersonId(3))), Ok(()));
}

#[test]
fn check_is_pure_over_seeded_random_states() {
    let w = town();
    for seed in 0..8u64 {
        let (things, _) = build_random(seed);
        let n = things.slots.len() as u32;
        let h: Vec<Holdings> = (0..4u64)
            .map(|p| {
                let mut x = Holdings::default();
                for (i, item) in Item::ALL.into_iter().enumerate() {
                    x.add(item, kernel::draw_below(seed, 98, p, i as u64, 0, 3) as u16);
                }
                x
            })
            .collect();
        let before = dig(&things);
        let stock = Stock { things: &things, holds: &h };
        for step in 0..300u64 {
            let r = |k: u64, m: u32| kernel::draw_below(seed, 97, step, k, 0, m);
            let who = Stand {
                who: PersonId(r(0, 4)),
                place: if r(1, 3) == 0 { None } else { Some(PlaceId(r(2, 2))) },
                level: r(19, 3) as i8 - 1,
                x: r(3, 4096) as i32,
                y: r(4, 4096) as i32,
            };
            let other = Stand { who: PersonId(r(5, 4)), x: who.x + r(6, 1024) as i32 - 512, y: who.y + r(7, 1024) as i32 - 512, ..who };
            let lot = if r(8, 2) == 0 {
                Lot::Thing(ThingId(r(9, n.max(1))), 1 + r(10, 3) as u16)
            } else {
                Lot::Count(Item::ALL[r(11, 10) as usize], r(12, 4) as u16)
            };
            let to = match r(13, 3) {
                0 => At::Tile(Pos::new(r(14, 16) as i32, r(15, 16) as i32)),
                1 => At::Floor { place: PlaceId(r(14, 2)), level: r(19, 3) as i8 - 1, x: r(15, 4096) as i32, y: r(16, 4096) as i32 },
                _ => At::In(ThingId(r(14, n.max(1)))),
            };
            let op = match r(17, 8) {
                0 => Operation::Drop(lot),
                1 => Operation::Place(lot, to),
                2 => Operation::Give(lot, PersonId(r(18, 4))),
                3 => Operation::Store(lot, PlaceId(r(18, 3))),
                4 => Operation::Equip(lot),
                5 => Operation::Use(lot),
                6 => Operation::Consume(lot),
                _ => Operation::Take(lot),
            };
            let first = check(&w, &stock, who, &[other], &op);
            assert_eq!(first, check(&w, &stock, who, &[other], &op), "seed {seed} step {step}");
        }
        assert_eq!(dig(&things), before, "seed {seed}");
    }
}
