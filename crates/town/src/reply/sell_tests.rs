use super::*;
use crate::ledger::Account;
use crate::living::Living;
use kernel::hash::Hash64;
use world::things::{At, Kind, Lot, Operation, Reason, Things};
use world::Params;

fn dig(t: &Things) -> u64 {
    let mut h = Hash64::new();
    t.digest(&mut h);
    h.finish()
}

/// A worker standing in the room of their own workplace, and a buyer with coins.
fn fixture() -> (world::World, Living, PersonId, PersonId, PlaceId, At) {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let l = Living::seed(&world, 1);
    let me = world.people.iter().find(|p| world.place(p.work).indoor).expect("a worker indoors").id;
    let inn = world.people[me.index()].work;
    let spot = crate::living::loose(&world, inn, 0);
    let buyer = world.people.iter().map(|p| p.id).find(|&p| p != me).unwrap();
    (world, l, me, buyer, inn, spot)
}

#[test]
fn store_inventory_excludes_the_keepers_pocket_and_includes_the_counter() {
    let mut f = crate::graph_view::fixture::fx();
    let (me, shop) = f.sim.world().people.iter().find(|p| f.sim.world().place(p.work).indoor).map(|p| (p.id, p.work)).unwrap();
    let tile = crate::living::loose(f.sim.world(), shop, 0);
    let stand = f.stands.iter_mut().find(|s| s.who == me).unwrap();
    *stand = handle::stand_at(me, tile);
    let mut l = Living::seed(f.sim.world(), 1);
    l.things = Things::new();
    l.things.spawn(Kind::Loaf, At::Held(me), 1, Owner::Person(me)).unwrap();
    let listed = |living: &Living, at| {
        let g = Ground { living: Some(living), ..f.ground() };
        would_sell_at(Kind::Loaf, me, f.player(), at, &g, &Trade::OLD)
    };
    assert!(listed(&l, None));
    assert!(!listed(&l, Some(shop)));
    let counter = l.things.spawn(Kind::Counter, tile, 1, Owner::Place(shop)).unwrap();
    l.things.spawn(Kind::Loaf, At::On(counter), 1, Owner::Place(shop)).unwrap();
    assert!(listed(&l, Some(shop)));
}

#[test]
fn sell_from_place_refuses_stock_of_another_place() {
    let (world, mut l, _keeper, buyer, inn, tile) = fixture();
    // Someone who does not work at the inn, standing in its room beside the inn's barrel.
    let other = (0..world.people.len() as u32).map(PersonId).find(|p| world.people[p.index()].work != inn).unwrap();
    let stands = [handle::stand_at(other, tile)];
    let barrel = l.things.spawn(Kind::Barrel, tile, 1, Owner::Place(inn)).unwrap();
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
    let stands = [handle::stand_at(me, tile)];
    let table = l.things.spawn(Kind::Table, tile, 1, Owner::Place(inn)).unwrap();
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

/// The spot the lot lies at, so that a worker standing there reaches it.
fn tile_of(l: &Living, lot: ThingId) -> At {
    let at = l.things.root(lot);
    assert!(matches!(at, At::Floor { .. }), "the lot lies in a room");
    at
}

fn organic() -> Trade<'static> {
    Trade { organic: true, ..Trade::OLD }
}

#[test]
fn a_stores_seller_names_its_wares_and_their_prices_from_the_files() {
    let (mut f, l, _, lamp, owner, _) = store_fixture();
    let tile = tile_of(&l, lamp);
    f.stands.iter_mut().find(|s| s.who == owner).map(|s| *s = handle::stand_at(s.who, tile));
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
    let (mut f, mut l, _, lamp, owner, clerk) = store_fixture();
    let tile = tile_of(&l, lamp);
    f.stands.iter_mut().filter(|s| s.who == clerk || s.who == owner).for_each(|s| *s = handle::stand_at(s.who, tile));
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

fn goods_named(f: &crate::graph_view::fixture::Fx, l: &Living, me: PersonId, tr: &Trade) -> crate::answers::exchange::Wares {
    let g = Ground { living: Some(l), ..f.ground() };
    crate::answers::exchange::wares(me, f.player(), None, &g, tr)
}

#[test]
fn the_store_sells_what_lies_on_its_shelves_and_the_tavern_host_keeps_to_bread_and_grain() {
    use crate::answers::exchange::Wares;
    use lingua::concepts::Concept;
    let (mut f, l, _, lamp, owner, _) = store_fixture();
    let tr = organic();
    let tile = tile_of(&l, lamp);
    f.stands.iter_mut().find(|s| s.who == owner).map(|s| *s = handle::stand_at(s.who, tile));
    assert_eq!(goods_named(&f, &l, owner, &tr), Wares::Goods(vec![Concept::Cup, Concept::Candle, Concept::Basket]));
    // The host stands at the tavern's counter: bread lies there; the bowls, cups and the regular's notebook lie on tables.
    let host = f.sim.world().people.iter().find(|p| p.trade == "host").expect("a host").id;
    let inn = f.sim.world().people[host.index()].work;
    let loaf = l.things.ids().into_iter().find(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Loaf && handle::lies_at(f.sim.world(), &l.things, id) == Some(inn))).expect("the tavern's bread");
    let tile = tile_of(&l, loaf);
    f.stands.iter_mut().find(|s| s.who == host).map(|s| *s = handle::stand_at(s.who, tile));
    let Wares::Goods(goods) = goods_named(&f, &l, host, &tr) else { panic!("the host sells") };
    assert!(goods.contains(&Concept::Bread), "{goods:?}");
    assert!(goods.iter().all(|c| !matches!(c, Concept::Bowl | Concept::Cup | Concept::Notebook | Concept::Table)), "{goods:?}");
}

