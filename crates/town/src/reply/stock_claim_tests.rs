use super::*;
use crate::living::Living;
use world::things::{At, Kind, Things};
use world::Params;

/// An inn with no stock at all, and the person who keeps it.
fn bare_inn() -> (world::World, Living, PersonId, PlaceId, At) {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let mut l = Living::seed(&world, 1);
    l.things = Things::new();
    let me = world.people.iter().find(|p| world.place(p.work).indoor).expect("a worker indoors").id;
    let inn = world.people[me.index()].work;
    let spot = crate::living::loose(&world, inn, 0);
    (world, l, me, inn, spot)
}

/// Fails on the old claim, which counted any loaf rooted in the room of the inn.
#[test]
fn a_loaf_in_a_private_closed_chest_is_not_the_inns_stock() {
    let (world, mut l, me, inn, tile) = bare_inn();
    assert!(!loaf_for_sale(&l, &world, inn), "no bread at all");
    let chest = l.things.spawn(Kind::Chest, tile, 1, Owner::Person(me)).unwrap();
    l.things.spawn(Kind::Loaf, At::In(chest), 4, Owner::Person(me)).unwrap();
    assert!(!loaf_for_sale(&l, &world, inn), "a private chest, open");
    l.things.set_open(chest, false).unwrap();
    assert!(!loaf_for_sale(&l, &world, inn), "a private chest, shut");
}

#[test]
fn a_loaf_the_inn_owns_or_a_worker_laid_on_a_surface_is_its_stock() {
    let (world, mut l, me, inn, tile) = bare_inn();
    let bread = l.things.spawn(Kind::Loaf, tile, 1, Owner::Place(inn)).unwrap();
    assert!(loaf_for_sale(&l, &world, inn), "the inn's own loaf");
    l.things.consume(bread, 1).unwrap();
    assert!(!loaf_for_sale(&l, &world, inn), "a consumed loaf is no stock");
    let counter = l.things.spawn(Kind::Counter, tile, 1, Owner::Place(inn)).unwrap();
    l.things.spawn(Kind::Loaf, At::On(counter), 2, Owner::Person(me)).unwrap();
    assert!(loaf_for_sale(&l, &world, inn), "a loaf of the keeper on the counter");
    // The same place elsewhere is not the inn.
    let other = world.places.iter().map(|p| p.id).find(|&p| p != inn).unwrap();
    assert!(!loaf_for_sale(&l, &world, other));
}
