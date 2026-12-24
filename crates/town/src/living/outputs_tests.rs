//! Contract C-OUT: `room_for_outputs` says whether every food of one production can be set out for the seller.
//! The oven is fired only when it does, so a production never leaves half its products without a place.

use super::tests::{fill_surfaces, host_of, strip, town};
use super::*;

/// A tavern with no Loaf or Stew, an optional stack of `stack` owned by `owner` on its counter, then every other
/// free place of its surfaces filled with cups.
fn full_counter(stack: Option<(Kind, Owner)>, free: usize) -> (World, Living, PlaceId, PersonId) {
    let w = town(1);
    let mut l = Living::seed(&w, 1);
    strip(&mut l, &[Kind::Loaf, Kind::Stew]);
    let tavern = l.ovens[0];
    let host = host_of(&w, &l);
    if let Some((kind, owner)) = stack {
        let counter = l.surfaces(&w, tavern)[0];
        l.ledger.import(&mut l.things, kind, 1, At::On(counter), owner).unwrap();
    }
    fill_surfaces(&w, &mut l, tavern);
    // Frees `free` places by taking cups off.
    for _ in 0..free {
        let cup = l.surfaces(&w, tavern).into_iter().flat_map(|s| l.things.contents(s)).find(|&o| l.things.get(o).is_some_and(|t| t.kind == Kind::Cup)).expect("a cup");
        let qty = l.things.get(cup).unwrap().qty;
        l.ledger.discard(&mut l.things, cup, qty.min(1)).unwrap();
    }
    (w, l, tavern, host)
}

const LOAF: (Kind, u16) = (Kind::Loaf, 1);
const STEW: (Kind, u16) = (Kind::Stew, 1);

#[test]
fn a_full_counter_takes_only_the_foods_that_join_a_stack() {
    let (w, l, tavern, host) = full_counter(Some((Kind::Loaf, Owner::Person(host_id()))), 0);
    assert_eq!(l.room_for_food(&w, tavern), 0);
    let fits = |outs: &[(Kind, u16)]| l.room_for_outputs(&w, tavern, host, outs);
    assert!(fits(&[LOAF]));
    assert!(!fits(&[STEW]), "no stack of stew and no free place");
    assert!(!fits(&[LOAF, STEW]), "the second product has no place");
    assert!(!fits(&[STEW, LOAF]), "the order of the products does not change the answer");
    assert!(fits(&[LOAF, LOAF]), "one stack takes both");
    assert!(fits(&[(Kind::Plank, 1)]), "what is not food is not set out");
    // The stack of the second product.
    let (w, l, tavern, host) = full_counter(Some((Kind::Stew, Owner::Person(host_id()))), 0);
    let fits = |outs: &[(Kind, u16)]| l.room_for_outputs(&w, tavern, host, outs);
    assert!(fits(&[STEW]) && !fits(&[LOAF]) && !fits(&[LOAF, STEW]) && !fits(&[STEW, LOAF]));
}

/// The host of the town every fixture here uses (the seller of the first tavern).
fn host_id() -> PersonId {
    let w = town(1);
    let l = Living::seed(&w, 1);
    host_of(&w, &l)
}

#[test]
fn a_stack_of_another_owner_is_not_a_stack_to_join() {
    let w = town(1);
    let other = w.people.iter().map(|p| p.id).find(|&p| p != host_id()).unwrap();
    let (w, l, tavern, host) = full_counter(Some((Kind::Loaf, Owner::Person(other))), 0);
    assert!(!l.room_for_outputs(&w, tavern, host, &[LOAF]));
}

#[test]
fn each_new_kind_needs_its_own_free_place() {
    // One free place, two new kinds: the production does not fit; one kind (even twice) does.
    let (w, l, tavern, host) = full_counter(None, 1);
    assert_eq!(l.room_for_food(&w, tavern), 1);
    let fits = |outs: &[(Kind, u16)]| l.room_for_outputs(&w, tavern, host, outs);
    assert!(!fits(&[LOAF, STEW]) && !fits(&[STEW, LOAF]));
    assert!(fits(&[LOAF]) && fits(&[STEW]) && fits(&[LOAF, LOAF]));
    // Two free places take both.
    let (w, l, tavern, host) = full_counter(None, 2);
    assert!(l.room_for_outputs(&w, tavern, host, &[LOAF, STEW]));
    // A stack of one kind and one free place: the joined kind needs none, the other takes the place.
    let (w, l, tavern, host) = full_counter(Some((Kind::Loaf, Owner::Person(host_id()))), 1);
    assert!(l.room_for_outputs(&w, tavern, host, &[LOAF, STEW]));
}

#[test]
fn the_oven_fires_only_for_a_production_that_has_its_place() {
    // Full counter, a loaf stack of the host to join, no stew: bread is baked and joins the stack, no stew is made.
    let (w, mut l, tavern, host) = full_counter(Some((Kind::Loaf, Owner::Person(host_id()))), 0);
    let mut rep = LivingReport::default();
    l.cook(&w, &mut rep);
    assert!(super::tests::made(&l, Recipe::Bake) > 0, "the bread joins its stack");
    assert_eq!(super::tests::made(&l, Recipe::Stew), 0, "no place for stew");
    for id in l.things.ids() {
        let t = l.things.get(id).unwrap();
        if edible(t.kind) && lies_at(&w, &l.things, id) == Some(tavern) {
            assert!(matches!(t.at, At::On(_)) && t.owner == Owner::Person(host), "{:?} {:?} {:?}", t.kind, t.at, t.owner);
        }
    }
    l.reconcile().unwrap();
}
