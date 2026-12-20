use super::*;
use crate::ledger::Account;
use crate::living::Living;
use kernel::hash::Hash64;
use world::things::{At, Kind, Lot, Operation, Reason, Things};
use world::{Params, Pos};

fn dig(t: &Things) -> u64 {
    let mut h = Hash64::new();
    t.digest(&mut h);
    h.finish()
}

/// A worker standing in the room of their own workplace, and a buyer with coins.
fn fixture() -> (world::World, Living, PersonId, PersonId, PlaceId, Pos) {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let l = Living::seed(&world, 1);
    let me = PersonId(0);
    let inn = world.people[me.index()].work;
    (world, l, me, PersonId(1), inn, Pos::new(2, 2))
}

#[test]
fn store_inventory_excludes_the_keepers_pocket_and_includes_the_counter() {
    let mut f = crate::graph_view::fixture::fx();
    let me = f.sim.world().people[0].id;
    let shop = f.sim.world().people[0].work;
    let tile = Pos::new(2, 2);
    let stand = f.stands.iter_mut().find(|s| s.who == me).unwrap();
    stand.place = Some(shop);
    stand.tile = tile;
    let mut l = Living::seed(f.sim.world(), 1);
    l.things = Things::new();
    l.things.spawn(Kind::Loaf, At::Held(me), 1, Owner::Person(me)).unwrap();
    let listed = |living: &Living, at| {
        let g = Ground { living: Some(living), ..f.ground() };
        would_sell_at(Kind::Loaf, me, f.player(), at, &g, &Trade::OLD)
    };
    assert!(listed(&l, None));
    assert!(!listed(&l, Some(shop)));
    let counter = l.things.spawn(Kind::Counter, At::Room(shop, tile), 1, Owner::Place(shop)).unwrap();
    l.things.spawn(Kind::Loaf, At::On(counter), 1, Owner::Place(shop)).unwrap();
    assert!(listed(&l, Some(shop)));
}

#[test]
fn sell_from_place_refuses_stock_of_another_place() {
    let (world, mut l, _keeper, buyer, inn, tile) = fixture();
    // Someone who does not work at the inn, standing in its room beside the inn's barrel.
    let other = (0..world.people.len() as u32).map(PersonId).find(|p| world.people[p.index()].work != inn).unwrap();
    let stands = [Stand { who: other, place: Some(inn), tile }];
    let barrel = l.things.spawn(Kind::Barrel, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
    let grain = l.things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Place(inn)).unwrap();
    l.things.set_open(barrel, false).unwrap();
    l.ledger.open(Account::Person(buyer), 10);
    let purse = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
    let before = dig(&l.things);
    assert_eq!(handle::vet(&world, &l.things, stands[0], &[], Operation::Take(Lot::Thing(grain, 2))), Err(Reason::NotYours));
    assert!(!sell_from_place(&mut l, &world, &stands, grain, 2, other, buyer, 2, 0));
    assert_eq!(dig(&l.things), before);
    assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), purse);
    assert_eq!(l.things.get(grain).map(|t| t.owner), Some(Owner::Place(inn)));
}

#[test]
fn sell_from_place_sells_an_item_on_the_counter_in_reach() {
    let (world, mut l, me, buyer, inn, tile) = fixture();
    let stands = [Stand { who: me, place: Some(inn), tile }];
    let table = l.things.spawn(Kind::Table, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
    let loaf = l.things.spawn(Kind::Loaf, At::On(table), 1, Owner::Place(inn)).unwrap();
    l.ledger.open(Account::Person(buyer), 10);
    let (purse, till) = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
    assert!(sell_from_place(&mut l, &world, &stands, loaf, 1, me, buyer, 2, 0));
    assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), (purse - 2, till + 2));
    assert_eq!(l.things.get(loaf).map(|t| t.owner), Some(Owner::Person(buyer)));
}
