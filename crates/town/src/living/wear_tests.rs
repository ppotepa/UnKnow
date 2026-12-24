use super::tests::town;
use super::*;
use crate::ledger::Entry;

/// The town of `seed` with a store keeper and a smith among its people.
fn traded(seed: u64) -> (World, Living, PlaceId, PersonId, PersonId) {
    let mut w = town(seed);
    let store = w.places.iter().find(|p| p.kind == PlaceKind::Store).expect("a store").id;
    let free: Vec<usize> = (0..w.people.len()).filter(|&i| !matches!(w.people[i].trade.as_str(), "host" | "farmer" | "cook")).collect();
    let (k, s) = (free[0], free[1]);
    w.people[k].trade = "keeper".to_string();
    w.people[k].work = store;
    w.people[s].trade = "smith".to_string();
    let (keeper, smith) = (w.people[k].id, w.people[s].id);
    let l = Living::seed(&w, seed);
    (w, l, store, keeper, smith)
}

#[test]
fn a_loaf_bought_at_the_store_moves_coins_to_the_keeper() {
    let (w, mut l, store, keeper, _) = traded(1);
    l.ledger.mint(Account::Person(keeper), 20, 0);
    l.stock_shops(&w, 1);
    assert!(l.for_sale(&w, store) > 0, "the store has bread");
    let buyer = w.people.iter().find(|p| p.id != keeper && p.trade != "host").unwrap();
    let item = l.surfaces(&w, store).into_iter().flat_map(|s| l.things.contents(s)).find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
    let before = l.ledger.coins(Account::Person(keeper));
    l.ledger.sell(&w, &mut l.things, item, 1, keeper, buyer.id, PRICE, 1).unwrap();
    assert_eq!(l.ledger.coins(Account::Person(keeper)), before + PRICE);
    l.reconcile().unwrap();
}

#[test]
fn a_used_up_axe_is_bought_from_the_smith() {
    let (w, mut l, _, _, smith) = traded(1);
    let who = axe_holder(&w).unwrap();
    let axe = l.tool_of(who, Kind::Axe).unwrap();
    l.things.wear(axe, 100);
    let before = l.ledger.coins(Account::Person(smith));
    l.upkeep(&w, 1);
    assert!(l.tool_of(who, Kind::Axe).is_some());
    if who != smith {
        assert!(l.ledger.coins(Account::Person(smith)) > before);
    }
    assert!(l.ledger.entries().iter().any(|e| matches!(e, Entry::Crafted { kind: Kind::Axe, .. })));
    l.reconcile().unwrap();
}

#[test]
fn taking_leaves_the_ledger_reconciled_and_marked() {
    let (w, mut l, ..) = traded(1);
    let home = w.people[0].home;
    let thief = w.people.iter().find(|p| p.home != home).unwrap().id;
    let loaf = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf) && crate::handle::lies_at(&w, &l.things, i) == Some(home)).expect("a loaf at home");
    let by_it = crate::handle::at_lot(&l.things, thief, loaf);
    let got = l.taken(&w, home, &by_it, &crate::sight::Sight::of(&w, &[])).expect("something to take");
    assert_eq!(got.kind, Kind::Loaf);
    assert!(matches!(l.ledger.entries().last(), Some(Entry::Taken { by, .. }) if *by == thief));
    l.reconcile().unwrap();
}
