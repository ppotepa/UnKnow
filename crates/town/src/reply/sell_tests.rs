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

/// A seed-1 town with its store furnished, the lot of the first lamp, its owner, and a co-worker of the owner.
fn store_fixture() -> (crate::graph_view::fixture::Fx, Living, PlaceId, ThingId, PersonId, PersonId) {
    let f = crate::graph_view::fixture::fx();
    let l = Living::seed(f.sim.world(), 1);
    let lamp = l.things.ids().into_iter().find(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Lamp)).expect("a store lamp");
    let Some(Owner::Person(owner)) = l.things.get(lamp).map(|t| t.owner) else { panic!("the store's goods belong to a worker") };
    let store = f.sim.world().people[owner.index()].work;
    let clerk = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != owner && f.sim.world().people[p.index()].work == store).expect("a co-worker");
    (f, l, store, lamp, owner, clerk)
}

/// The tile the lot lies at, so that a worker standing there reaches it.
fn tile_of(l: &Living, lot: ThingId) -> Pos {
    let At::Room(_, tile) = l.things.root(lot) else { panic!("the lot lies in a room") };
    tile
}

fn organic() -> Trade<'static> {
    Trade { organic: true, ..Trade::OLD }
}

#[test]
fn a_stores_seller_names_its_wares_and_their_prices_from_the_files() {
    let (mut f, l, store, lamp, owner, _) = store_fixture();
    let tile = tile_of(&l, lamp);
    f.stands.iter_mut().find(|s| s.who == owner).map(|s| { s.place = Some(store); s.tile = tile; });
    let g = Ground { living: Some(&l), ..f.ground() };
    let tr = organic();
    let asker = f.player();
    for kind in [Kind::Lamp, Kind::Cup, Kind::Basket] {
        assert!(would_sell(kind, owner, asker, &g, &tr), "{kind:?} is on the shelf and the files give it a worth");
        let one = ask_for(kind, 1, 2, owner, asker, &g, tr.stock()).expect("a price");
        assert_eq!(ask_for(kind, 2, 2, owner, asker, &g, tr.stock()), Some(one * 2), "the total is the unit times the count");
    }
    // The lamp is worth 8 coins; two on the shelf is less than the usual three, so it asks a little more.
    assert_eq!(ask_for(Kind::Lamp, 1, 3, owner, asker, &g, tr.stock()), Some(8));
    assert!(ask_for(Kind::Lamp, 1, 1, owner, asker, &g, tr.stock()) > Some(8));
    // What had a rule keeps it.
    assert_eq!(ask_for(Kind::Grain, 1, 5, owner, asker, &g, tr.stock()), Some(GRAIN_UNIT));
    // The world's worth serves the organic mode only.
    assert_eq!(ask_for(Kind::Lamp, 1, 3, owner, asker, &g, Trade::OLD.stock()), None, "the old mode keeps its rules");
}

#[test]
fn a_co_worker_sells_the_owners_lot_and_the_owner_is_paid() {
    let (mut f, mut l, store, lamp, owner, clerk) = store_fixture();
    let tile = tile_of(&l, lamp);
    f.stands.iter_mut().filter(|s| s.who == clerk || s.who == owner).for_each(|s| { s.place = Some(store); s.tile = tile; });
    let buyer = f.player();
    let tr = organic();
    let price = {
        let g = Ground { living: Some(&l), ..f.ground() };
        assert!(sale_lots(&g, clerk, Kind::Lamp).iter().any(|&(id, _)| id == lamp), "the clerk may sell the keeper's lamp");
        assert!(would_sell(Kind::Lamp, clerk, buyer, &g, &tr));
        ask_for(Kind::Lamp, 1, sale_stock(&g, clerk, Kind::Lamp), clerk, buyer, &g, tr.stock()).expect("a price")
    };
    l.ledger.open(Account::Person(buyer), 50);
    let total = |l: &Living| [owner, clerk, buyer].map(|p| l.ledger.coins(Account::Person(p))).iter().sum::<u32>();
    let (before, owner_before, things_before) = (total(&l), l.ledger.coins(Account::Person(owner)), l.things.ids().len());
    let seller = seller_of_stock(&l, lamp, clerk);
    assert_eq!(seller, owner);
    l.ledger.sell(f.sim.world(), &mut l.things, lamp, 1, seller, buyer, price, 0).expect("the sale");
    assert_eq!(l.things.get(lamp).map(|t| (t.at, t.owner)), Some((At::Held(buyer), Owner::Person(buyer))));
    assert_eq!(l.ledger.coins(Account::Person(owner)), owner_before + price, "the owner of the lot is paid");
    assert_eq!(total(&l), before, "coins are conserved");
    assert_eq!(l.things.ids().len(), things_before, "things are conserved");
}
