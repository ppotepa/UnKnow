//! Card F173 (R5.1, S4.4): a transfer of goods splits stacks and keeps the reserve, and what it reports is what the ledger
//! and the stacks show. Written by reading the source; not compiled or run.

use super::*;
use crate::ledger::Entry;
use world::PlaceKind;
use world::Params;

fn town() -> World {
    genesis::generate(&Params { seed: 2, size: 44, people: 16, ..Params::default() })
}

/// A living world with the grain of every home and farm used up (through the ledger), so a test puts in only what it means to.
fn bare(world: &World) -> Living {
    let mut l = Living::seed(world, 2);
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        let kept = lies_at(world, &l.things, id).is_some_and(|p| world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)));
        if t.kind == Kind::Grain && kept {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
    l
}

fn put(l: &mut Living, world: &World, p: PlaceId, qty: u16, spot: usize) {
    l.ledger.import(&mut l.things, Kind::Grain, qty, crate::living::loose(world, p, spot), Owner::Place(p)).unwrap();
}

fn grain_in(world: &World, l: &Living, p: PlaceId) -> u32 {
    l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == Kind::Grain && lies_at(world, &l.things, t.id) == Some(p)).map(|t| u32::from(t.qty)).sum()
}

/// A home that may spare goods, and the place that receives them.
fn source_and_target(world: &World, l: &Living) -> (PlaceId, PlaceId) {
    let from = world.places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).find(|&h| l.may_spare(world, h)).expect("a home that may spare");
    let to = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).map(|p| p.id).expect("a tavern");
    (from, to)
}

#[test]
fn a_transfer_splits_the_stack_it_cuts_into_and_every_unit_changes_owner_with_its_ledger_entry() {
    let world = town();
    let mut l = bare(&world);
    let (from, to) = source_and_target(&world, &l);
    for (i, q) in [5u16, 5, 5].into_iter().enumerate() {
        put(&mut l, &world, from, q, i);
    }
    let (home0, gain0, all0, entries0) = (grain_in(&world, &l, from), grain_in(&world, &l, to), l.things.total(Kind::Grain), l.ledger.entries().len());
    assert_eq!(home0, 15);
    // keep 4 of 15: 11 to spare; 7 asked: the first stack whole and 2 cut from the second.
    assert_eq!(l.transfer(&world, Kind::Grain, 7, to, 4), (7, Some(from)));
    assert_eq!((grain_in(&world, &l, from), grain_in(&world, &l, to)), (8, gain0 + 7));
    assert_eq!(l.things.total(Kind::Grain), all0, "nothing made or lost");
    let moved: Vec<(u16, Owner, Owner)> = l.ledger.entries()[entries0..].iter().filter_map(|e| match e { Entry::Moved { qty, from, to, .. } => Some((*qty, *from, *to)), _ => None }).collect();
    assert_eq!(moved, vec![(5, Owner::Place(from), Owner::Place(to)), (2, Owner::Place(from), Owner::Place(to))], "one entry for each stack moved, in the order of their ids");
    assert_eq!(l.ledger.entries().len(), entries0 + 2, "no other entry");
    // the stacks left at the source are still the source's own; those at the target are the target's own
    for id in l.things.ids() {
        let t = *l.things.get(id).unwrap();
        if t.kind != Kind::Grain {
            continue;
        }
        match lies_at(&world, &l.things, id) {
            Some(p) if p == from => assert_eq!(t.owner, Owner::Place(from), "{id:?} at the source"),
            Some(p) if p == to && t.owner == Owner::Place(to) => {}
            Some(p) if p == to => assert!(!matches!(t.owner, Owner::Place(q) if q == from), "{id:?}: a unit left at the source's name in the target"),
            _ => {}
        }
    }
    l.reconcile().unwrap();
}

#[test]
fn a_transfer_to_a_target_that_holds_none_fills_it_and_the_reserve_stays_when_the_ask_is_larger() {
    let world = town();
    let mut l = bare(&world);
    let (from, to) = source_and_target(&world, &l);
    put(&mut l, &world, from, 6, 0);
    put(&mut l, &world, from, 3, 1);
    let gain0 = grain_in(&world, &l, to);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 50, to, 4), 5, "9 held, 4 kept: only 5 may go, however much is asked");
    assert_eq!((grain_in(&world, &l, from), grain_in(&world, &l, to)), (4, gain0 + 5));
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 50, to, 4), 0, "the reserve is not given on a second ask");
    assert_eq!((grain_in(&world, &l, from), grain_in(&world, &l, to)), (4, gain0 + 5));
    l.reconcile().unwrap();
}
