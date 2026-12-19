//! The execution of a sale through the ledger (matrix rows W15 and W16, packet P38): a sale that is no longer
//! the one that was agreed is refused and changes nothing, and an accepted sale is executed once. Tests only.
//!
//! What this file does not cover: a resident who has left, an expired quote (`speech/view.rs`, `STALE`) and a
//! full destination are decided above the ledger or by the store and are checked by the lab (`/stock`, `/coins`).

use kernel::hash::Hash64;
use kernel::id::PersonId;
use town::ledger::{Account, Ledger, No};
use world::things::{At, Kind, Owner, Refuse, Things};
use world::World;

const SELLER: PersonId = PersonId(1);
const BUYER: PersonId = PersonId(2);
const OTHER: PersonId = PersonId(3);

fn town() -> World {
    genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() })
}

fn digest(ledger: &Ledger, things: &Things) -> u64 {
    let mut h = Hash64::new();
    ledger.digest(&mut h);
    things.digest(&mut h);
    h.finish()
}

fn purses() -> Ledger {
    let mut ledger = Ledger::new();
    ledger.open(Account::Person(SELLER), 5);
    ledger.open(Account::Person(BUYER), 20);
    ledger.open(Account::Person(OTHER), 20);
    ledger
}

/// W15: the lot was sold to somebody else, or is no longer what was quoted: no substitute lot, no double spend.
#[test]
fn a_lot_that_has_changed_hands_cannot_be_sold_again() {
    let world = town();
    let mut things = Things::new();
    let mut ledger = purses();
    let grain = things.spawn(Kind::Grain, At::Held(SELLER), 10, Owner::Person(SELLER)).unwrap();
    let wood = things.spawn(Kind::Wood, At::Held(SELLER), 10, Owner::Person(SELLER)).unwrap();
    ledger.sell(&world, &mut things, grain, 10, SELLER, BUYER, 4, 1).unwrap();
    let before = digest(&ledger, &things);
    let entries = ledger.entries().len();
    // The same lot, quoted to somebody else: refused, and the wood of the same owner is not put in its place.
    assert_eq!(ledger.sell(&world, &mut things, grain, 10, SELLER, OTHER, 4, 2), Err(No::NotYours));
    assert_eq!(ledger.coins(Account::Person(OTHER)), 20);
    assert_eq!(ledger.coins(Account::Person(BUYER)), 16);
    assert_eq!(ledger.coins(Account::Person(SELLER)), 9);
    assert_eq!(things.get(wood).unwrap().qty, 10);
    assert!(things.held_by(SELLER).contains(&wood));
    assert_eq!(ledger.entries().len(), entries, "a refused sale writes nothing");
    assert_eq!(digest(&ledger, &things), before);
}

/// W15: a person who does not own the lot, and a quantity that is no longer there, are refused without a trace.
#[test]
fn a_stranger_or_a_shrunken_lot_is_refused_without_a_trace() {
    let world = town();
    let mut things = Things::new();
    let mut ledger = purses();
    let wood = things.spawn(Kind::Wood, At::Held(SELLER), 6, Owner::Person(SELLER)).unwrap();
    let before = digest(&ledger, &things);
    assert_eq!(ledger.sell(&world, &mut things, wood, 2, OTHER, BUYER, 1, 1), Err(No::NotYours));
    assert_eq!(ledger.sell(&world, &mut things, wood, 7, SELLER, BUYER, 1, 2), Err(No::Store(Refuse::TooFew)));
    assert_eq!(ledger.sell(&world, &mut things, wood, 0, SELLER, BUYER, 1, 3), Err(No::Store(Refuse::TooFew)));
    assert_eq!(digest(&ledger, &things), before);
    ledger.sell(&world, &mut things, wood, 4, SELLER, BUYER, 1, 4).unwrap();
    // Two are left: the sale of the four that were quoted cannot be made again from them.
    let after = digest(&ledger, &things);
    assert_eq!(ledger.sell(&world, &mut things, wood, 4, SELLER, BUYER, 1, 5), Err(No::Store(Refuse::TooFew)));
    assert_eq!(digest(&ledger, &things), after);
}

/// W16: one accepted sale is one execution: the goods reach the buyer, the coins reach the seller, and the books balance.
#[test]
fn an_accepted_sale_is_executed_once_and_the_books_balance() {
    let world = town();
    let mut things = Things::new();
    let mut ledger = purses();
    let grain = things.spawn(Kind::Grain, At::Held(SELLER), 10, Owner::Person(SELLER)).unwrap();
    let entries = ledger.entries().len();
    ledger.sell(&world, &mut things, grain, 4, SELLER, BUYER, 3, 1).unwrap();
    assert_eq!(ledger.entries().len(), entries + 2, "one payment and one move of goods");
    assert_eq!(ledger.coins(Account::Person(SELLER)), 8);
    assert_eq!(ledger.coins(Account::Person(BUYER)), 17);
    assert_eq!(things.get(grain).unwrap().qty, 6);
    let held = things.held_by(BUYER);
    assert_eq!(held.len(), 1);
    let lot = things.get(held[0]).unwrap();
    assert_eq!((lot.kind, lot.qty, lot.owner), (Kind::Grain, 4, Owner::Person(BUYER)));
    assert_eq!(things.total(Kind::Grain), 10, "goods are moved, not made");
    ledger.reconcile(&things, &[(Kind::Grain, 10)]).unwrap();
}

/// W16: too little money refuses the whole sale: no goods move and no coin is paid.
#[test]
fn a_buyer_without_the_money_gets_nothing_and_pays_nothing() {
    let world = town();
    let mut things = Things::new();
    let mut ledger = purses();
    let grain = things.spawn(Kind::Grain, At::Held(SELLER), 10, Owner::Person(SELLER)).unwrap();
    let before = digest(&ledger, &things);
    assert_eq!(ledger.sell(&world, &mut things, grain, 4, SELLER, BUYER, 21, 1), Err(No::Funds));
    assert_eq!(digest(&ledger, &things), before);
    assert!(things.held_by(BUYER).is_empty());
    assert_eq!(ledger.coins(Account::Person(BUYER)), 20);
    ledger.reconcile(&things, &[(Kind::Grain, 10)]).unwrap();
}