#[test]
fn a_notebook_of_another_person_is_never_offered() {
    let (mut f, mut l, store, lamp, owner, clerk) = store_fixture();
    let tile = tile_of(&l, lamp);
    let shelf = match l.things.get(lamp).map(|t| t.at) { Some(At::On(s)) => s, _ => panic!("the lamp lies on a shelf") };
    let stranger = f.sim.world().people.iter().map(|p| p.id).find(|&p| f.sim.world().people[p.index()].work != store).expect("someone elsewhere");
    let book = l.things.spawn(Kind::Notebook, At::On(shelf), 1, Owner::Person(stranger)).expect("a notebook");
    let mate = l.things.spawn(Kind::Notebook, At::On(shelf), 1, Owner::Person(clerk)).expect("a co-worker's notebook");
    f.stands.iter_mut().filter(|s| s.who == owner).for_each(|s| *s = handle::stand_at(s.who, tile));
    let g = Ground { living: Some(&l), ..f.ground() };
    let lots = shelf_lots(&g, owner, Kind::Notebook);
    assert!(!lots.iter().any(|&(id, _)| id == book), "a stranger's notebook is not for sale at this store");
    assert!(lots.iter().any(|&(id, _)| id == mate), "a co-worker's notebook is offered: {lots:?}");
}

#[test]
fn a_count_is_met_from_two_lots_and_things_and_coins_are_conserved() {
    let (mut f, mut l, _, lamp, owner, _) = store_fixture();
    let tile = tile_of(&l, lamp);
    let buyer = f.player();
    f.stands.iter_mut().filter(|s| s.who == owner).for_each(|s| *s = handle::stand_at(s.who, tile));
    // Two lamps lie as two lots of one; give the second the first's shelf so one stand reaches both.
    let shelf = match l.things.get(lamp).map(|t| t.at) { Some(At::On(s)) => s, _ => panic!("on a shelf") };
    let second = l.things.spawn(Kind::Lamp, At::On(shelf), 1, Owner::Person(owner)).expect("a second lamp");
    l.ledger.open(Account::Person(buyer), 50);
    let parts = {
        let g = Ground { living: Some(&l), ..f.ground() };
        assert!(sale_stock(&g, owner, Kind::Lamp) >= 2);
        sale_plan(&g, owner, lamp, 2, 17)
    };
    assert_eq!(parts.iter().map(|p| u32::from(p.1)).sum::<u32>(), 2);
    assert_eq!(parts.iter().map(|p| p.2).sum::<u32>(), 17, "the coins of the parts sum to the price");
    assert_eq!(parts[0].0, lamp, "the lot asked for goes first");
    assert!(parts.len() == 2 && parts[1].0 != lamp && parts[1].0 > lamp, "then the next lot in id order: {parts:?} (the new lot is {second:?})");
    let total = |l: &Living| [owner, buyer].map(|p| l.ledger.coins(Account::Person(p))).iter().sum::<u32>();
    let (coins, lamps) = (total(&l), l.things.ids().iter().filter(|&&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Lamp)).count());
    assert!(sell_lots(&mut l, f.sim.world(), &f.stands, &parts, owner, buyer, 0), "the sale stands");
    assert_eq!(total(&l), coins);
    assert_eq!(l.things.ids().iter().filter(|&&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Lamp)).count(), lamps);
    assert!(parts.iter().all(|p| l.things.get(p.0).is_some_and(|t| t.at == At::Held(buyer))));
}

#[test]
fn a_failed_sale_of_several_lots_moves_nothing() {
    let (mut f, mut l, _, lamp, owner, _) = store_fixture();
    let tile = tile_of(&l, lamp);
    let buyer = f.player();
    f.stands.iter_mut().filter(|s| s.who == owner).for_each(|s| *s = handle::stand_at(s.who, tile));
    let shelf = match l.things.get(lamp).map(|t| t.at) { Some(At::On(s)) => s, _ => panic!("on a shelf") };
    l.things.spawn(Kind::Lamp, At::On(shelf), 1, Owner::Person(owner)).expect("a second lamp");
    l.ledger.open(Account::Person(buyer), 50);
    let parts = sale_plan(&Ground { living: Some(&l), ..f.ground() }, owner, lamp, 2, 17);
    assert_eq!(parts.len(), 2);
    // The second lot is gone from the shelf by the time the sale reaches it: the first lot must stay.
    l.things.move_to(parts[1].0, At::Held(buyer)).expect("the second lot is taken away");
    let (things, ledger) = (l.things.clone(), l.ledger.clone());
    assert!(!sell_lots(&mut l, f.sim.world(), &f.stands, &parts, owner, buyer, 0));
    assert_eq!(l.things.get(lamp).map(|t| (t.at, t.owner)), things.get(lamp).map(|t| (t.at, t.owner)), "the first lot did not move");
    assert_eq!(l.ledger.coins(Account::Person(buyer)), ledger.coins(Account::Person(buyer)));
    assert_eq!(l.ledger.coins(Account::Person(owner)), ledger.coins(Account::Person(owner)));
    // Too few coins: nothing moves either.
    let poor = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != buyer && p != owner && l.ledger.coins(Account::Person(p)) < 17).expect("a poor buyer");
    let snap = l.things.get(lamp).map(|t| (t.at, t.owner));
    assert!(!sell_lots(&mut l, f.sim.world(), &f.stands, &parts, owner, poor, 0));
    assert_eq!(l.things.get(lamp).map(|t| (t.at, t.owner)), snap);
}

#[test]
fn a_quote_for_a_count_that_several_lots_meet_is_priced_and_stands() {
    let (mut f, l, _, lamp, owner, _) = store_fixture();
    let tile = tile_of(&l, lamp);
    let buyer = f.player();
    f.stands.iter_mut().filter(|s| s.who == owner).for_each(|s| *s = handle::stand_at(s.who, tile));
    let g = Ground { living: Some(&l), ..f.ground() };
    let tr = organic();
    let lots = sale_lots(&g, owner, Kind::Lamp);
    assert!(lots.len() >= 2 && lots.iter().all(|&(_, n)| n == 1), "the store lays out single lamps: {lots:?}");
    let mut ask = Content::new(Concept::Cost);
    ask.thing = Arg::Thing { concept: Concept::Candle, det: Det::Bare, referent: None };
    ask.qty = Some(2);
    let mut ctx = know::context::Context::new(1);
    let (said, deed, _) = price(owner, buyer, &ask, &mut ctx, &g, Register::Plain, 0, tr.quote()).expect("a quote for two");
    let c = said.utt.content.as_ref().expect("a cost");
    assert_eq!((said.utt.act, c.pred, c.qty), (Act::Assert, Concept::Cost, Some(2)), "{said:?}");
    assert!(deed.is_none());
    let one = ask_for(Kind::Lamp, 1, sale_stock(&g, owner, Kind::Lamp), owner, buyer, &g, tr.stock()).expect("a unit price");
    assert_eq!(c.coins, Some(one * 2), "the price of the count is the unit price times the count");
    // The quote stands though no single lot holds the count.
    let q = Quote { me: owner, asker: buyer, thing: lots[0].0, qty: 2, coins: one * 2 };
    assert!(open_quote(&g.with_quote(Some(q)), owner, buyer).is_some());
    assert!(!in_stock(&g, owner, lots[0].0, 2), "no one lot holds two");
    let negotiated = Quote { coins: q.coins - 1, ..q };
    let requoted = |count| {
        let (plan, _) = super::pricing::priced_count(negotiated, count, &g, Register::Plain, 0, tr.stock()).expect("a standing price");
        plan.utt.content.and_then(|content| content.coins)
    };
    assert_eq!(requoted(2), Some(negotiated.coins), "the quoted lot keeps its exact total");
    assert_eq!(requoted(1), Some(one), "a different lot gets a fresh price when the old total is indivisible");
}
